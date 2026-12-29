//! FILTER (type 1019): one filter with ten types, each played in five characters. It takes the place of the Dual Filter
//! ([`crate::dual_filter`]), which old songs keep.
//!
//! Everything is made of a few cells that solve their feedback within the sample (topology-preserving state variable
//! filters, a four-pole ladder, a comb), and runs at two (CLEAN) or four times the sample rate: DRIVE and the characters
//! bend the signal inside the filter, and what they add above the range is gone before it can fold back.
//!
//! [`Setup`] is what the knobs come to: the audio runs on it, and the card's window reads [`Setup::response`] off the same
//! numbers. A test holds the two together for every type, character and key.
//!
//! Nothing here allocates while it runs.

use std::f32::consts::{PI, TAU};

use crate::biquad::flush;

pub const FILTER: u16 = 1019;

pub const PARAMS: usize = 17;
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

pub const CHARACTERS: [&str; 5] = ["Clean", "Warm", "Ladder", "Acid", "Scream"];
pub const CLEAN: usize = 0;
pub const WARM: usize = 1;
pub const LADDER: usize = 2;
pub const ACID: usize = 3;
pub const SCREAM: usize = 4;

pub const DEFAULTS: [f32; PARAMS] = [
    1.0, 0.0, 0.0, 0.566, 0.2, 0.0, 0.0, 0.0, 0.666_667, 0.5, 0.5, 0.2, 0.55, 0.3, 0.5, 0.0, 0.5,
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
        _ => "STRETCH",
    }
}

/// Where a type's own knob stands at first: the middle where it goes both ways.
pub fn shape_rest(kind: usize) -> f32 {
    match kind {
        BELL | TILT => 0.75,
        BAND_PASS | NOTCH | COMB => 0.25,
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

/// How many octaves the envelope at full depth moves the cut-off, and STEREO the two sides against each other.
pub const ENV_OCTAVES: f32 = 5.0;
const STEREO_OCTAVES: f32 = 1.2;

const CELLS: usize = 8;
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
    Comb,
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
    /// The gain in front, the feedback, the ladder's 2-pole share, the comb's delay in samples and its damping's
    /// coefficient, the gain behind, DRIVE's gain, its level match and its share.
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

/// The first four formants of a sung a, e, i, o and u in Hz, and how loud each is in dB.
const FORMANTS: [[(f32, f32); 4]; 5] = [
    [
        (650.0, 0.0),
        (1080.0, -5.0),
        (2650.0, -8.0),
        (3300.0, -14.0),
    ],
    [
        (400.0, 0.0),
        (1700.0, -9.0),
        (2600.0, -10.0),
        (3400.0, -15.0),
    ],
    [
        (290.0, 0.0),
        (1950.0, -11.0),
        (2800.0, -13.0),
        (3500.0, -18.0),
    ],
    [
        (430.0, 0.0),
        (800.0, -7.0),
        (2600.0, -15.0),
        (3100.0, -18.0),
    ],
    [
        (330.0, 0.0),
        (600.0, -13.0),
        (2700.0, -18.0),
        (3100.0, -20.0),
    ],
];

const BAR: [f32; CELLS] = [1.0, 2.756, 5.404, 8.933, 13.34, 18.64, 24.81, 31.87];
const DRUM: [f32; CELLS] = [1.0, 1.594, 2.136, 2.296, 2.653, 2.918, 3.156, 3.501];

/// The most the resonance rings, by character.
const RINGS: [f32; 5] = [30.0, 12.0, 22.0, 45.0, 200.0];

impl Setup {
    /// What `params` come to with the cut-off moved by `octaves`.
    pub fn new(params: &[f32; PARAMS], octaves: f32, sample_rate: f32) -> Self {
        let p = params;
        let (kind, character) = (type_of(p[TYPE]), character_of(p[CHARACTER]));
        let option = option_of(p[OPTION]);
        let over = if character == CLEAN { 2 } else { 4 };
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
                for (i, cell_) in cells.iter_mut().take(4).enumerate() {
                    let ((a, la), (b, lb)) = (FORMANTS[from][i], FORMANTS[from + 1][i]);
                    let f = a * (b / a).powf(t) * size;
                    let gain = 10.0_f32.powf((la + (lb - la) * t) / 20.0)
                        * if i % 2 == 0 { 1.0 } else { -1.0 };
                    let q = (3.0 + i as f32) * (rings / 5.0).max(3.0).powf(res);
                    *cell_ = cell(rate, near(f), q, |d| [0.0, d * gain, 0.0]);
                }
                v[POST] = 1.5 * 2.2_f32.powf(res);
                Shape::Bank(4)
            }
            _ => {
                let q = 6.0 * (rings.max(60.0) * 1.5 / 6.0).powf(res);
                for (i, cell_) in cells.iter_mut().enumerate() {
                    let of = match option {
                        0 => (i + 1) as f32,
                        1 => BAR[i],
                        _ => DRUM[i],
                    };
                    let f = hz * of.powf(1.0 + 0.7 * shape);
                    // What does not fit stays away instead of piling up at the end.
                    let fits = ((0.45 * sample_rate - f) / (0.05 * sample_rate)).clamp(0.0, 1.0);
                    let gain = fits / ((i + 1) as f32).powf(0.4);
                    *cell_ = cell(rate, near(f), q * of.powf(0.35), |d| [0.0, d * gain, 0.0]);
                }
                v[POST] = 1.0 + 2.5 * res;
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
                .fold((0.0, 0.0), |all, c| add(all, of(c))),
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
                let ring = scale(mul(line, damp), -v[FEEDBACK]);
                div((1.0, 0.0), add((1.0, 0.0), ring))
            }
        };
        v[POST] * (h.0 * h.0 + h.1 * h.1).sqrt()
    }

    pub fn db(&self, hz: f32) -> f32 {
        20.0 * self.response(hz).max(1e-6).log10()
    }

    /// A step of `share` of the way to `to`.
    fn glide(&mut self, to: &Self, share: f32) {
        let pairs = self
            .cells
            .as_flattened_mut()
            .iter_mut()
            .zip(to.cells.as_flattened());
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
    /// The ladder's first four poles are the cells' first numbers. The ring's last output, the comb's damping, DRIVE's
    /// rest.
    ring: f32,
    damp: f32,
    lean: f32,
    line: Vec<f32>,
    at: usize,
    /// To twice the rate, and from there to four times: there is nothing near the edge any more.
    outer: Half<8>,
    inner: Half<4>,
}

impl Side {
    fn clear(&mut self) {
        self.cells = [[0.0; 2]; CELLS];
        (self.ring, self.damp, self.lean) = (0.0, 0.0, 0.0);
        self.line.fill(0.0);
    }

    #[inline]
    fn cell(&mut self, i: usize, c: &Cell, holds: (f32, f32, f32), x: f32) -> f32 {
        let [g, d, low, band, high] = *c;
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

    /// One sample at the filter's own rate.
    #[inline]
    fn run(&mut self, s: &Setup, x: f32) -> f32 {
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
                    y = self.cell(i, &s.cells[i], holds, y);
                }
                y
            }
            Shape::Bank(n) => (0..n).map(|i| self.cell(i, &s.cells[i], holds, x)).sum(),
            Shape::Ladder(n) => {
                let k = v[FEEDBACK];
                let g: [f32; 4] = std::array::from_fn(|i| s.cells[i][0] / (1.0 + s.cells[i][0]));
                // What the poles hold, seen at the last one: the ring is solved within the sample.
                let held = (0..4).fold(0.0, |h, i| h * g[i] + (1.0 - g[i]) * self.cells[i][0]);
                let u = (x * v[PRE] - k * held) / (1.0 + k * g[0] * g[1] * g[2] * g[3]);
                let u = match s.character {
                    ACID if u < 0.0 => 1.1 * soft(u / 1.1),
                    ACID => 1.9 * soft(u / 1.9),
                    _ => 1.6 * soft(u / 1.6),
                };
                let mut y = u;
                let mut two = 0.0;
                for (i, g) in g.into_iter().enumerate() {
                    let z = self.cells[i][0];
                    let t = (y - z) * g;
                    y = t + z;
                    self.cells[i][0] = flush(y + t);
                    if i == 1 {
                        two = y;
                    }
                }
                y += v[TWO] * (two - y);
                for i in 4..n {
                    y = self.cell(i, &s.cells[i], holds, y);
                }
                y
            }
            Shape::Phaser(n) => {
                let mut y = x + v[FEEDBACK] * hold(s.character, self.ring);
                for i in 0..n {
                    y = self.cell(i, &s.cells[i], (0.0, 1.0, 1.0), y);
                }
                self.ring = flush(y);
                0.5 * (x + y)
            }
            Shape::Comb => {
                let n = self.line.len();
                let delay = v[DELAY].clamp(1.0, (n - 2) as f32);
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
                let y = x + v[FEEDBACK] * hold(s.character, self.damp);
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
    fn frame(&mut self, s: &Setup, x: f32, wet: f32, gain: f32) -> f32 {
        let go = |side: &mut Self, x: f32| x + wet * (gain * side.run(s, x) - x);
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

/// How a character bends what a ring brings back.
#[inline]
fn hold(character: usize, x: f32) -> f32 {
    match character {
        CLEAN => x.clamp(-16.0, 16.0),
        WARM => 1.5 * soft(x / 1.5),
        LADDER => soft(x),
        ACID if x < 0.0 => 0.5 * soft(x / 0.5),
        ACID => soft(x),
        _ => 0.8 * hard(1.25 * x),
    }
}

/// Twice the rate and back: two rows of all-passes in turn.
#[derive(Clone)]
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
    gate: bool,
    released_from: f32,
    hit: bool,
    seen_hits: Option<u32>,
    key: f32,
    octaves: f32,
    /// The numbers glide in this tick, and LEVEL's gain.
    moves: bool,
    gain: f32,
    /// The module's WET and Post Gain ([`Self::mixed`]), and WET as it is followed.
    mix: (f32, f32),
    wet: f32,
}

impl FilterState {
    pub fn new(params: &[f32], sample_rate: f32) -> Self {
        let params = taken(params);
        let side = Side {
            cells: [[0.0; 2]; CELLS],
            ring: 0.0,
            damp: 0.0,
            lean: 0.0,
            line: vec![0.0; (4.0 * sample_rate / MIN) as usize + 8],
            at: 0,
            outer: Half::new(0.02),
            inner: Half::new(0.13),
        };
        let setups = sides(&params, 0.0, sample_rate);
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
            gate: false,
            released_from: 0.0,
            hit: false,
            seen_hits: None,
            key: 60.0,
            octaves: 0.0,
            moves: false,
            gain: 10.0_f32.powf(level_db(params[LEVEL]) / 20.0),
            mix: (1.0, 1.0),
            wet: 1.0,
        }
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
        self.setups = sides(&self.now, 0.0, self.sample_rate);
        self.goals = self.setups;
        (self.tick, self.up, self.octaves) = (0, 1.0, 0.0);
        self.wet = self.mix.0;
        (self.env, self.attacking, self.gate, self.hit) = (0.0, false, false, false);
        (self.released_from, self.seen_hits) = (0.0, None);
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
        let turns = !(same(TYPES.len(), self.now[TYPE], self.params[TYPE])
            && same(
                CHARACTERS.len(),
                self.now[CHARACTER],
                self.params[CHARACTER],
            )
            && same(3, self.now[OPTION], self.params[OPTION]));
        if turns && self.up <= 0.0 {
            self.now = self.params;
            for side in &mut self.sides {
                side.clear();
            }
        }
        let share = 1.0 - (-(TICK as f32) / (FOLLOW * self.sample_rate)).exp();
        for i in (0..PARAMS).filter(|i| ![TYPE, CHARACTER, OPTION].contains(i)) {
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
        let bend = [p[CURVE], 1.0 - p[CURVE], 1.0 - p[CURVE]];
        let env = crate::wavetable_osc::shaped_level(
            self.env,
            self.attacking,
            self.gate,
            self.released_from,
            p[SUSTAIN],
            bend,
        );
        self.octaves = (self.now[ENV_AMOUNT] * 2.0 - 1.0) * ENV_OCTAVES * env
            + (self.key - 60.0) / 12.0 * self.now[KEY];
        self.goals = sides(&self.now, self.octaves, self.sample_rate);
        if self.goals[0].shape != self.setups[0].shape
            || self.goals[0].character != self.setups[0].character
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
        let mut out = [l, r];
        for (((side, setup), goal), x) in self
            .sides
            .iter_mut()
            .zip(&mut self.setups)
            .zip(&self.goals)
            .zip(&mut out)
        {
            if self.moves {
                setup.glide(goal, share);
            }
            *x = side.frame(setup, *x, wet, gain);
        }
        out.into()
    }

    fn step_envelope(&mut self) {
        let frames = |v: f32| crate::wavetable_osc::envelope_seconds(v) * self.sample_rate;
        if std::mem::take(&mut self.hit) {
            self.attacking = true;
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
            rising.min(1.0)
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
fn sides(params: &[f32; PARAMS], octaves: f32, sample_rate: f32) -> [Setup; 2] {
    let apart = 0.5 * STEREO_OCTAVES * params[STEREO];
    [-apart, apart].map(|side| Setup::new(params, octaves + side, sample_rate))
}

pub mod view;

#[cfg(test)]
mod tests;
