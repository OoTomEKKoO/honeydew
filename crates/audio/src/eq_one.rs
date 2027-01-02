//! EQ One (module type [`EQ_ONE`]), Honeydew's own equalizer for clean mixing, and the same one in the fixed place at the
//! end of every track.
//!
//! Six bands: LOW CUT, LOW, MID 1, MID 2, HIGH, HIGH CUT. Each has a frequency, a gain, a width, DYNAMIC (it works only as
//! far as it gets too loud there), MID - SIDE, and may listen to another track ([`KEYED`]) so as to make room for it.
//!
//! **Exact.** A band is one digital filter of second order (a cut up to four) whose poles are those of the analog one and
//! whose zeros are set so that its response is the analog one's at 0 Hz, at its own frequency and at the top of the range
//! (after M. Vicanek, "Matched Second Order Digital Filters"). A bell of +6 dB at 12 kHz is +6 dB at 12 kHz and as wide as
//! one at 1 kHz; the usual bilinear filters get narrow up there. [`Curve`] gives the response of the very same numbers,
//! which is what the window draws.
//!
//! **Nothing where nothing is set.** A band that is off or at 0 dB is not worked out at all; with none at work what comes in
//! goes out bit by bit, without delay or turned phases.

use crate::biquad::flush;
use std::f64::consts::{LN_2, PI};

pub mod find;
pub mod view;

pub const EQ_ONE: u16 = 1022;

pub const BANDS: usize = 6;
pub const LOW_CUT: usize = 0;
pub const HIGH_CUT: usize = 5;
/// A band's params from its first ([`band`]).
pub const ON: usize = 0;
pub const SHAPE: usize = 1;
pub const FREQ: usize = 2;
pub const GAIN: usize = 3;
pub const WIDTH: usize = 4;
pub const DYNAMIC: usize = 5;
pub const SIDE: usize = 6;
pub const KEYED: usize = 7;
pub const PER_BAND: usize = 8;
/// What goes out, and whether it is held as loud as what comes in.
pub const OUT: usize = 1 + BANDS * PER_BAND;
pub const SAME_LEVEL: usize = OUT + 1;
pub const PARAMS: usize = SAME_LEVEL + 1;

/// The setting that lets only one band be heard, 1 … 6 (0 none): on the screen and in the engine, not in the song.
pub const LISTEN: u32 = 9001;

/// Band `b`'s param `p`.
pub const fn band(b: usize, p: usize) -> usize {
    1 + PER_BAND * b + p
}

/// The shapes of the four bands between the cuts, and the slopes of a cut.
pub const SHAPES: [&str; 4] = ["Bell", "Low Shelf", "High Shelf", "Notch"];
pub const BELL: usize = 0;
pub const LOW_SHELF: usize = 1;
pub const HIGH_SHELF: usize = 2;
pub const NOTCH: usize = 3;
pub const SLOPES: [&str; 3] = ["12 dB", "24 dB", "48 dB"];

pub const fn is_cut(b: usize) -> bool {
    b == LOW_CUT || b == HIGH_CUT
}

/// The names band `b` has for its [`SHAPE`].
pub const fn shapes(b: usize) -> &'static [&'static str] {
    if is_cut(b) { &SLOPES } else { &SHAPES }
}

/// Which of [`shapes`] the value is.
pub fn shape_of(b: usize, v: f32) -> usize {
    let last = shapes(b).len() - 1;
    (v.clamp(0.0, 1.0) * last as f32).round() as usize
}

pub fn hz(v: f32) -> f32 {
    20.0 * 1000f32.powf(v)
}

pub fn freq_value(hz: f32) -> f32 {
    ((hz / 20.0).ln() / 1000f32.ln()).clamp(0.0, 1.0)
}

/// How far a band lifts or lowers, dB.
pub fn gain_db(v: f32) -> f32 {
    36.0f32.mul_add(v, -18.0)
}

pub fn gain_value(db: f32) -> f32 {
    ((db + 18.0) / 36.0).clamp(0.0, 1.0)
}

/// A bell's (and a notch's) width in octaves, between the two places where it has half its gain.
pub fn octaves(v: f32) -> f32 {
    0.1 * 40f32.powf(v)
}

pub fn width_value(octaves: f32) -> f32 {
    ((octaves / 0.1).ln() / 40f32.ln()).clamp(0.0, 1.0)
}

/// A cut's and a shelf's Q: without a hump at the middle of the knob.
pub fn q(v: f32) -> f32 {
    0.25 * 8f32.powf(v)
}

pub fn out_db(v: f32) -> f32 {
    24.0f32.mul_add(v, -12.0)
}

/// Whether the [`WIDTH`] of band `b` is a width in octaves, not a Q.
pub fn has_width(b: usize, shape: usize) -> bool {
    !is_cut(b) && (shape == BELL || shape == NOTCH)
}

/// A new module's params: the cuts off, the others flat.
pub const DEFAULTS: [f32; PARAMS] = {
    // 30 Hz, 100 Hz, 400 Hz, 2 kHz, 8 kHz and 16 kHz.
    const AT: [f32; BANDS] = [
        0.058_697, 0.232_99, 0.433_677, 0.666_667, 0.867_353, 0.967_697,
    ];
    const FORM: [f32; BANDS] = [0.5, 1.0 / 3.0, 0.0, 0.0, 2.0 / 3.0, 0.5];
    // One octave; the cuts' and the shelves' middle.
    const WIDE: [f32; BANDS] = [0.5, 0.5, 0.624_197, 0.624_197, 0.5, 0.5];
    let mut p = [0.0; PARAMS];
    p[0] = 1.0;
    let mut b = 0;
    while b < BANDS {
        p[band(b, ON)] = if is_cut(b) { 0.0 } else { 1.0 };
        p[band(b, SHAPE)] = FORM[b];
        p[band(b, FREQ)] = AT[b];
        p[band(b, GAIN)] = 0.5;
        p[band(b, WIDTH)] = WIDE[b];
        p[band(b, SIDE)] = 0.5;
        b += 1;
    }
    p[OUT] = 0.5;
    p
};

/// One filter of second order: what goes in now and before, and what came out before.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Numbers {
    b: [f64; 3],
    a: [f64; 2],
}

impl Numbers {
    const THROUGH: Self = Self {
        b: [1.0, 0.0, 0.0],
        a: [0.0; 2],
    };

    /// The poles of `1 / (s² + 2·damp·s + 1)` at `w` (radians a sample), where the analog ones ring as they do.
    fn poles(w: f64, damp: f64) -> [f64; 2] {
        let fall = (-damp * w).exp();
        let turn = match damp <= 1.0 {
            true => ((1.0 - damp * damp).sqrt() * w).cos(),
            false => ((damp * damp - 1.0).sqrt() * w).cosh(),
        };
        [-2.0 * fall * turn, fall * fall]
    }

    /// The square of `1 + a₁z⁻¹ + a₂z⁻²` at 0 Hz and at the top, and what comes between ([`basis`]).
    fn squares(a: [f64; 2]) -> [f64; 3] {
        [
            (1.0 + a[0] + a[1]).powi(2),
            (1.0 - a[0] + a[1]).powi(2),
            -4.0 * a[1],
        ]
    }

    /// The filter with the poles `a` whose response squared is `want` at 0 Hz, at `w` and at the top of the range.
    fn matched(a: [f64; 2], w: f64, want: [f64; 3]) -> Self {
        let all = Self::squares(a);
        let at = basis(w);
        let here = dot(all, at);
        let (low, top) = (want[0] * all[0], want[2] * all[1]);
        let rest = (want[1] * here - low * at[0] - top * at[1]) / at[2];
        let sum = 0.5 * (low.max(0.0).sqrt() + top.max(0.0).sqrt());
        // Where no real filter does all three, the one nearest to it.
        let b0 = 0.5 * (sum + (sum * sum + rest).max(0.0).sqrt());
        let b1 = 0.5 * (low.max(0.0).sqrt() - top.max(0.0).sqrt());
        let b2 = if b0 > 1e-30 { -rest / (4.0 * b0) } else { 0.0 };
        Self { b: [b0, b1, b2], a }
    }

    /// The bell of `gain` (amplitude) at `w`, `q` as wide.
    fn bell(w: f64, q: f64, gain: f64) -> Self {
        if gain < 1.0 {
            // What takes away is what adds, turned round: it is the one whose poles are narrow, and exact.
            return Self::bell(w, q, 1.0 / gain).turned();
        }
        let root = gain.sqrt();
        let top = (PI / w).min(1e6);
        // The analog one at the top: (s² + s·√g/q + 1) / (s² + s/(√g·q) + 1).
        let side = (1.0 - top * top).powi(2);
        let (up, down) = ((top * root / q).powi(2), (top / (root * q)).powi(2));
        let a = Self::poles(w, 0.5 / (root * q));
        Self::matched(a, w, [1.0, gain * gain, (side + up) / (side + down)])
    }

    /// What undoes it.
    fn turned(&self) -> Self {
        let [b0, b1, b2] = self.b;
        Self {
            b: [1.0 / b0, self.a[0] / b0, self.a[1] / b0],
            a: [b1 / b0, b2 / b0],
        }
    }

    /// A shelf of `gain` under `w` (`high`: over it), which has half of it at `w`.
    fn shelf(w: f64, q: f64, gain: f64, high: bool) -> Self {
        // A·(s² + √A/q·s + A) / (A·s² + √A/q·s + 1) for a high one turned round, with A² the gain.
        let a = gain.sqrt();
        let squared = |x: f64| {
            let x2 = x * x;
            let mid = a * x2 / (q * q);
            let (up, down) = match high {
                true => ((1.0 - a * x2).powi(2) + mid, (a - x2).powi(2) + mid),
                false => ((a - x2).powi(2) + mid, (1.0 - a * x2).powi(2) + mid),
            };
            a * a * up / down
        };
        // Its poles lie beside `w`, for a high shelf a little over it and for a low one under.
        let at = if high { a.sqrt() } else { 1.0 / a.sqrt() };
        let poles = Self::poles((w * at).min(3.0), 0.5 / q);
        Self::matched(poles, w, [squared(0.0), squared(1.0), squared(PI / w)])
    }

    /// One filter of a cut: of what lies under `w` (`high`: over it).
    fn cut(w: f64, q: f64, high: bool) -> Self {
        let a = Self::poles(w, 0.5 / q);
        let all = Self::squares(a);
        let at = basis(w);
        let here = dot(all, at) * q * q;
        if high {
            // Flat at 0 Hz, `q` at its own place.
            let (low, top) = (all[0].sqrt(), (here - all[0] * at[0]) / at[1]);
            let b0 = 0.5 * (low + top.max(0.0).sqrt());
            return Self {
                b: [b0, low - b0, 0.0],
                a,
            };
        }
        let b0 = here.sqrt() / (4.0 * at[1]);
        Self {
            b: [b0, -2.0 * b0, b0],
            a,
        }
    }

    /// Nothing at `w`, all of it elsewhere; `much` of it (0 … 1).
    fn notch(w: f64, q: f64, much: f64) -> Self {
        let (sin, cos) = w.sin_cos();
        let side = 0.5 * sin / q;
        let over = 1.0 / (1.0 + side);
        let a = [-2.0 * cos * over, (1.0 - side) * over];
        let b = [over, a[0], over];
        let mix = |k: usize| [1.0, a[0], a[1]][k] * (1.0 - much) + b[k] * much;
        Self {
            b: [mix(0), mix(1), mix(2)],
            a,
        }
    }

    /// What it takes with every sample of a control step to become `to`.
    fn way_to(&self, to: &Self) -> Self {
        let part = 1.0 / STEP as f64;
        Self {
            b: std::array::from_fn(|i| (to.b[i] - self.b[i]) * part),
            a: std::array::from_fn(|i| (to.a[i] - self.a[i]) * part),
        }
    }

    #[inline]
    fn walk(&mut self, way: &Self) {
        for (x, w) in self.b.iter_mut().zip(way.b) {
            *x += w;
        }
        for (x, w) in self.a.iter_mut().zip(way.a) {
            *x += w;
        }
    }

    /// The response squared at `w`.
    fn power(&self, w: f64) -> f64 {
        let at = |c0: f64, c1: f64, c2: f64| {
            let re = c0 + c1 * w.cos() + c2 * (2.0 * w).cos();
            let im = c1 * w.sin() + c2 * (2.0 * w).sin();
            re * re + im * im
        };
        at(self.b[0], self.b[1], self.b[2]) / at(1.0, self.a[0], self.a[1]).max(1e-300)
    }
}

/// What the squared response of a filter of second order is made of at `w`.
fn basis(w: f64) -> [f64; 3] {
    let top = (0.5 * w).sin().powi(2);
    [1.0 - top, top, 4.0 * top * (1.0 - top)]
}

fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

/// The Q of a bell `octaves` wide.
fn q_of(octaves: f64) -> f64 {
    0.5 / (0.5 * LN_2 * octaves).sinh()
}

/// What a band is set to.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Setting {
    /// How far it is in, 0 … 1.
    on: f64,
    shape: usize,
    /// ln Hz.
    pitch: f64,
    db: f64,
    /// Octaves or Q ([`has_width`]), as ln.
    wide: f64,
    dynamic: f64,
    side: f64,
    keyed: bool,
}

impl Setting {
    fn read(params: &[f32], b: usize) -> Self {
        let at = |p: usize| {
            let i = band(b, p);
            params.get(i).copied().unwrap_or(DEFAULTS[i])
        };
        let shape = shape_of(b, at(SHAPE));
        let wide = match has_width(b, shape) {
            true => octaves(at(WIDTH)),
            false => q(at(WIDTH)),
        };
        Self {
            on: f64::from(u8::from(at(ON) >= 0.5)),
            shape,
            pitch: f64::from(hz(at(FREQ))).ln(),
            db: f64::from(gain_db(at(GAIN))),
            wide: f64::from(wide).ln(),
            dynamic: f64::from(at(DYNAMIC)),
            side: f64::from(at(SIDE)),
            keyed: at(KEYED) >= 0.5,
        }
    }

    /// How much of it the middle (0) and the sides (1) get.
    fn share(&self, channel: usize) -> f64 {
        match channel {
            0 => (2.0 - 2.0 * self.side).min(1.0),
            _ => (2.0 * self.side).min(1.0),
        }
    }

    /// Its filters for a channel that gets `share` of it: how many of `out` it takes.
    fn numbers(&self, b: usize, share: f64, rate: f64, out: &mut [Numbers; STAGES]) -> usize {
        let much = self.on * share;
        let place = |pitch: f64| (2.0 * PI * pitch.exp() / rate).clamp(1e-5, 0.98 * PI);
        let wide = self.wide.exp();
        if is_cut(b) {
            if much < 1e-3 {
                return 0;
            }
            // It comes in from where nobody hears.
            let gone = if b == LOW_CUT { 2.0 } else { 40_000.0_f64 }.ln();
            let w = place(gone + (self.pitch - gone) * much);
            let stages = [1, 2, 4][self.shape];
            for (k, out) in out.iter_mut().take(stages).enumerate() {
                // A Butterworth's; the sharpest of them takes the hump.
                let turn = PI * (2 * k + 1) as f64 / (4 * stages) as f64;
                let flat = 0.5 / turn.cos();
                let q = match k + 1 == stages {
                    true => flat * wide * std::f64::consts::SQRT_2,
                    false => flat,
                };
                *out = Numbers::cut(w, q, b == HIGH_CUT);
            }
            return stages;
        }
        let w = place(self.pitch);
        if self.shape == NOTCH {
            if much < 1e-3 {
                return 0;
            }
            out[0] = Numbers::notch(w, q_of(wide), much);
            return 1;
        }
        let db = self.db * much;
        if db.abs() < 1e-3 {
            return 0;
        }
        let gain = 10f64.powf(db / 20.0);
        out[0] = match self.shape {
            BELL => Numbers::bell(w, q_of(wide), gain),
            shape => Numbers::shelf(w, wide, gain, shape == HIGH_SHELF),
        };
        1
    }
}

/// The most filters in a row a band has.
const STAGES: usize = 4;

/// The response of all bands, as the sound has it.
pub struct Curve {
    filters: Vec<Numbers>,
    rate: f64,
    out: f64,
}

impl Curve {
    /// Of `params`; `only` one band, or all of them with OUT; for what the middle (0) or the sides (1) get. `moved` is how
    /// much of each band is at work ([`view`]), 1 where it is not known.
    pub fn new(
        params: &[f32],
        rate: f32,
        only: Option<usize>,
        channel: usize,
        moved: &[f32; BANDS],
    ) -> Self {
        let mut filters = Vec::with_capacity(BANDS * STAGES);
        for b in (0..BANDS).filter(|b| only.is_none_or(|o| o == *b)) {
            let set = Setting::read(params, b);
            let mut room = [Numbers::THROUGH; STAGES];
            let share = set.share(channel) * f64::from(moved[b]);
            let n = set.numbers(b, share, f64::from(rate), &mut room);
            filters.extend_from_slice(&room[..n]);
        }
        let out = params.get(OUT).copied().unwrap_or(0.5);
        Self {
            filters,
            rate: f64::from(rate),
            out: if only.is_none() {
                f64::from(out_db(out))
            } else {
                0.0
            },
        }
    }

    /// dB at `hz`.
    pub fn db(&self, hz: f32) -> f32 {
        let w = (2.0 * PI * f64::from(hz) / self.rate).min(PI);
        let all = (self.filters.iter()).fold(1.0, |p, n| p * n.power(w));
        (10.0 * all.max(1e-20).log10() + self.out) as f32
    }
}

/// A filter's memory for two channels.
#[derive(Clone, Copy, Default)]
struct Memory {
    x: [[f64; 2]; 2],
    y: [[f64; 2]; 2],
}

impl Memory {
    #[inline]
    fn run(&mut self, n: &Numbers, c: usize, x: f64) -> f64 {
        let ([x1, x2], [y1, y2]) = (self.x[c], self.y[c]);
        let y = n.b[0] * x + n.b[1] * x1 + n.b[2] * x2 - n.a[0] * y1 - n.a[1] * y2;
        self.x[c] = [x, x1];
        self.y[c] = [y, y1];
        y
    }

    /// Left and right to middle and sides, or back: the filters are linear, so what they remember turns with the sound.
    fn turn(&mut self, to_middle: bool) {
        for of in [&mut self.x, &mut self.y] {
            let (a, b) = (of[0], of[1]);
            let half = if to_middle { 0.5 } else { 1.0 };
            of[0] = [0, 1].map(|k| half * (a[k] + b[k]));
            of[1] = [0, 1].map(|k| half * (a[k] - b[k]));
        }
    }
}

/// The part of the sound a band works on: for [`LISTEN`] and for how loud it is there.
#[derive(Clone, Copy, Default)]
struct Part {
    /// 0 the band itself, 1 what lies under it, 2 over it.
    kind: u8,
    g: f64,
    k: f64,
    state: [[f64; 2]; 2],
}

impl Part {
    fn set(&mut self, b: usize, set: &Setting, rate: f64) {
        let hz = set.pitch.exp().min(0.45 * rate);
        self.g = (PI * hz / rate).tan();
        let shape = set.shape;
        self.kind = match b {
            LOW_CUT => 1,
            HIGH_CUT => 2,
            _ if shape == LOW_SHELF => 1,
            _ if shape == HIGH_SHELF => 2,
            _ => 0,
        };
        self.k = match self.kind {
            0 => 1.0 / q_of(set.wide.exp()).max(0.3),
            _ => std::f64::consts::SQRT_2,
        };
    }

    #[inline]
    fn run(&mut self, c: usize, x: f64) -> f64 {
        let [s1, s2] = self.state[c];
        let (g, k) = (self.g, self.k);
        let v3 = x - s2;
        let band = (s1 + g * v3) / (1.0 + g * (g + k));
        let low = s2 + g * band;
        self.state[c] = [2.0 * band - s1, 2.0 * low - s2];
        match self.kind {
            0 => k * band,
            1 => low,
            _ => x - k * band - low,
        }
    }
}

/// A band at work.
struct Band {
    now: Setting,
    to: Setting,
    filters: [[Numbers; STAGES]; 2],
    /// While they change: where they are going until the next control step, and how far with every sample.
    aim: [[Numbers; STAGES]; 2],
    step: [[Numbers; STAGES]; 2],
    glides: bool,
    stages: [usize; 2],
    memory: [Memory; STAGES],
    /// Its numbers are those of `now`.
    fresh: bool,
    /// How loud it is in its part now (a power), of its own sound and of the other track's.
    part: Part,
    loud: f64,
    /// The loudest the other track was there, dB, slowly forgotten.
    peak: f64,
    /// How much of it is at work, 0 … 1.
    moved: f64,
}

/// A control step: the bands' numbers are worked out anew this often while something moves.
const STEP: usize = 16;

pub struct EqOneState {
    rate: f64,
    bands: [Band; BANDS],
    /// Which bands have anything to do.
    works: [bool; BANDS],
    /// The sound is taken as middle and sides.
    middle: bool,
    since: usize,
    /// The whole sound's power, for what is too loud in it.
    all: f64,
    /// LISTEN, which lasts only as long as the window is looked at.
    listen: Option<usize>,
    watched: bool,
    heard: Part,
    /// How far LISTEN is in.
    solo: f64,
    out: [f64; 2],
    same: bool,
    /// SAME LEVEL: what comes in and goes out, its lows taken less seriously, and the gain it gives.
    weigh: [[f64; 2]; 2],
    levels: [f64; 2],
    gain: f64,
    fresh: bool,
}

/// What lies in one of a band's two sides as the ear takes it: a fall for a time `ms`, a control step at a time.
fn glide(ms: f64, rate: f64) -> f64 {
    1.0 - (-(STEP as f64) / (0.001 * ms * rate)).exp()
}

impl EqOneState {
    pub fn new(params: &[f32], rate: f32) -> Self {
        let rate = f64::from(rate);
        let mut state = Self {
            rate,
            bands: std::array::from_fn(|b| {
                let set = Setting::read(&DEFAULTS, b);
                Band {
                    now: set,
                    to: set,
                    filters: [[Numbers::THROUGH; STAGES]; 2],
                    aim: [[Numbers::THROUGH; STAGES]; 2],
                    step: [[Numbers::THROUGH; STAGES]; 2],
                    glides: false,
                    stages: [0; 2],
                    memory: Default::default(),
                    fresh: false,
                    part: Part::default(),
                    loud: 0.0,
                    peak: -120.0,
                    moved: 0.0,
                }
            }),
            works: [false; BANDS],
            middle: false,
            since: STEP,
            all: 0.0,
            listen: None,
            watched: true,
            heard: Part::default(),
            solo: 0.0,
            out: [1.0; 2],
            same: false,
            weigh: [[0.0; 2]; 2],
            levels: [0.0; 2],
            gain: 1.0,
            fresh: true,
        };
        state.refresh(params, rate as f32);
        state
    }

    pub fn refresh(&mut self, params: &[f32], rate: f32) {
        self.rate = f64::from(rate);
        for (b, band) in self.bands.iter_mut().enumerate() {
            band.to = Setting::read(params, b);
            if self.fresh {
                band.now = band.to;
                band.fresh = false;
            }
        }
        let at = |i: usize| params.get(i).copied().unwrap_or(DEFAULTS[i]);
        self.out[1] = 10f64.powf(f64::from(out_db(at(OUT))) / 20.0);
        if at(OUT) == 0.5 {
            self.out[1] = 1.0;
        }
        self.same = at(SAME_LEVEL) >= 0.5;
        if self.fresh {
            self.out[0] = self.out[1];
        }
        self.since = STEP;
    }

    /// Only band `listen` is heard.
    pub fn listen(&mut self, listen: Option<usize>) {
        self.listen = listen.filter(|b| *b < BANDS);
    }

    /// Whether the window is open: nobody is left with a band alone because the card went away.
    pub(crate) fn watched(&mut self, watched: bool) {
        self.watched = watched;
    }

    pub fn reset(&mut self) {
        for band in &mut self.bands {
            band.now = band.to;
            band.fresh = false;
            band.memory = Default::default();
            band.part.state = Default::default();
            (band.loud, band.peak, band.moved) = (0.0, -120.0, 0.0);
        }
        self.out[0] = self.out[1];
        self.heard.state = Default::default();
        self.weigh = Default::default();
        (self.levels, self.gain, self.all) = ([0.0; 2], 1.0, 0.0);
        self.since = STEP;
        self.fresh = true;
    }

    /// How much of each band is at work now, 0 … 1: all of it without DYNAMIC.
    pub fn moved(&self) -> [f32; BANDS] {
        std::array::from_fn(|b| {
            let band = &self.bands[b];
            band_share(band.to.dynamic, band.moved) as f32
        })
    }

    /// The bands on their way, and how loud it is where they stand.
    fn control(&mut self) {
        let way = glide(12.0, self.rate);
        let all = 10.0 * self.all.max(1e-12).log10();
        let silent = self.all < 1e-9;
        let (rise, fall) = (glide(4.0, self.rate), glide(90.0, self.rate));
        let forget = 3.0 * STEP as f64 / self.rate;
        let mut middle = false;
        for (b, band) in self.bands.iter_mut().enumerate() {
            let (now, to) = (&mut band.now, &band.to);
            if *now != *to {
                band.fresh = false;
                // Another shape cannot be moved to; what it does is brought down first, and then up again.
                let same = now.shape == to.shape && now.on.min(to.on) > 0.0;
                let aim = if now.shape == to.shape { to.on } else { 0.0 };
                let near = |now: &mut f64, to: f64, least: f64| {
                    *now += (to - *now) * way;
                    if (*now - to).abs() < least {
                        *now = to;
                    }
                };
                near(&mut now.on, aim, 1e-3);
                if now.shape != to.shape && now.on == 0.0 {
                    *now = Setting { on: 0.0, ..*to };
                    band.memory = Default::default();
                } else if same || now.shape == to.shape {
                    near(&mut now.pitch, to.pitch, 1e-4);
                    near(&mut now.db, to.db, 1e-3);
                    near(&mut now.wide, to.wide, 1e-4);
                    near(&mut now.side, to.side, 1e-3);
                }
                (now.dynamic, now.keyed) = (to.dynamic, to.keyed);
            }
            let mut much = 1.0;
            if now.dynamic > 0.0 {
                if !band.fresh {
                    band.part.set(b, now, self.rate);
                }
                let here = 10.0 * band.loud.max(1e-12).log10();
                let want = if now.keyed {
                    // As far as the other track comes near the loudest it was there.
                    band.peak = (band.peak - forget).max(here).max(-60.0);
                    ((here - band.peak + 15.0) / 11.0).clamp(0.0, 1.0)
                } else if silent {
                    0.0
                } else {
                    // Louder than its share of the whole, as the octaves of music share it.
                    let wide = match band.part.kind {
                        0 => now.wide.exp().max(0.3),
                        1 => (now.pitch.exp() / 20.0).log2().max(0.5),
                        _ => (20_000.0 / now.pitch.exp()).log2().max(0.5),
                    };
                    let over = here - all - 10.0 * (0.1 * wide).log10();
                    ((over - 3.0) / 6.0).clamp(0.0, 1.0)
                };
                let way = if want > band.moved { rise } else { fall };
                let before = band.moved;
                band.moved += (want - band.moved) * way;
                if (before - band.moved).abs() > 1e-5 {
                    band.fresh = false;
                }
                much = band_share(now.dynamic, band.moved);
            }
            if band.glides {
                band.glides = false;
                band.filters = band.aim;
            }
            if !band.fresh {
                band.fresh = true;
                for c in 0..2 {
                    let share = band.now.share(c) * much;
                    let n = band.now.numbers(b, share, self.rate, &mut band.aim[c]);
                    band.aim[c][n..].fill(Numbers::THROUGH);
                    let goes = !self.fresh && n > 0 && n == band.stages[c];
                    band.stages[c] = n;
                    if !goes {
                        band.filters[c] = band.aim[c];
                    }
                    for k in 0..STAGES {
                        band.step[c][k] = band.filters[c][k].way_to(&band.aim[c][k]);
                    }
                    band.glides |= goes;
                }
                self.works[b] = band.stages != [0; 2];
                if !self.works[b] {
                    band.memory = Default::default();
                }
            }
            middle |= self.works[b] && band.now.side != 0.5;
        }
        if middle != self.middle {
            self.middle = middle;
            for m in self.bands.iter_mut().flat_map(|b| &mut b.memory) {
                m.turn(middle);
            }
        }
        // The gain that makes up for what the bands add or take.
        let want = match self.same && self.levels[0] > 1e-9 && self.levels[1] > 1e-12 {
            true => (self.levels[0] / self.levels[1]).sqrt().clamp(0.25, 4.0),
            false if self.same => self.gain,
            false => 1.0,
        };
        if self.gain != want {
            self.gain += (want - self.gain) * glide(60.0, self.rate);
            if (self.gain - want).abs() < 1e-4 {
                self.gain = want;
            }
        }
        if self.out[0] != self.out[1] {
            self.out[0] += (self.out[1] - self.out[0]) * way;
            if (self.out[0] - self.out[1]).abs() < 1e-4 {
                self.out[0] = self.out[1];
            }
        }
        let listen = self.listen.filter(|_| self.watched);
        if let Some(b) = listen {
            let set = self.bands[b].now;
            self.heard.set(b, &set, self.rate);
        }
        let solo = f64::from(u8::from(listen.is_some()));
        if self.solo != solo {
            self.solo += (solo - self.solo) * way;
            if (self.solo - solo).abs() < 1e-3 {
                self.solo = solo;
            }
            if self.solo == 0.0 {
                self.heard.state = Default::default();
            }
        }
        self.fresh = false;
    }

    pub fn process_frame(&mut self, l: f32, r: f32, key: Option<(f32, f32)>) -> (f32, f32) {
        self.since += 1;
        if self.since >= STEP {
            self.since = 0;
            self.control();
        }
        let input = [f64::from(l), f64::from(r)];
        // How fast a level follows, per sample: 6 ms (owner, 2.1.: quick enough for a kick), a second, and a filter at 100 Hz.
        let quick = 1.0 / (0.006 * self.rate);
        let slow = 1.0 / self.rate;
        let deep = 2.0 * PI * 100.0 / self.rate;
        let mut listens = false;
        for band in &mut self.bands {
            if band.now.dynamic > 0.0 {
                let [a, b] = match key.filter(|_| band.now.keyed) {
                    Some((l, r)) => [f64::from(l), f64::from(r)],
                    None => input,
                };
                let (a, b) = (band.part.run(0, a), band.part.run(1, b));
                band.loud += (a * a + b * b - band.loud) * quick;
                listens = true;
            }
        }
        if listens {
            self.all += (input[0] * input[0] + input[1] * input[1] - self.all) * quick;
        }
        let [mut a, mut b] = input;
        let works = self.works != [false; BANDS];
        if works {
            if self.middle {
                (a, b) = (0.5 * (a + b), 0.5 * (a - b));
            }
            for (band, _) in self.bands.iter_mut().zip(self.works).filter(|w| w.1) {
                let stages = band.stages[0].max(band.stages[1]);
                if band.glides {
                    for (now, way) in band.filters.iter_mut().zip(&band.step) {
                        for (n, w) in now.iter_mut().zip(way).take(stages) {
                            n.walk(w);
                        }
                    }
                }
                for (k, m) in band.memory.iter_mut().take(stages).enumerate() {
                    a = m.run(&band.filters[0][k], 0, a);
                    b = m.run(&band.filters[1][k], 1, b);
                }
            }
            if self.middle {
                (a, b) = (a + b, a - b);
            }
        }
        if self.same {
            for (k, pair) in [input, [a, b]].into_iter().enumerate() {
                let mut power = 0.0;
                for (c, x) in pair.into_iter().enumerate() {
                    // Without what lies under some 100 Hz, which the ear takes less seriously.
                    let low = &mut self.weigh[k][c];
                    *low += (x - *low) * deep;
                    power += (x - 0.7 * *low).powi(2);
                }
                self.levels[k] += (power - self.levels[k]) * slow;
            }
        }
        let gain = self.gain * self.out[0];
        if gain != 1.0 {
            (a, b) = (a * gain, b * gain);
        }
        if self.solo > 0.0 {
            let (x, y) = (self.heard.run(0, a), self.heard.run(1, b));
            (a, b) = (a + (x - a) * self.solo, b + (y - b) * self.solo);
        }
        if !works && gain == 1.0 && self.solo == 0.0 {
            return (l, r);
        }
        (flush(a as f32), flush(b as f32))
    }
}

/// How much of a band is at work that is `dynamic` and was `moved` so far.
fn band_share(dynamic: f64, moved: f64) -> f64 {
    1.0 - dynamic + dynamic * moved
}

#[cfg(test)]
mod tests;
