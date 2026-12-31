//! FILTER (type 1019): one filter with twelve types, each played in five characters. It takes the place of the Dual Filter
//! ([`crate::dual_filter`]), which old songs keep.
//!
//! Everything is made of a few cells that solve their feedback within the sample (topology-preserving state variable
//! filters, a four-pole ladder, a comb), and runs at two or four times the sample rate: DRIVE and the characters
//! bend the signal inside the filter, and what they add above the range is gone before it can fold back.
//!
//! [`Setup`] is what the knobs come to: the audio runs on it, and the card's window reads [`Setup::response`] off the same
//! numbers. A test holds the two together for every type, character and key.
//!
//! Nothing here allocates while it runs.

use std::f32::consts::{PI, TAU};

use crate::biquad::flush;
use crate::instrument::Quality;

pub const FILTER: u16 = 1019;

pub const PARAMS: usize = 25;
pub const ENABLE: usize = 0;
pub const TYPE: usize = 1;
pub const CHARACTER: usize = 2;
pub const CUTOFF: usize = 3;
pub const RESO: usize = 4;
/// The knob that is the type's own ([`shape_name`]).
pub const SHAPE: usize = 5;
pub const DRIVE: usize = 6;
pub const STEREO: usize = 7;
pub const LEVEL: usize = 8;
/// The keys under the knobs ([`options`]), three to a type.
pub const OPTION: usize = 9;
pub const ENV_AMOUNT: usize = 10;
pub const ATTACK: usize = 11;
pub const DECAY: usize = 12;
pub const SUSTAIN: usize = 13;
pub const RELEASE: usize = 14;
pub const KEY: usize = 15;
/// The envelope's bend: straight in the middle, quick at first towards 1.
pub const CURVE: usize = 16;
/// How long the envelope stays at its top (owner, 30.12.: without it a smooth envelope has no knock).
pub const HOLD: usize = 17;
/// The types that came after the ten [`TYPE`] has room for: none, MORPH, DROPS. A param of its own, so that an older song's
/// type and its automation stay where they are.
pub const MORE: usize = 18;
/// GROWL moves the cut-off as quick as a tone, at the key's pitch times [`growl_ratio`].
pub const GROWL: usize = 19;
pub const GROWL_PITCH: usize = 20;
/// How far AMOUNT goes: the five octaves of older songs, or the whole range.
pub const RANGE: usize = 21;
/// How attack, decay and release bend, on top of [`CURVE`].
pub const BENDS: [usize; 3] = [22, 23, 24];

pub const TYPES: [&str; 10] = [
    "Low Pass",
    "Band Pass",
    "High Pass",
    "Notch",
    "Bell",
    "Tilt",
    "Comb",
    "Phaser",
    "Vowel",
    "Resonator",
];
pub const LOW_PASS: usize = 0;
pub const BAND_PASS: usize = 1;
pub const HIGH_PASS: usize = 2;
pub const NOTCH: usize = 3;
pub const BELL: usize = 4;
pub const TILT: usize = 5;
pub const COMB: usize = 6;
pub const PHASER: usize = 7;
pub const VOWEL: usize = 8;
pub const RESONATOR: usize = 9;
pub const MORPH: usize = 10;
pub const DROPS: usize = 11;

/// Every type there is: [`TYPES`], and what [`MORE`] adds.
pub const KINDS: [&str; 12] = [
    "Low Pass",
    "Band Pass",
    "High Pass",
    "Notch",
    "Bell",
    "Tilt",
    "Comb",
    "Phaser",
    "Vowel",
    "Resonator",
    "Morph",
    "Drops",
];

/// The type `params` name.
pub fn kind_of(params: &[f32]) -> usize {
    let at = |i: usize| params.get(i).copied().unwrap_or(DEFAULTS[i]);
    match step(at(MORE), 3) {
        0 => type_of(at(TYPE)),
        k => TYPES.len() + k - 1,
    }
}

/// Makes `params` name type `kind`.
pub fn set_kind(params: &mut [f32], kind: usize) {
    let last = TYPES.len() - 1;
    // MORPH and DROPS leave TYPE at the nearest there was: a low pass, a phaser.
    let (first, more) = match kind {
        MORPH => (LOW_PASS, 0.5),
        DROPS => (PHASER, 1.0),
        k => (k.min(last), 0.0),
    };
    params[TYPE] = first as f32 / last as f32;
    params[MORE] = more;
}

/// GROWL's pitches against the key's.
pub const GROWL_RATIOS: [f32; 9] = [0.25, 0.5, 1.0, 1.5, 2.0, 3.0, 4.0, 5.0, 7.0];

pub fn growl_ratio(v: f32) -> f32 {
    GROWL_RATIOS[step(v, GROWL_RATIOS.len())]
}

/// Gives a module saved with `saved` params what it was without the later ones.
pub fn upgrade(p: &mut [f32], saved: usize) {
    for which in [HOLD, RANGE] {
        if saved <= which
            && let Some(v) = p.get_mut(which)
        {
            *v = 0.0;
        }
    }
}

pub const CHARACTERS: [&str; 5] = ["Clean", "Warm", "Ladder", "Acid", "Scream"];
pub const CLEAN: usize = 0;
pub const WARM: usize = 1;
pub const LADDER: usize = 2;
pub const ACID: usize = 3;
pub const SCREAM: usize = 4;

pub const DEFAULTS: [f32; PARAMS] = [
    1.0, 0.0, 0.0, 0.566, 0.2, 0.0, 0.0, 0.0, 0.666_667, 0.5, 0.5, 0.2, 0.55, 0.3, 0.5, 0.0, 0.5,
    0.27, 0.0, 0.0, 0.25, 1.0, 0.5, 0.5, 0.5,
];

/// What a type's own knob does.
pub fn shape_name(kind: usize) -> &'static str {
    match kind {
        LOW_PASS | HIGH_PASS => "SKEW",
        BAND_PASS | NOTCH => "WIDTH",
        BELL | TILT => "GAIN",
        COMB => "DAMP",
        PHASER => "SPREAD",
        VOWEL => "VOWEL",
        MORPH => "MORPH",
        DROPS => "MIX",
        _ => "STRETCH",
    }
}

/// Where a type's own knob stands at first: the middle where it goes both ways.
pub fn shape_rest(kind: usize) -> f32 {
    match kind {
        BELL | TILT => 0.75,
        BAND_PASS | NOTCH | COMB | MORPH => 0.25,
        DROPS => 1.0,
        PHASER => 0.4,
        _ => 0.0,
    }
}

/// The keys of a type, in order; VOWEL's set its knob.
pub fn options(kind: usize) -> &'static [&'static str] {
    match kind {
        BELL => &["BELL", "LOW", "HIGH"],
        TILT => &["SOFT", "STEEP"],
        COMB => &["PLUS", "MINUS"],
        PHASER => &["2", "4", "6"],
        VOWEL => &["A", "E", "I", "O", "U"],
        RESONATOR => &["STRING", "BAR", "DRUM"],
        DROPS => &["SHORT", "MID", "LONG"],
        _ => &["12 dB", "24 dB", "48 dB"],
    }
}

fn step(v: f32, count: usize) -> usize {
    ((v.clamp(0.0, 1.0) * (count - 1) as f32).round() as usize).min(count - 1)
}

pub fn type_of(v: f32) -> usize {
    step(v, TYPES.len())
}

pub fn character_of(v: f32) -> usize {
    step(v, CHARACTERS.len())
}

pub fn option_of(v: f32) -> usize {
    step(v, 3)
}

const MIN: f32 = 20.0;
const MAX: f32 = 20_000.0;

pub fn cutoff_hz(v: f32) -> f32 {
    MIN * (MAX / MIN).powf(v.clamp(0.0, 1.0))
}

pub fn level_db(v: f32) -> f32 {
    -24.0 + 36.0 * v.clamp(0.0, 1.0)
}

/// How many octaves the envelope at full depth moves the cut-off: from one end of its way to the other.
pub const ENV_OCTAVES: f32 = 10.0;

/// What AMOUNT comes to in octaves.
pub fn env_octaves(params: &[f32]) -> f32 {
    let at = |i: usize| params.get(i).copied().unwrap_or(DEFAULTS[i]);
    (2.0 * at(ENV_AMOUNT) - 1.0) * ENV_OCTAVES * (0.5 + 0.5 * at(RANGE))
}

/// How many octaves STEREO moves the two sides against each other, and GROWL the cut-off to either side.
const STEREO_OCTAVES: f32 = 1.2;
const GROWL_OCTAVES: f32 = 2.5;

const CELLS: usize = 24;
/// The most all-passes DROPS has in a row.
const DROPLETS: usize = 80;
/// A cell's numbers: its gain g, its damping, and how much of its low, band and high output it gives.
type Cell = [f32; 5];
const THROUGH: Cell = [0.1, 1.4, 1.0, 1.4, 1.0];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Shape {
    /// `n` cells in a row.
    Chain(usize),
    /// Four poles in a ring (the first four cells' g), then the cells from the fifth on.
    Ladder(usize),
    /// `n` cells side by side.
    Bank(usize),
    /// `n` all-pass cells in a ring, against the signal.
    Phaser(usize),
    /// As many all-passes in a row, all like the first cell.
    Drops(usize),
    Comb,
}

impl Shape {
    /// How many cells it uses.
    fn cells(self) -> usize {
        match self {
            Self::Chain(n) | Self::Ladder(n) | Self::Bank(n) | Self::Phaser(n) => n,
            Self::Drops(_) => 1,
            Self::Comb => 0,
        }
    }
}

/// What a filter is now. Numbers only, so that one can glide into another of the same [`Shape`].
#[derive(Clone, Copy, Debug)]
pub struct Setup {
    shape: Shape,
    character: usize,
    /// The rate it runs at, and how many times the sample rate that is.
    rate: f32,
    over: usize,
    cells: [Cell; CELLS],
    /// The gain in front, the feedback, the ladder's 2-pole share (a bank's dry one, DROPS' MIX), the comb's delay in
    /// samples and its damping's coefficient, the gain behind, DRIVE's gain, its level match and its share.
    v: [f32; 9],
}

const PRE: usize = 0;
const FEEDBACK: usize = 1;
const TWO: usize = 2;
const DELAY: usize = 3;
const DAMP: usize = 4;
const POST: usize = 5;
const PUSH: usize = 6;
const MATCH: usize = 7;
const DRIVEN: usize = 8;

/// A cell at `hz` with quality `q`.
fn cell(rate: f32, hz: f32, q: f32, mix: impl Fn(f32) -> [f32; 3]) -> Cell {
    let d = 1.0 / q;
    let [low, band, high] = mix(d);
    [
        (PI * (hz / rate).clamp(5e-5, 0.45)).tan(),
        d,
        low,
        band,
        high,
    ]
}

fn bell(rate: f32, hz: f32, q: f32, db: f32) -> Cell {
    let a = 10.0_f32.powf(db / 40.0);
    cell(rate, hz, q * a, |d| [1.0, d * a * a, 1.0])
}

/// The first `n` stages' qualities of a flat pass of 12, 24 or 48 dB.
const FLAT: [&[f32]; 3] = [&[0.707], &[0.541, 1.307], &[0.51, 0.601, 0.9, 2.563]];

/// The first five formants of a, e, i, o and u in Hz; how loud each is, and how wide in Hz.
const FORMANTS: [[f32; 5]; 5] = [
    [700.0, 1150.0, 2600.0, 3300.0, 4200.0],
    [400.0, 2000.0, 2750.0, 3400.0, 4300.0],
    [280.0, 2250.0, 2950.0, 3500.0, 4400.0],
    [420.0, 800.0, 2500.0, 3200.0, 4100.0],
    [310.0, 700.0, 2400.0, 3100.0, 4000.0],
];
const FORMANT_GAINS: [f32; 5] = [1.0, 0.7, 0.45, 0.28, 0.15];
const FORMANT_WIDTHS: [f32; 5] = [80.0, 95.0, 130.0, 150.0, 200.0];

/// The partials of a drum's skin (the zeros of the Bessel functions against the first).
const DRUM: [f32; CELLS] = [
    1.0, 1.594, 2.136, 2.296, 2.653, 2.918, 3.156, 3.501, 3.600, 3.652, 4.060, 4.154, 4.231, 4.601,
    4.610, 4.832, 4.903, 5.084, 5.131, 5.412, 5.541, 5.553, 5.651, 5.977,
];

/// Partial `i` (from 0) of the RESONATOR's body `option`, against the first.
fn partial(option: usize, i: usize) -> f32 {
    match option {
        0 => (i + 1) as f32,
        // A bar that lies free: odd numbers squared, the first a little off.
        1 if i == 0 => 1.0,
        1 => ((2 * i + 3) as f32 / 3.0112).powi(2),
        _ => DRUM[i],
    }
}

/// The most the resonance rings, by character.
const RINGS: [f32; 5] = [30.0, 12.0, 22.0, 45.0, 200.0];

impl Setup {
    /// What `params` come to with the cut-off moved by `octaves`.
    pub fn new(params: &[f32; PARAMS], octaves: f32, sample_rate: f32) -> Self {
        Self::at(params, octaves, sample_rate, Quality::Full)
    }

    /// [`Self::new`] at no more than `quality` times the rate.
    fn at(params: &[f32; PARAMS], octaves: f32, sample_rate: f32, quality: Quality) -> Self {
        let p = params;
        let (kind, character) = (kind_of(p), character_of(p[CHARACTER]));
        let option = option_of(p[OPTION]);
        // The two with many cells bend nothing in them.
        let over = if character == CLEAN || matches!(kind, RESONATOR | DROPS) {
            2
        } else {
            4
        };
        let over = over.min(quality.most());
        let rate = sample_rate * over as f32;
        let hz = (cutoff_hz(p[CUTOFF]) * octaves.exp2()).clamp(MIN, MAX);
        let (res, shape) = (p[RESO].clamp(0.0, 1.0), p[SHAPE].clamp(0.0, 1.0));
        let near = |hz: f32| hz.clamp(10.0, 0.47 * sample_rate);
        let mut cells = [THROUGH; CELLS];
        let mut v = [0.0; 9];
        (v[PRE], v[POST]) = (1.0, 1.0);
        let push = 10.0_f32.powf(p[DRIVE].clamp(0.0, 1.0) * 1.7);
        v[PUSH] = push;
        // As loud as it was, for a wave as loud as tracks are (0.45 at its top).
        let (mut square, mut lean) = (0.0, 0.0);
        for i in 0..16 {
            let y = bend(
                character,
                0.45 * push * (TAU * (i as f32 + 0.5) / 16.0).sin(),
            );
            (square, lean) = (square + y * y, lean + y);
        }
        let loud = (square / 16.0 - (lean / 16.0).powi(2)).max(1e-9).sqrt();
        v[MATCH] = 0.45 * std::f32::consts::FRAC_1_SQRT_2 / loud;
        v[DRIVEN] = (p[DRIVE] * 12.0).clamp(0.0, 1.0);
        let rings = RINGS[character];
        // The quality a flat stage of `flat` has at this RESO, and what the peak gives back in level.
        let quality = |flat: f32| flat * (rings / flat).powf(res);
        let give = (rings / 0.707_f32).powf(-0.4 * res);
        let low = |_: f32| [1.0, 0.0, 0.0];
        let high = |_: f32| [0.0, 0.0, 1.0];
        // SKEW: a second peak that leaves the cut-off, down into what a low pass keeps, up into what a high pass does.
        let second = |way: f32| {
            let db = (4.0 * shape).min(1.0) * (7.0 + 15.0 * res);
            bell(
                rate,
                near(hz * (way * 3.5 * shape).exp2()),
                2.0 + 6.0 * res,
                db,
            )
        };
        let steep = FLAT[option];
        let made = match kind {
            LOW_PASS if matches!(character, LADDER | ACID) => {
                // The acid box's poles do not stand together, which makes its slope rounder and its cry thinner.
                let spread: [f32; 4] = if character == ACID {
                    [1.9, 1.0, 1.0, 0.8]
                } else {
                    [1.0; 4]
                };
                let a = spread.map(|s| 1.0 / s);
                let c1: f32 = a.iter().sum();
                let c4: f32 = a.iter().product();
                let c3: f32 = a.iter().map(|x| c4 / x).sum();
                let c2 = (c1 * c1 - a.iter().map(|x| x * x).sum::<f32>()) * 0.5;
                // Where the ring turns by half a wave, and how much feedback makes it sing there.
                let w2 = c1 / c3;
                let sings = c2 * w2 - 1.0 - c4 * w2 * w2;
                for (cell, s) in cells.iter_mut().zip(spread) {
                    cell[0] = (PI * (near(hz) / rate)).tan() * s / w2.sqrt();
                }
                let k = sings * res.powf(0.75) * if character == ACID { 0.992 } else { 0.98 };
                v[FEEDBACK] = k;
                v[PRE] = 1.0 + k * if character == ACID { 0.3 } else { 0.55 };
                v[TWO] = f32::from(option == 0);
                let mut n = 4;
                if option == 2 {
                    for q in FLAT[1] {
                        cells[n] = cell(rate, near(hz), *q, low);
                        n += 1;
                    }
                }
                cells[n] = second(-1.0);
                Shape::Ladder(n + 1)
            }
            LOW_PASS | HIGH_PASS => {
                for (i, flat) in steep.iter().enumerate() {
                    let q = if i + 1 == steep.len() {
                        quality(*flat)
                    } else {
                        *flat
                    };
                    cells[i] = match kind {
                        LOW_PASS => cell(rate, near(hz), q, low),
                        _ => cell(rate, near(hz), q, high),
                    };
                }
                let n = steep.len();
                cells[n] = second(if kind == LOW_PASS { -1.0 } else { 1.0 });
                v[POST] = give;
                Shape::Chain(n + 1)
            }
            BAND_PASS => {
                // A high and a low pass, up to four octaves apart; together at the cut-off a band as narrow as RESO says.
                let apart = 2.0 * shape * shape;
                let n = steep.len();
                let mut middle = 1.0;
                for (i, flat) in steep.iter().enumerate() {
                    let last = i + 1 == n;
                    // Two peaks that meet are one of twice the height.
                    let q = if last {
                        flat * (rings.sqrt() * 1.6 / flat).powf(res)
                    } else {
                        *flat
                    };
                    cells[i] = cell(rate, near(hz * (-apart).exp2()), q, high);
                    cells[n + i] = cell(rate, near(hz * apart.exp2()), q, low);
                    let r = (-2.0 * apart).exp2();
                    middle *= ((1.0 - r).powi(2) + r / (flat * flat)).sqrt();
                }
                v[POST] = middle * give.powf(0.8);
                Shape::Chain(2 * n)
            }
            NOTCH => {
                let n = steep.len();
                let wide = 0.25 + 3.0 * shape;
                for (i, cell_) in cells.iter_mut().take(n).enumerate() {
                    let at = if n == 1 {
                        0.0
                    } else {
                        i as f32 / (n - 1) as f32 - 0.5
                    };
                    let q = 1.0
                        / ((0.5 * wide / n as f32).exp2() - (-0.5 * wide / n as f32).exp2())
                        / 1.6;
                    let turns = at * wide * (1.0 - 1.0 / n as f32);
                    *cell_ = cell(rate, near(hz * turns.exp2()), q, |_| [1.0, 0.0, 1.0]);
                }
                // RESO: the hole's edges stand up.
                for (k, way) in [-1.0, 1.0].into_iter().enumerate() {
                    let at = way * (0.5 * wide + 0.35);
                    cells[n + k] = bell(rate, near(hz * at.exp2()), 2.0 + 4.0 * res, 20.0 * res);
                }
                Shape::Chain(n + 2)
            }
            BELL => {
                let db = 48.0 * shape - 24.0;
                let a = 10.0_f32.powf(db / 40.0);
                cells[0] = match option {
                    0 => bell(rate, near(hz), 0.4 * 40.0_f32.powf(res), db),
                    1 => cell(rate, near(hz / a.sqrt()), 0.6 * 8.0_f32.powf(res), |d| {
                        [a * a, d * a, 1.0]
                    }),
                    _ => cell(rate, near(hz * a.sqrt()), 0.6 * 8.0_f32.powf(res), |d| {
                        [1.0, d * a, a * a]
                    }),
                };
                Shape::Chain(1)
            }
            TILT => {
                let a = 10.0_f32.powf((48.0 * shape - 24.0) / 40.0);
                let q = if option == 0 { 0.32 } else { 0.8 } * 9.0_f32.powf(res);
                cells[0] = cell(rate, near(hz), q, |d| [1.0 / a, d, a]);
                Shape::Chain(1)
            }
            COMB => {
                let most = [0.985, 0.975, 0.985, 0.992, 0.997][character];
                let minus = option != 0;
                let fb = most * (1.0 - (1.0 - res).powi(2));
                v[FEEDBACK] = if minus { -fb } else { fb };
                // DAMP: how high the echoes reach.
                let reach = 20_000.0 * 0.02_f32.powf(shape);
                let a = 1.0 - (-TAU * reach / rate).exp();
                v[DAMP] = a;
                // The ring's own low pass is late too: in tune with it. With MINUS only the odd partials ring, from the
                // same note up.
                let w = TAU * hz / rate;
                let late = ((1.0 - a) * w.sin()).atan2(1.0 - (1.0 - a) * w.cos()) / w;
                v[DELAY] = (rate / hz * if minus { 0.5 } else { 1.0 } - late).max(1.0);
                v[POST] = (1.0 - fb * fb).powf(0.35);
                Shape::Comb
            }
            PHASER => {
                let n = 2 * (option + 1);
                for (i, cell_) in cells.iter_mut().take(n).enumerate() {
                    let at = (i as f32 / (n - 1) as f32 - 0.5) * 6.0 * shape;
                    *cell_ = cell(rate, near(hz * at.exp2()), 0.7, |d| [1.0, -d, 1.0]);
                }
                let k = res * [0.93, 0.85, 0.93, 0.96, 0.98][character];
                v[FEEDBACK] = k;
                v[POST] = 0.5 + 0.5 * (1.0 - k).powf(0.6);
                Shape::Phaser(n)
            }
            VOWEL => {
                // CUTOFF is the size of the mouth: half as far as it says, a kHz the singer's own.
                let size = (hz / 1000.0).sqrt();
                let at = shape * (FORMANTS.len() - 1) as f32;
                let from = (at as usize).min(FORMANTS.len() - 2);
                let t = at - from as f32;
                for (i, cell_) in cells.iter_mut().take(5).enumerate() {
                    let (a, b) = (FORMANTS[from][i], FORMANTS[from + 1][i]);
                    let own = a * (b / a).powf(t);
                    // RESO: from a mumble to a whistle; in the middle as narrow as a voice has it.
                    let q = own / FORMANT_WIDTHS[i] * 0.3 * 11.0_f32.powf(res);
                    let gain = FORMANT_GAINS[i];
                    *cell_ = cell(rate, near(own * size), q, |d| [0.0, d * gain, 0.0]);
                }
                v[POST] = 1.3 * 2.4_f32.powf(res);
                Shape::Bank(5)
            }
            MORPH => {
                let m = 2.0 * shape;
                let (to_low, to_high) = ((1.0 - m).max(0.0), (m - 1.0).max(0.0));
                let to_band = 1.0 - to_low - to_high;
                for (i, flat) in steep.iter().enumerate() {
                    let last = i + 1 == steep.len();
                    let q = if last { quality(*flat) } else { *flat };
                    cells[i] = cell(rate, near(hz), q, |d| {
                        // Its ring stands out of a band too, but not as far as it does out of a low pass.
                        let band = if last { 0.3 + 0.7 * d } else { d };
                        [to_low, to_band * band, to_high]
                    });
                }
                v[POST] = give;
                Shape::Chain(steep.len())
            }
            DROPS => {
                // One long fall over all pitches (owner, 31.12.): each cell is two plain all-passes of one pole. PINCH: how
                // much of the turning lies at one pitch.
                let q = 0.5 * 10.0_f32.powf(res);
                cells[0] = cell(rate, near(hz), q, |d| [1.0, -d, 1.0]);
                v[TWO] = shape;
                Shape::Drops([20, 45, DROPLETS][option])
            }
            _ => {
                // Each partial dies in its own time, the high ones sooner.
                let secs = 0.03 * 40.0_f32.powf(res);
                for (i, cell_) in cells.iter_mut().enumerate() {
                    let f = hz * partial(option, i).powf(1.0 + 0.5 * shape);
                    let q = (PI * f * secs / (1.0 + 0.12 * i as f32)).clamp(4.0, 900.0);
                    // What does not fit stays away instead of piling up at the end.
                    let fits = ((0.42 * sample_rate - f) / (0.05 * sample_rate)).clamp(0.0, 1.0);
                    // Uneven, as a body is: no two alike, and not all on one side.
                    let own = 0.4 + 0.6 * (0.5 + 0.5 * (7.3 * i as f32 + 1.0).sin());
                    let side = if i % 3 == 1 { -1.0 } else { 1.0 };
                    let gain = side * own * fits / (1.0 + 0.05 * i as f32);
                    *cell_ = cell(rate, near(f), q, |d| [0.0, d * gain, 0.0]);
                }
                v[TWO] = 0.5;
                v[POST] = 1.0 + 1.5 * res;
                Shape::Bank(CELLS)
            }
        };
        Self {
            shape: made,
            character,
            rate,
            over,
            cells,
            v,
        }
    }

    /// The gain at `hz` for a quiet signal without DRIVE.
    pub fn response(&self, hz: f32) -> f32 {
        let w = TAU * hz / self.rate;
        let t = (0.5 * w).tan();
        let of = |c: &Cell| {
            let x = t / c[0];
            div((c[2] - c[4] * x * x, c[3] * x), (1.0 - x * x, c[1] * x))
        };
        let row = |cells: &[Cell]| cells.iter().fold((1.0, 0.0), |all, c| mul(all, of(c)));
        let back = |n: f32| ((w * n).cos(), -(w * n).sin());
        let v = &self.v;
        let h = match self.shape {
            Shape::Chain(n) => row(&self.cells[..n]),
            Shape::Bank(n) => self.cells[..n]
                .iter()
                .fold((v[TWO], 0.0), |all, c| add(all, of(c))),
            Shape::Drops(n) => {
                let turned = (0..n).fold((1.0, 0.0), |all, _| mul(all, of(&self.cells[0])));
                add((1.0 - v[TWO], 0.0), scale(turned, v[TWO]))
            }
            Shape::Ladder(n) => {
                let pole = |i: usize| div((1.0, 0.0), (1.0, t / self.cells[i][0]));
                let two = mul(pole(0), pole(1));
                let four = mul(two, mul(pole(2), pole(3)));
                let out = add(scale(two, v[TWO]), scale(four, 1.0 - v[TWO]));
                let ring = div(out, add((1.0, 0.0), scale(four, v[FEEDBACK])));
                scale(mul(ring, row(&self.cells[4..n])), v[PRE])
            }
            Shape::Phaser(n) => {
                let turned = row(&self.cells[..n]);
                let ring = add((1.0, 0.0), scale(mul(turned, back(1.0)), -v[FEEDBACK]));
                scale(add((1.0, 0.0), div(turned, ring)), 0.5)
            }
            Shape::Comb => {
                let (whole, part) = (v[DELAY].floor(), v[DELAY].fract());
                let line = add(
                    scale(back(whole), 1.0 - part),
                    scale(back(whole + 1.0), part),
                );
                let one = back(1.0);
                let damp = div(
                    (v[DAMP], 0.0),
                    (1.0 - (1.0 - v[DAMP]) * one.0, -(1.0 - v[DAMP]) * one.1),
                );
                let still = 30.0 / self.rate;
                let stands = div(
                    (still, 0.0),
                    (1.0 - (1.0 - still) * one.0, -(1.0 - still) * one.1),
                );
                let damp = mul(damp, add((1.0, 0.0), scale(stands, -1.0)));
                let ring = scale(mul(line, damp), -v[FEEDBACK]);
                div((1.0, 0.0), add((1.0, 0.0), ring))
            }
        };
        v[POST] * (h.0 * h.0 + h.1 * h.1).sqrt()
    }

    pub fn db(&self, hz: f32) -> f32 {
        20.0 * self.response(hz).max(1e-6).log10()
    }

    /// How high the window stands at `hz`, dB: DROPS, which leave every pitch as loud as it is, show how late it comes.
    pub fn shown(&self, hz: f32) -> f32 {
        let Shape::Drops(n) = self.shape else {
            return self.db(hz);
        };
        let [g, d, ..] = self.cells[0];
        let x = (PI * hz / self.rate).tan() / g;
        // The turning of an all-pass by the octave; the longest at its sharpest stays under the top of the window.
        let late = x * d * (1.0 + x * x) / ((1.0 - x * x).powi(2) + (d * x).powi(2));
        let most = 5.0 * 2.0 * DROPLETS as f32;
        -36.0 + 50.0 * (late * n as f32 * self.v[TWO]).ln_1p() / most.ln_1p()
    }

    /// Two of the same settings. Their numbers glide in step, so the first cell and what is beside the cells tell.
    #[inline]
    fn is(&self, other: &Self) -> bool {
        self.cells[0] == other.cells[0] && self.v == other.v && self.shape == other.shape
    }

    /// A step of `share` of the way to `to`.
    fn glide(&mut self, to: &Self, share: f32) {
        let used = self.shape.cells();
        let pairs = self.cells[..used]
            .as_flattened_mut()
            .iter_mut()
            .zip(to.cells[..used].as_flattened());
        for (a, b) in pairs.chain(self.v.iter_mut().zip(&to.v)) {
            *a += (b - *a) * share;
        }
    }
}

type Complex = (f32, f32);

fn mul(a: Complex, b: Complex) -> Complex {
    (a.0 * b.0 - a.1 * b.1, a.0 * b.1 + a.1 * b.0)
}

fn add(a: Complex, b: Complex) -> Complex {
    (a.0 + b.0, a.1 + b.1)
}

fn scale(a: Complex, k: f32) -> Complex {
    (a.0 * k, a.1 * k)
}

fn div(a: Complex, b: Complex) -> Complex {
    let d = (b.0 * b.0 + b.1 * b.1).max(1e-20);
    ((a.0 * b.0 + a.1 * b.1) / d, (a.1 * b.0 - a.0 * b.1) / d)
}

/// A tanh that costs a division.
#[inline]
fn soft(x: f32) -> f32 {
    let x = x.clamp(-3.0, 3.0);
    x * (27.0 + x * x) / (27.0 + 9.0 * x * x)
}

/// A corner that is only just round.
#[inline]
fn hard(x: f32) -> f32 {
    let x = (0.8 * x).clamp(-1.0, 1.0);
    x * (1.25 - 0.25 * x * x * x * x)
}

/// DRIVE's curve of a character.
#[inline]
fn bend(character: usize, x: f32) -> f32 {
    match character {
        CLEAN => soft(x),
        // A tube leans to one side.
        WARM => soft(0.8 * x + 0.45) - soft(0.45),
        LADDER => soft(1.3 * soft(x)),
        // Diodes: one side gives way first.
        ACID => {
            if x > 0.0 {
                hard(x)
            } else {
                0.55 * hard(x / 0.55)
            }
        }
        // It folds: what goes over the edge comes back.
        _ => {
            let x = hard(0.25 * x) * 4.0;
            (x * (1.0 + 0.12 * x * x)).sin()
        }
    }
}

/// How a character's resonance holds itself: the damping it gains when loud, how loud that is, and how much sooner on
/// the lower side.
const HOLDS: [(f32, f32, f32); 5] = [
    (0.0, 1.0, 1.0),
    (0.45, 1.2, 1.3),
    (0.7, 0.9, 1.0),
    (1.1, 0.7, 2.4),
    (1.9, 0.75, 1.5),
];

/// One side's memory.
#[derive(Clone)]
struct Side {
    cells: [[f32; 2]; CELLS],
    droplets: [[f32; 2]; DROPLETS],
    /// The ladder's first four poles are the cells' first numbers. The ring's last output, the comb's damping, DRIVE's
    /// rest.
    ring: f32,
    damp: f32,
    lean: f32,
    /// The ladder's last input, and what of the comb's ring stands still.
    inside: f32,
    still: f32,
    line: Vec<f32>,
    at: usize,
    /// To twice the rate, and from there to four times: there is nothing near the edge any more.
    outer: Half<8>,
    inner: Half<4>,
}

impl Side {
    /// Takes the memory of `other`, which is as large, without a new allocation.
    fn take(&mut self, other: &Self) {
        let mut line = std::mem::take(&mut self.line);
        line.copy_from_slice(&other.line);
        *self = Self {
            line,
            outer: other.outer.clone(),
            inner: other.inner.clone(),
            ..*other
        };
    }

    /// Both remember the same.
    fn like(&self, other: &Self) -> bool {
        let all = |s: &Self| (s.ring, s.damp, s.lean, s.inside, s.still, s.at);
        self.cells == other.cells
            && all(self) == all(other)
            && self.droplets == other.droplets
            && self.outer == other.outer
            && self.inner == other.inner
            && self.line == other.line
    }

    fn clear(&mut self) {
        self.cells = [[0.0; 2]; CELLS];
        self.droplets = [[0.0; 2]; DROPLETS];
        (self.ring, self.damp, self.lean) = (0.0, 0.0, 0.0);
        (self.inside, self.still) = (0.0, 0.0);
        self.line.fill(0.0);
    }

    #[inline]
    fn cell(&mut self, i: usize, c: &Cell, by: f32, holds: (f32, f32, f32), x: f32) -> f32 {
        let [g, d, low, band, high] = *c;
        let g = moved(g, by);
        let [s1, s2] = self.cells[i];
        let d = if holds.0 > 0.0 {
            let side = if s1 < 0.0 { holds.2 } else { 1.0 };
            let loud = s1 * s1 * side;
            d + holds.0 * loud / (loud + holds.1)
        } else {
            d
        };
        let h = (x - (d + g) * s1 - s2) / (1.0 + g * (d + g));
        let b = g * h + s1;
        let l = g * b + s2;
        self.cells[i] = [flush(g * h + b), flush(g * b + l)];
        low * l + band * b + high * h
    }

    /// One sample at the filter's own rate, its cut-off `by` times as high as `s` has it.
    #[inline]
    fn run(&mut self, s: &Setup, x: f32, by: f32) -> f32 {
        let v = &s.v;
        let holds = HOLDS[s.character];
        let mut x = x;
        if v[DRIVEN] > 0.0 {
            let y = bend(s.character, x * v[PUSH]) * v[MATCH];
            self.lean = flush(self.lean + (y - self.lean) * 60.0 / s.rate);
            x += v[DRIVEN] * (y - self.lean - x);
        }
        let y = match s.shape {
            Shape::Chain(n) => {
                let mut y = x;
                for i in 0..n {
                    y = self.cell(i, &s.cells[i], by, holds, y);
                }
                y
            }
            Shape::Bank(n) => {
                let ring: f32 = (0..n)
                    .map(|i| self.cell(i, &s.cells[i], by, holds, x))
                    .sum();
                v[TWO] * x + ring
            }
            Shape::Drops(n) => {
                let [g, d, ..] = s.cells[0];
                let g = moved(g, by);
                let over = 1.0 / (1.0 + g * (d + g));
                let mut y = x;
                for z in &mut self.droplets[..n] {
                    let h = (y - (d + g) * z[0] - z[1]) * over;
                    let b = g * h + z[0];
                    let l = g * b + z[1];
                    *z = [flush(g * h + b), flush(g * b + l)];
                    y = l - d * b + h;
                }
                x + v[TWO] * (y - x)
            }
            Shape::Ladder(n) => {
                // Every stage bends what goes through it, not only the first (owner, 30.12.): each is a transistor pair
                // whose gain falls as it is driven. How much it falls is taken from where the stage stands; with that the
                // ring is solved within the sample.
                let k = v[FEEDBACK];
                let push = if s.character == ACID { 1.5 } else { 1.15 };
                let f: [f32; 4] = std::array::from_fn(|i| moved(s.cells[i][0], by));
                let z: [f32; 4] = std::array::from_fn(|i| self.cells[i][0]);
                let u = x * v[PRE];
                let gain = give(push * (0.5 * (u + self.inside) - k * z[3]), s.character);
                self.inside = u;
                let t = z.map(|z| give(push * z, LADDER));
                let g: [f32; 4] = std::array::from_fn(|i| 1.0 / (1.0 + f[i] * t[i]));
                // What the last stage would give for nothing, and for one, at the input.
                let mut held = 0.0;
                let mut through = gain;
                for i in 0..4 {
                    // A stage takes what the one before gives away: its height times how far it still opens.
                    let into = if i == 0 { 1.0 } else { t[i - 1] };
                    held = g[i] * (z[i] + f[i] * into * held);
                    through *= g[i] * f[i] * into;
                }
                let last = (held + through * u) / (1.0 + k * through);
                let mut give_ = gain * (u - k * last);
                let mut y = 0.0;
                let mut two = 0.0;
                for i in 0..4 {
                    let stands = g[i] * (z[i] + f[i] * give_);
                    self.cells[i][0] = flush(z[i] + 2.0 * f[i] * (give_ - t[i] * stands));
                    give_ = t[i] * stands;
                    if i == 1 {
                        two = stands;
                    }
                    y = stands;
                }
                y += v[TWO] * (two - y);
                for i in 4..n {
                    y = self.cell(i, &s.cells[i], by, holds, y);
                }
                y
            }
            Shape::Phaser(n) => {
                let mut y = x + v[FEEDBACK] * hold(s.character, self.ring);
                for i in 0..n {
                    y = self.cell(i, &s.cells[i], by, (0.0, 1.0, 1.0), y);
                }
                self.ring = flush(y);
                0.5 * (x + y)
            }
            Shape::Comb => {
                let n = self.line.len();
                let delay = (v[DELAY] / by).clamp(1.0, (n - 2) as f32);
                let whole = delay as usize;
                let part = delay - whole as f32;
                let read = |back: usize| {
                    self.line[if self.at >= back {
                        self.at - back
                    } else {
                        self.at + n - back
                    }]
                };
                let echo = read(whole) * (1.0 - part) + read(whole + 1) * part;
                self.damp = flush(self.damp + v[DAMP] * (echo - self.damp));
                // What stands still in the ring drains away, or it pushes the ring to one side.
                self.still = flush(self.still + (self.damp - self.still) * 30.0 / s.rate);
                let y = x + v[FEEDBACK] * hold(s.character, self.damp - self.still);
                self.line[self.at] = flush(y);
                self.at = if self.at + 1 == n { 0 } else { self.at + 1 };
                y
            }
        };
        y * v[POST]
    }

    /// One sample of the song: up, through the filter against the signal itself, and down again. The dry share goes the
    /// same way round, so that the two never stand against each other.
    #[inline]
    fn frame(&mut self, s: &Setup, x: f32, wet: f32, gain: f32, by: [f32; 2]) -> f32 {
        // GROWL's way from the last sample to this one, a step at a time.
        let (mut now, step) = (by[0], (by[1] - by[0]) / s.over as f32);
        let mut go = |side: &mut Self, x: f32| {
            now += step;
            x + wet * (gain * side.run(s, x, now) - x)
        };
        if s.over == 1 {
            return go(self, x);
        }
        let [a, b] = self.outer.up(x);
        let pair = if s.over == 2 {
            [go(self, a), go(self, b)]
        } else {
            [a, b].map(|x| {
                let [a, b] = self.inner.up(x);
                let pair = [go(self, a), go(self, b)];
                self.inner.down(pair)
            })
        };
        self.outer.down(pair)
    }
}

/// A cell's gain with its cut-off `by` times as high, no higher than it holds.
#[inline]
fn moved(g: f32, by: f32) -> f32 {
    if by == 1.0 { g } else { (g * by).min(6.0) }
}

/// How much of `x` a transistor pair lets through: all of a little, ever less of more. The acid box's gives way sooner on
/// one side.
#[inline]
fn give(x: f32, character: usize) -> f32 {
    let x = if character == ACID && x < 0.0 {
        1.5 * x
    } else {
        x
    };
    let x = x.abs();
    if x < 3.0 {
        (27.0 + x * x) / (27.0 + 9.0 * x * x)
    } else {
        1.0 / x
    }
}

/// How a character bends what a ring brings back.
#[inline]
fn hold(character: usize, x: f32) -> f32 {
    match character {
        CLEAN => 2.5 * soft(x / 2.5),
        WARM => 1.5 * soft(x / 1.5),
        LADDER => soft(x),
        ACID if x < 0.0 => 0.5 * soft(x / 0.5),
        ACID => soft(x),
        _ => 0.8 * hard(1.25 * x),
    }
}

/// Twice the rate and back: two rows of all-passes in turn.
#[derive(Clone, PartialEq)]
pub(crate) struct Half<const N: usize> {
    pub(crate) coefs: [f32; N],
    up: [[f32; 2]; N],
    down: [[f32; 2]; N],
}

impl<const N: usize> Half<N> {
    /// `band`: the width of the way from pass to stop, as a share of the higher rate. The coefficients are those of the
    /// elliptic half-band filter (Valenzuela and Constantinides).
    pub(crate) fn new(band: f64) -> Self {
        use std::f64::consts::PI;
        let k = ((1.0 - 2.0 * band) * PI / 4.0).tan().powi(2);
        let root = (1.0 - k * k).powf(0.25);
        let e = 0.5 * (1.0 - root) / (1.0 + root);
        let q = e * (1.0 + e.powi(4) * (2.0 + e.powi(4) * (15.0 + 150.0 * e.powi(4))));
        let order = (2 * N + 1) as f64;
        let coefs = std::array::from_fn(|i| {
            let c = (i + 1) as f64;
            let sign = |i: i32| if i % 2 == 0 { 1.0 } else { -1.0 };
            let over: f64 = (0..8)
                .map(|i| {
                    sign(i) * q.powi(i * (i + 1)) * (f64::from(2 * i + 1) * c * PI / order).sin()
                })
                .sum();
            let under: f64 = (1..8)
                .map(|i| sign(i) * q.powi(i * i) * (f64::from(2 * i) * c * PI / order).cos())
                .sum();
            let w = (over * q.powf(0.25) / (under + 0.5)).powi(2);
            let x = ((1.0 - w * k) * (1.0 - w / k)).sqrt() / (1.0 + w);
            ((1.0 - x) / (1.0 + x)) as f32
        });
        Self {
            coefs,
            up: [[0.0; 2]; N],
            down: [[0.0; 2]; N],
        }
    }

    #[inline]
    fn rows(coefs: &[f32; N], memory: &mut [[f32; 2]; N], mut x: [f32; 2]) -> [f32; 2] {
        for (i, (c, m)) in coefs.iter().zip(memory).enumerate() {
            let x = &mut x[i % 2];
            let y = (*x - m[1]) * c + m[0];
            *m = [*x, flush(y)];
            *x = y;
        }
        x
    }

    #[inline]
    fn up(&mut self, x: f32) -> [f32; 2] {
        Self::rows(&self.coefs, &mut self.up, [x, x])
    }

    #[inline]
    fn down(&mut self, [a, b]: [f32; 2]) -> f32 {
        let [a, b] = Self::rows(&self.coefs, &mut self.down, [b, a]);
        0.5 * (a + b)
    }

    fn clear(&mut self) {
        (self.up, self.down) = ([[0.0; 2]; N], [[0.0; 2]; N]);
    }
}

/// Frames between two workings-out of the numbers; in between they glide.
const TICK: usize = 16;
/// How fast knobs are followed (s), so that a jump is no click.
const FOLLOW: f32 = 0.004;
/// The frames in which it falls silent before it turns into another kind of filter, and comes up after.
const TURN: f32 = 160.0;

pub struct FilterState {
    sample_rate: f32,
    params: [f32; PARAMS],
    /// The knobs as they are followed.
    now: [f32; PARAMS],
    sides: [Side; 2],
    setups: [Setup; 2],
    goals: [Setup; 2],
    tick: usize,
    /// How far it is up after a turn, 0 … 1, and whether it is on its way down.
    up: f32,
    env: f32,
    attacking: bool,
    /// Frames it still stays at its top.
    held: f32,
    gate: bool,
    released_from: f32,
    hit: bool,
    seen_hits: Option<u32>,
    key: f32,
    octaves: f32,
    /// Where GROWL's wave is, how far it goes a frame, and how much higher it has the cut-off.
    growl: f32,
    growl_step: f32,
    by: f32,
    /// The numbers glide in this tick, and LEVEL's gain.
    moves: bool,
    gain: f32,
    /// The module's WET and Post Gain ([`Self::mixed`]), and WET as it is followed.
    mix: (f32, f32),
    wet: f32,
    /// Both sides remember the same: while they also get the same, one is worked out for both. `alike`: for how many frames
    /// they got the same since they did not.
    twin: bool,
    alike: u32,
    /// The track's quality as it runs, and as it is wanted.
    quality: [Quality; 2],
}

/// How long both sides get the same before it is looked whether they remember the same again (frames).
const ALIKE: u32 = 4096;

impl FilterState {
    pub fn new(params: &[f32], sample_rate: f32) -> Self {
        let params = taken(params);
        let side = Side {
            cells: [[0.0; 2]; CELLS],
            droplets: [[0.0; 2]; DROPLETS],
            ring: 0.0,
            damp: 0.0,
            lean: 0.0,
            inside: 0.0,
            still: 0.0,
            line: vec![0.0; (4.0 * sample_rate / MIN) as usize + 8],
            at: 0,
            outer: Half::new(0.02),
            inner: Half::new(0.13),
        };
        let setups = sides(&params, 0.0, sample_rate, Quality::Full);
        Self {
            sample_rate,
            params,
            now: params,
            sides: [side.clone(), side],
            setups,
            goals: setups,
            tick: 0,
            up: 1.0,
            env: 0.0,
            attacking: false,
            held: 0.0,
            gate: false,
            released_from: 0.0,
            hit: false,
            seen_hits: None,
            key: 60.0,
            octaves: 0.0,
            growl: 0.0,
            growl_step: 0.0,
            by: 1.0,
            moves: false,
            gain: 10.0_f32.powf(level_db(params[LEVEL]) / 20.0),
            mix: (1.0, 1.0),
            wet: 1.0,
            twin: true,
            alike: 0,
            quality: [Quality::Full; 2],
        }
    }

    /// Changes as a TYPE does: it falls silent for a moment, as a filter at another rate is another filter.
    pub(crate) fn set_quality(&mut self, quality: Quality) {
        self.quality[1] = quality;
    }

    /// As if the sides had got something else: both are worked out.
    #[cfg(test)]
    fn sides_apart(&mut self) {
        if self.twin {
            let [a, b] = &mut self.sides;
            b.take(a);
        }
        (self.twin, self.alike) = (false, 0);
    }

    pub fn refresh(&mut self, params: &[f32], sample_rate: f32) {
        (self.params, self.sample_rate) = (taken(params), sample_rate);
    }

    pub fn reset(&mut self) {
        for side in &mut self.sides {
            side.clear();
            side.outer.clear();
            side.inner.clear();
        }
        self.now = self.params;
        self.quality[0] = self.quality[1];
        self.setups = sides(&self.now, 0.0, self.sample_rate, self.quality[0]);
        self.goals = self.setups;
        (self.tick, self.up, self.octaves) = (0, 1.0, 0.0);
        self.wet = self.mix.0;
        (self.env, self.attacking, self.gate, self.hit) = (0.0, false, false, false);
        (self.released_from, self.seen_hits) = (0.0, None);
        (self.held, self.growl, self.by) = (0.0, 0.0, 1.0);
        (self.twin, self.alike) = (true, 0);
    }

    /// The WET and the gain every module has. The filter mixes itself: its way through the higher rate turns the phase a
    /// little, and the signal beside it has to go the same way.
    pub(crate) fn mixed(&mut self, wet: f32, gain: f32) {
        self.mix = (wet, gain);
    }

    /// The host's report of the keys at its channel, as the Dual Filter's
    /// ([`crate::dual_filter::DualFilterState::set_notes`]).
    pub fn set_notes(&mut self, sounding: u128, hits: u32) {
        let hit = self.seen_hits.is_some_and(|seen| seen != hits);
        self.seen_hits = Some(hits);
        if self.gate && sounding == 0 {
            self.released_from = self.env;
        }
        self.gate = sounding != 0;
        self.hit |= hit && self.gate;
        if sounding != 0 {
            self.key = sounding.trailing_zeros() as f32;
        }
    }

    /// How many octaves envelope and key move the cut-off now.
    pub fn octaves(&self) -> f32 {
        self.octaves
    }

    fn work_out(&mut self) {
        let same = |a: usize, b: f32, c: f32| step(b, a) == step(c, a);
        let turns = !(kind_of(&self.now) == kind_of(&self.params)
            && same(
                CHARACTERS.len(),
                self.now[CHARACTER],
                self.params[CHARACTER],
            )
            && same(3, self.now[OPTION], self.params[OPTION])
            && self.quality[0] == self.quality[1]);
        if turns && self.up <= 0.0 {
            self.now = self.params;
            self.quality[0] = self.quality[1];
            for side in &mut self.sides {
                side.clear();
            }
        }
        let share = 1.0 - (-(TICK as f32) / (FOLLOW * self.sample_rate)).exp();
        for i in (0..PARAMS).filter(|i| ![TYPE, MORE, CHARACTER, OPTION].contains(i)) {
            let left = self.params[i] - self.now[i];
            self.now[i] = if left.abs() < 1e-5 {
                self.params[i]
            } else {
                self.now[i] + left * share
            };
        }
        let way = if turns && self.up > 0.0 { -1.0 } else { 1.0 };
        self.up = (self.up + way * TICK as f32 / TURN).clamp(0.0, 1.0);
        let p = self.params;
        let own = BENDS.map(|k| p[k] - 0.5);
        let bend = [
            (p[CURVE] + own[0]).clamp(0.0, 1.0),
            (1.0 - p[CURVE] + own[1]).clamp(0.0, 1.0),
            (1.0 - p[CURVE] + own[2]).clamp(0.0, 1.0),
        ];
        let env = crate::wavetable_osc::shaped_level(
            self.env,
            self.attacking,
            self.gate,
            self.released_from,
            p[SUSTAIN],
            bend,
        );
        self.octaves = env_octaves(&self.now) * env + (self.key - 60.0) / 12.0 * self.now[KEY];
        let hz = 440.0 * ((self.key - 69.0) / 12.0).exp2() * growl_ratio(p[GROWL_PITCH]);
        self.growl_step = hz / self.sample_rate;
        self.goals = sides(&self.now, self.octaves, self.sample_rate, self.quality[0]);
        if self.goals[0].shape != self.setups[0].shape
            || self.goals[0].character != self.setups[0].character
            || self.goals[0].over != self.setups[0].over
        {
            self.setups = self.goals;
        }
        self.gain = 10.0_f32.powf(level_db(self.now[LEVEL]) / 20.0);
        self.moves =
            (self.setups.iter().zip(&self.goals)).any(|(a, b)| a.cells != b.cells || a.v != b.v);
    }

    pub fn process_frame(&mut self, l: f32, r: f32) -> (f32, f32) {
        if self.tick == 0 {
            self.work_out();
            self.tick = TICK;
        }
        let share = 1.0 / self.tick as f32;
        self.tick -= 1;
        self.step_envelope();
        self.wet += (self.mix.0 - self.wet) * 0.002;
        let wet = self.wet;
        let gain = self.gain * self.up * self.mix.1;
        let by = [self.by, self.growls()];
        self.by = by[1];
        let mut out = [l, r];
        // A mono sound with STEREO off costs one side: the other one would come to the same, bit by bit.
        let same = l == r && self.now[STEREO] == 0.0 && self.setups[0].is(&self.setups[1]);
        if self.twin && !same {
            let [a, b] = &mut self.sides;
            b.take(a);
            (self.twin, self.alike) = (false, 0);
        } else if !self.twin {
            self.alike = if same { self.alike + 1 } else { 0 };
            if self.alike >= ALIKE {
                self.alike = 0;
                self.twin = self.sides[0].like(&self.sides[1]);
            }
        }
        let many = if self.twin { 1 } else { 2 };
        for (k, x) in out[..many].iter_mut().enumerate() {
            if self.moves {
                self.setups[k].glide(&self.goals[k], share);
            }
            *x = self.sides[k].frame(&self.setups[k], *x, wet, gain, by);
        }
        if self.twin {
            if self.moves {
                self.setups[1] = self.setups[0];
            }
            out[1] = out[0];
        }
        out.into()
    }

    /// How many times as high GROWL has the cut-off in this frame.
    fn growls(&mut self) -> f32 {
        self.growl = (self.growl + self.growl_step).fract();
        let much = self.now[GROWL];
        if much <= 0.0 {
            return 1.0;
        }
        (much * GROWL_OCTAVES * (TAU * self.growl).sin()).exp2()
    }

    /// Where its envelope is ([`crate::wavetable_osc::envelope_place`]).
    pub fn place(&self) -> f32 {
        let hold = crate::wavetable_osc::envelope_seconds(self.params[HOLD]) * self.sample_rate;
        let kept = self.held / hold;
        crate::wavetable_osc::envelope_place(
            self.env,
            (self.attacking, self.gate),
            kept,
            self.released_from,
            self.params[SUSTAIN],
        )
    }

    fn step_envelope(&mut self) {
        let frames = |v: f32| crate::wavetable_osc::envelope_seconds(v) * self.sample_rate;
        if std::mem::take(&mut self.hit) {
            self.attacking = true;
            // Every note growls alike.
            self.growl = 0.0;
        }
        self.env = if !self.gate {
            self.attacking = false;
            match self.env > 0.0 {
                true => (self.env - 1.0 / frames(self.params[RELEASE])).max(0.0),
                false => 0.0,
            }
        } else if self.attacking {
            let rising = self.env + 1.0 / frames(self.params[ATTACK]);
            self.attacking = rising < 1.0;
            self.held = match self.params[HOLD] {
                v if v > 0.0 => frames(v),
                _ => 0.0,
            };
            rising.min(1.0)
        } else if self.held >= 1.0 {
            self.held -= 1.0;
            1.0
        } else {
            let rate = (4.6 / frames(self.params[DECAY])).min(1.0);
            self.env + (self.params[SUSTAIN] - self.env) * rate
        };
    }
}

fn taken(params: &[f32]) -> [f32; PARAMS] {
    std::array::from_fn(|i| {
        params
            .get(i)
            .copied()
            .unwrap_or(DEFAULTS[i])
            .clamp(0.0, 1.0)
    })
}

/// Both sides, STEREO apart.
fn sides(params: &[f32; PARAMS], octaves: f32, sample_rate: f32, quality: Quality) -> [Setup; 2] {
    let apart = 0.5 * STEREO_OCTAVES * params[STEREO];
    [-apart, apart].map(|side| Setup::at(params, octaves + side, sample_rate, quality))
}

pub mod view;

#[cfg(test)]
mod tests;
