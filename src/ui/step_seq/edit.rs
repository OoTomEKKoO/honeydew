//! The drum-lane edits behind the step grid and the row menu, on song data only.
//! A drum hit is an [`Event::Drum`] whose `pad` is the row.

use std::collections::{BTreeMap, HashMap};

use honeydew_audio::sequencer::apply_drum_swing;

use crate::song::{Clip, Event, Lane, LaneKind, PPQ, PadCycle, TimeSig};
use crate::ui::graph_lane::Prop;

// The grid has d = `TDIV` byte 0 steps a beat; step i starts at tick round(i·PPQ/d) ([`TimeSig::step_start`]). A new
// pattern's loop is one bar (b = byte 1 beats).

/// The most steps Fill writes and a copy or paste reaches: 32 bars of 4/4 (against a file's huge loop).
pub const MAX_STEPS: usize = 512;

/// Rows of the grid: one per kit pad, and more if events use higher pads.
pub fn row_count(lane: &Lane, kit_pads: usize) -> usize {
    lane.clips
        .iter()
        .flat_map(|c| &c.events)
        .filter_map(pad_of)
        .map(|p| usize::from(p) + 1)
        .max()
        .unwrap_or(0)
        .max(kit_pads)
}

pub fn pad_of(e: &Event) -> Option<u8> {
    match *e {
        Event::Drum { pad, .. } => Some(pad),
        _ => None,
    }
}

fn with_pad(mut e: Event, to: u8) -> Event {
    if let Event::Drum { pad, .. } = &mut e {
        *pad = to;
    }
    e
}

/// The step of a hit at tick `pos`: llround(start·d) (the active step and Rotate). A hit Swing moved past half a step
/// (at d = 8, Swing over 0.5) is on the next one.
pub fn step_of(pos: u32, sig: TimeSig) -> usize {
    // `as` saturates.
    (f64::from(pos) * f64::from(sig.steps_per_beat()) / f64::from(PPQ)).round() as usize
}

/// The ticks whose step ([`step_of`]) is `step`, first and last.
fn step_span(step: usize, sig: TimeSig) -> (i64, i64) {
    let w = f64::from(PPQ) / f64::from(sig.steps_per_beat());
    let first = ((step as f64 - 0.5) * w).ceil().max(0.0) as i64;
    (first, ((step as f64 + 0.5) * w).ceil() as i64 - 1)
}

fn in_step(e: &Event, pad: u8, step: usize, sig: TimeSig) -> bool {
    cell_of(e, sig) == Some((pad, step))
}

/// A hit at the start of `step`, pitch centred, no repeat.
fn hit(pad: u8, step: usize, len_beats: f64, velocity: u8, pan: u8, sig: TimeSig) -> Event {
    Event::Drum {
        chance: Event::ALWAYS,
        pos: sig.step_start(step),
        len_beats,
        pad,
        velocity,
        pan,
        value: Event::DEFAULT_PITCH,
        repeat: 0,
    }
}

/// Inserts `e` after every event at or before its position, keeping the clip sorted.
fn insert(events: &mut Vec<Event>, e: Event) {
    let i = events.partition_point(|x| x.pos() <= e.pos());
    events.insert(i, e);
}

/// The hit each (pad, step) cell shows, on any step (the grid has no end): of several in a cell, the last in clip
/// order (drawn on top, as the graph lane draws them).
pub fn cells(clip: &Clip, sig: TimeSig) -> HashMap<(u8, usize), &Event> {
    (clip.events.iter())
        .filter_map(|e| Some((cell_of(e, sig)?, e)))
        .collect()
}

/// A step's start tick `tick` moved by the drum Swing `amount` as the Swing dialog moves it (odd steps start
/// 0.125·amount beat late); unmoved for an invalid amount.
fn swung(tick: u32, sig: TimeSig, amount: f64) -> u32 {
    let mut t = [i64::from(tick)];
    match apply_drum_swing(&mut t, sig.steps_per_beat(), amount, false) {
        Ok(()) => u32::try_from(t[0]).unwrap_or(tick),
        Err(_) => tick,
    }
}

/// The strongest swing a row takes on this grid: its late steps stay a tick short of the next step's half, so that each
/// hit is still on its own step.
pub fn most_swing(sig: TimeSig) -> f64 {
    let step = 1.0 / f64::from(sig.steps_per_beat());
    ((0.5 * step - 1.0 / f64::from(PPQ)) / 0.125).clamp(0.0, 1.0)
}

/// How late a swing of `amount` plays a hit, in ticks.
fn late(amount: f64) -> i64 {
    (0.125 * amount * f64::from(PPQ)).round() as i64
}

/// Moves the hits of row `pad` in place: `to` gets a hit's step and how many ticks it is off it, and says the new ones.
fn shift(clip: &mut Clip, pad: u8, sig: TimeSig, to: impl Fn(usize, i64) -> i64) {
    for e in &mut clip.events {
        if let Some((p, step)) = cell_of(e, sig)
            && p == pad
        {
            let start = i64::from(sig.step_start(step));
            let off = i64::from(e.pos()) - start;
            // Never out of its step.
            let (first, last) = step_span(step, sig);
            *e = with_pos(*e, (start + to(step, off)).clamp(first, last) as u32);
        }
    }
    clip.events.sort_by_key(Event::pos);
}

/// Row `pad` swings by `amount` (at most [`most_swing`]) instead of `was`: every other one of its hits
/// ([`Clip::swing_grain`]) moves by the difference, so that what it was off the grid by hand stays. Its later hits have
/// it too ([`Clip::pad_swing`]).
pub fn set_pad_swing(clip: &mut Clip, pad: u8, was: f64, amount: f64, sig: TimeSig) {
    let amount = amount.clamp(0.0, most_swing(sig));
    let grain = clip.swing_grain(pad, sig.steps_per_beat());
    let had = late(was.min(most_swing(sig)));
    shift(clip, pad, sig, |step, off| {
        if step % (2 * grain) != grain {
            return off;
        }
        // Songs from before the wider grids have a swing on such rows that never moved them.
        let has = grain == 1 || (off - had).abs() < off.abs();
        off - if has { had } else { 0 } + late(amount)
    });
    clip.file.pad_swings.retain(|s| s.0 != pad);
    clip.file.pad_swings.push((pad, amount as f32));
    clip.file.pad_swings.sort_by_key(|s| s.0);
}

/// After an edit of row `pad`, whose swing moved every other hit on a grid of `was` steps before: if it plays another
/// grid now, the swing goes over to that one.
pub fn settle_swing(clip: &mut Clip, pad: u8, was: usize, sig: TimeSig) {
    let grain = clip.swing_grain(pad, sig.steps_per_beat());
    let own = clip.file.pad_swings.iter().find(|s| s.0 == pad);
    let Some(late) = own.map(|s| late(f64::from(s.1))).filter(|&l| l > 0) else {
        return;
    };
    // An edit puts a hit on an off step late by itself, whatever the row's grid is.
    if grain == was && grain == 1 {
        return;
    }
    shift(clip, pad, sig, |step, off| {
        let has = (off - late).abs() < off.abs();
        match step % (2 * grain) == grain {
            true if !has => off + late,
            false if has => off - late,
            _ => off,
        }
    });
}

/// Removes every hit of `pad` inside `step`, or, when there is none, adds one a step long with `velocity` and `pan`
/// (the remembered values), at the step's start moved by the lane's Swing: `swing` is (the song's `TDIV`, amount),
/// applied as the Swing dialog does ([`swing`]; odd subdivisions only). Returns the cell of the hit it added, if it
/// added one ([`cell_of`]: the next step for a hit Swing moved past half a step).
pub fn toggle(
    clip: &mut Clip,
    pad: u8,
    step: usize,
    velocity: u8,
    pan: u8,
    (sig, amount): (TimeSig, f64),
) -> Option<(u8, usize)> {
    let before = clip.events.len();
    clip.events.retain(|e| !in_step(e, pad, step, sig));
    if clip.events.len() != before {
        return None;
    }
    let len = 1.0 / f64::from(sig.steps_per_beat());
    let e = hit(pad, step, len, velocity, pan, sig);
    let e = with_pos(e, swung(e.pos(), sig, amount));
    insert(&mut clip.events, e);
    cell_of(&e, sig)
}

/// `Clear`: removes the row's hits.
pub fn clear(clip: &mut Clip, pad: u8) {
    clip.events.retain(|e| pad_of(e) != Some(pad));
}

/// `Fill every step` (1), `Fill each 2 step` (2), `Fill each 4 step` (4) in step mode: [`fill_hits`] with hits 0
/// long, on the grid's at most [`MAX_STEPS`] steps.
pub fn fill(clip: &mut Clip, pad: u8, every: usize, sig: TimeSig) {
    fill_hits(clip, pad, every, sig, 0.0, MAX_STEPS);
}

/// Fill, N = `every`, both drum modes: every hit of row `pad` goes, past the loop too, then for j = 0, N, 2N, … below
/// llround(loopLen·d), d = TDIV byte 0, a hit at step j's start (j/d beat, [`TimeSig::step_start`]), `len_beats` long,
/// at velocity 255 and pan centred (the remembered values are for taps). Over at most `most` subdivisions (a NaN or
/// negative loop makes none).
pub fn fill_hits(
    clip: &mut Clip,
    pad: u8,
    every: usize,
    sig: TimeSig,
    len_beats: f64,
    most: usize,
) {
    clear(clip, pad);
    // `as` saturates: NaN and negatives give 0.
    let count =
        ((clip.loop_len_beats * f64::from(sig.steps_per_beat())).round() as usize).min(most);
    for j in (0..count).step_by(every.max(1)) {
        (clip.events).push(hit(pad, j, len_beats, 255, Event::DEFAULT_PAN, sig));
    }
    // Stable: the new hits follow what was at their positions, as `insert` puts them, in one sort.
    clip.events.sort_by_key(Event::pos);
}

/// `Rotate right` / `Rotate left`: over n = llround(L·d) steps, every hit of row `pad` goes, and each occupied step i
/// (a hit's step is llround(start·d)) comes back at the start of step (i ± 1) mod n, keeping its length and values;
/// several on one step collapse to the last in clip order. The lane's Swing (`swing` is the song's `TDIV` and the
/// amount) is re-applied to the moved hits at once, so a hit moved onto the loop's last (odd) step ends past the loop,
/// which the host's refit then doubles. A loop under half a step rotates nothing.
pub fn rotate(clip: &mut Clip, pad: u8, right: bool, (sig, amount): (TimeSig, f64)) {
    let d = f64::from(sig.steps_per_beat());
    let n = (clip.loop_len_beats * d).round();
    // NaN too (`as` saturates a huge loop).
    if n.is_nan() || n < 1.0 {
        return;
    }
    // A pad with a cycle of its own rotates inside it.
    let n = cycle_of(clip, pad, sig).map_or(n as i64, |(len, _)| len as i64);
    let r = if right { 1 } else { -1 };
    let mut moved = BTreeMap::new();
    clip.events.retain(|e| {
        if pad_of(e) != Some(pad) {
            return true;
        }
        let i = step_of(e.pos(), sig) as i64;
        moved.insert((i + r).rem_euclid(n), *e);
        false
    });
    for (j, e) in moved {
        let start = sig.step_start(usize::try_from(j).unwrap_or(0));
        insert(&mut clip.events, with_pos(e, swung(start, sig, amount)));
    }
}

/// `pos` in step `from` moved to step `to`, keeping its offset from the step's start (before it, for a hit nearest
/// the step from below) but never out of `to`'s ticks ([`step_span`]; steps of a fractional width differ by a tick).
fn to_step(pos: u32, from: usize, to: usize, sig: TimeSig) -> u32 {
    let off = i64::from(pos) - i64::from(sig.step_start(from));
    let (first, last) = step_span(to, sig);
    let at = (i64::from(sig.step_start(to)) + off).clamp(first, last);
    u32::try_from(at).unwrap_or(u32::MAX)
}

/// The graph lane's paint: `pad`'s hits in `step` take `value` for `prop`.
pub fn set_prop(clip: &mut Clip, pad: u8, step: usize, prop: Prop, value: u16, sig: TimeSig) {
    for e in &mut clip.events {
        if cell_of(e, sig) == Some((pad, step)) {
            prop.set(e, value);
        }
    }
}

/// The (pad, step) cell of a drum hit ([`step_of`]).
pub fn cell_of(e: &Event, sig: TimeSig) -> Option<(u8, usize)> {
    pad_of(e).map(|pad| (pad, step_of(e.pos(), sig)))
}

/// The floating `Copy`: the hits in `cells` are copied as many steps on as the cells span, first to last (clip
/// `Copy` on a one-step grid), each copy replacing what its cell held; returns the copies' cells. Copies past
/// [`MAX_STEPS`] are dropped; each keeps its offset into its step. (The host fits the loop to the hits after it, as
/// after every hit edit.)
pub fn copy_steps(clip: &mut Clip, cells: &[(u8, usize)], sig: TimeSig) -> Vec<(u8, usize)> {
    let steps = cells.iter().map(|c| c.1);
    let (Some(first), Some(last)) = (steps.clone().min(), steps.max()) else {
        return Vec::new();
    };
    let shift = last - first + 1;
    let copies: Vec<Event> = (clip.events.iter())
        .filter_map(|&e| Some((e, cell_of(&e, sig)?)))
        // ponytail: copies past MAX_STEPS are dropped, a 32-bar ceiling; lift it when the grid's loop may outgrow it.
        .filter(|(_, c)| cells.contains(c) && c.1 + shift < MAX_STEPS)
        .map(|(e, c)| with_pos(e, to_step(e.pos(), c.1, c.1 + shift, sig)))
        .collect();
    land(&mut clip.events, copies, sig)
}

/// `Paste` at step `at` (as the automation editor's): the first step of the clipboard's `hits` lands on `at`, the
/// others keep their pads and their distances in steps from it; each keeps its offset into its step, replaces what its
/// cell held, and is dropped past [`MAX_STEPS`]. Returns the pasted cells.
pub fn paste_steps(clip: &mut Clip, hits: &[Event], at: usize, sig: TimeSig) -> Vec<(u8, usize)> {
    let cells = hits.iter().filter_map(|e| Some((*e, cell_of(e, sig)?)));
    let Some(first) = cells.clone().map(|(_, c)| c.1).min() else {
        return Vec::new();
    };
    let pasted = cells
        .map(|(e, c)| (e, c.1, at + (c.1 - first)))
        // ponytail: as copy_steps, pasted hits past MAX_STEPS are dropped.
        .filter(|&(_, _, to)| to < MAX_STEPS)
        .map(|(e, from, to)| with_pos(e, to_step(e.pos(), from, to, sig)))
        .collect();
    land(&mut clip.events, pasted, sig)
}

/// Puts `hits` into `events`, each replacing what its cell held; returns their cells, sorted.
fn land(events: &mut Vec<Event>, hits: Vec<Event>, sig: TimeSig) -> Vec<(u8, usize)> {
    let mut targets: Vec<(u8, usize)> = hits.iter().filter_map(|e| cell_of(e, sig)).collect();
    targets.sort_unstable();
    targets.dedup();
    events.retain(|e| cell_of(e, sig).is_none_or(|c| !targets.contains(&c)));
    for e in hits {
        insert(events, e);
    }
    targets
}

/// A drag of the hits in `cells` by (`rows`, `steps`) in step mode: each goes to the start of its new step with the
/// row's Swing re-applied (`swing` is the song's `TDIV` and each pad's amount), one step long, and replaces what its new
/// cell held. The group keeps its shape: the shift stops at step 0 and at the rows `0..row_count`. Returns the moved
/// hits' cells, sorted.
pub fn move_steps(
    events: &mut Vec<Event>,
    cells: &[(u8, usize)],
    (rows, steps): (i64, i64),
    row_count: usize,
    (sig, amount): (TimeSig, &dyn Fn(u8) -> f64),
) -> Vec<(u8, usize)> {
    let pads = cells.iter().map(|c| i64::from(c.0));
    let (Some(top), Some(bottom)) = (pads.clone().min(), pads.max()) else {
        return Vec::new();
    };
    let first = cells.iter().map(|c| c.1).min().unwrap_or(0) as i64;
    let rows = rows.min(row_count as i64 - 1 - bottom).max(-top);
    let steps = steps.max(-first);
    let len = 1.0 / f64::from(sig.steps_per_beat());
    let mut moved = Vec::new();
    events.retain(|e| match cell_of(e, sig) {
        Some(c) if cells.contains(&c) => {
            moved.push(*e);
            false
        }
        _ => true,
    });
    let moved = (moved.into_iter())
        .filter_map(|e| {
            let (pad, step) = cell_of(&e, sig)?;
            let to = (step as i64 + steps) as usize;
            let row = (i64::from(pad) + rows) as u8;
            let mut e = with_pad(e, row);
            if let Event::Drum { len_beats, .. } = &mut e {
                *len_beats = len;
            }
            Some(with_pos(e, swung(sig.step_start(to), sig, amount(row))))
        })
        .collect();
    land(events, moved, sig)
}

/// The floating `Delete`: removes every hit in `cells`.
pub fn delete_steps(clip: &mut Clip, cells: &[(u8, usize)], sig: TimeSig) {
    clip.events
        .retain(|e| cell_of(e, sig).is_none_or(|c| !cells.contains(&c)));
}

fn with_pos(mut e: Event, to: u32) -> Event {
    if let Event::Drum { pos, .. } = &mut e {
        *pos = to;
    }
    e
}

/// The event lists of every clip in the channel's drum lanes: pad indices are the channel's.
fn drum_events(lanes: &mut [Lane]) -> impl Iterator<Item = &mut Vec<Event>> {
    lanes
        .iter_mut()
        .filter(|l| l.kind == LaneKind::Drums)
        .flat_map(|l| l.clips.iter_mut().map(|c| &mut c.events))
}

/// What the drum clips keep of their single rows ([`drum_events`]).
fn drum_files(lanes: &mut [Lane]) -> impl Iterator<Item = &mut crate::song::ClipFileState> {
    lanes
        .iter_mut()
        .filter(|l| l.kind == LaneKind::Drums)
        .flat_map(|l| l.clips.iter_mut().map(|c| &mut c.file))
}

/// `Clone`: in every drum clip of the channel, a copy of `pad`'s hits becomes row `pad + 1` and the later rows
/// move down one. The menu disables `Clone` once the rows fill the 22 pads; past pad 255 (pads are `u8`) nothing
/// moves.
pub fn clone_row(lanes: &mut [Lane], pad: u8) {
    let Some(below) = pad.checked_add(1) else {
        return;
    };
    for file in drum_files(lanes) {
        // The copy has the row's own length and swing.
        let cycle = file.pad_cycles.iter().find(|c| c.pad == pad).copied();
        let swing = file.pad_swings.iter().find(|s| s.0 == pad).copied();
        let down = |p: &mut u8| *p = if *p > pad { p.saturating_add(1) } else { *p };
        file.pad_cycles.iter_mut().for_each(|c| down(&mut c.pad));
        file.pad_swings.iter_mut().for_each(|s| down(&mut s.0));
        let cycle = cycle.map(|c| PadCycle { pad: below, ..c });
        file.pad_cycles.extend(cycle);
        file.pad_swings.extend(swing.map(|s| (below, s.1)));
        file.pad_cycles.sort_by_key(|c| c.pad);
        file.pad_swings.sort_by_key(|s| s.0);
    }
    for events in drum_events(lanes) {
        let copies: Vec<Event> = events
            .iter()
            .filter(|e| pad_of(e) == Some(pad))
            .map(|e| with_pad(*e, below))
            .collect();
        for e in events.iter_mut() {
            if let Some(p) = pad_of(e)
                && p > pad
            {
                *e = with_pad(*e, p.saturating_add(1));
            }
        }
        for e in copies {
            insert(events, e);
        }
    }
}

/// `Delete`: removes `pad`'s hits from every drum clip of the channel; the later rows move up one.
pub fn delete_row(lanes: &mut [Lane], pad: u8) {
    for file in drum_files(lanes) {
        file.pad_cycles.retain(|c| c.pad != pad);
        file.pad_swings.retain(|s| s.0 != pad);
        let up = |p: &mut u8| *p -= u8::from(*p > pad);
        file.pad_cycles.iter_mut().for_each(|c| up(&mut c.pad));
        file.pad_swings.iter_mut().for_each(|s| up(&mut s.0));
    }
    for events in drum_events(lanes) {
        events.retain(|e| pad_of(e) != Some(pad));
        for e in events.iter_mut() {
            if let Some(p) = pad_of(e)
                && p > pad
            {
                *e = with_pad(*e, p - 1);
            }
        }
    }
}

/// The drum editor's Swing (regular grid): every hit moves to the audio crate's `apply_drum_swing` of its position in
/// `from`, the clip's positions (one per event) before the swing edit. Playback plays the moved hits as they are; d is
/// the subdivision (`TDIV` byte 0; 0 counts as 1). Nothing happens when `from` no longer matches the clip or the amount
/// is invalid.
pub fn swing(clip: &mut Clip, from: &[u32], sig: TimeSig, amount: f64) {
    if from.len() != clip.events.len() {
        return;
    }
    let mut ticks: Vec<i64> = from.iter().map(|&p| i64::from(p)).collect();
    if apply_drum_swing(&mut ticks, sig.steps_per_beat(), amount, false).is_err() {
        return;
    }
    for (e, tick) in clip.events.iter_mut().zip(ticks) {
        if let Event::Drum { pos, .. } = e {
            *pos = u32::try_from(tick).unwrap_or(0);
        }
    }
    clip.events.sort_by_key(Event::pos);
    clip.file.pad_swings.clear();
}

// ---------------------------------------------------------------------------------------------------------------------
// The SEQ strip's lane edits: a pad's own length (`LEN`, `OFS`), Euclid, Random and Mutate. A pad's pattern lives in the
// first `len` steps of the clip's content; the engine plays it over and over from the clip's start
// ([`Clip::drum_plays`]), so the grid shows it repeated and every edit of a repeat is an edit of the pattern.
// ---------------------------------------------------------------------------------------------------------------------

/// The steps of the clip's loop (the pattern the grid shows).
pub fn loop_steps(clip: &Clip, sig: TimeSig) -> usize {
    // `as` saturates: NaN and negatives give 0.
    (clip.loop_len_beats * f64::from(sig.steps_per_beat())).round() as usize
}

/// A pad's own cycle as (length, offset) in steps, `None` while it follows the clip's loop.
pub fn cycle_of(clip: &Clip, pad: u8, sig: TimeSig) -> Option<(usize, usize)> {
    let c = clip.pad_cycle(pad)?;
    let len = step_of(c.len_ticks, sig).max(1);
    Some((len, step_of(c.offset_ticks, sig) % len))
}

/// The steps a pad plays in, as (length, offset): its cycle, or the clip's loop with no offset.
pub fn lane_span(clip: &Clip, pad: u8, sig: TimeSig) -> (usize, usize) {
    cycle_of(clip, pad, sig).unwrap_or((loop_steps(clip, sig).max(1), 0))
}

/// The pattern step the grid's column `column` of pad `pad` stands for: the column itself for a pad on the clip's loop,
/// else `(column + offset) mod length` — the cycle repeats, and an offset rotates it.
pub fn unfold(clip: &Clip, pad: u8, column: usize, sig: TimeSig) -> usize {
    match cycle_of(clip, pad, sig) {
        Some((len, ofs)) => (column + ofs) % len,
        // A column past the loop but inside the clip's visible length is a repeat of the loop.
        None => {
            let n = loop_steps(clip, sig);
            if n > 0 && column >= n && column < visible_steps(clip, sig) {
                column % n
            } else {
                column
            }
        }
    }
}

/// The steps of the clip's visible length: the loop's repeats show in the grid too.
pub fn visible_steps(clip: &Clip, sig: TimeSig) -> usize {
    // `as` saturates: NaN and negatives give 0.
    (clip.visible_ticks() / f64::from(PPQ) * f64::from(sig.steps_per_beat())).round() as usize
}

/// Sets a pad's own length and offset in steps. A length of at least the clip's loop with no offset is no cycle (the pad
/// follows the loop); a longer one grows the loop to hold it (kept by hand, as the playlist's loop handle does).
pub fn set_cycle(clip: &mut Clip, pad: u8, len: usize, offset: usize, sig: TimeSig) {
    let len = len.clamp(1, MAX_STEPS);
    let offset = offset % len;
    clip.file.pad_cycles.retain(|c| c.pad != pad);
    let n = loop_steps(clip, sig);
    if offset == 0 && len == n {
        return;
    }
    if len > n {
        let beats = (len as f64 / f64::from(sig.steps_per_beat())).ceil();
        clip.loop_len_beats = clip.loop_len_beats.max(beats);
        clip.file.loop_free = true;
    }
    clip.file.pad_cycles.push(PadCycle {
        pad,
        len_ticks: sig.step_start(len),
        offset_ticks: sig.step_start(offset),
    });
    clip.file.pad_cycles.sort_by_key(|c| c.pad);
}

/// A new hit of row `pad` on `step`, as a tap makes it.
fn tap_hit(pad: u8, step: usize, velocity: u8, pan: u8, (sig, amount): (TimeSig, f64)) -> Event {
    let e = hit(
        pad,
        step,
        1.0 / f64::from(sig.steps_per_beat()),
        velocity,
        pan,
        sig,
    );
    with_pos(e, swung(e.pos(), sig, amount))
}

/// `EUCLID`: the row's hits go and `hits` are spread as evenly as they go over the pad's steps, the first one `rotation`
/// steps late. More hits than steps fill every step.
pub fn euclid(
    clip: &mut Clip,
    pad: u8,
    (hits, rotation): (usize, usize),
    (velocity, pan): (u8, u8),
    swing: (TimeSig, f64),
) {
    let (n, _) = lane_span(clip, pad, swing.0);
    clear(clip, pad);
    let hits = hits.min(n);
    for k in 0..hits {
        let step = (k * n / hits + rotation) % n;
        insert(&mut clip.events, tap_hit(pad, step, velocity, pan, swing));
    }
}

/// A small, seedable generator: the same seed gives the same pattern (testable), the strip draws a fresh seed per tap.
fn next(state: &mut u64) -> f32 {
    *state ^= *state << 13;
    *state ^= *state >> 7;
    *state ^= *state << 17;
    ((*state >> 40) as f32) / ((1u64 << 24) as f32)
}

/// `ROLL`: the row's hits go and every step of the pad gets a hit with the chance `density` (0…1), its velocity
/// lowered by up to `variation` (0…1) of `velocity`.
pub fn roll(
    clip: &mut Clip,
    pad: u8,
    (density, variation): (f32, f32),
    seed: u64,
    (velocity, pan): (u8, u8),
    swing: (TimeSig, f64),
) {
    let (n, _) = lane_span(clip, pad, swing.0);
    clear(clip, pad);
    let mut state = seed | 1;
    for step in 0..n {
        let (chance, soften) = (next(&mut state), next(&mut state));
        if chance < density {
            let v = f32::from(velocity) * (1.0 - 0.7 * variation * soften);
            let v = v.round().clamp(24.0, 255.0) as u8;
            insert(&mut clip.events, tap_hit(pad, step, v, pan, swing));
        }
    }
}

/// `MUT`: every step of the pad flips (a hit goes, an empty step gets one) with the chance `amount` (0…1) halved, so a
/// full amount changes about half the pattern and a small one nudges it.
pub fn mutate(
    clip: &mut Clip,
    pad: u8,
    amount: f32,
    seed: u64,
    (velocity, pan): (u8, u8),
    swing: (TimeSig, f64),
) {
    let (n, _) = lane_span(clip, pad, swing.0);
    let mut state = seed | 1;
    for step in 0..n {
        if next(&mut state) < amount * 0.5 {
            let sig = swing.0;
            let before = clip.events.len();
            clip.events.retain(|e| !in_step(e, pad, step, sig));
            if clip.events.len() == before {
                insert(&mut clip.events, tap_hit(pad, step, velocity, pan, swing));
            }
        }
    }
}

/// [`cells`] as the grid shows them: a pad with a cycle of its own shows its pattern repeated over the clip's loop, rotated
/// by its offset ([`unfold`]), and not the hits past the cycle, which are silent. Other pads are as in [`cells`].
pub fn display_cells(clip: &Clip, sig: TimeSig) -> HashMap<(u8, usize), &Event> {
    let mut shown = cells(clip, sig);
    let (n, visible) = (
        loop_steps(clip, sig),
        visible_steps(clip, sig).min(MAX_STEPS),
    );
    if clip.file.pad_cycles.is_empty() && visible <= n {
        return shown;
    }
    let pattern = shown.clone();
    for c in &clip.file.pad_cycles {
        shown.retain(|&(pad, _), _| pad != c.pad);
    }
    // A pad with a cycle of its own shows it over the whole clip, rotated by its offset; the others show the loop's
    // repeats past the loop.
    for c in &clip.file.pad_cycles {
        for column in 0..n.max(visible).min(MAX_STEPS) {
            let step = unfold(clip, c.pad, column, sig);
            if let Some(&e) = pattern.get(&(c.pad, step)) {
                shown.insert((c.pad, column), e);
            }
        }
    }
    if n > 0 {
        for (&(pad, step), &e) in &pattern {
            if step >= n || clip.pad_cycle(pad).is_some() {
                continue;
            }
            let mut column = step + n;
            while column < visible {
                shown.insert((pad, column), e);
                column += n;
            }
        }
    }
    shown
}

/// The dice of the shown graph-lane property: `prop` of the hits of row `pad` moves by a random amount of up to `amount`
/// (0…1) of its range, either way, kept inside it. Only the hits on `steps` (pattern steps) while there are any given,
/// else all the row's. No hit is added or removed.
pub fn randomize_prop(
    clip: &mut Clip,
    pad: u8,
    steps: &[usize],
    (prop, amount): (Prop, f32),
    seed: u64,
    sig: TimeSig,
) {
    let mut state = seed | 1;
    let amount = amount.clamp(0.0, 1.0);
    for e in &mut clip.events {
        if pad_of(e) != Some(pad) {
            continue;
        }
        if !steps.is_empty() && !steps.contains(&step_of(e.pos(), sig)) {
            continue;
        }
        let Some(now) = prop.get(e) else { continue };
        // From −1 to 1, then the range's share; the stored law keeps a value in its limits.
        let shift = (next(&mut state) * 2.0 - 1.0) * amount;
        prop.set(e, prop.stored(prop.frac(now) + shift));
    }
}
