//! The rebuilt Slicer's own data (fork): manual slice markers and the per-slice settings, kept in the module's `CSTM`
//! as one extra chunk, `HDSl` (Honeydew Slicer).
//!
//! - **Why a chunk of its own:** the original Slicer chunks (`SENS`, `PATH`, `ADD1`) stay exactly as they were, so a song
//!   from FL Mobile loads unchanged and a song saved here still opens there (the loader skips a chunk it does not know;
//!   the panel's knob writes keep every byte they do not own, `cstm::cstm_from_settings`). Without `HDSl` the Slicer
//!   plays as before.
//! - **Layout** (little endian): version `u8` (2), flags `u8` (bit 0: the slices are the manual markers, not the detector's
//!   and not the file's), marker count `u16` then that many start frames `u32`, settings count `u16` then per slice 37 bytes
//!   ([`RECORD`]; version 1 had 29: no pitch and pan): gain `f32`, flags `u8` (bit 0 reverse, bits 1-2 the [`SliceMode`]), fade in `f32`, fade out `f32`, trim
//!   start `u32`, trim end `u32`, attack `f32` and decay `f32` (NaN: the module's knob).
//!   Version 3 adds the effects of the slices the Sampler plays ([`SliceFx`]): their count `u16`, then per slice 13 bytes:
//!   filter `f32`, roll `u8`, bend `f32`, chance `f32`. It is written only when a slice has any.
//! - A reader takes what it understands: a short or damaged chunk reads as no data (the detector's slices), never an error.

use crate::flm::chunk::ChunkIter;
use honeydew_audio::sampler::{MAX_BEND, MAX_ROLL, SliceFx};
use honeydew_audio::slicer::{
    MAX_SLICE_GAIN, MAX_SLICE_PITCH, MAX_SLICES, SliceMode, SliceSettings,
};

/// The chunk id.
pub const ID: [u8; 4] = *b"HDSl";
/// The current version.
const VERSION: u8 = 2;
/// The version with effects, and one slice's in bytes.
const VERSION_FX: u8 = 3;
const FX_RECORD: usize = 13;
/// One slice's settings in bytes, by version: version 1 stops after the decay, version 2 adds pitch and pan.
const RECORD_V1: usize = 29;
const RECORD: usize = 37;

/// The Slicer's own data: see the module docs.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SliceData {
    /// The slices are [`SliceData::markers`] (grid or hand set), not the detector's.
    pub manual: bool,
    /// Slice start frames (ascending when valid, see [`honeydew_audio::slicer::clean_starts`]).
    pub markers: Vec<u32>,
    /// Settings by slice index; slices past its end have the default.
    pub settings: Vec<SliceSettings>,
    /// The Sampler's effects by slice index, as the settings.
    pub fx: Vec<SliceFx>,
}

impl SliceData {
    /// Slice `k`'s effects (none past the end).
    pub fn fx_of(&self, k: usize) -> SliceFx {
        self.fx.get(k).copied().unwrap_or_default()
    }

    /// Slice `k`'s effects for editing, as [`Self::settings_mut`].
    pub fn fx_mut(&mut self, k: usize) -> Option<&mut SliceFx> {
        if k < MAX_SLICES && self.fx.len() <= k {
            self.fx.resize(k + 1, SliceFx::default());
        }
        self.fx.get_mut(k)
    }

    /// Slice `k`'s settings (the default past the end).
    pub fn settings_of(&self, k: usize) -> SliceSettings {
        self.settings.get(k).copied().unwrap_or_default()
    }

    /// Slice `k`'s settings for editing, growing the list with defaults up to it. `None` past [`MAX_SLICES`].
    pub fn settings_mut(&mut self, k: usize) -> Option<&mut SliceSettings> {
        if k >= MAX_SLICES {
            return None;
        }
        if self.settings.len() <= k {
            self.settings.resize(k + 1, SliceSettings::default());
        }
        self.settings.get_mut(k)
    }

    /// Whether this holds anything worth a chunk (a plain module writes none).
    pub fn is_empty(&self) -> bool {
        !self.manual
            && self.markers.is_empty()
            && self.settings.iter().all(|s| *s == SliceSettings::default())
            && self.fx.iter().all(|f| *f == SliceFx::default())
    }

    /// The chunk payload.
    pub fn to_bytes(&self) -> Vec<u8> {
        let fx = (self.fx.iter()).rposition(|f| *f != SliceFx::default());
        let fx = &self.fx[..fx.map_or(0, |i| i + 1).min(MAX_SLICES)];
        let version = if fx.is_empty() { VERSION } else { VERSION_FX };
        let mut out = vec![version, u8::from(self.manual)];
        let markers = &self.markers[..self.markers.len().min(MAX_SLICES)];
        out.extend((markers.len() as u16).to_le_bytes());
        out.extend(markers.iter().flat_map(|m| m.to_le_bytes()));
        // Trailing default records carry nothing.
        let used = self
            .settings
            .iter()
            .rposition(|s| *s != SliceSettings::default());
        let settings = &self.settings[..used.map_or(0, |i| i + 1).min(MAX_SLICES)];
        out.extend((settings.len() as u16).to_le_bytes());
        for s in settings {
            out.extend(s.gain.to_le_bytes());
            out.push(u8::from(s.reverse) | (mode_bits(s.mode) << 1));
            out.extend(s.fade_in.to_le_bytes());
            out.extend(s.fade_out.to_le_bytes());
            out.extend(s.trim_start.to_le_bytes());
            out.extend(s.trim_end.to_le_bytes());
            out.extend(s.attack.unwrap_or(f32::NAN).to_le_bytes());
            out.extend(s.decay.unwrap_or(f32::NAN).to_le_bytes());
            out.extend(s.pitch.to_le_bytes());
            out.extend(s.pan.to_le_bytes());
        }
        if !fx.is_empty() {
            out.extend((fx.len() as u16).to_le_bytes());
            for f in fx {
                out.extend(f.filter.to_le_bytes());
                out.push(f.roll);
                out.extend(f.bend.to_le_bytes());
                out.extend(f.chance.to_le_bytes());
            }
        }
        out
    }

    /// The data a chunk payload holds; a payload that is too short or of another version reads as nothing.
    pub fn from_bytes(payload: &[u8]) -> Self {
        Self::try_from_bytes(payload).unwrap_or_default()
    }

    fn try_from_bytes(payload: &[u8]) -> Option<Self> {
        let ([version, flags], rest) = payload.split_first_chunk::<2>()?;
        let (version, flags) = (*version, *flags);
        if !matches!(version, 1..=3) {
            return None;
        }
        let size = if version == 1 { RECORD_V1 } else { RECORD };
        let (count, rest) = rest.split_first_chunk::<2>()?;
        let count = usize::from(u16::from_le_bytes(*count)).min(MAX_SLICES);
        let (markers, rest) = rest.split_at_checked(count * 4)?;
        let markers = markers
            .chunks_exact(4)
            .map(|b| u32::from_le_bytes([b[0], b[1], b[2], b[3]]))
            .collect();
        let (count, rest) = rest.split_first_chunk::<2>()?;
        let count = usize::from(u16::from_le_bytes(*count)).min(MAX_SLICES);
        let (records, rest) = rest.split_at_checked(count * size)?;
        let settings = records.chunks_exact(size).map(record).collect();
        let fx = match rest.split_first_chunk::<2>() {
            Some((count, rest)) if version == VERSION_FX => {
                let count = usize::from(u16::from_le_bytes(*count)).min(MAX_SLICES);
                let records = rest.chunks_exact(FX_RECORD).take(count);
                records.map(fx_record).collect()
            }
            _ => Vec::new(),
        };
        Some(Self {
            manual: flags & 1 != 0,
            markers,
            settings,
            fx,
        })
    }

    /// The data in `blob` (a Slicer's `CSTM`); none without an `HDSl` chunk.
    pub fn read(blob: &[u8]) -> Self {
        let chunk = ChunkIter::new(blob, "CSTM")
            .map_while(Result::ok)
            .find(|c| c.id == ID);
        chunk.map_or_else(Self::default, |c| Self::from_bytes(c.payload))
    }

    /// `blob` with its `HDSl` chunk replaced by this data (none when [`SliceData::is_empty`]), every other byte kept.
    /// The chunk is appended after the last whole chunk when `blob` has none yet.
    pub fn write_into(&self, blob: &[u8]) -> Vec<u8> {
        let mut iter = ChunkIter::new(blob, "CSTM");
        let mut spans = Vec::new();
        for chunk in iter.by_ref().map_while(Result::ok) {
            let end =
                chunk.payload.as_ptr() as usize - blob.as_ptr() as usize + chunk.payload.len();
            spans.push((chunk.id, end - chunk.payload.len() - 8, end));
        }
        let whole = blob.len() - iter.remainder().len();
        let (head, tail) = match spans.iter().find(|(id, ..)| *id == ID) {
            Some(&(_, start, end)) => (&blob[..start], &blob[end..]),
            None => (&blob[..whole], &blob[whole..]),
        };
        let mut out = head.to_vec();
        if !self.is_empty() {
            let payload = self.to_bytes();
            out.extend(ID);
            out.extend((payload.len() as u32).to_le_bytes());
            out.extend(payload);
        }
        out.extend(tail);
        out
    }
}

/// The closest a marker may come to a neighbour (or an end of the loop), in frames: a slice shorter than this is not
/// worth a key.
pub const MIN_SLICE: u32 = 64;

/// Editing. The settings follow their slices: `settings[k]` is slice `k`'s, so an edit that changes the slice count
/// moves them with it.
impl SliceData {
    /// Makes the slices the markers in use, seeding them with the slices that played until now (`current`, from the
    /// detector or the file's markers) the first time. Settings stay with their slices (the same indices).
    pub fn take_over(&mut self, current: &[usize]) {
        if !self.manual {
            self.markers = current.iter().map(|&s| s as u32).collect();
            self.manual = true;
        }
    }

    /// The grid split: `parts` equal slices of a `frames`-long loop. The settings of slices that stay are kept.
    pub fn set_grid(&mut self, frames: usize, parts: usize) {
        let starts = honeydew_audio::slicer::grid_starts(frames, parts);
        self.markers = starts.iter().map(|&s| s as u32).collect();
        self.manual = true;
        self.settings.truncate(self.markers.len());
        self.fx.truncate(self.markers.len());
    }

    /// The index of the slice `frame` is in, for slice starts `starts` (ascending); `None` without slices.
    pub fn slice_at(starts: &[u32], frame: u32) -> Option<usize> {
        let after = starts.partition_point(|&s| s <= frame);
        // Before the first start (a loop whose first marker is not 0) belongs to the first slice.
        (!starts.is_empty()).then(|| after.saturating_sub(1))
    }

    /// Adds a marker at `frame`, splitting the slice there in two (the new second half starts with a copy of the
    /// first's settings). Returns the new slice's index, or `None` when the frame is within [`MIN_SLICE`] of another
    /// marker or of the loop's end, or there are [`MAX_SLICES`] already. Expects `manual` markers
    /// ([`SliceData::take_over`]).
    pub fn add_marker(&mut self, frame: u32, frames: u32) -> Option<usize> {
        let near = |m: &u32| m.abs_diff(frame) < MIN_SLICE;
        if self.markers.len() >= MAX_SLICES
            || frame + MIN_SLICE > frames
            || self.markers.iter().any(near)
        {
            return None;
        }
        let at = self.markers.partition_point(|&m| m < frame);
        self.markers.insert(at, frame);
        // The slice that was split is the one before the new start; a new first slice (before the old first marker)
        // has no predecessor and starts with the defaults.
        if at > 0 && self.settings.len() >= at {
            let copy = self.settings[at - 1];
            self.settings.insert(at, copy);
        } else if self.settings.len() >= at {
            self.settings.insert(at, SliceSettings::default());
        }
        if self.fx.len() >= at {
            let copy = at.checked_sub(1).map(|k| self.fx[k]).unwrap_or_default();
            self.fx.insert(at, copy);
        }
        Some(at)
    }

    /// Moves slice `k`'s marker to `frame`, kept [`MIN_SLICE`] from its neighbours and inside the loop (`frames`).
    /// Returns where it ended up, `None` for a slice that does not exist. The first marker may move too (the audio
    /// before it then plays on no key).
    pub fn move_marker(&mut self, k: usize, frame: u32, frames: u32) -> Option<u32> {
        if k >= self.markers.len() {
            return None;
        }
        let below = k
            .checked_sub(1)
            .map_or(0, |p| self.markers[p].saturating_add(MIN_SLICE));
        let above = self
            .markers
            .get(k + 1)
            .map_or(frames, |&n| n.saturating_sub(MIN_SLICE));
        let marker = self.markers.get_mut(k)?;
        *marker = frame.clamp(below, above.max(below));
        Some(*marker)
    }

    /// Removes slice `k`'s marker: the slice joins the one before it (which keeps its settings), or, for the first,
    /// the one after. The last slice cannot go. Returns whether one was removed.
    pub fn remove_marker(&mut self, k: usize) -> bool {
        if self.markers.len() <= 1 || k >= self.markers.len() {
            return false;
        }
        self.markers.remove(k);
        // A slice that joined its predecessor drops its own settings; the first joins its successor: that one goes.
        let gone = if k == 0 { 0 } else { k };
        if gone < self.settings.len() {
            self.settings.remove(gone);
        }
        if gone < self.fx.len() {
            self.fx.remove(gone);
        }
        true
    }
}

fn mode_bits(mode: SliceMode) -> u8 {
    match mode {
        SliceMode::Global => 0,
        SliceMode::OneShot => 1,
        SliceMode::Gate => 2,
        SliceMode::Loop => 3,
    }
}

/// One slice's effects, clamped as the engine takes them.
fn fx_record(b: &[u8]) -> SliceFx {
    let f = |at: usize, least: f32, most: f32, none: f32| {
        let v = f32::from_le_bytes([b[at], b[at + 1], b[at + 2], b[at + 3]]);
        if v.is_finite() {
            v.clamp(least, most)
        } else {
            none
        }
    };
    SliceFx {
        filter: f(0, -1.0, 1.0, 0.0),
        roll: b[4].clamp(1, MAX_ROLL),
        bend: f(5, -MAX_BEND, MAX_BEND, 0.0),
        chance: f(9, 0.0, 1.0, 1.0),
    }
}

/// One settings record; every value clamped to what the engine accepts.
fn record(b: &[u8]) -> SliceSettings {
    let f = |at: usize| f32::from_le_bytes([b[at], b[at + 1], b[at + 2], b[at + 3]]);
    let unit = |v: f32| {
        if v.is_finite() {
            v.clamp(0.0, 1.0)
        } else {
            0.0
        }
    };
    let optional = |v: f32| v.is_finite().then(|| v.clamp(0.0, 1.0));
    SliceSettings {
        gain: if f(0).is_finite() {
            f(0).clamp(0.0, MAX_SLICE_GAIN)
        } else {
            1.0
        },
        reverse: b[4] & 1 != 0,
        mode: match (b[4] >> 1) & 3 {
            1 => SliceMode::OneShot,
            2 => SliceMode::Gate,
            3 => SliceMode::Loop,
            _ => SliceMode::Global,
        },
        fade_in: unit(f(5)),
        fade_out: unit(f(9)),
        trim_start: unit(f(13)),
        trim_end: unit(f(17)),
        attack: optional(f(21)),
        decay: optional(f(25)),
        // Version 1 records end here: no pitch, centred.
        pitch: if b.len() >= RECORD && f(29).is_finite() {
            f(29).clamp(-MAX_SLICE_PITCH, MAX_SLICE_PITCH)
        } else {
            0.0
        },
        pan: if b.len() >= RECORD && f(33).is_finite() {
            f(33).clamp(-1.0, 1.0)
        } else {
            0.0
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_data() -> SliceData {
        SliceData {
            manual: true,
            markers: vec![0, 4410, 9000],
            settings: vec![
                SliceSettings::default(),
                SliceSettings {
                    gain: 1.5,
                    reverse: true,
                    mode: SliceMode::Loop,
                    fade_in: 0.25,
                    fade_out: 0.5,
                    trim_start: 0.1,
                    trim_end: 0.2,
                    attack: Some(0.4),
                    decay: None,
                    pitch: -7.5,
                    pan: 0.25,
                },
            ],
            fx: Vec::new(),
        }
    }

    /// The effects come back, move with their slices, and a chunk without any stays of the version before.
    #[test]
    fn the_effects_of_the_slices_are_kept() {
        let mut data = sample_data();
        assert_eq!(data.to_bytes()[0], VERSION);
        let fx = SliceFx {
            filter: -0.5,
            roll: 4,
            bend: 7.0,
            chance: 0.25,
        };
        *data.fx_mut(1).unwrap() = fx;
        assert_eq!(data.to_bytes()[0], VERSION_FX);
        assert_eq!(SliceData::from_bytes(&data.to_bytes()), data);
        assert_eq!(data.add_marker(2_000, 20_000), Some(1));
        assert_eq!((data.fx_of(1), data.fx_of(2)), (SliceFx::default(), fx));
        assert!(data.remove_marker(1));
        assert_eq!(data.fx_of(1), fx);
    }

    #[test]
    fn data_survives_a_round_trip() {
        let data = sample_data();
        assert_eq!(SliceData::from_bytes(&data.to_bytes()), data);
    }

    #[test]
    fn trailing_default_slices_are_not_written() {
        let mut data = sample_data();
        data.settings.extend([SliceSettings::default(); 5]);
        let back = SliceData::from_bytes(&data.to_bytes());
        assert_eq!(back.settings.len(), 2);
        assert_eq!(back.settings_of(7), SliceSettings::default());
    }

    #[test]
    fn damaged_payloads_read_as_nothing_and_values_are_clamped() {
        assert_eq!(SliceData::from_bytes(&[]), SliceData::default());
        assert_eq!(
            SliceData::from_bytes(&[9, 1, 0, 0, 0, 0]),
            SliceData::default(),
            "another version"
        );
        let bytes = sample_data().to_bytes();
        for cut in 0..bytes.len() {
            // Never a panic; a cut payload is nothing or a shorter list.
            let _ = SliceData::from_bytes(&bytes[..cut]);
        }
        let mut wild = sample_data();
        wild.settings[1].gain = 100.0;
        wild.settings[1].fade_in = f32::NAN;
        let back = SliceData::from_bytes(&wild.to_bytes());
        assert_eq!(back.settings[1].gain, MAX_SLICE_GAIN);
        assert_eq!(back.settings[1].fade_in, 0.0);
    }

    /// A chunk by its on-disk layout: id, u32 length, payload.
    fn chunk(id: &[u8; 4], payload: &[u8]) -> Vec<u8> {
        [&id[..], &(payload.len() as u32).to_le_bytes(), payload].concat()
    }

    #[test]
    fn writing_replaces_only_its_own_chunk() {
        let sens = chunk(b"SENS", &[0, 0, 0x80, 0x3E, 0]);
        let path = chunk(b"PATH", &[1, 2, 3, 4]);
        let blob = [sens.clone(), path.clone()].concat();
        // Added after the last chunk.
        let data = sample_data();
        let written = data.write_into(&blob);
        assert_eq!(&written[..blob.len()], &blob[..]);
        assert_eq!(SliceData::read(&written), data);
        // Replaced in place: the other chunks stay byte for byte, in order, wherever HDSl stands.
        let between = [sens.clone(), written[blob.len()..].to_vec(), path.clone()].concat();
        let other = SliceData {
            manual: false,
            markers: vec![5],
            settings: vec![],
            fx: Vec::new(),
        };
        let replaced = other.write_into(&between);
        assert_eq!(SliceData::read(&replaced), other);
        assert!(replaced.starts_with(&sens) && replaced.ends_with(&path));
        // Emptied: the chunk is gone and the blob is the original again.
        assert_eq!(SliceData::default().write_into(&written), blob);
    }

    #[test]
    fn a_blob_without_the_chunk_has_no_data() {
        let blob = chunk(b"SENS", &[0, 0, 0x80, 0x3E, 0]);
        assert_eq!(SliceData::read(&blob), SliceData::default());
        assert_eq!(SliceData::read(&[]), SliceData::default());
        // An empty write changes nothing.
        assert_eq!(SliceData::default().write_into(&blob), blob);
    }

    #[test]
    fn markers_split_move_and_join_with_their_settings() {
        let loud = SliceSettings {
            gain: 2.0,
            ..Default::default()
        };
        let rev = SliceSettings {
            reverse: true,
            ..Default::default()
        };
        let mut d = SliceData {
            manual: true,
            markers: vec![0, 1000, 2000],
            settings: vec![SliceSettings::default(), loud, rev],
            fx: Vec::new(),
        };
        // A split inside slice 1 gives the new slice a copy of its settings and shifts the later ones.
        assert_eq!(d.add_marker(1500, 4000), Some(2));
        assert_eq!(d.markers, [0, 1000, 1500, 2000]);
        assert_eq!(d.settings, [SliceSettings::default(), loud, loud, rev]);
        // Too close to a marker, to the end, or a duplicate: nothing happens.
        assert_eq!(d.add_marker(1510, 4000), None);
        assert_eq!(d.add_marker(3990, 4000), None);
        assert_eq!(d.markers.len(), 4);
        // A marker moves between its neighbours and no further.
        assert_eq!(d.move_marker(2, 1700, 4000), Some(1700));
        assert_eq!(d.move_marker(2, 5000, 4000), Some(2000 - MIN_SLICE));
        assert_eq!(d.move_marker(2, 0, 4000), Some(1000 + MIN_SLICE));
        assert_eq!(d.move_marker(9, 0, 4000), None);
        // Joining drops the removed slice's settings; the last marker cannot go.
        assert!(d.remove_marker(2));
        assert_eq!(d.settings, [SliceSettings::default(), loud, rev]);
        assert_eq!(d.markers.len(), 3);
        let mut one = SliceData {
            manual: true,
            markers: vec![0],
            settings: vec![],
            fx: Vec::new(),
        };
        assert!(!one.remove_marker(0));
    }

    #[test]
    fn taking_over_seeds_the_markers_once_and_the_grid_replaces_them() {
        let mut d = SliceData::default();
        d.take_over(&[0, 500, 900]);
        assert!(d.manual);
        assert_eq!(d.markers, [0, 500, 900]);
        d.take_over(&[1, 2]);
        assert_eq!(d.markers, [0, 500, 900], "already manual");
        d.settings = vec![
            SliceSettings {
                gain: 0.5,
                ..Default::default()
            };
            3
        ];
        d.set_grid(1000, 2);
        assert_eq!(d.markers, [0, 500]);
        assert_eq!(d.settings.len(), 2);
        assert_eq!(SliceData::slice_at(&d.markers, 499), Some(0));
        assert_eq!(SliceData::slice_at(&d.markers, 500), Some(1));
        assert_eq!(SliceData::slice_at(&[100, 200], 5), Some(0));
        assert_eq!(SliceData::slice_at(&[], 5), None);
    }

    /// A chunk written before pitch and pan (version 1, 29-byte records) still reads: the settings it had, pitch 0, centred.
    #[test]
    fn a_version_1_chunk_reads_without_pitch_and_pan() {
        let mut bytes = vec![1, 1, 0, 0]; // version 1, manual, no markers
        bytes.extend(1u16.to_le_bytes());
        bytes.extend(1.5f32.to_le_bytes()); // gain
        bytes.push(1); // reverse
        bytes.extend(0.25f32.to_le_bytes()); // fade in
        bytes.extend(0.5f32.to_le_bytes()); // fade out
        bytes.extend(0.1f32.to_le_bytes()); // trim start
        bytes.extend(0.2f32.to_le_bytes()); // trim end
        bytes.extend(f32::NAN.to_le_bytes()); // attack
        bytes.extend(0.75f32.to_le_bytes()); // decay
        let data = SliceData::from_bytes(&bytes);
        assert!(data.manual);
        let s = data.settings_of(0);
        assert_eq!(
            (s.gain, s.reverse, s.fade_in, s.fade_out),
            (1.5, true, 0.25, 0.5)
        );
        assert_eq!((s.attack, s.decay), (None, Some(0.75)));
        assert_eq!((s.pitch, s.pan), (0.0, 0.0));
    }

    #[test]
    fn pitch_and_pan_are_kept_and_clamped() {
        let mut d = SliceData::default();
        d.settings_mut(0).unwrap().pitch = 99.0;
        d.settings_mut(0).unwrap().pan = f32::NAN;
        let back = SliceData::from_bytes(&d.to_bytes());
        assert_eq!(back.settings_of(0).pitch, MAX_SLICE_PITCH);
        assert_eq!(back.settings_of(0).pan, 0.0);
    }
}
