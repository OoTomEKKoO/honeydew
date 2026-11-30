//! The rebuilt Slicer's own data (fork): manual slice markers and the per-slice settings, kept in the module's `CSTM`
//! as one extra chunk, `HDSl` (Honeydew Slicer).
//!
//! - **Why a chunk of its own:** the original Slicer chunks (`SENS`, `PATH`, `ADD1`) stay exactly as they were, so a song
//!   from FL Mobile loads unchanged and a song saved here still opens there (the loader skips a chunk it does not know;
//!   the panel's knob writes keep every byte they do not own, `cstm::cstm_from_settings`). Without `HDSl` the Slicer
//!   plays as before.
//! - **Layout** (little endian): version `u8` (1), flags `u8` (bit 0: the slices are the manual markers, not the detector's
//!   and not the file's), marker count `u16` then that many start frames `u32`, settings count `u16` then per slice 29 bytes
//!   ([`RECORD`]): gain `f32`, flags `u8` (bit 0 reverse, bits 1-2 the [`SliceMode`]), fade in `f32`, fade out `f32`, trim
//!   start `u32`, trim end `u32`, attack `f32` and decay `f32` (NaN: the module's knob).
//! - A reader takes what it understands: a short or damaged chunk reads as no data (the detector's slices), never an error.

use crate::flm::chunk::ChunkIter;
use honeydew_audio::slicer::{MAX_SLICE_GAIN, MAX_SLICES, SliceMode, SliceSettings};

/// The chunk id.
pub const ID: [u8; 4] = *b"HDSl";
/// The current version.
const VERSION: u8 = 1;
/// One slice's settings in bytes.
const RECORD: usize = 29;

/// The Slicer's own data: see the module docs.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SliceData {
    /// The slices are [`SliceData::markers`] (grid or hand set), not the detector's.
    pub manual: bool,
    /// Slice start frames (ascending when valid, see [`honeydew_audio::slicer::clean_starts`]).
    pub markers: Vec<u32>,
    /// Settings by slice index; slices past its end have the default.
    pub settings: Vec<SliceSettings>,
}

impl SliceData {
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
    }

    /// The chunk payload.
    pub fn to_bytes(&self) -> Vec<u8> {
        let mut out = vec![VERSION, u8::from(self.manual)];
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
        }
        out
    }

    /// The data a chunk payload holds; a payload that is too short or of another version reads as nothing.
    pub fn from_bytes(payload: &[u8]) -> Self {
        Self::try_from_bytes(payload).unwrap_or_default()
    }

    fn try_from_bytes(payload: &[u8]) -> Option<Self> {
        let (&[version, flags], rest) = payload.split_first_chunk::<2>()? else {
            return None;
        };
        if version != VERSION {
            return None;
        }
        let (count, rest) = rest.split_first_chunk::<2>()?;
        let count = usize::from(u16::from_le_bytes(*count)).min(MAX_SLICES);
        let (markers, rest) = rest.split_at_checked(count * 4)?;
        let markers = markers
            .chunks_exact(4)
            .map(|b| u32::from_le_bytes([b[0], b[1], b[2], b[3]]))
            .collect();
        let (count, rest) = rest.split_first_chunk::<2>()?;
        let count = usize::from(u16::from_le_bytes(*count)).min(MAX_SLICES);
        let records = rest.get(..count * RECORD)?;
        let settings = records.chunks_exact(RECORD).map(record).collect();
        Some(Self {
            manual: flags & 1 != 0,
            markers,
            settings,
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

fn mode_bits(mode: SliceMode) -> u8 {
    match mode {
        SliceMode::Global => 0,
        SliceMode::OneShot => 1,
        SliceMode::Gate => 2,
        SliceMode::Loop => 3,
    }
}

/// One settings record; every value clamped to what the engine accepts.
fn record(b: &[u8]) -> SliceSettings {
    let f = |at: usize| f32::from_le_bytes([b[at], b[at + 1], b[at + 2], b[at + 3]]);
    let u = |at: usize| u32::from_le_bytes([b[at], b[at + 1], b[at + 2], b[at + 3]]);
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
        trim_start: u(13),
        trim_end: u(17),
        attack: optional(f(21)),
        decay: optional(f(25)),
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
                    trim_start: 10,
                    trim_end: 20,
                    attack: Some(0.4),
                    decay: None,
                },
            ],
        }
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
}
