//! OTT (module type [`OTT`]), Honeydew's own effect: the "over the top" multiband compressor. Three bands, each
//! compressed **downwards** (loud parts pressed down to a ceiling) and **upwards** (quiet parts lifted to a floor) at
//! once, so that everything ends up at about the same loudness: dense, bright and in your face. It is the sound of the
//! well-known Xfer / Ableton OTT, rebuilt here from its description (owner's wish, GitHub-less: Tag 13).
//!
//! **Params**, normalized, in this order (the saved one): 0 Enable, [`DEPTH`], [`TIME`], [`IN_GAIN`], [`UP`], [`DOWN`],
//! [`LOW`], [`MID`], [`HIGH`], the bands' own lines and [`FAT`]. Post Gain, Mix and Wet Pan are the rack's (`CommonModule`):
//! the output level and the dry/wet mix of the original are those. The laws from `v`:
//! - Depth `v`: how far all of it goes (0 leaves the sound alone, 1 is the full effect).
//! - Time `4^(2v−1)` (0.25×…4×): the speed of the detectors; low is fast and snappy, high slow and breathing.
//! - In `24v − 12` dB, before the split. Low, Mid and High `24v − 12` dB each, after the compression.
//! - Up and Down `v`: how strong the upward and the downward half are (both × Depth).
//! - Fat `v`: how hard each band is driven into a soft edge behind the compression.
//!
//! **The sound** is the one the owner chose by ear (31.12., `tools/fork/klang/neu5.py`, "Fett"): it hears loudness and not
//! peaks, a knock is let through before it is pressed, and what is pressed down comes back as gain behind it
//! ([`MAKE_UP_DB`]), so that the whole gets thicker instead of quieter.
//!
//! **Bands.** Linkwitz–Riley crossovers at [`LOW_HZ`] and [`HIGH_HZ`]. The three bands sum flat while nothing is done.
//!
//! **Per band.** The power of both channels through an envelope that rises over the band's attack and falls over its
//! release (both × Time), as a level `L` in dB. Above its upper line the gain falls by nearly all of what is over it, below its
//! lower line it rises by three quarters of what is missing, at most [`MAX_BOOST_DB`]; both begin round. What is nearly silent
//! is left alone. The lift comes slowly and goes at once, or the first knock after a rest would come lifted. The stereo image
//! is kept: both channels get one gain.
//!
//! The soft edges are worked out at four times the rate. The way there and back turns the highs a little, so the dry share
//! goes the same way ([`OttState::mixed`]), as Filter One's does.
//!
//! **Picture.** [`OttState::levels`]: per band, the level that came in and the level that left, dB, for the panel.
//!
//! Nothing allocates while it runs.

use crate::biquad::flush;
use crate::distortion::Halves;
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
/// The per-band offsets of the two lines (added later, so the earlier params keep their places): three Down offsets
/// (low, mid, high) from [`DOWN_OFF`] and three Up offsets from [`UP_OFF`]. Each is a `v` that stands for
/// `(v − ½) · 2 · OFFSET_DB` dB on top of the line the Up and Down knobs set; ½ is none. They are what a drag on a band's
/// own lines changes: the knobs still move all lines together, the offsets stay.
pub const DOWN_OFF: usize = 9;
pub const UP_OFF: usize = 12;
/// How hard the bands are driven into their soft edges (31.12.).
pub const FAT: usize = 15;
pub const PARAMS: usize = 16;
/// How far a band's line can be moved from where the knob puts it, dB either way.
pub const OFFSET_DB: f32 = 24.0;

/// A new module's params: all of the depth, as it was chosen by ear ("C Voll", 2.1.), middle Time, 0 dB In, full Up and Down, bands at 0 dB,
/// and as fat as it was chosen.
pub const DEFAULTS: [f32; PARAMS] = [
    1.0, 1.0, 0.5, 0.5, 1.0, 1.0, 0.5, 0.5, 0.5, 0.5, 0.5, 0.5, 0.5, 0.5, 0.5, 0.9,
];

/// The crossovers, Hz.
pub const LOW_HZ: f32 = 100.0;
pub const HIGH_HZ: f32 = 2500.0;
/// Above this level (dB, low to high) a band is pressed, below the other it is lifted, with the knobs all the way up.
pub const DOWN_DB: [f32; 3] = [-34.0, -31.0, -36.0];
pub const UP_DB: [f32; 3] = [-40.0, -41.0, -42.0];
/// The lines of `band` move with the knobs: DOWN at 0 puts its line near the top, at 1 at [`DOWN_DB`]; UP at 0 puts it at
/// the bottom, at 1 at [`UP_DB`]. So a turn of the knob is seen at once as a line that moves.
pub fn down_threshold(band: usize, down: f32) -> f32 {
    -6.0 + (DOWN_DB[band] + 6.0) * down.clamp(0.0, 1.0)
}

/// See [`down_threshold`].
pub fn up_threshold(band: usize, up: f32) -> f32 {
    -60.0 + (UP_DB[band] + 60.0) * up.clamp(0.0, 1.0)
}

/// The two lines of `band`, dB: the knobs' lines moved by the band's offsets (`offs`: the params' `v`, of the upper and the
/// lower), kept in the picture's range and the lower at least 3 dB under the upper.
pub fn band_lines(band: usize, down: f32, up: f32, offs: [f32; 2]) -> (f32, f32) {
    let moved = |line: f32, off: f32| line + (off.clamp(0.0, 1.0) - 0.5) * 2.0 * OFFSET_DB;
    let top = moved(down_threshold(band, down), offs[0]).clamp(-57.0, -3.0);
    let bottom = moved(up_threshold(band, up), offs[1]).clamp(-60.0, top - 3.0);
    (top, bottom)
}

/// The offset param value that puts a band's line at `line` dB when the knob puts it at `knob_line`.
pub fn offset_for(line: f32, knob_line: f32) -> f32 {
    (0.5 + (line - knob_line) / (2.0 * OFFSET_DB)).clamp(0.0, 1.0)
}

/// The most the upward half lifts, dB, and where it fades out: nothing at the first, all of it 18 dB above.
pub const MAX_BOOST_DB: f32 = 30.0;
const NEARLY_SILENT_DB: f32 = -90.0;
/// How much of what is under the lower line is lifted, and of what is over the upper one pressed.
const UP_SLOPE: f32 = 0.92;
const DOWN_SLOPE: f32 = 0.97;
/// What each band gets back for being pressed, dB.
pub const MAKE_UP_DB: [f32; 3] = [9.5, 6.5, 14.0];
/// The bands' detector times at Time 1×, ms: attack and release, low to high.
const ATTACK_MS: [f32; 3] = [6.8, 3.6, 1.8];
const RELEASE_MS: [f32; 3] = [105.0, 75.0, 47.5];
/// How long the lift takes to come, ms.
const LIFT_MS: f32 = 18.0;
/// How far over its lower line a band begins to be lifted, dB.
const REACH_DB: f32 = 5.0;
/// How far over its lower line a band's peak must be to be taken for a knock, dB.
const KNOCK_DB: f32 = 6.0;
/// How hard FAT drives each band.
const DRIVES: [f32; 3] = [22.0, 12.0, 5.0];
/// How much harder the whole goes into its round top at full DEPTH: that brings it back to the loudness it came with.
const END: f32 = 2.0;
/// The soft edge leans to one side by so much: a trace of even overtones.
const LEAN: f32 = 0.1;
/// Frames between two workings-out of the gains; in between they glide.
const TICK: usize = 4;
/// How many times the rate the soft edges are worked out at.
const OVER: usize = 4;

/// How far `d` dB are past a line that begins round.
fn soft(d: f32) -> f32 {
    if d <= -3.0 {
        0.0
    } else if d >= 3.0 {
        d
    } else {
        (d + 3.0) * (d + 3.0) / 12.0
    }
}

/// A hyperbolic tangent to a ten-thousandth, without its price.
#[inline]
fn tanh(x: f32) -> f32 {
    let x = x.clamp(-4.9, 4.9);
    let q = x * x;
    let over = x * (135_135.0 + q * (17_325.0 + q * (378.0 + q)));
    (over / (135_135.0 + q * (62_370.0 + q * (3_150.0 + 28.0 * q)))).clamp(-1.0, 1.0)
}

/// A power in dB.
fn power_db(p: f32) -> f32 {
    10.0 * p.max(1e-9).log10()
}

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
    power: f32,
    /// The highest the band went since the gains were worked out.
    peak: f32,
    /// How much it is lifted, dB.
    lifted: f32,
    /// Its gain now, and the step to the next a frame.
    gain: f32,
    step: f32,
    /// The level in, dB, and the level out (with the band's gain), dB.
    level_in: f32,
    level_out: f32,
}

const RESTING: Band = Band {
    power: 0.0,
    peak: 0.0,
    lifted: 0.0,
    gain: 1.0,
    step: 0.0,
    level_in: -90.0,
    level_out: -90.0,
};

/// To four times the rate or back.
struct Way<const L: usize>(Halves<8, L>, Halves<4, L>);

impl<const L: usize> Way<L> {
    fn new() -> Self {
        Self(Halves::new(0.02), Halves::new(0.13))
    }

    #[inline]
    fn up(&mut self, x: [f32; L]) -> [[f32; L]; OVER] {
        let [a, b] = self.0.up(x);
        let ([a, b], [c, d]) = (self.1.up(a), self.1.up(b));
        [a, b, c, d]
    }

    #[inline]
    fn down(&mut self, [a, b, c, d]: [[f32; L]; OVER]) -> [f32; L] {
        let (a, b) = (self.1.down(a, b), self.1.down(c, d));
        self.0.down(a, b)
    }
}

/// The knobs as numbers.
#[derive(Clone, Copy)]
struct Knobs {
    depth: f32,
    up: f32,
    down: f32,
    fat: f32,
    input: f32,
    lines: [(f32, f32); 3],
    band_db: [f32; 3],
}

/// The OTT's state.
pub struct OttState {
    splitters: [Splitter; 3],
    bands: [Band; 3],
    sample_rate: f32,
    /// Where the knobs are, and as they are followed.
    goal: Knobs,
    now: Knobs,
    attack: [f32; 3],
    release: [f32; 3],
    tick: usize,
    /// What follows from the rate: how far a knob is followed in a tick, and what is left of a lift's way.
    ways: [f32; 2],
    /// What follows from the knobs as they are followed: how loud each band's own gain makes it.
    loud: [f32; 3],
    /// The low and the mid band; the high one and the sound itself; and back.
    ups: [Way<4>; 2],
    back: Way<2>,
    /// What of the soft edges' output stands still.
    still: [f32; 2],
    /// The module's WET and Post Gain ([`Self::mixed`]), and as they are followed.
    mix: [f32; 2],
    mixes: [f32; 2],
}

impl OttState {
    pub fn new(params: &[f32], sample_rate: f32) -> Self {
        let rest = Knobs {
            depth: 0.0,
            up: 0.0,
            down: 0.0,
            fat: 0.0,
            input: 1.0,
            lines: [(0.0, -60.0); 3],
            band_db: [0.0; 3],
        };
        let mut state = Self {
            splitters: [
                Splitter::new(LOW_HZ, sample_rate),
                Splitter::new(HIGH_HZ, sample_rate),
                Splitter::new(HIGH_HZ, sample_rate),
            ],
            bands: [RESTING; 3],
            sample_rate,
            goal: rest,
            now: rest,
            attack: [0.0; 3],
            release: [0.0; 3],
            tick: 0,
            ways: [0.0; 2],
            loud: [1.0; 3],
            ups: [Way::new(), Way::new()],
            back: Way::new(),
            still: [0.0; 2],
            mix: [1.0; 2],
            mixes: [1.0; 2],
        };
        state.refresh(params, sample_rate);
        state.reset();
        state
    }

    /// Takes the params: coefficients only, no sample.
    pub fn refresh(&mut self, params: &[f32], sample_rate: f32) {
        let v = |i: usize| (params.get(i).copied().unwrap_or(DEFAULTS[i])).clamp(0.0, 1.0);
        if sample_rate != self.sample_rate {
            self.sample_rate = sample_rate;
            self.splitters[0].set_frequency(LOW_HZ, sample_rate);
            self.splitters[1].set_frequency(HIGH_HZ, sample_rate);
            self.splitters[2].set_frequency(HIGH_HZ, sample_rate);
        }
        self.goal = Knobs {
            depth: v(DEPTH),
            up: v(UP),
            down: v(DOWN),
            fat: v(FAT),
            input: db_to_gain(gain_db(v(IN_GAIN))),
            lines: std::array::from_fn(|b| {
                band_lines(b, v(DOWN), v(UP), [v(DOWN_OFF + b), v(UP_OFF + b)])
            }),
            band_db: [LOW, MID, HIGH].map(|i| gain_db(v(i))),
        };
        self.ways = [
            1.0 - (-(TICK as f32) / (0.004 * sample_rate)).exp(),
            (-(TICK as f32) * 1000.0 / (LIFT_MS * sample_rate)).exp(),
        ];
        let scale = time_scale(v(TIME));
        let coef = |ms: f32| (-1000.0 / (ms * scale * sample_rate)).exp();
        self.attack = ATTACK_MS.map(coef);
        self.release = RELEASE_MS.map(coef);
    }

    pub fn reset(&mut self) {
        for splitter in &mut self.splitters {
            splitter.clear();
        }
        self.bands = [RESTING; 3];
        self.now = self.goal;
        self.tick = 0;
        (self.ups, self.back) = ([Way::new(), Way::new()], Way::new());
        (self.still, self.mixes) = ([0.0; 2], self.mix);
    }

    /// The WET and the gain every module has: it mixes itself, for the same reason as Filter One
    /// ([`crate::filter::FilterState::mixed`]).
    pub(crate) fn mixed(&mut self, wet: f32, gain: f32) {
        self.mix = [wet, gain];
    }

    /// Per band the level in and the level out, dB, for the panel's picture.
    pub fn levels(&self) -> [[f32; 2]; 3] {
        self.bands.map(|b| [b.level_in, b.level_out])
    }

    /// How much of the module there is beside the plain sound: all of it from 70 % DEPTH on.
    fn share(&self) -> f32 {
        (self.now.depth / 0.7).min(1.0)
    }

    fn work_out(&mut self) {
        // A jump of a knob is no click.
        let [way, rises] = self.ways;
        let to = |a: &mut f32, b: f32| *a += (b - *a) * way;
        let (now, goal) = (&mut self.now, &self.goal);
        to(&mut now.depth, goal.depth);
        to(&mut now.up, goal.up);
        to(&mut now.down, goal.down);
        to(&mut now.fat, goal.fat);
        to(&mut now.input, goal.input);
        for b in 0..3 {
            to(&mut now.band_db[b], goal.band_db[b]);
            to(&mut now.lines[b].0, goal.lines[b].0);
            to(&mut now.lines[b].1, goal.lines[b].1);
        }
        let now = self.now;
        self.loud = now.band_db.map(db_to_gain);
        for (b, band) in self.bands.iter_mut().enumerate() {
            let level = power_db(band.power);
            let (top, bottom) = now.lines[b];
            let there = ((level - NEARLY_SILENT_DB) / 18.0).clamp(0.0, 1.0);
            let mut lift = (UP_SLOPE * soft(bottom + REACH_DB - level)).min(MAX_BOOST_DB) * there;
            // A knock is known at once by its peak.
            let peak = power_db(band.peak * band.peak);
            if peak > bottom + KNOCK_DB {
                lift = lift.min((bottom + KNOCK_DB - peak).max(0.0));
            }
            band.peak = 0.0;
            band.lifted = match lift < band.lifted {
                true => lift,
                false => lift + rises * (band.lifted - lift),
            };
            let change = now.depth
                * (now.up * band.lifted
                    + now.down * (MAKE_UP_DB[b] - DOWN_SLOPE * soft(level - top)));
            let to = db_to_gain(change);
            band.step = (to - band.gain) / TICK as f32;
            band.level_in = level;
            band.level_out = level + change + now.band_db[b];
        }
    }

    /// One frame (the module doc's **Per band**).
    pub fn process_frame(&mut self, l: f32, r: f32) -> (f32, f32) {
        let share = self.share();
        // It was chosen with 6 dB more going in: the lines and the edges are meant for that.
        let input = self.now.input * (1.0 + share);
        let parts = split(&mut self.splitters, (l * input, r * input));
        for (b, band) in self.bands.iter_mut().enumerate() {
            let (bl, br) = parts[b];
            let power = 0.5 * (bl * bl + br * br);
            let coef = match power > band.power {
                true => self.attack[b],
                false => self.release[b],
            };
            band.power = flush(power + coef * (band.power - power));
            band.peak = band.peak.max(bl.abs()).max(br.abs());
        }
        if self.tick == 0 {
            self.work_out();
            self.tick = TICK;
        }
        self.tick -= 1;
        for (now, to) in self.mixes.iter_mut().zip(self.mix) {
            *now += (to - *now) * 0.002;
        }
        let [low, mid, high] = std::array::from_fn(|b| {
            let band = &mut self.bands[b];
            band.gain += band.step;
            [parts[b].0 * band.gain, parts[b].1 * band.gain]
        });
        let one = self.ups[0].up([low[0], low[1], mid[0], mid[1]]);
        let two = self.ups[1].up([high[0], high[1], l, r]);
        let fat = self.now.fat * share;
        let drive = DRIVES.map(|d| 1.0 + d * fat);
        // LOW, MID and HIGH say how loud what was made is.
        let loud = self.loud;
        let after: [f32; 3] = std::array::from_fn(|b| loud[b] / drive[b]);
        let rest = tanh(LEAN);
        let [wet, gain] = self.mixes;
        let slow = std::f32::consts::TAU * 5.0 / (OVER as f32 * self.sample_rate);
        // Only as much of the edge as there is of FAT.
        let edge = (4.0 * fat).min(1.0);
        // Band by band, both sides and all frames at once: that way the processor takes several in one step.
        let mut sum = [[0.0; 2]; OVER];
        for b in 0..3 {
            let band: [[f32; 2]; OVER] = std::array::from_fn(|i| match b {
                0 => [one[i][0], one[i][1]],
                1 => [one[i][2], one[i][3]],
                _ => [two[i][0], two[i][1]],
            });
            for (y, x) in sum.as_flattened_mut().iter_mut().zip(band.as_flattened()) {
                let bent = (tanh(drive[b] * x + LEAN) - rest) * after[b];
                let plain = x * loud[b];
                *y += plain + (bent - plain) * edge;
            }
        }
        // Never far over the top, and round where it gets there.
        let hot = 0.9 * (1.0 + END * self.now.depth);
        for y in sum.as_flattened_mut() {
            *y += share * (tanh(hot * *y) / 0.9 - *y);
        }
        let mut out = [[0.0; 2]; OVER];
        for (i, out) in out.iter_mut().enumerate() {
            for k in 0..2 {
                let (y, dry, still) = (sum[i][k], two[i][2 + k], &mut self.still[k]);
                *still = flush(*still + (y - *still) * slow);
                out[k] = gain * (dry + wet * (y - *still * share - dry));
            }
        }
        self.back.down(out).into()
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
        // At full depth 54 dB are brought to a third: the lift takes three quarters of what is missing and stops at 30 dB.
        let loud = rms_db(1000.0, 0.5, &[(DEPTH, 1.0)]);
        let quiet = rms_db(1000.0, 0.001, &[(DEPTH, 1.0)]);
        assert!(loud - quiet < 20.0, "{loud} − {quiet}");
    }

    #[test]
    fn a_bands_offsets_move_its_lines_and_keep_them_apart() {
        let (d, u) = band_lines(1, 1.0, 1.0, [0.5, 0.5]);
        assert_eq!((d, u), (DOWN_DB[1], UP_DB[1]));
        let (d2, _) = band_lines(1, 1.0, 1.0, [0.75, 0.5]);
        assert!((d2 - (DOWN_DB[1] + OFFSET_DB / 2.0)).abs() < 1e-4);
        // The up line never reaches the down line.
        let (d3, u3) = band_lines(1, 1.0, 1.0, [0.0, 1.0]);
        assert!(u3 <= d3 - 3.0 + 1e-4, "{d3} {u3}");
        // offset_for undoes the offset.
        let knob = down_threshold(1, 0.8);
        let v = offset_for(knob - 7.0, knob);
        let (d4, _) = band_lines(1, 0.8, 1.0, [v, 0.5]);
        assert!((d4 - (knob - 7.0)).abs() < 1e-3);
    }

    /// What a held tone of 1 kHz at `amp` changes by in its band, dB, before the whole goes into its round top.
    fn mid_change(amp: f32, set: &[(usize, f32)]) -> f32 {
        let mut params = DEFAULTS;
        set.iter().for_each(|&(p, v)| params[p] = v);
        let mut state = OttState::new(&params, RATE);
        for i in 0..48_000 {
            let s = amp * (std::f32::consts::TAU * 1000.0 * i as f32 / RATE).sin();
            state.process_frame(s, s);
        }
        let [into, out] = state.levels()[1];
        out - into
    }

    /// Chosen by ear (2.1.) because it is no longer 9 dB quieter than what goes in.
    #[test]
    fn a_beat_comes_out_about_as_loud_as_it_went_in() {
        let mut state = OttState::new(&DEFAULTS, RATE);
        let (mut before, mut after, mut top) = (0.0, 0.0, 0.0_f32);
        for i in 0..96_000 {
            let t = (i % 24_000) as f32 / RATE;
            let sine = |hz: f32| (std::f32::consts::TAU * hz * i as f32 / RATE).sin();
            let s = 0.6 * sine(55.0) * (-t / 0.1).exp()
                + 0.12 * (sine(220.0) + sine(330.0) + sine(1760.0))
                + 0.15 * sine(8000.0) * (-t / 0.03).exp();
            let (l, _) = state.process_frame(s, s);
            if i >= 48_000 {
                (before, after, top) = (before + s * s, after + l * l, top.max(l.abs()));
            }
        }
        let more = 10.0 * (after / before).log10();
        assert!((-3.0..5.0).contains(&more), "{more}");
        assert!(top < 1.2, "{top}");
    }

    #[test]
    fn a_band_with_its_down_line_moved_up_is_pressed_less() {
        let plain = mid_change(0.5, &[(UP, 0.0)]);
        let raised = mid_change(0.5, &[(UP, 0.0), (DOWN_OFF + 1, 1.0)]);
        assert!(raised > plain + 6.0, "{raised} vs {plain}");
    }

    #[test]
    fn the_lines_move_with_the_knobs() {
        for b in 0..3 {
            let (down, up) = (|v| down_threshold(b, v), |v| up_threshold(b, v));
            assert_eq!((down(1.0), up(1.0)), (DOWN_DB[b], UP_DB[b]));
            assert!(down(0.5) > DOWN_DB[b] && down(0.0) > down(0.5));
            assert!(up(0.5) < UP_DB[b] && up(0.0) < up(0.5));
        }
    }

    #[test]
    fn up_and_down_work_separately() {
        let plain_quiet = rms_db(1000.0, 0.001, &[(DEPTH, 0.0)]);
        // Only down: the loud tone falls, the quiet one gets what every tone gets, 6 dB in, the make-up
        // and what the end is driven by.
        let given = 6.0 + MAKE_UP_DB[1] + 20.0 * (1.0 + END).log10();
        let loud = mid_change(0.5, &[(UP, 0.0)]);
        let quiet = rms_db(1000.0, 0.001, &[(DEPTH, 1.0), (UP, 0.0)]);
        assert!(loud < -6.0, "{loud}");
        assert!(
            (quiet - plain_quiet - given).abs() < 0.8,
            "{quiet} vs {plain_quiet}"
        );
        // Only up: the quiet tone rises, the loud one is not lifted.
        let quiet = rms_db(1000.0, 0.001, &[(DEPTH, 1.0), (DOWN, 0.0)]);
        assert!(quiet > plain_quiet + 6.0 + 8.0, "{quiet} vs {plain_quiet}");
        let loud = mid_change(0.1, &[(DOWN, 0.0)]);
        assert!(loud.abs() < 0.5, "{loud}");
    }

    /// The energy of a held tone's overtones against its own, dB.
    fn overtones(fat: f32) -> f32 {
        let mut state = OttState::new(
            &{
                let mut p = DEFAULTS;
                p[FAT] = fat;
                p
            },
            RATE,
        );
        let n = 48_000;
        let hz = 60.0;
        let turn = |i: usize, k: f32| std::f32::consts::TAU * hz * k * i as f32 / RATE;
        let out: Vec<f32> = (0..2 * n)
            .map(|i| 0.4 * turn(i, 1.0).sin())
            .map(|s| state.process_frame(s, s).0)
            .skip(n)
            .collect();
        let part = |k: f32| {
            let sum = |f: fn(f32) -> f32| -> f32 {
                out.iter().enumerate().map(|(i, y)| y * f(turn(i, k))).sum()
            };
            sum(f32::sin).powi(2) + sum(f32::cos).powi(2)
        };
        10.0 * ((part(2.0) + part(3.0) + part(5.0)) / part(1.0)).log10()
    }

    #[test]
    fn fat_brings_overtones_to_a_bass() {
        let (none, some) = (overtones(0.0), overtones(0.9));
        assert!(some > none + 6.0, "{none} → {some}");
    }

    #[test]
    fn the_first_knock_after_a_rest_is_not_lifted() {
        let mut state = OttState::new(&DEFAULTS, RATE);
        let mut top = [0.0_f32; 2];
        for i in 0..48_000 {
            // A quiet tone, then a loud one: the lift is gone before a thousandth of a second is over.
            let amp = if i < 24_000 { 0.002 } else { 0.5 };
            let s = amp * (std::f32::consts::TAU * 1000.0 * i as f32 / RATE).sin();
            let (l, _) = state.process_frame(s, s);
            if i >= 24_000 {
                let part = usize::from(i > 24_000 + 480);
                top[part] = top[part].max(l.abs());
            }
        }
        assert!(top[0] < 1.0, "{top:?}");
    }

    #[test]
    fn half_wet_keeps_the_highs() {
        // Dry and wet meet in step: nothing cancels at half WET.
        let level = |wet: f32| {
            let mut state = OttState::new(
                &{
                    let mut p = DEFAULTS;
                    p[DEPTH] = 0.0;
                    p
                },
                RATE,
            );
            state.mixed(wet, 1.0);
            state.reset();
            let mut sum = 0.0;
            for i in 0..24_000 {
                let s = 0.1 * (std::f32::consts::TAU * 9000.0 * i as f32 / RATE).sin();
                let (l, _) = state.process_frame(s, s);
                sum += if i > 12_000 { l * l } else { 0.0 };
            }
            10.0 * sum.log10()
        };
        assert!((level(0.0) - level(1.0)).abs() < 0.3);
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
            assert!(l.abs() < 1e-9 && r.abs() < 1e-9);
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
