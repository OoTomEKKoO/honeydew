//! OTT (module type [`OTT`]), Honeydew's own effect: the "over the top" multiband compressor. Three bands, each
//! compressed **downwards** (loud parts pressed down to a ceiling) and **upwards** (quiet parts lifted to a floor) at
//! once, so that everything ends up at about the same loudness: dense, bright and in your face. It is the sound of the
//! well-known Xfer / Ableton OTT, rebuilt here from its description (owner's wish, GitHub-less: Tag 13).
//!
//! **Params**, normalized, in this order (the saved one): 0 Enable, [`DEPTH`], [`TIME`], [`IN_GAIN`], [`UP`], [`DOWN`],
//! [`LOW`], [`MID`], [`HIGH`]. Post Gain, Mix and Wet Pan are the rack's (`CommonModule`): the output level and the
//! dry/wet mix of the original are those. The laws from `v`:
//! - Depth `v`: how far both compressions go (0 leaves the sound alone, 1 is the full effect).
//! - Time `4^(2v−1)` (0.25×…4×): the speed of the detectors; low is fast and snappy, high slow and breathing.
//! - In `24v − 12` dB, before the split. Low, Mid and High `24v − 12` dB each, after the compression.
//! - Up and Down `v`: how strong the upward and the downward half are (both × Depth).
//!
//! **Bands.** The Multiband Compressor's Linkwitz–Riley crossovers at [`LOW_HZ`] and [`HIGH_HZ`] (the original's fixed
//! 88 Hz and 2.5 kHz). The three bands sum flat while nothing is compressed.
//!
//! **Per band.** The louder channel's `|x|` through an envelope that rises over the band's attack and falls over its
//! release (both × Time), as a level `L` in dB. Above [`DOWN_DB`] the gain falls by `Down·Depth·(L − DOWN_DB)` dB, so at
//! full amount the band is held at that ceiling. Below [`UP_DB`] it rises by `Up·Depth·(UP_DB − L)` dB, at most
//! [`MAX_BOOST_DB`], and tapers away under [`FLOOR_DB`] so that silence is not pumped up. Between the two lines nothing
//! happens. The stereo image is kept: both channels get one gain.
//!
//! **Picture.** [`OttState::levels`]: per band, the level that came in and the level that left, dB, for the panel.
//!
//! Nothing allocates while it runs.

use crate::biquad::flush;
use crate::multiband::{Splitter, split};

/// The module type: Honeydew's own id, which a song file keeps apart from the song format's modules.
pub const OTT: u16 = 1015;

pub const DEPTH: usize = 1;
pub const TIME: usize = 2;
pub const IN_GAIN: usize = 3;
pub const UP: usize = 4;
pub const DOWN: usize = 5;
pub const LOW: usize = 6;
pub const MID: usize = 7;
pub const HIGH: usize = 8;
/// Enable and the eight above.
/// The per-band offsets of the two lines (added later, so the earlier params keep their places): three Down offsets
/// (low, mid, high) from [`DOWN_OFF`] and three Up offsets from [`UP_OFF`]. Each is a `v` that stands for
/// `(v − ½) · 2 · OFFSET_DB` dB on top of the line the Up and Down knobs set; ½ is none. They are what a drag on a band's
/// own lines changes: the knobs still move all lines together, the offsets stay.
pub const DOWN_OFF: usize = 9;
pub const UP_OFF: usize = 12;
pub const PARAMS: usize = 15;
/// How far a band's line can be moved from where the knob puts it, dB either way.
pub const OFFSET_DB: f32 = 24.0;

/// A new module's params: 70 % depth (a strong but musical start), middle Time, 0 dB In, full Up and Down, bands at 0 dB.
pub const DEFAULTS: [f32; PARAMS] = [
    1.0, 0.7, 0.5, 0.5, 1.0, 1.0, 0.5, 0.5, 0.5, 0.5, 0.5, 0.5, 0.5, 0.5, 0.5,
];

/// The crossovers, Hz.
pub const LOW_HZ: f32 = 88.3;
pub const HIGH_HZ: f32 = 2500.0;
/// Above this level (dB, per band) the downward compression works; below [`UP_DB`] the upward.
pub const DOWN_DB: f32 = -28.0;
pub const UP_DB: f32 = -34.0;
/// The lines move with the knobs: DOWN at 0 puts the line at the top, at 1 at [`DOWN_DB`]; UP at 0 puts it at the
/// bottom, at 1 at [`UP_DB`]. So a turn of the knob is seen at once as a line that moves.
pub fn down_threshold(down: f32) -> f32 {
    -6.0 + (DOWN_DB + 6.0) * down.clamp(0.0, 1.0)
}

/// The two lines of a band, dB: the knobs' lines moved by the band's offsets (`down_off`, `up_off`: the params' `v`),
/// kept in the picture's range and the up line at least 3 dB under the down line.
pub fn band_lines(down: f32, up: f32, down_off: f32, up_off: f32) -> (f32, f32) {
    let moved = |line: f32, off: f32| line + (off.clamp(0.0, 1.0) - 0.5) * 2.0 * OFFSET_DB;
    let top = moved(down_threshold(down), down_off).clamp(-57.0, -3.0);
    let bottom = moved(up_threshold(up), up_off).clamp(-60.0, top - 3.0);
    (top, bottom)
}

/// The offset param value that puts a band's line at `line` dB when the knob puts it at `knob_line`.
pub fn offset_for(line: f32, knob_line: f32) -> f32 {
    (0.5 + (line - knob_line) / (2.0 * OFFSET_DB)).clamp(0.0, 1.0)
}

/// See [`down_threshold`].
pub fn up_threshold(up: f32) -> f32 {
    -60.0 + (UP_DB + 60.0) * up.clamp(0.0, 1.0)
}
/// The most the upward half lifts, dB, and the level under which it fades out (silence stays silent).
pub const MAX_BOOST_DB: f32 = 40.0;
pub const FLOOR_DB: f32 = -84.0;
/// How hard the upward half lifts per dB under [`UP_DB`] at full amount: 1 brings a quiet part up to the line at full amount
/// (more would turn the order of loud and quiet around).
const UP_SLOPE: f32 = 1.0;
/// The bands' detector times at Time 1×, ms: attack and release, low to high.
const ATTACK_MS: [f32; 3] = [8.0, 5.0, 2.5];
const RELEASE_MS: [f32; 3] = [100.0, 70.0, 45.0];

/// In, Low, Mid and High, dB.
pub fn gain_db(v: f32) -> f32 {
    24.0 * v - 12.0
}

/// Time as a factor on the detector times.
pub fn time_scale(v: f32) -> f32 {
    4f32.powf(2.0 * v - 1.0)
}

fn db_to_gain(db: f32) -> f32 {
    10f32.powf(db / 20.0)
}

/// One band's detector and what it did last.
#[derive(Clone, Copy, Default)]
struct Band {
    envelope: f32,
    /// The level in, dB, and the level out (with the band's gain), dB.
    level_in: f32,
    level_out: f32,
}

/// The OTT's state.
pub struct OttState {
    splitters: [Splitter; 3],
    bands: [Band; 3],
    sample_rate: f32,
    input: f32,
    up: f32,
    down: f32,
    down_line: [f32; 3],
    up_line: [f32; 3],
    band_gain: [f32; 3],
    attack: [f32; 3],
    release: [f32; 3],
}

impl OttState {
    pub fn new(params: &[f32], sample_rate: f32) -> Self {
        let mut state = Self {
            splitters: [
                Splitter::new(LOW_HZ, sample_rate),
                Splitter::new(HIGH_HZ, sample_rate),
                Splitter::new(HIGH_HZ, sample_rate),
            ],
            bands: [Band::default(); 3],
            sample_rate,
            input: 1.0,
            up: 0.0,
            down: 0.0,
            down_line: [DOWN_DB; 3],
            up_line: [UP_DB; 3],
            band_gain: [1.0; 3],
            attack: [0.0; 3],
            release: [0.0; 3],
        };
        state.refresh(params, sample_rate);
        state.reset();
        state
    }

    /// Takes the params: coefficients only, no sample.
    pub fn refresh(&mut self, params: &[f32], sample_rate: f32) {
        let v = |i: usize| params.get(i).copied().unwrap_or(DEFAULTS[i]);
        if sample_rate != self.sample_rate {
            self.sample_rate = sample_rate;
            self.splitters[0].set_frequency(LOW_HZ, sample_rate);
            self.splitters[1].set_frequency(HIGH_HZ, sample_rate);
            self.splitters[2].set_frequency(HIGH_HZ, sample_rate);
        }
        let depth = v(DEPTH).clamp(0.0, 1.0);
        self.up = depth * v(UP).clamp(0.0, 1.0);
        self.down = depth * v(DOWN).clamp(0.0, 1.0);
        for b in 0..3 {
            (self.down_line[b], self.up_line[b]) =
                band_lines(v(DOWN), v(UP), v(DOWN_OFF + b), v(UP_OFF + b));
        }
        self.input = db_to_gain(gain_db(v(IN_GAIN)));
        self.band_gain = [LOW, MID, HIGH].map(|i| gain_db(v(i)));
        let scale = time_scale(v(TIME));
        let coef = |ms: f32| (-1000.0 / (ms * scale * sample_rate)).exp();
        self.attack = ATTACK_MS.map(coef);
        self.release = RELEASE_MS.map(coef);
    }

    pub fn reset(&mut self) {
        for splitter in &mut self.splitters {
            splitter.clear();
        }
        self.bands = [Band {
            envelope: 0.0,
            level_in: -90.0,
            level_out: -90.0,
        }; 3];
    }

    /// Per band the level in and the level out, dB, for the panel's picture.
    pub fn levels(&self) -> [[f32; 2]; 3] {
        self.bands.map(|b| [b.level_in, b.level_out])
    }

    /// One frame (the module doc's **Per band**).
    pub fn process_frame(&mut self, l: f32, r: f32) -> (f32, f32) {
        let parts = split(&mut self.splitters, (l * self.input, r * self.input));
        let (mut out_l, mut out_r) = (0.0, 0.0);
        for (b, band) in self.bands.iter_mut().enumerate() {
            let (bl, br) = parts[b];
            let level = bl.abs().max(br.abs());
            let coef = if level > band.envelope {
                self.attack[b]
            } else {
                self.release[b]
            };
            band.envelope = flush(level + coef * (band.envelope - level));
            let db = 20.0 * band.envelope.max(1e-6).log10();
            let mut change = 0.0;
            if db > self.down_line[b] {
                change = -self.down * (db - self.down_line[b]);
            } else if db < self.up_line[b] {
                let fade = ((db - FLOOR_DB) / 14.0).clamp(0.0, 1.0);
                change = (self.up * UP_SLOPE * (self.up_line[b] - db)).min(MAX_BOOST_DB) * fade;
            }
            let total = change + self.band_gain[b];
            let g = db_to_gain(total);
            out_l += bl * g;
            out_r += br * g;
            band.level_in = db;
            band.level_out = db + total;
        }
        (out_l, out_r)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{AudioEffect, ProcessContext};

    const RATE: f32 = 48_000.0;

    fn context() -> ProcessContext {
        ProcessContext {
            sample_rate: RATE,
            tempo_bpm: 120.0,
            start_beat: 0.0,
            playing: true,
        }
    }

    /// `seconds` of a sine at `hz` and amplitude `amp`, run through an OTT with `set` params; the last quarter second's
    /// RMS in dB.
    fn rms_db(hz: f32, amp: f32, set: &[(usize, f32)]) -> f32 {
        let mut effect = AudioEffect::new(OTT, RATE).unwrap();
        for &(p, v) in set {
            effect.set_parameter(p, v).unwrap();
        }
        let n = 48_000;
        let mut left: Vec<f32> = (0..n)
            .map(|i| amp * (std::f32::consts::TAU * hz * i as f32 / RATE).sin())
            .collect();
        let mut right = left.clone();
        for (l, r) in left.chunks_mut(480).zip(right.chunks_mut(480)) {
            effect.process(l, r, context()).unwrap();
        }
        let tail = &left[n - 12_000..];
        let mean = tail.iter().map(|s| s * s).sum::<f32>() / tail.len() as f32;
        10.0 * mean.log10()
    }

    #[test]
    fn depth_zero_leaves_a_tone_alone() {
        let plain = 20.0 * (0.3_f32 / 2f32.sqrt()).log10();
        let out = rms_db(1000.0, 0.3, &[(DEPTH, 0.0)]);
        assert!((out - plain).abs() < 0.3, "{out} vs {plain}");
    }

    #[test]
    fn loud_and_quiet_tones_end_up_much_closer_together() {
        // A -6 dBFS and a -60 dBFS tone in the mid band, at the default (70 %) and at full depth.
        for depth in [0.7, 1.0] {
            let loud = rms_db(1000.0, 0.5, &[(DEPTH, depth)]);
            let quiet = rms_db(1000.0, 0.001, &[(DEPTH, depth)]);
            let before = 20.0 * (0.5_f32 / 0.001).log10();
            assert!(
                loud - quiet < before * 0.6,
                "depth {depth}: {loud} − {quiet} is not much less than {before}"
            );
            assert!(loud > quiet, "the louder stays louder");
        }
        // At full depth the two are within the gap between the two lines (12 dB) and a little.
        let loud = rms_db(1000.0, 0.5, &[(DEPTH, 1.0)]);
        let quiet = rms_db(1000.0, 0.001, &[(DEPTH, 1.0)]);
        assert!(loud - quiet < 14.0, "{loud} − {quiet}");
    }

    #[test]
    fn a_bands_offsets_move_its_lines_and_keep_them_apart() {
        let (d, u) = band_lines(1.0, 1.0, 0.5, 0.5);
        assert_eq!((d, u), (DOWN_DB, UP_DB));
        let (d2, _) = band_lines(1.0, 1.0, 0.75, 0.5);
        assert!((d2 - (DOWN_DB + OFFSET_DB / 2.0)).abs() < 1e-4);
        // The up line never reaches the down line.
        let (d3, u3) = band_lines(1.0, 1.0, 0.0, 1.0);
        assert!(u3 <= d3 - 3.0 + 1e-4, "{d3} {u3}");
        // offset_for undoes the offset.
        let knob = down_threshold(0.8);
        let v = offset_for(knob - 7.0, knob);
        let (d4, _) = band_lines(0.8, 1.0, v, 0.5);
        assert!((d4 - (knob - 7.0)).abs() < 1e-3);
    }

    #[test]
    fn a_band_with_its_down_line_moved_up_is_pressed_less() {
        let plain = rms_db(1000.0, 0.5, &[(DEPTH, 1.0), (UP, 0.0)]);
        let raised = rms_db(1000.0, 0.5, &[(DEPTH, 1.0), (UP, 0.0), (DOWN_OFF + 1, 1.0)]);
        assert!(raised > plain + 6.0, "{raised} vs {plain}");
    }

    #[test]
    fn the_lines_move_with_the_knobs() {
        assert_eq!(down_threshold(1.0), DOWN_DB);
        assert_eq!(up_threshold(1.0), UP_DB);
        assert!(down_threshold(0.5) > DOWN_DB && down_threshold(0.0) > down_threshold(0.5));
        assert!(up_threshold(0.5) < UP_DB && up_threshold(0.0) < up_threshold(0.5));
    }

    #[test]
    fn up_and_down_work_separately() {
        let plain_loud = rms_db(1000.0, 0.5, &[(DEPTH, 0.0)]);
        let plain_quiet = rms_db(1000.0, 0.001, &[(DEPTH, 0.0)]);
        // Only down: the loud tone falls, the quiet one stays.
        let loud = rms_db(1000.0, 0.5, &[(DEPTH, 1.0), (UP, 0.0)]);
        let quiet = rms_db(1000.0, 0.001, &[(DEPTH, 1.0), (UP, 0.0)]);
        assert!(loud < plain_loud - 6.0, "{loud} vs {plain_loud}");
        assert!(
            (quiet - plain_quiet).abs() < 0.5,
            "{quiet} vs {plain_quiet}"
        );
        // Only up: the quiet tone rises, the loud one stays.
        let loud = rms_db(1000.0, 0.5, &[(DEPTH, 1.0), (DOWN, 0.0)]);
        let quiet = rms_db(1000.0, 0.001, &[(DEPTH, 1.0), (DOWN, 0.0)]);
        assert!(quiet > plain_quiet + 10.0, "{quiet} vs {plain_quiet}");
        assert!((loud - plain_loud).abs() < 0.5, "{loud} vs {plain_loud}");
    }

    #[test]
    fn the_band_gains_and_in_gain_are_plain_decibels() {
        let plain = rms_db(1000.0, 0.3, &[(DEPTH, 0.0)]);
        // +12 dB on the mid band (v = 1) and -12 dB on the low band (which a 1 kHz tone is not in).
        let mid = rms_db(1000.0, 0.3, &[(DEPTH, 0.0), (MID, 1.0), (LOW, 0.0)]);
        assert!((mid - plain - 12.0).abs() < 0.6, "{mid} vs {plain}");
        let inp = rms_db(1000.0, 0.3, &[(DEPTH, 0.0), (IN_GAIN, 1.0)]);
        assert!((inp - plain - 12.0).abs() < 0.3, "{inp} vs {plain}");
    }

    #[test]
    fn silence_stays_silent_and_nothing_blows_up() {
        let mut state = OttState::new(&DEFAULTS, RATE);
        for _ in 0..4800 {
            let (l, r) = state.process_frame(0.0, 0.0);
            assert!(l == 0.0 && r == 0.0);
        }
        // Noise at every level stays finite.
        let mut x = 1u32;
        for i in 0..48_000 {
            x ^= x << 13;
            x ^= x >> 17;
            x ^= x << 5;
            let amp = [1.0, 0.01, 1e-5][(i / 4000) % 3];
            let s = amp * (x as f32 / u32::MAX as f32 * 2.0 - 1.0);
            let (l, r) = state.process_frame(s, -s);
            assert!(l.is_finite() && r.is_finite() && l.abs() < 40.0);
        }
    }

    #[test]
    fn the_levels_report_what_came_in_and_what_left() {
        let mut state = OttState::new(&DEFAULTS, RATE);
        for i in 0..24_000 {
            let s = 0.001 * (std::f32::consts::TAU * 3000.0 * i as f32 / RATE).sin();
            state.process_frame(s, s);
        }
        // A quiet high tone: the high band's level out is higher than in (lifted).
        let [input, output] = state.levels()[2];
        assert!(output > input + 6.0, "{input} → {output}");
    }
}
