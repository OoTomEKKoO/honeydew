//! The sample row's FADE and SLICE tabs: a clip's fades (ramps in its Level envelope, `song::fades`), the onset
//! marks `DETECT` finds ([`honeydew_audio::slicer::detect`]) and `SLICE TO CLIPS`, which cuts the clip at the marks
//! and gives every slice a short fade at both ends so no cut clicks.

use honeydew_audio::slicer;

use super::HoneydewApp;
use crate::sample_cache::SampleKey;
use crate::song::{PPQ, Song};
use crate::ui::audio_editor::SLICE_FADE_TICKS;
use crate::ui::clips;
use crate::ui::preview::ClipKey;
use crate::ui::sample_row::{FADE_MAX_BEATS, clip_mut};
use crate::ui::views::SongEdit;

/// The Level value (u16) a clip's fades rise to: its slot's Level.
fn plateau(song: &Song, key: ClipKey) -> u16 {
    let level = key
        .clip(song)
        .and_then(|c| c.file.sample.as_deref())
        .map_or(0.8531, |s| s.params[0]);
    crate::song::points::raw(level)
}

/// Writes fade `fade_in`/`fade_out` shares (of [`FADE_MAX_BEATS`]) into the clip `key`; `None` leaves that side as it
/// is. Returns whether the clip changed.
pub fn set_fade(
    song: &mut Song,
    key: ClipKey,
    fade_in: Option<f32>,
    fade_out: Option<f32>,
) -> bool {
    let level = plateau(song, key);
    let Some(clip) = clip_mut(song, key) else {
        return false;
    };
    let ticks = |share: f32| (f64::from(share) * FADE_MAX_BEATS * f64::from(PPQ)).round() as u32;
    let (now_in, now_out) = clip.fades();
    let before = clip.events.clone();
    clip.set_fades(
        level,
        fade_in.map_or(now_in, ticks),
        fade_out.map_or(now_out, ticks),
    );
    clip.events != before
}

/// The marks (content beats) the detector finds in `sample` at `sensitivity`, for the clip's tempo and stretch.
pub fn detect_marks(
    sample: &honeydew_audio::sample::SampleData,
    sensitivity: f32,
    tempo: f64,
    ratio: f64,
) -> Vec<f64> {
    let rate = f64::from(sample.sample_rate.max(1));
    slicer::detect(sample, sensitivity.max(0.01))
        .into_iter()
        .skip(1)
        .map(|frame| frame as f64 / rate * tempo / 60.0 * ratio)
        .collect()
}

/// Cuts the clip `key` at the content beats `marks` that fall inside its window and gives every slice the fades.
/// Returns the ids of the clips now playing it (the first is `key`'s), empty if nothing was cut.
pub fn slice_at_marks(song: &mut Song, key: ClipKey, marks: &[f64]) -> Vec<u32> {
    let level = plateau(song, key);
    let Some(clip) = key.clip(song) else {
        return Vec::new();
    };
    let (start, offset, end) = (
        f64::from(clip.start_tick),
        clip.offset_beats,
        clips::end_tick(clip),
    );
    let mut cuts: Vec<u64> = marks
        .iter()
        .map(|b| start + (b - offset) * f64::from(PPQ))
        .filter(|&t| t > start + 1.0 && t < end - 1.0)
        .map(|t| t.round() as u64)
        .collect();
    cuts.sort_unstable();
    cuts.dedup();
    let Some(lane) = song
        .channels
        .get_mut(key.channel)
        .and_then(|c| c.lanes.get_mut(key.lane))
    else {
        return Vec::new();
    };
    let mut ids = vec![key.id];
    let mut current = key.id;
    for at in cuts {
        match clips::slice(lane, current, at) {
            Some(tail) => {
                ids.push(tail);
                current = tail;
            }
            None => continue,
        }
    }
    if ids.len() == 1 {
        return Vec::new();
    }
    {
        for &id in &ids {
            if let Some(clip) = lane.clips.iter_mut().find(|c| c.id == id) {
                clip.set_fades(level, SLICE_FADE_TICKS, SLICE_FADE_TICKS);
            }
        }
    }
    ids
}

impl HoneydewApp {
    /// `DETECT`: finds the marks of the row's clip and shows them in the audio editor.
    pub(super) fn detect_slices(&mut self, key: ClipKey) {
        let Some(clip) = key.clip(&self.song) else {
            return;
        };
        let slot = clip.file.sample.as_deref();
        let sample = slot
            .and_then(SampleKey::of_slot)
            .and_then(|k| self.audio.samples.get(&k));
        let (Some(sample), Some(slot)) = (sample, slot) else {
            return;
        };
        let ratio = if slot.file.stretch_mode != 0 {
            slot.file.stretch_ratio
        } else {
            1.0
        };
        let marks = detect_marks(&sample, self.slice_sens, self.song.tempo_bpm, ratio);
        let at = (key.channel, key.lane, key.id);
        self.slots.audio_editor.editor.marks = Some((at, marks));
    }

    /// `CLEAR`: the marks go.
    pub(super) fn clear_slice_marks(&mut self) {
        self.slots.audio_editor.editor.marks = None;
    }

    /// `SLICE TO CLIPS`: one undo step; the marks go.
    pub(super) fn slice_to_clips(&mut self, key: ClipKey, tick: u64) {
        let at = (key.channel, key.lane, key.id);
        let marks = match self.slots.audio_editor.editor.marks.take() {
            Some((m_at, marks)) if m_at == at => marks,
            other => {
                self.slots.audio_editor.editor.marks = other;
                return;
            }
        };
        if !slice_at_marks(&mut self.song, key, &marks).is_empty() {
            self.song_edited(SongEdit::Final, tick);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::song::{ChannelKind, LaneKind, SamplerSlot};

    /// A song with one audio clip of 4 beats playing a slot, and its key.
    fn song_with_a_clip() -> (Song, ClipKey) {
        let mut song = Song::default();
        song.add_channel(ChannelKind::AudioClip);
        let lane = &mut song.channels[1].lanes[0];
        assert_eq!(lane.kind, LaneKind::Audio);
        let clip = lane.add_clip(0, 4.0);
        clip.visible_len_beats = 4.0;
        clip.file.sample = Some(Box::new(SamplerSlot::default()));
        let id = clip.id;
        (
            song,
            ClipKey {
                channel: 1,
                lane: 0,
                id,
            },
        )
    }

    #[test]
    fn slicing_cuts_the_clip_at_the_marks_and_fades_every_slice() {
        let (mut song, key) = song_with_a_clip();
        let ids = slice_at_marks(&mut song, key, &[1.0, 2.0, 3.0]);
        assert_eq!(ids.len(), 4);
        let lane = &song.channels[1].lanes[0];
        assert_eq!(lane.clips.len(), 4);
        for c in &lane.clips {
            assert_eq!(
                c.fades(),
                (SLICE_FADE_TICKS, SLICE_FADE_TICKS),
                "clip {}",
                c.id
            );
        }
        let mut starts: Vec<u32> = lane.clips.iter().map(|c| c.start_tick).collect();
        starts.sort_unstable();
        assert_eq!(starts, [0, 128, 256, 384]);
        // Marks outside the clip cut nothing.
        let (mut song, key) = song_with_a_clip();
        assert!(slice_at_marks(&mut song, key, &[0.0, 9.0]).is_empty());
        assert_eq!(song.channels[1].lanes[0].clips.len(), 1);
    }

    #[test]
    fn a_fade_slider_writes_the_ramp_and_keeps_the_other_side() {
        let (mut song, key) = song_with_a_clip();
        assert!(set_fade(&mut song, key, Some(0.25), None));
        assert!(set_fade(&mut song, key, None, Some(0.5)));
        let clip = key.clip(&song).unwrap();
        assert_eq!(clip.fades(), (64, 128));
        assert!(set_fade(&mut song, key, Some(0.0), Some(0.0)));
        assert_eq!(key.clip(&song).unwrap().fades(), (0, 0));
    }
}
