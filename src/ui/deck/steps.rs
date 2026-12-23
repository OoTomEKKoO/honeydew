//! The DECK's step sequencer: what its 16 pads and the STEP page's knobs do to a clip. Pure edits of a [`Clip`]; the notes and
//! hits are the ones the piano roll and the drum editor show.
//!
//! A step is one of the song's grid steps (a sixteenth by default). A note or hit belongs to the step it starts in, so one
//! moved late ([`Field::Timing`]) stays on its pad. The clip's loop never changes here but by [`set_bars`].

use crate::song::{Clip, Event, PPQ, TimeSig};

/// The steps the pads show at once.
pub const PADS: usize = 16;
/// The lengths a step's note takes, in steps.
pub const LENGTHS: [f64; 11] = [0.25, 0.5, 1.0, 2.0, 3.0, 4.0, 6.0, 8.0, 12.0, 16.0, 32.0];
/// The bars a clip can be made.
pub const BARS: [u32; 7] = [1, 2, 3, 4, 8, 12, 16];
/// The latest a step can be moved, as a part of a step: it stays on its own pad.
const LATEST: f64 = 0.95;

/// What the pads write: notes of a pitched track, or the hits of one drum sound (its slot in the kit).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Voice {
    Notes,
    Drum(u8),
}

/// What a new step gets: the STEP page's knobs while no step is held.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pen {
    pub key: u8,
    pub velocity: u8,
    /// In steps.
    pub len: f64,
}

impl Default for Pen {
    fn default() -> Self {
        Self {
            key: 60,
            velocity: Event::DEFAULT_VELOCITY,
            len: 1.0,
        }
    }
}

/// A value of a step's notes or hits that a knob turns.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Field {
    /// The note's key: the value is the key itself.
    Key,
    /// 0 to 1.
    Velocity,
    /// In steps.
    Length,
    /// How late in its step it starts, 0 to 1 of [`LATEST`].
    Timing,
    /// 0 to 1, 0.5 the middle.
    Pan,
    /// A hit's pitch, 0 to 1, 0.5 none.
    Pitch,
    /// A hit's chance, 0 to 1.
    Chance,
    /// A hit's repeats, 0 to 8.
    Repeat,
}

/// The steps in `clip`'s loop.
pub fn count(clip: &Clip, sig: TimeSig) -> usize {
    let steps = clip.loop_len_beats.max(0.0) * f64::from(sig.steps_per_beat());
    // A loop that ends inside a step has that step.
    (steps - 1e-6).ceil().clamp(0.0, 4096.0) as usize
}

fn is(e: &Event, voice: Voice) -> bool {
    match (*e, voice) {
        (Event::Note { .. }, Voice::Notes) => true,
        (Event::Drum { pad, .. }, Voice::Drum(p)) => pad == p,
        _ => false,
    }
}

/// The notes or hits that start in `step`, by index.
pub fn at(clip: &Clip, voice: Voice, step: usize, sig: TimeSig) -> Vec<usize> {
    (clip.events.iter().enumerate())
        .filter(|(_, e)| is(e, voice) && sig.step_of(e.pos()) == step)
        .map(|(i, _)| i)
        .collect()
}

/// The strongest velocity in `step` (0 to 1), `None` for an empty one.
pub fn level(clip: &Clip, voice: Voice, step: usize, sig: TimeSig) -> Option<f32> {
    (at(clip, voice, step, sig).into_iter())
        .map(|i| match clip.events[i] {
            Event::Note { velocity, .. } | Event::Drum { velocity, .. } => velocity,
            _ => 0,
        })
        .max()
        .map(|v| f32::from(v) / 255.0)
}

/// Whether a note that started earlier still sounds in `step`.
pub fn tied(clip: &Clip, step: usize, sig: TimeSig) -> bool {
    let start = f64::from(sig.step_start(step));
    clip.events.iter().any(|e| match *e {
        Event::Note { pos, len_beats, .. } => {
            let end = f64::from(pos) + len_beats * f64::from(PPQ);
            sig.step_of(pos) < step && end > start + 1.0
        }
        _ => false,
    })
}

/// A new note or hit on `step`. False past the clip's loop.
pub fn put(clip: &mut Clip, voice: Voice, step: usize, sig: TimeSig, pen: &Pen) -> bool {
    if step >= count(clip, sig) {
        return false;
    }
    let pos = sig.step_start(step);
    // It ends with the loop at the latest: a clip never grows by a tapped step.
    let room = clip.loop_len_beats - f64::from(pos) / f64::from(PPQ);
    let len_beats = (pen.len / f64::from(sig.steps_per_beat())).min(room);
    let event = match voice {
        Voice::Notes => Event::Note {
            pos,
            len_beats,
            key: pen.key.min(127),
            velocity: pen.velocity,
            pan: Event::DEFAULT_PAN,
            slide: false,
        },
        Voice::Drum(pad) => Event::Drum {
            pos,
            len_beats: (1.0 / f64::from(sig.steps_per_beat())).min(room),
            pad,
            velocity: pen.velocity,
            pan: Event::DEFAULT_PAN,
            value: Event::DEFAULT_PITCH,
            repeat: 0,
            chance: Event::ALWAYS,
        },
    };
    let i = clip.events.partition_point(|e| e.pos() <= pos);
    clip.events.insert(i, event);
    true
}

/// Takes everything of `voice` off `step`; whether there was anything.
pub fn clear(clip: &mut Clip, voice: Voice, step: usize, sig: TimeSig) -> bool {
    let before = clip.events.len();
    (clip.events).retain(|e| !(is(e, voice) && sig.step_of(e.pos()) == step));
    clip.events.len() != before
}

fn byte(v: f64) -> u8 {
    (v.clamp(0.0, 1.0) * 255.0).round() as u8
}

/// Field `field` of `e`, `None` for one it lacks.
pub fn get(e: &Event, field: Field, sig: TimeSig) -> Option<f64> {
    let timing = |pos: u32| {
        let start = sig.step_start(sig.step_of(pos));
        (f64::from(pos - start) / sig.step_ticks() / LATEST).clamp(0.0, 1.0)
    };
    match *e {
        Event::Note {
            pos,
            len_beats,
            key,
            velocity,
            pan,
            ..
        } => Some(match field {
            Field::Key => f64::from(key),
            Field::Velocity => f64::from(velocity) / 255.0,
            Field::Length => len_beats * f64::from(sig.steps_per_beat()),
            Field::Timing => timing(pos),
            Field::Pan => f64::from(pan) / 254.0,
            _ => return None,
        }),
        Event::Drum {
            pos,
            velocity,
            pan,
            value,
            repeat,
            chance,
            ..
        } => Some(match field {
            Field::Velocity => f64::from(velocity) / 255.0,
            Field::Timing => timing(pos),
            Field::Pan => f64::from(pan) / 254.0,
            Field::Pitch => match value == Event::DEFAULT_PITCH {
                true => 0.5,
                false => f64::from(value) / f64::from(u16::MAX),
            },
            Field::Chance => f64::from(chance) / 100.0,
            Field::Repeat => f64::from(repeat),
            _ => return None,
        }),
        _ => None,
    }
}

/// Sets field `field` of `e` to `v`, in the field's own unit, kept in its range.
pub fn set(e: &mut Event, field: Field, v: f64, sig: TimeSig) {
    if !v.is_finite() {
        return;
    }
    let late = |pos: u32| {
        let step = sig.step_of(pos);
        let to = f64::from(sig.step_start(step)) + v.clamp(0.0, 1.0) * LATEST * sig.step_ticks();
        // The last tick of the step at most, whatever the rounding.
        (to.floor() as u32).min(sig.step_start(step + 1).saturating_sub(1))
    };
    match e {
        Event::Note {
            pos,
            len_beats,
            key,
            velocity,
            pan,
            ..
        } => match field {
            Field::Key => *key = v.round().clamp(0.0, 127.0) as u8,
            Field::Velocity => *velocity = byte(v).max(1),
            Field::Length => *len_beats = v.max(0.05) / f64::from(sig.steps_per_beat()),
            Field::Timing => *pos = late(*pos),
            Field::Pan => *pan = (v.clamp(0.0, 1.0) * 254.0).round() as u8,
            _ => {}
        },
        Event::Drum {
            pos,
            velocity,
            pan,
            value,
            repeat,
            chance,
            ..
        } => match field {
            Field::Velocity => *velocity = byte(v).max(1),
            Field::Timing => *pos = late(*pos),
            Field::Pan => *pan = (v.clamp(0.0, 1.0) * 254.0).round() as u8,
            Field::Pitch => {
                *value = match (v - 0.5).abs() < 1e-3 {
                    true => Event::DEFAULT_PITCH,
                    false => (v.clamp(0.0, 1.0) * f64::from(u16::MAX)).round() as u16,
                }
            }
            Field::Chance => *chance = (v.clamp(0.0, 1.0) * 100.0).round() as u8,
            Field::Repeat => *repeat = v.round().clamp(0.0, 8.0) as u8,
            _ => {}
        },
        _ => {}
    }
}

/// The events a knob starts to turn: those flagged in `which` that have `field`, by index, with its value now.
pub fn grab(events: &[Event], which: &[bool], field: Field, sig: TimeSig) -> Vec<(usize, f64)> {
    (events.iter().zip(which).enumerate())
        .filter(|(_, (_, on))| **on)
        .filter_map(|(i, (e, _))| Some((i, get(e, field, sig)?)))
        .collect()
}

/// Sets field `field` of the `grabbed` events to where it was plus `by`: they keep their differences, past an end and back.
/// A note stays in its step whatever its timing. Re-sorts nothing ([`sort`] at the end of the turn).
pub fn turn(events: &mut [Event], grabbed: &[(usize, f64)], field: Field, by: f64, sig: TimeSig) {
    for &(i, from) in grabbed {
        if let Some(e) = events.get_mut(i) {
            set(e, field, from + by, sig);
        }
    }
}

/// Puts the events back in order after an edit that moved some.
pub fn sort(clip: &mut Clip) {
    clip.events.sort_by_key(Event::pos);
}

/// Makes the clip `bars` bars long. Longer: the new bars repeat what is there. Shorter: what lies behind goes. The length is
/// the user's own from then on (`loop_free`), so the editors do not fit it back.
pub fn set_bars(clip: &mut Clip, bars: u32, sig: TimeSig) {
    let new = f64::from(bars.max(1) * sig.bar_beats());
    let old = clip.loop_len_beats;
    if old <= 0.0 || (new - old).abs() < 1e-9 {
        return;
    }
    let ticks = |beats: f64| (beats * f64::from(PPQ)).round();
    let shift = |e: &Event, by: f64| {
        let mut e = *e;
        match &mut e {
            Event::Note { pos, .. }
            | Event::Drum { pos, .. }
            | Event::Automation { pos, .. }
            | Event::Envelope { pos, .. } => *pos = (f64::from(*pos) + by).round() as u32,
        }
        e
    };
    let whole = clip.events.clone();
    let mut at = old;
    while at < new - 1e-9 {
        (clip.events).extend(whole.iter().map(|e| shift(e, ticks(at))));
        at += old;
    }
    let end = ticks(new);
    clip.events.retain(|e| f64::from(e.pos()) < end);
    for e in &mut clip.events {
        if let Event::Note { pos, len_beats, .. } | Event::Drum { pos, len_beats, .. } = e {
            *len_beats = len_beats.min(new - f64::from(*pos) / f64::from(PPQ));
        }
    }
    sort(clip);
    clip.loop_len_beats = new;
    clip.file.loop_free = true;
    // A clip that showed its loop once goes on doing so.
    if clip.visible_len_beats > 0.0 && (clip.visible_len_beats - old).abs() < 1e-9 {
        clip.visible_len_beats = new;
    }
    if clip.offset_beats >= new {
        clip.offset_beats = 0.0;
    }
}

/// The tick of the clip's own content that sounds at song tick `tick`; `None` outside the clip.
pub fn local(clip: &Clip, tick: u64) -> Option<f64> {
    let loop_ticks = clip.loop_ticks()?;
    let into = tick.checked_sub(u64::from(clip.start_tick))? as f64;
    (into < clip.visible_ticks())
        .then(|| (into + clip.offset_beats * f64::from(PPQ)).rem_euclid(loop_ticks))
}

/// The step that sounds at song tick `tick` ([`local`]).
pub fn playing(clip: &Clip, tick: u64, sig: TimeSig) -> Option<usize> {
    local(clip, tick).map(|t| sig.step_of(t as u32))
}

/// The hits of drum sound `pad`, for the clipboard.
pub fn copy(clip: &Clip, pad: u8) -> Vec<Event> {
    (clip.events.iter())
        .filter(|e| is(e, Voice::Drum(pad)))
        .copied()
        .collect()
}

/// `hits` in place of drum sound `pad`'s own, as far as they fit in the loop.
pub fn paste(clip: &mut Clip, pad: u8, hits: &[Event]) {
    let end = clip.loop_len_beats * f64::from(PPQ);
    clip.events.retain(|e| !is(e, Voice::Drum(pad)));
    for &hit in hits {
        let mut hit = hit;
        if let Event::Drum { pad: p, .. } = &mut hit {
            *p = pad;
        }
        if f64::from(hit.pos()) < end {
            clip.events.push(hit);
        }
    }
    sort(clip);
}

/// Moves every hit of drum sound `pad` onto its nearest step, round the loop's end.
pub fn quantize(clip: &mut Clip, pad: u8, sig: TimeSig) {
    let n = count(clip, sig).max(1);
    for e in &mut clip.events {
        if let Event::Drum { pos, pad: p, .. } = e
            && *p == pad
        {
            *pos = sig.step_start((f64::from(*pos) / sig.step_ticks()).round() as usize % n);
        }
    }
    sort(clip);
}

/// Plays the steps of drum sound `pad` from the last to the first.
pub fn reverse(clip: &mut Clip, pad: u8, sig: TimeSig) {
    let n = count(clip, sig).max(1);
    for e in &mut clip.events {
        if let Event::Drum { pos, pad: p, .. } = e
            && *p == pad
        {
            *pos = sig.step_start(n - 1 - sig.step_of(*pos).min(n - 1));
        }
    }
    sort(clip);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::song::{Lane, LaneKind};

    fn clip() -> Clip {
        let mut lane = Lane::new(LaneKind::Notes);
        lane.add_clip(0, 4.0).clone()
    }
    const SIG: TimeSig = TimeSig {
        subdivision: 4,
        beats_per_bar: 4,
    };

    #[test]
    fn a_step_is_set_felt_and_taken_away() {
        let mut c = clip();
        assert_eq!(count(&c, SIG), 16);
        assert!(put(&mut c, Voice::Notes, 4, SIG, &Pen::default()));
        assert!(!put(&mut c, Voice::Notes, 16, SIG, &Pen::default()));
        assert_eq!(c.events[0].pos(), PPQ);
        assert_eq!(level(&c, Voice::Notes, 4, SIG), Some(0.8));
        assert!(clear(&mut c, Voice::Notes, 4, SIG));
        assert!(!clear(&mut c, Voice::Notes, 4, SIG) && c.events.is_empty());
    }

    #[test]
    fn a_drum_sound_leaves_the_others_alone() {
        let mut c = clip();
        put(&mut c, Voice::Drum(0), 0, SIG, &Pen::default());
        put(&mut c, Voice::Drum(3), 0, SIG, &Pen::default());
        assert_eq!(at(&c, Voice::Drum(0), 0, SIG).len(), 1);
        clear(&mut c, Voice::Drum(0), 0, SIG);
        assert_eq!(level(&c, Voice::Drum(3), 0, SIG), Some(0.8));
    }

    #[test]
    fn every_field_reads_back_what_was_set_and_a_late_step_stays_on_its_pad() {
        let mut c = clip();
        put(&mut c, Voice::Drum(1), 15, SIG, &Pen::default());
        let e = &mut c.events[0];
        for (field, v) in [
            (Field::Velocity, 0.4),
            (Field::Timing, 1.0),
            (Field::Pitch, 0.75),
            (Field::Chance, 0.5),
            (Field::Repeat, 3.0),
        ] {
            set(e, field, v, SIG);
            let read = get(e, field, SIG).unwrap();
            assert!((read - v).abs() < 0.05, "{field:?}: {read}");
        }
        set(e, Field::Pitch, 0.5, SIG);
        assert!(matches!(e, Event::Drum { value, .. } if *value == Event::DEFAULT_PITCH));
        assert_eq!(at(&c, Voice::Drum(1), 15, SIG), [0]);
        set(&mut c.events[0], Field::Velocity, f64::NAN, SIG);
        assert!(get(&c.events[0], Field::Velocity, SIG).unwrap() > 0.3);
    }

    #[test]
    fn a_long_note_is_tied_over_the_next_steps() {
        let mut c = clip();
        let pen = Pen {
            len: 3.0,
            ..Pen::default()
        };
        put(&mut c, Voice::Notes, 0, SIG, &pen);
        let on: Vec<bool> = (0..4).map(|s| tied(&c, s, SIG)).collect();
        assert_eq!(on, [false, true, true, false]);
        // The last step's note ends with the loop.
        put(&mut c, Voice::Notes, 15, SIG, &pen);
        assert!(c.content_end_beats() <= 4.0);
    }

    #[test]
    fn more_bars_repeat_the_pattern_and_fewer_cut_it() {
        let mut c = clip();
        put(&mut c, Voice::Notes, 2, SIG, &Pen::default());
        set_bars(&mut c, 2, SIG);
        assert_eq!(count(&c, SIG), 32);
        assert_eq!(at(&c, Voice::Notes, 18, SIG).len(), 1);
        // The editors' own fit leaves it.
        c.fit_loop(4);
        assert_eq!(c.loop_len_beats, 8.0);
        set_bars(&mut c, 1, SIG);
        assert_eq!((c.events.len(), c.loop_len_beats), (1, 4.0));
    }

    #[test]
    fn the_running_step_follows_the_loop() {
        let mut c = clip();
        c.start_tick = 512;
        c.visible_len_beats = 8.0;
        assert_eq!(playing(&c, 100, SIG), None);
        assert_eq!(playing(&c, 512 + 33, SIG), Some(1));
        assert_eq!(playing(&c, 512 + 512, SIG), Some(0));
        assert_eq!(playing(&c, 512 + 1024, SIG), None);
    }

    #[test]
    fn a_turn_keeps_the_differences_past_an_end_and_back() {
        let mut c = clip();
        put(&mut c, Voice::Notes, 0, SIG, &Pen::default());
        put(&mut c, Voice::Notes, 1, SIG, &Pen::default());
        set(&mut c.events[1], Field::Velocity, 0.4, SIG);
        let held = grab(&c.events, &[true, true], Field::Velocity, SIG);
        turn(&mut c.events, &held, Field::Velocity, 0.5, SIG);
        let v = |c: &Clip, i: usize| get(&c.events[i], Field::Velocity, SIG).unwrap();
        assert_eq!(v(&c, 0), 1.0);
        turn(&mut c.events, &held, Field::Velocity, 0.1, SIG);
        assert!((v(&c, 0) - 0.9).abs() < 0.01 && (v(&c, 1) - 0.5).abs() < 0.01);
    }

    #[test]
    fn a_sounds_pattern_is_copied_quantized_and_reversed() {
        let mut c = clip();
        put(&mut c, Voice::Drum(0), 1, SIG, &Pen::default());
        set(&mut c.events[0], Field::Timing, 0.9, SIG);
        let hits = copy(&c, 0);
        paste(&mut c, 2, &hits);
        quantize(&mut c, 2, SIG);
        assert_eq!(at(&c, Voice::Drum(2), 2, SIG).len(), 1);
        assert_eq!(at(&c, Voice::Drum(0), 1, SIG).len(), 1);
        reverse(&mut c, 2, SIG);
        assert_eq!(at(&c, Voice::Drum(2), 13, SIG).len(), 1);
    }
}
