//! DISTORTION ONE (type 1020): two of twelve kinds of distortion, mixed or in a row, on the part of the sound between two
//! edges. It takes the place of the old Distortion and the Waveshaper in the browser (owner, 29.12.: one clean, versatile
//! module, quick to use).
//!
//! What is bent makes overtones without end; those over half the sample rate would fold back as false tones. So the sound
//! is bent at eight times the rate, and what does not belong to it is gone before the way back. BITS and RATE scratch, but
//! that is what they are for.
//!
//! Each has its own DRIVE and can be switched off; then the other is alone. DRIVE is made up for: a wave of a usual height comes out as loud as it went in, so that one hears the colour and not the
//! loudness.

use crate::biquad::flush;
use crate::filter::Half;

pub const DISTORTION: u16 = 1020;

pub const TYPE_A: usize = 1;
pub const TYPE_B: usize = 2;
pub const DRIVE: usize = 3;
pub const SHAPE: usize = 4;
pub const SKEW: usize = 5;
pub const BLEND: usize = 6;
pub const MIX: usize = 7;
pub const LEVEL: usize = 8;
pub const LOW: usize = 9;
pub const HIGH: usize = 10;
pub const ROUTE: usize = 11;
/// B's own DRIVE ([`DRIVE`] is A's), and whether each is there at all.
pub const DRIVE_B: usize = 12;
pub const ON_A: usize = 13;
pub const ON_B: usize = 14;
pub const PARAMS: usize = 15;

pub const TUBE: usize = 0;
pub const TAPE: usize = 1;
pub const DIODE: usize = 2;
pub const TRANSISTOR: usize = 3;
pub const CLIP: usize = 4;
pub const FUZZ: usize = 5;
pub const FOLD: usize = 6;
pub const OCTAVE: usize = 7;
pub const BITS: usize = 8;
pub const RATE: usize = 9;
pub const TEAR: usize = 10;
pub const SINE: usize = 11;
/// What a kind that is switched off is: the sound as it is. Not in the list of types; [`ON_A`] and [`ON_B`] say it.
pub const OFF: usize = 12;

pub const TYPES: [&str; 12] = [
    "Tube",
    "Tape",
    "Diode",
    "Transistor",
    "Clip",
    "Fuzz",
    "Fold",
    "Octave",
    "Bits",
    "Rate",
    "Tear",
    "Sine",
];

/// Both beside each other; one into the other; A for the lows and B for the highs; A for the middle and B for the sides.
pub const PARALLEL: usize = 0;
pub const SERIES: usize = 1;
pub const LOW_HIGH: usize = 2;
pub const MID_SIDE: usize = 3;
pub const ROUTES: [&str; 4] = ["A + B", "A into B", "Low A High B", "Mid A Side B"];

pub const DEFAULTS: [f32; PARAMS] = {
    let mut p = [0.0; PARAMS];
    p[0] = 1.0;
    // A fresh one is a warm saturation at once: one kind, softly driven.
    p[TYPE_A] = TAPE as f32 / (TYPES.len() - 1) as f32;
    p[TYPE_B] = FOLD as f32 / (TYPES.len() - 1) as f32;
    p[DRIVE] = 0.25;
    p[DRIVE_B] = 0.25;
    p[ON_A] = 1.0;
    p[SHAPE] = 0.4;
    p[SKEW] = 0.5;
    p[MIX] = 1.0;
    p[LEVEL] = 0.5;
    p[HIGH] = 1.0;
    p
};

/// DRIVE's and LEVEL's reach in dB.
pub const DRIVE_DB: f32 = 48.0;
pub const LEVEL_DB: f32 = 24.0;
/// The least LOW and HIGH stand apart (about half an octave).
pub const APART: f32 = 0.05;
/// How high the wave is by which DRIVE is made up for.
const USUAL: f32 = 0.4;
/// The points of that wave.
const POINTS: usize = 32;
/// How many times the rate the sound is bent at.
const OVER: usize = 8;

fn step(v: f32, count: usize) -> usize {
    (v.clamp(0.0, 1.0) * (count - 1) as f32).round() as usize
}

pub fn type_of(v: f32) -> usize {
    step(v, TYPES.len())
}

pub fn route_of(v: f32) -> usize {
    step(v, ROUTES.len())
}

/// The pitch an edge stands at.
pub fn edge_hz(v: f32) -> f32 {
    20.0 * 1000.0_f32.powf(v)
}

fn gain(db: f32) -> f32 {
    10.0_f32.powf(db / 20.0)
}

/// A smooth way from a straight line to 1 (`x` ≥ 0).
#[inline]
fn soft(x: f32) -> f32 {
    let x = x.min(3.0);
    x * (27.0 + x * x) / (27.0 + 9.0 * x * x)
}

/// Straight up to `at`, then over a knee to 1 (`x` ≥ 0): the higher `at`, the harder.
#[inline]
fn knee(x: f32, at: f32) -> f32 {
    if x <= at {
        x
    } else {
        at + (1.0 - at) * soft((x - at) / (1.0 - at))
    }
}

/// A triangle wave of height 1, rising from 0, once round for `turns` of 1.
#[inline]
fn triangle(turns: f32) -> f32 {
    let t = turns + 0.25;
    1.0 - 4.0 * (t - t.floor() - 0.5).abs()
}

/// A sine wave, once round for `turns` of 1.
#[inline]
fn sine(turns: f32) -> f32 {
    let t = triangle(turns);
    let q = t * t;
    t * (1.570_790_6 + q * (-0.645_892_7 + q * (0.079_434_4 - q * 0.004_333_1)))
}

/// One kind as SHAPE and SKEW have set it.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Bend {
    kind: usize,
    shape: f32,
    /// What SKEW leans the wave by, and where silence then lies.
    lean: f32,
    rest: f32,
    /// What the kind works out once from SHAPE.
    own: f32,
}

impl Bend {
    /// `rate`: the frames a second it is asked in.
    fn new(kind: usize, shape: f32, lean: f32, rate: f32) -> Self {
        let own = match kind {
            // How fast the tape follows.
            TAPE => {
                let hz = 16_000.0 * 0.3_f32.powf(shape);
                1.0 - (-std::f32::consts::TAU * hz / rate).exp()
            }
            // The steps to either side.
            BITS => 2.0_f32.powf(7.0 - 6.0 * shape),
            // How much of a held value's time a frame is.
            RATE => 24_000.0 * 0.02_f32.powf(shape) / rate,
            _ => 0.0,
        };
        let mut new = Self {
            kind,
            shape,
            lean,
            rest: 0.0,
            own,
        };
        new.rest = new.curve(lean);
        new
    }

    /// The kind's curve. Every one is a straight line through silence but for those whose sound lies there, and none
    /// passes 1.
    #[inline]
    fn curve(&self, x: f32) -> f32 {
        let h = self.shape;
        let a = x.abs();
        match self.kind {
            // One side gives way before the other.
            TUBE if x < 0.0 => -0.62 * knee(a / 0.62, 0.35 * h),
            TUBE => knee(a, 0.7 * h),
            TAPE => knee(a, 0.5 * h).copysign(x),
            DIODE if x < 0.0 => {
                let room = 0.35 * (1.0 - h) + 0.02;
                -room * soft(a / room)
            }
            DIODE => knee(a, 0.8 * h),
            // It wakes up only over a threshold.
            TRANSISTOR => {
                let sleep = 0.04 + 0.4 * h;
                knee(a - sleep * soft(a / sleep), 0.6).copysign(x)
            }
            CLIP => knee(a, 0.97 * h).copysign(x),
            FUZZ => {
                let x = 6.0 * x + 0.8 * h;
                knee(x.abs(), 0.75).copysign(x)
            }
            FOLD => {
                let turns = 0.35 * within(x);
                let (round, sharp) = (sine(turns), triangle(turns));
                round + h * (sharp - round)
            }
            OCTAVE => {
                let x = x + (0.35 + 0.65 * h) * (a - x);
                knee(x.abs(), 0.4).copysign(x)
            }
            BITS => (knee(a, 0.9) * self.own).round().copysign(x) / self.own,
            RATE => knee(a, 0.8).copysign(x),
            OFF => x,
            TEAR => {
                let x = within(x);
                sine(0.25 * x + (0.1 + 0.3 * h) * sine(0.9 * x))
            }
            _ => sine(0.25 * (1.0 + 2.0 * h) * soft(a).copysign(x)),
        }
    }

    /// The curve, leant, with silence at 0.
    #[inline]
    fn still(&self, x: f32) -> f32 {
        self.curve(x + self.lean) - self.rest
    }

    /// The next frame, with what a kind remembers.
    #[inline]
    fn run(&self, memory: &mut [f32; 2], x: f32) -> f32 {
        match self.kind {
            TAPE => {
                memory[0] = flush(memory[0] + self.own * (self.still(x) - memory[0]));
                memory[0]
            }
            RATE => {
                memory[1] += self.own;
                if memory[1] >= 1.0 {
                    memory[1] -= memory[1].floor();
                    memory[0] = self.still(x);
                }
                memory[0]
            }
            _ => self.still(x),
        }
    }
}

/// The kinds that fold turn only so often: past that there is nothing but noise.
#[inline]
fn within(x: f32) -> f32 {
    (8.0 * soft(x.abs() / 8.0)).copysign(x)
}

/// How the two stand against each other: A's and B's share.
fn shares(blend: f32) -> (f32, f32) {
    ((2.0 - 2.0 * blend).min(1.0), (2.0 * blend).min(1.0))
}

/// What the module makes of a wave, worked out from the knobs.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Setup {
    route: usize,
    /// A's and B's.
    drive: [f32; 2],
    blend: f32,
    a: Bend,
    b: Bend,
    /// What makes up for DRIVE: of each, and of both in a row.
    even: [f32; 3],
}

impl Setup {
    fn new(p: &[f32; PARAMS], rate: f32) -> Self {
        let on = [p[ON_A] >= 0.5, p[ON_B] >= 0.5];
        let route = route_of(p[ROUTE]);
        let skew = 2.0 * p[SKEW] - 1.0;
        let lean = |drive: f32| skew * (0.3 + 0.25 * (USUAL * drive).powf(0.6));
        // What is off gives the sound on as it is: no drive, no lean.
        let make = |on: bool, kind: f32, drive: f32| match on {
            true => {
                let drive = gain(DRIVE_DB * drive);
                (drive, Bend::new(type_of(kind), p[SHAPE], lean(drive), rate))
            }
            false => (1.0, Bend::new(OFF, 0.0, 0.0, rate)),
        };
        let (drive_a, a) = make(on[0], p[TYPE_A], p[DRIVE]);
        let (drive_b, b) = make(on[1], p[TYPE_B], p[DRIVE_B]);
        let drive = [drive_a, drive_b];
        // Beside each other, one that is off leaves the whole of it to the other.
        let blend = match (route, on) {
            (PARALLEL, [true, false]) => 0.0,
            (PARALLEL, [false, true]) => 1.0,
            _ => p[BLEND],
        };
        let mut new = Self {
            route,
            drive,
            blend,
            a,
            b,
            even: [1.0; 3],
        };
        new.even = match route {
            SERIES => [1.0, 1.0, even(|x| new.row(x, |b, x| b.still(x)))],
            _ => [
                even(|x| new.a.still(drive[0] * x)),
                even(|x| new.b.still(drive[1] * x)),
                1.0,
            ],
        };
        new
    }

    /// Both in a row: up to the middle of A - B more and more of B comes behind A, from there A goes.
    #[inline]
    fn row(&self, x: f32, mut go: impl FnMut(&Bend, f32) -> f32) -> f32 {
        let (a, b) = shares(self.blend);
        let first = x + a * (go(&self.a, self.drive[0] * x) - x);
        first + b * (go(&self.b, self.drive[1] * first) - first)
    }
}

/// How much louder a usual wave has to be after `bend` to be as loud as before; what stands still does not count.
fn even(bend: impl FnMut(f32) -> f32) -> f32 {
    let mut bend = bend;
    let (mut sum, mut square) = (0.0, 0.0);
    for i in 0..POINTS {
        let y = bend(USUAL * sine((i as f32 + 0.5) / POINTS as f32));
        sum += y;
        square += y * y;
    }
    let n = POINTS as f32;
    let loud = (square / n - (sum / n) * (sum / n)).max(0.0).sqrt();
    (USUAL * std::f32::consts::FRAC_1_SQRT_2 / loud.max(1e-4)).clamp(0.05, 4.0)
}

/// One turn of a wave before and after kind `kind`, `n` points of it, for the small pictures: both as high as the picture
/// allows, 1 at most.
pub fn turn(kind: usize, shape: f32, skew: f32, drive: f32, n: usize) -> Vec<[f32; 2]> {
    let mut p = DEFAULTS;
    p[ON_A] = f32::from(kind != OFF);
    p[TYPE_A] = kind.min(TYPES.len() - 1) as f32 / (TYPES.len() - 1) as f32;
    (p[SHAPE], p[SKEW], p[DRIVE]) = (shape, skew, drive);
    let mut setup = Setup::new(&p, 48_000.0);
    // As many steps to a turn as one can see.
    if kind == RATE {
        setup.a.own = (18.0 - 14.0 * shape) / n as f32;
    }
    let wave = |i: usize| sine((i as f32 + 0.5) / n as f32);
    let mut memory = [0.0, 1.0];
    let scale = 0.72 / USUAL;
    let made: Vec<f32> = (0..n)
        .map(|i| {
            let x = setup.drive[0] * USUAL * wave(i);
            let y = match kind {
                TAPE => setup.a.still(x),
                _ => setup.a.run(&mut memory, x),
            };
            scale * setup.even[0] * y
        })
        .collect();
    // It has no height that stands still, as what one hears.
    let still = made.iter().sum::<f32>() / n as f32;
    (made.iter().enumerate())
        .map(|(i, y)| [0.72 * wave(i), (y - still).clamp(-1.0, 1.0)])
        .collect()
}

/// A filter of two poles that gives low, high and what lies between at once.
#[derive(Clone, Copy, Default)]
struct Cell([f32; 2]);

impl Cell {
    #[inline]
    fn run(&mut self, g: f32, x: f32) -> (f32, f32, f32) {
        const K: f32 = std::f32::consts::SQRT_2;
        let high = (x - (K + g) * self.0[0] - self.0[1]) / (1.0 + g * (g + K));
        let mid = g * high + self.0[0];
        let low = g * mid + self.0[1];
        self.0 = [flush(2.0 * mid - self.0[0]), flush(2.0 * low - self.0[1])];
        (low, mid, high)
    }

    /// The turn of phase a [`Split`] makes, and nothing else.
    #[inline]
    fn turn(&mut self, g: f32, x: f32) -> f32 {
        let (_, mid, _) = self.run(g, x);
        x - 2.0 * std::f32::consts::SQRT_2 * mid
    }
}

/// Takes the sound apart at one pitch; both parts together are the sound again but for a turn of its phase.
#[derive(Clone, Copy, Default)]
struct Split([Cell; 3]);

impl Split {
    #[inline]
    fn run(&mut self, g: f32, x: f32) -> (f32, f32) {
        let (low, _, high) = self.0[0].run(g, x);
        (self.0[1].run(g, low).0, self.0[2].run(g, high).2)
    }
}

/// Twice the rate and back ([`Half`]) for `L` sounds at once: they all go the same way, so the processor takes them in one
/// step.
#[derive(Clone)]
pub(crate) struct Halves<const N: usize, const L: usize> {
    coefs: [f32; N],
    memory: [[[f32; L]; 2]; N],
}

impl<const N: usize, const L: usize> Halves<N, L> {
    pub(crate) fn new(band: f64) -> Self {
        Self {
            coefs: Half::<N>::new(band).coefs,
            memory: [[[0.0; L]; 2]; N],
        }
    }

    #[inline]
    fn rows(&mut self, mut x: [[f32; L]; 2]) -> [[f32; L]; 2] {
        for (i, (c, m)) in self.coefs.iter().zip(&mut self.memory).enumerate() {
            let x = &mut x[i % 2];
            for k in 0..L {
                // The breath keeps what fades from numbers that are slow to work with.
                let y = (x[k] - m[1][k]) * c + m[0][k] + 1e-20;
                m[0][k] = x[k];
                m[1][k] = y;
                x[k] = y;
            }
        }
        x
    }

    #[inline]
    pub(crate) fn up(&mut self, x: [f32; L]) -> [[f32; L]; 2] {
        self.rows([x, x])
    }

    #[inline]
    pub(crate) fn down(&mut self, a: [f32; L], b: [f32; L]) -> [f32; L] {
        let [a, b] = self.rows([b, a]);
        std::array::from_fn(|k| 0.5 * (a[k] + b[k]))
    }
}

/// To eight times the rate or back.
#[derive(Clone)]
struct Way<const L: usize>(Halves<8, L>, Halves<4, L>, Halves<3, L>);

impl<const L: usize> Way<L> {
    fn new() -> Self {
        Self(Halves::new(0.02), Halves::new(0.13), Halves::new(0.19))
    }

    #[inline]
    fn up(&mut self, x: [f32; L]) -> [[f32; L]; OVER] {
        let mut out = [[0.0; L]; OVER];
        for (i, x) in self.0.up(x).into_iter().enumerate() {
            for (k, x) in self.1.up(x).into_iter().enumerate() {
                let at = 4 * i + 2 * k;
                [out[at], out[at + 1]] = self.2.up(x);
            }
        }
        out
    }

    #[inline]
    fn down(&mut self, x: &[[f32; L]; OVER]) -> [f32; L] {
        let mut half = [[0.0; L]; 2];
        for (y, x) in half.iter_mut().zip(x.chunks_exact(4)) {
            let a = self.2.down(x[0], x[1]);
            let b = self.2.down(x[2], x[3]);
            *y = self.1.down(a, b);
        }
        self.0.down(half[0], half[1])
    }

    fn clear(&mut self) {
        *self = Self::new();
    }
}

/// One side's memory.
#[derive(Clone)]
struct Side {
    splits: [Split; 3],
    turns: [Cell; 2],
    kinds: [[f32; 2]; 2],
    /// What takes out a height that stands still.
    still: f32,
}

impl Side {
    fn new() -> Self {
        Self {
            splits: Default::default(),
            turns: Default::default(),
            kinds: [[0.0, 1.0]; 2],
            still: 0.0,
        }
    }

    fn clear(&mut self) {
        (self.splits, self.turns) = (Default::default(), Default::default());
        (self.kinds, self.still) = ([[0.0, 1.0]; 2], 0.0);
    }
}

/// Frames between two workings-out of the numbers.
const TICK: usize = 16;
/// How fast knobs are followed (s), so that a jump is no click.
const FOLLOW: f32 = 0.004;
/// The frames in which it falls silent before a kind or the way of the two changes, and comes up after.
const TURN: f32 = 160.0;
/// After so long a silence (s) it rests until something comes.
const REST: f32 = 0.5;

pub struct DistortionState {
    sample_rate: f32,
    params: [f32; PARAMS],
    /// The knobs as they are followed.
    now: [f32; PARAMS],
    sides: [Side; 2],
    /// Up: the whole sound of both sides, and the part of it that is bent; the upper half of that part ([`LOW_HIGH`]). Down.
    up_way: Way<4>,
    upper_way: Way<2>,
    down_way: Way<2>,
    setup: Setup,
    /// The splits' numbers: LOW, HIGH and between A and B.
    edges: [f32; 3],
    tick: usize,
    /// How far it is up after a turn, 0 … 1.
    up: f32,
    level: f32,
    /// The module's WET and Post Gain, and WET as it is followed.
    mix: (f32, f32),
    wet: f32,
    silent: usize,
}

fn taken(params: &[f32]) -> [f32; PARAMS] {
    std::array::from_fn(|i| {
        let v = params.get(i).copied().unwrap_or(DEFAULTS[i]);
        v.clamp(0.0, 1.0)
    })
}

fn edges(p: &[f32; PARAMS], sample_rate: f32) -> [f32; 3] {
    let low = p[LOW].min(1.0 - APART);
    let high = p[HIGH].max(low + APART);
    // More of B: it takes over further down.
    let between = high + (low - high) * p[BLEND];
    [low, high, between].map(|v| {
        let share = (edge_hz(v) / sample_rate).min(0.46);
        (std::f32::consts::PI * share).tan()
    })
}

impl DistortionState {
    pub fn new(params: &[f32], sample_rate: f32) -> Self {
        let params = taken(params);
        Self {
            sample_rate,
            params,
            now: params,
            sides: [Side::new(), Side::new()],
            up_way: Way::new(),
            upper_way: Way::new(),
            down_way: Way::new(),
            setup: Setup::new(&params, OVER as f32 * sample_rate),
            edges: edges(&params, sample_rate),
            tick: 0,
            up: 1.0,
            level: gain(2.0 * LEVEL_DB * params[LEVEL] - LEVEL_DB),
            mix: (1.0, 1.0),
            wet: 1.0,
            silent: 0,
        }
    }

    pub fn refresh(&mut self, params: &[f32], sample_rate: f32) {
        (self.params, self.sample_rate) = (taken(params), sample_rate);
    }

    pub fn reset(&mut self) {
        self.clear();
        self.now = self.params;
        self.numbers();
        (self.tick, self.up, self.wet, self.silent) = (0, 1.0, self.mix.0, 0);
    }

    /// The WET and the gain every module has: it mixes itself, for the same reason as Filter One
    /// ([`crate::filter::FilterState::mixed`]).
    pub(crate) fn mixed(&mut self, wet: f32, gain: f32) {
        self.mix = (wet, gain);
    }

    fn clear(&mut self) {
        for side in &mut self.sides {
            side.clear();
        }
        self.up_way.clear();
        self.upper_way.clear();
        self.down_way.clear();
    }

    fn numbers(&mut self) {
        self.setup = Setup::new(&self.now, OVER as f32 * self.sample_rate);
        self.edges = edges(&self.now, self.sample_rate);
        self.level = gain(2.0 * LEVEL_DB * self.now[LEVEL] - LEVEL_DB);
    }

    fn work_out(&mut self) {
        let turns = [
            (TYPE_A, TYPES.len()),
            (TYPE_B, TYPES.len()),
            (ROUTE, ROUTES.len()),
            (ON_A, 2),
            (ON_B, 2),
        ]
        .iter()
        .any(|&(i, n)| step(self.now[i], n) != step(self.params[i], n));
        let mut moved = false;
        if turns && self.up <= 0.0 {
            for i in [TYPE_A, TYPE_B, ROUTE, ON_A, ON_B] {
                self.now[i] = self.params[i];
            }
            self.clear();
            moved = true;
        }
        let share = 1.0 - (-(TICK as f32) / (FOLLOW * self.sample_rate)).exp();
        for i in [DRIVE, DRIVE_B, SHAPE, SKEW, BLEND, MIX, LEVEL, LOW, HIGH] {
            let left = self.params[i] - self.now[i];
            if left != 0.0 {
                moved = true;
                self.now[i] = if left.abs() < 1e-5 {
                    self.params[i]
                } else {
                    self.now[i] + left * share
                };
            }
        }
        let way = if turns && self.up > 0.0 { -1.0 } else { 1.0 };
        self.up = (self.up + way * TICK as f32 / TURN).clamp(0.0, 1.0);
        if moved {
            self.numbers();
        }
    }

    pub fn process_frame(&mut self, l: f32, r: f32) -> (f32, f32) {
        if l.abs().max(r.abs()) > 1e-7 {
            self.silent = 0;
        } else if self.silent as f32 >= REST * self.sample_rate {
            return (0.0, 0.0);
        } else {
            self.silent += 1;
        }
        if self.tick == 0 {
            self.work_out();
            self.tick = TICK;
        }
        self.tick -= 1;
        self.wet += (self.mix.0 - self.wet) * 0.002;
        let s = self.setup;
        let [low, high, between] = self.edges;

        let (mut whole, mut part, mut above) = ([0.0; 2], [0.0; 2], [0.0; 2]);
        for (k, (side, x)) in self.sides.iter_mut().zip([l, r]).enumerate() {
            let (under, rest) = side.splits[0].run(low, x);
            let (mid, over) = side.splits[1].run(high, rest);
            let clean = side.turns[0].turn(high, under) + over;
            (whole[k], part[k]) = if s.route == LOW_HIGH {
                let (lower, upper) = side.splits[2].run(between, mid);
                above[k] = upper;
                (side.turns[1].turn(between, clean) + lower + upper, lower)
            } else {
                (clean + mid, mid)
            };
        }
        let fast = self.up_way.up([whole[0], whole[1], part[0], part[1]]);
        let upper = match s.route {
            LOW_HIGH => self.upper_way.up(above),
            _ => [[0.0; 2]; OVER],
        };

        let [one, two] = &mut self.sides;
        let (a, b) = shares(s.blend);
        let [even_a, even_b, even_row] = s.even;
        // At 5 Hz: a wave that stands higher than it hangs is brought back to the middle.
        let slow = std::f32::consts::TAU * 5.0 / (OVER as f32 * self.sample_rate);
        let (mix, wet) = (self.now[MIX], self.wet);
        let level = self.level * self.up * self.mix.1;
        let mut out = [[0.0; 2]; OVER];
        for (i, out) in out.iter_mut().enumerate() {
            let [dry_l, dry_r, l, r] = fast[i];
            let mut x = [l, r];
            // What bending adds, for each side.
            let more = match s.route {
                PARALLEL => {
                    for (x, m) in x.iter_mut().zip([&mut one.kinds, &mut two.kinds]) {
                        // Only what is heard is worked out.
                        let mut y = 0.0;
                        if s.blend < 1.0 {
                            y += (1.0 - s.blend) * even_a * s.a.run(&mut m[0], s.drive[0] * *x);
                        }
                        if s.blend > 0.0 {
                            y += s.blend * even_b * s.b.run(&mut m[1], s.drive[1] * *x);
                        }
                        *x = y - *x;
                    }
                    x
                }
                SERIES => {
                    for (x, m) in x.iter_mut().zip([&mut one.kinds, &mut two.kinds]) {
                        let mut at = 0;
                        let y = s.row(*x, |bend, x| {
                            at += 1;
                            bend.run(&mut m[at - 1], x)
                        });
                        *x = even_row * y - *x;
                    }
                    x
                }
                LOW_HIGH => {
                    for ((x, h), m) in
                        (x.iter_mut().zip(upper[i])).zip([&mut one.kinds, &mut two.kinds])
                    {
                        *x = even_a * s.a.run(&mut m[0], s.drive[0] * *x) - *x
                            + even_b * s.b.run(&mut m[1], s.drive[1] * h)
                            - h;
                    }
                    x
                }
                _ => {
                    let (mid, side) = (0.5 * (x[0] + x[1]), 0.5 * (x[0] - x[1]));
                    let mid = a * (even_a * s.a.run(&mut one.kinds[0], s.drive[0] * mid) - mid);
                    let side = b * (even_b * s.b.run(&mut two.kinds[1], s.drive[1] * side) - side);
                    [mid + side, mid - side]
                }
            };
            for (k, dry) in [dry_l, dry_r].into_iter().enumerate() {
                let still = if k == 0 {
                    &mut one.still
                } else {
                    &mut two.still
                };
                *still = flush(*still + slow * (more[k] - *still));
                let made = level * (dry + mix * (more[k] - *still));
                out[k] = dry + wet * (made - dry);
            }
        }
        self.down_way.down(&out).into()
    }
}

#[cfg(test)]
mod tests;
