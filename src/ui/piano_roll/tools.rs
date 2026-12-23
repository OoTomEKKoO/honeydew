//! The DECK's EDIT pads on the piano roll's selection: fixed keys that move, copy and cut the chosen notes, so that no finger
//! has to hit a note. They work on the roll's clip whether the roll is drawn or not.

use eframe::egui::Context;

use super::notes::*;
use super::{PianoRoll, note_clipboard, set_note_clipboard};
use crate::song::{Clip, Event, PPQ, Song};

/// One EDIT pad.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tool {
    /// Up or down by this many tones of the project scale (semitones under Chromatic).
    Tones(i32),
    Octave(i32),
    /// Earlier or later by this many grid steps.
    Steps(i32),
    /// Longer (true) or shorter by a step, a note no longer than a step doubled or halved.
    Length(bool),
    Duplicate,
    Delete,
    Split,
    /// Each note reaches the next one.
    Join,
    Quantize,
    Copy,
    Paste,
    /// The next note becomes the selection, and after the last one the first.
    Next,
    All,
}

/// What a tool did, for the caller to report.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Done {
    /// The clip changed: a final song edit.
    pub edited: bool,
    /// The selection or the clipboard changed.
    pub selected: bool,
    /// The keys to sound for a moment.
    pub sound: Vec<u8>,
}

impl PianoRoll {
    /// Brings the selection in line with the clip, as the next drawn frame would: a clip changed elsewhere has none.
    fn sync(&mut self, song: &Song) {
        let events = self.clip(song).map_or(&[][..], |c| &c.events);
        if events != self.seen.as_slice() || self.selected.len() != events.len() {
            self.seen = events.to_vec();
            self.selected = vec![false; events.len()];
        }
    }

    /// The clip's notes the knobs and tools act on: the selection, or every note while none is chosen.
    pub(crate) fn chosen(&mut self, song: &Song) -> Vec<bool> {
        self.sync(song);
        targets(&self.seen, &self.selected)
    }

    /// How many notes are selected.
    pub(crate) fn selected_count(&self) -> usize {
        self.selected.iter().filter(|s| **s).count()
    }

    /// The clip was edited by the caller with its events in place (a knob of the NOTE page): the selection stays.
    pub(crate) fn edited_in_place(&mut self, song: &Song) {
        if let Some(clip) = self.clip(song)
            && clip.events.len() == self.selected.len()
        {
            self.seen = clip.events.clone();
        }
    }

    /// Puts the clip's notes in order after a knob moved some, the selection along with them.
    pub(crate) fn sort_in_place(&mut self, song: &mut Song) {
        let mut sel = std::mem::take(&mut self.selected);
        let known = self.clip(song).is_some_and(|c| c.events == self.seen);
        if let Some(clip) = self.clip_mut(song).filter(|_| known) {
            sort(&mut clip.events, &mut sel);
            self.seen = clip.events.clone();
        }
        self.selected = sel;
    }

    /// Applies `tool` to the clip. `playhead` is the clip's own tick a paste goes to.
    pub(crate) fn tool(
        &mut self,
        ctx: &Context,
        song: &mut Song,
        tool: Tool,
        playhead: Option<f64>,
    ) -> Done {
        self.sync(song);
        let sig = song.time_sig;
        let (root, mask) = project_scale(song);
        let step = sig.step_ticks();
        let bar = f64::from(sig.bar_beats() * PPQ);
        let mut sel = self.selected.clone();
        let some = sel.contains(&true);
        let mut done = Done::default();
        let Some(clip) = self.clip_mut(song) else {
            return done;
        };
        let end = clip.loop_len_beats * f64::from(PPQ);
        let which = targets(&clip.events, &sel);
        let before = clip.events.clone();
        match tool {
            Tool::All => {
                let all = clip.events.iter().map(|e| note(e).is_some()).collect();
                // A second tap lets go of them.
                sel = match sel == all {
                    true => vec![false; clip.events.len()],
                    false => all,
                };
                done.selected = true;
            }
            Tool::Next => {
                let from = sel.iter().rposition(|s| *s).map_or(0, |i| i + 1);
                let n = clip.events.len();
                let next = (0..n)
                    .map(|i| (from + i) % n)
                    .find(|&i| note(&clip.events[i]).is_some());
                if let Some(i) = next {
                    sel.fill(false);
                    sel[i] = true;
                    done.selected = true;
                    done.sound.extend(note(&clip.events[i]).map(|n| n.2));
                }
            }
            Tool::Tones(by) => {
                clip.events = match mask.count_ones() {
                    12 => shift_notes(&before, &which, 0.0, by),
                    _ => tones(&before, &which, by, root, mask),
                };
            }
            Tool::Octave(by) => {
                // The whole group or nothing: an octave that is cut short is another interval.
                let (down, up) = transpose_range(&before, &which);
                if (down..=up).contains(&(12 * by)) {
                    clip.events = shift_notes(&before, &which, 0.0, 12 * by);
                }
            }
            Tool::Steps(by) => {
                let last = flagged(&before, &which)
                    .map(|n| n.0)
                    .reduce(f64::max)
                    .unwrap_or(0.0);
                let by = f64::from(by) * step;
                // Kept inside the clip: it never grows under a finger.
                if last + by < end - 0.5 {
                    clip.events = shift_notes(&before, &which, by, 0);
                    fit(clip, end);
                    sort(&mut clip.events, &mut sel);
                }
            }
            Tool::Length(longer) => {
                clip.events = (before.iter().zip(&which))
                    .map(|(e, &on)| match note(e).filter(|_| on) {
                        Some((pos, len, key)) => with(*e, pos, sized(len, step, longer), key),
                        None => *e,
                    })
                    .collect();
                fit(clip, end);
            }
            Tool::Quantize => {
                let mut all = which.clone();
                quantize_selected(&mut clip.events, &mut all, step);
                // A note rounded onto the loop's end goes to its start, where it is heard.
                for e in &mut clip.events {
                    if let Some((pos, len, key)) = note(e).filter(|n| n.0 >= end) {
                        *e = with(*e, pos - end, len, key);
                    }
                }
                fit(clip, end);
                sort(&mut clip.events, &mut all);
                if some {
                    sel = all;
                }
            }
            Tool::Join => legato_selected(&mut clip.events, &which, bar),
            Tool::Split if some => {
                slice_selected(&mut clip.events, &mut sel, Slice::Into(2));
            }
            Tool::Duplicate if some => {
                duplicate_selected(&mut clip.events, &mut sel, step);
                // What does not fit in the clip any more stays out.
                let mut keep = clip.events.iter().map(|e| f64::from(e.pos()) < end);
                let keep: Vec<bool> = keep.by_ref().collect();
                let mut at = keep.iter();
                sel.retain(|_| *at.next().unwrap_or(&true));
                clip.events.retain(|e| f64::from(e.pos()) < end);
                fit(clip, end);
            }
            Tool::Delete if some => {
                remove_selected(&mut clip.events, &mut sel);
            }
            Tool::Copy if some => {
                let notes =
                    (clip.events.iter().zip(&sel)).filter(|(e, s)| **s && note(e).is_some());
                set_note_clipboard(ctx, notes.map(|(e, _)| *e).collect());
                done.selected = true;
            }
            Tool::Paste => {
                let notes = note_clipboard(ctx);
                let first = notes.iter().filter_map(note).map(|n| n.0).reduce(f64::min);
                if let Some(first) = first {
                    // At the playhead, on the grid; without one, after the selection, else at the clip's start.
                    let after = flagged(&before, &sel).map(|n| n.0 + n.1).reduce(f64::max);
                    let to = snap_floor(playhead.or(after).unwrap_or(0.0), Some(step));
                    let to = if to >= end - 0.5 { 0.0 } else { to };
                    sel.fill(false);
                    for e in &notes {
                        if let Some((pos, len, key)) = note(e)
                            && pos - first + to < end
                        {
                            clip.events.push(with(*e, pos - first + to, len, key));
                            sel.push(true);
                        }
                    }
                    fit(clip, end);
                    sort(&mut clip.events, &mut sel);
                }
            }
            Tool::Split | Tool::Duplicate | Tool::Delete | Tool::Copy => {}
        }
        done.edited = clip.events != before;
        if done.edited && matches!(tool, Tool::Tones(_) | Tool::Octave(_)) {
            // The chord at the first note's place is heard, not the whole phrase at once.
            let first = flagged(&clip.events, &which).map(|n| n.0).reduce(f64::min);
            done.sound = (flagged(&clip.events, &which))
                .filter(|n| Some(n.0) == first)
                .map(|n| n.2)
                .take(6)
                .collect();
        }
        self.seen = clip.events.clone();
        self.quiet = false;
        self.selected = sel;
        done
    }
}

/// A note `len` ticks long made longer or shorter by a step of `step` ticks; up to a step it doubles and halves.
fn sized(len: f64, step: f64, longer: bool) -> f64 {
    match longer {
        true if len < step - 0.5 => (2.0 * len).min(step),
        true => len + step,
        false if len <= step + 0.5 => (len / 2.0).max(step / 8.0),
        false => (len - step).max(step),
    }
}

/// Cuts every note off at the clip's end (`end` ticks).
fn fit(clip: &mut Clip, end: f64) {
    for e in &mut clip.events {
        if let Some((pos, len, key)) = note(e).filter(|n| n.0 < end && n.0 + n.1 > end) {
            *e = with(*e, pos, end - pos, key).min_len(len);
        }
    }
}

trait MinLen {
    fn min_len(self, len: f64) -> Self;
}

impl MinLen for Event {
    /// Never longer than it was.
    fn min_len(self, len: f64) -> Self {
        match note(&self) {
            Some((pos, now, key)) if now > len => with(self, pos, len, key),
            _ => self,
        }
    }
}

/// `events` with the flagged notes moved by `by` tones of the scale (`root`, `mask`); one off the scale goes to the next tone
/// that way first. Nothing moves when a note would leave the keys.
fn tones(events: &[Event], which: &[bool], by: i32, root: u8, mask: u16) -> Vec<Event> {
    let step = |key: u8| -> Option<u8> {
        let mut k = i32::from(key);
        for _ in 0..by.abs() {
            loop {
                k += by.signum();
                if in_scale(u8::try_from(k).ok().filter(|k| *k <= TOP_KEY)?, root, mask) {
                    break;
                }
            }
        }
        u8::try_from(k).ok()
    };
    let moved: Option<Vec<Event>> = (events.iter().zip(which))
        .map(|(e, &on)| match note(e).filter(|_| on) {
            Some((pos, len, key)) => Some(with(*e, pos, len, step(key)?)),
            None => Some(*e),
        })
        .collect();
    moved.unwrap_or_else(|| events.to_vec())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::song::ChannelKind;
    use crate::song::scales::scale_to_stored;

    /// A one-bar clip with notes at the steps and keys given, a step long each, and its roll.
    fn rig(notes: &[(u32, u8)]) -> (Song, PianoRoll, Context) {
        let mut song = Song::default();
        let c = (song.insert_channel(song.channels.len(), ChannelKind::Instrument)).unwrap();
        let lane =
            (song.channels[c].lanes.iter()).position(|l| l.kind == crate::song::LaneKind::Notes);
        let lane = lane.unwrap();
        song.channels[c].lanes[lane].clips.clear();
        let clip = song.channels[c].lanes[lane].add_clip(0, 4.0);
        for &(step, key) in notes {
            clip.events
                .push(note_event(f64::from(step) * 32.0, 32.0, key));
        }
        let id = clip.id;
        (song, PianoRoll::new(c, lane, Some(id)), Context::default())
    }

    fn list(roll: &PianoRoll, song: &Song) -> Vec<(f64, f64, u8)> {
        (roll.clip(song).unwrap().events.iter())
            .filter_map(note)
            .collect()
    }

    #[test]
    fn next_walks_the_notes_and_only_that_one_moves() {
        let (mut song, mut roll, ctx) = rig(&[(0, 60), (4, 64)]);
        let done = roll.tool(&ctx, &mut song, Tool::Next, None);
        assert_eq!((done.edited, done.sound), (false, vec![60]));
        roll.tool(&ctx, &mut song, Tool::Next, None);
        assert_eq!(roll.selected_count(), 1);
        let done = roll.tool(&ctx, &mut song, Tool::Steps(1), None);
        assert!(done.edited);
        assert_eq!(list(&roll, &song), [(0.0, 32.0, 60), (160.0, 32.0, 64)]);
        // Past the last one it starts again.
        roll.tool(&ctx, &mut song, Tool::Next, None);
        roll.tool(&ctx, &mut song, Tool::Octave(1), None);
        assert_eq!(list(&roll, &song)[0].2, 72);
    }

    #[test]
    fn up_goes_by_the_tones_of_the_scale() {
        let (mut song, mut roll, ctx) = rig(&[(0, 60), (4, 64)]);
        // C major: C to D, E to F.
        song.key_scale = scale_to_stored(0);
        let done = roll.tool(&ctx, &mut song, Tool::Tones(1), None);
        assert_eq!(done.sound, [62]);
        assert_eq!(list(&roll, &song)[1].2, 65);
        song.key_scale = scale_to_stored(crate::song::scales::CHROMATIC);
        roll.tool(&ctx, &mut song, Tool::Tones(-1), None);
        assert_eq!(list(&roll, &song)[0].2, 61);
    }

    #[test]
    fn nothing_leaves_the_clip() {
        let (mut song, mut roll, ctx) = rig(&[(0, 60), (15, 64)]);
        assert!(!roll.tool(&ctx, &mut song, Tool::Steps(1), None).edited);
        assert!(!roll.tool(&ctx, &mut song, Tool::Steps(-1), None).edited);
        roll.tool(&ctx, &mut song, Tool::Length(true), None);
        let notes = list(&roll, &song);
        assert_eq!((notes[0].1, notes[1].1), (64.0, 32.0));
        roll.tool(&ctx, &mut song, Tool::All, None);
        let done = roll.tool(&ctx, &mut song, Tool::Duplicate, None);
        assert!(!done.edited, "a full bar has no room behind it");
        assert_eq!(roll.clip(&song).unwrap().loop_len_beats, 4.0);
    }

    #[test]
    fn delete_split_and_copy_need_a_selection() {
        let (mut song, mut roll, ctx) = rig(&[(0, 60)]);
        for tool in [Tool::Delete, Tool::Split, Tool::Copy, Tool::Duplicate] {
            let done = roll.tool(&ctx, &mut song, tool, None);
            assert_eq!(done, Done::default(), "{tool:?}");
        }
        roll.tool(&ctx, &mut song, Tool::All, None);
        assert!(roll.tool(&ctx, &mut song, Tool::Copy, None).selected);
        assert!(roll.tool(&ctx, &mut song, Tool::Paste, Some(130.0)).edited);
        assert_eq!(list(&roll, &song), [(0.0, 32.0, 60), (128.0, 32.0, 60)]);
        // The paste is the selection: it splits in two and goes.
        roll.tool(&ctx, &mut song, Tool::Split, None);
        assert_eq!(list(&roll, &song).len(), 3);
        roll.tool(&ctx, &mut song, Tool::Delete, None);
        assert_eq!(list(&roll, &song), [(0.0, 32.0, 60)]);
    }
}
