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
/// How much it hears of itself, tuned to the key that plays.
pub const FEEDBACK: usize = 15;
pub const PARAMS: usize = 16;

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
    // Worked out either way: a choice between two numbers can be made for several frames in one step, a branch not.
    let over = at + (1.0 - at) * soft((x - at) / (1.0 - at));
    if x <= at { x } else { over }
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

/// What a smoother takes of the way to its goal in a frame: one that lets through up to `hz`.
fn pole(hz: f32, rate: f32) -> f32 {
    1.0 - (-std::f32::consts::TAU * hz / rate).exp()
}

/// The same for one that needs `secs`.
fn lag(secs: f32, rate: f32) -> f32 {
    1.0 - (-1.0 / (secs * rate)).exp()
}

/// How loud it is: up at once, down slowly.
#[inline]
fn follow(quick: &mut f32, slow: &mut f32, (up, down): (f32, f32), x: f32) -> f32 {
    *quick = flush(*quick + up * (x - *quick));
    *slow = flush(*slow + down * (x - *slow));
    quick.max(*slow)
}

/// What a kind remembers of a side.
type Memory = [f32; 6];
const FRESH: Memory = [0.0, 1.0, 0.0, 0.0, 0.0, 0.0];

/// How a kind is made: what everything knows of the sound.
#[derive(Clone, Copy, Debug)]
struct Room {
    /// The frames a second it is asked in.
    rate: f32,
    /// The pitch of the key that plays (Hz).
    key: Option<f32>,
    /// The kinds as Sting's voice has them, whose sounds were made with them: curves and nothing that moves.
    steady: bool,
}

/// One kind as SHAPE and SKEW have set it.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Bend {
    kind: usize,
    steady: bool,
    shape: f32,
    /// What SKEW leans the wave by, and where silence then lies.
    lean: f32,
    rest: f32,
    /// What the kind works out once from SHAPE.
    own: f32,
    /// Its smoothers' numbers.
    poles: [f32; 5],
}

impl Bend {
    fn new(kind: usize, shape: f32, lean: f32, room: Room) -> Self {
        let Room { rate, key, steady } = room;
        let own = match kind {
            // How fast the tape follows.
            TAPE => pole(16_000.0 * 0.3_f32.powf(shape), rate),
            // The steps to either side.
            BITS => 2.0_f32.powf(7.0 - 6.0 * shape),
            // How much of a held value's time a frame is.
            // A whole number of times the key: what folds back is in tune then.
            RATE => {
                let hz = 24_000.0 * 0.02_f32.powf(shape);
                let hz = key.map_or(hz, |key| key * (hz / key).round().max(2.0));
                hz / rate
            }
            // How much each fold is of the one before.
            FOLD => 0.5 + 0.6 * shape,
            _ => 0.0,
        };
        let poles = match kind {
            _ if steady => [0.0; 5],
            TUBE => [
                lag(0.004, rate),
                lag(0.09, rate),
                pole(25.0, rate),
                pole(11_000.0, rate),
                0.0,
            ],
            TAPE => [
                lag(0.001, rate),
                lag(0.05, rate),
                pole(110.0, rate),
                pole(45.0, rate),
                pole(5000.0, rate),
            ],
            _ => [0.0; 5],
        };
        // Tape is never quite even.
        let lean = match kind == TAPE && !steady {
            true => lean + 0.05,
            false => lean,
        };
        let mut new = Self {
            kind,
            steady,
            shape,
            lean,
            rest: 0.0,
            own,
            poles,
        };
        new.rest = match new.kind == TUBE && !steady {
            true => new.grid(lean),
            false => new.curve(lean),
        };
        new
    }

    /// The tube's first stage, which leans.
    #[inline]
    fn grid(&self, x: f32) -> f32 {
        const LEANS: f32 = 0.35;
        let x = x + LEANS;
        soft(x.abs()).copysign(x) - soft(LEANS)
    }

    /// Its second, which gives way sooner below than above.
    #[inline]
    fn plate(&self, x: f32) -> f32 {
        let at = 0.5 * self.shape;
        let (below, above) = (-knee(-2.4 * x, at) / 1.4, knee(1.5 * x, at));
        if x < 0.0 { below } else { above }
    }

    /// The kind's curve. Every one is a straight line through silence but for those whose sound lies there, and none
    /// passes 1.
    #[inline]
    fn curve(&self, x: f32) -> f32 {
        self.curve_of(self.kind, x)
    }

    /// The curve of `kind`. Always inlined: where `kind` is known as the program is made ([`Self::through`]), nothing is
    /// left of the choice, and the processor takes several frames in one step.
    #[inline(always)]
    fn curve_of(&self, kind: usize, x: f32) -> f32 {
        let h = self.shape;
        let a = x.abs();
        match kind {
            // One side gives way before the other.
            TUBE => {
                let (below, above) = (-0.62 * knee(a / 0.62, 0.35 * h), knee(a, 0.7 * h));
                if x < 0.0 { below } else { above }
            }
            TAPE => knee(a, 0.5 * h).copysign(x),
            DIODE => {
                let room = 0.35 * (1.0 - h) + 0.02;
                let (below, above) = (-room * soft(a / room), knee(a, 0.8 * h));
                if x < 0.0 { below } else { above }
            }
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
            // Four folds that set in one after the other.
            FOLD if !self.steady => {
                let x = 1.7 * within(x);
                let (mut y, mut size, mut all) = (0.0, 1.0, 0.0);
                for k in 0..4 {
                    // The last goes on folding.
                    let most = if k == 3 { f32::MAX } else { 2.0 };
                    let turns = 0.25 * (x - 1.6 * k as f32).clamp(-2.0, most) + 0.04;
                    y += size * sine(turns);
                    all += size;
                    size *= self.own;
                }
                // Silence lies below its middle.
                0.6 * y / all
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
        match self.kind == TUBE && !self.steady {
            true => self.plate(self.grid(x + self.lean) - self.rest),
            false => self.curve(x + self.lean) - self.rest,
        }
    }

    /// [`Self::run`] for the frames of `x` one after the other, driven by `drive`, for `L` sides beside each other: the same
    /// numbers, but the kind is chosen once for all of them and the processor takes several in one step.
    #[inline]
    fn through<const L: usize>(
        &self,
        memory: [&mut Memory; L],
        drive: f32,
        x: &mut [[f32; L]; OVER],
    ) {
        let [up, down, c, d, e] = self.poles;
        // One thing remembered, of all sides; and kept again.
        macro_rules! take {
            ($($name:ident $i:literal)*) => { $(let mut $name: [f32; L] = std::array::from_fn(|k| memory[k][$i]);)* };
        }
        macro_rules! keep {
            ($($name:ident $i:literal)*) => { for k in 0..L { $(memory[k][$i] = $name[k];)* } };
        }
        macro_rules! curve {
            ($kind:ident) => {
                for x in x.as_flattened_mut() {
                    *x = self.curve_of($kind, drive * *x + self.lean) - self.rest;
                }
            };
        }
        match self.kind {
            // What remembers goes from frame to frame, and the curves between its steps for all of them.
            TUBE if !self.steady => {
                take!(out 0 quick 2 slow 3 still 4);
                let mut loud = [[0.0; L]; OVER];
                for (x, loud) in x.iter().zip(&mut loud) {
                    for k in 0..L {
                        loud[k] = follow(
                            &mut quick[k],
                            &mut slow[k],
                            (up, down),
                            (drive * x[k]).abs(),
                        );
                    }
                }
                for (x, loud) in x.as_flattened_mut().iter_mut().zip(loud.as_flattened()) {
                    let y = drive * *x / (1.0 + 0.52 * loud / (1.0 + 0.25 * loud));
                    *x = self.grid(y + self.lean) - self.rest;
                }
                for x in x.iter_mut() {
                    for k in 0..L {
                        still[k] = flush(still[k] + c * (x[k] - still[k]));
                        x[k] -= still[k];
                    }
                }
                for x in x.as_flattened_mut() {
                    *x = self.plate(*x);
                }
                for x in x {
                    for k in 0..L {
                        out[k] = flush(out[k] + d * (x[k] - out[k]));
                    }
                    *x = out;
                }
                keep!(out 0 quick 2 slow 3 still 4);
            }
            TAPE if !self.steady => {
                take!(out 0 quick 1 slow 2 wide 3 deep 4 under 5);
                let (mut lows, mut loud) = ([[0.0; L]; OVER], [[0.0; L]; OVER]);
                for ((x, low), loud) in x.iter_mut().zip(&mut lows).zip(&mut loud) {
                    for k in 0..L {
                        let y = drive * x[k];
                        wide[k] = flush(wide[k] + c * (y - wide[k]));
                        deep[k] = flush(deep[k] + d * (y - deep[k]));
                        under[k] = flush(under[k] + e * (y - under[k]));
                        x[k] = y - under[k];
                        low[k] = under[k] + 1.07 * (wide[k] - deep[k]);
                        loud[k] = follow(&mut quick[k], &mut slow[k], (up, down), x[k].abs());
                    }
                }
                let beside = lows.as_flattened().iter().zip(loud.as_flattened());
                for (x, (low, loud)) in x.as_flattened_mut().iter_mut().zip(beside) {
                    let y = low + *x / (1.0 + 2.5 * loud);
                    *x = self.curve_of(TAPE, y + self.lean) - self.rest;
                }
                for x in x {
                    for k in 0..L {
                        out[k] = flush(out[k] + self.own * (x[k] - out[k]));
                    }
                    *x = out;
                }
                keep!(out 0 quick 1 slow 2 wide 3 deep 4 under 5);
            }
            TAPE => {
                take!(out 0);
                curve!(TAPE);
                for x in x {
                    for k in 0..L {
                        out[k] = flush(out[k] + self.own * (x[k] - out[k]));
                    }
                    *x = out;
                }
                keep!(out 0);
            }
            RATE => {
                for x in x {
                    for k in 0..L {
                        x[k] = self.run(memory[k], drive * x[k]);
                    }
                }
            }
            TUBE => curve!(TUBE),
            DIODE => curve!(DIODE),
            TRANSISTOR => curve!(TRANSISTOR),
            CLIP => curve!(CLIP),
            FUZZ => curve!(FUZZ),
            FOLD => curve!(FOLD),
            OCTAVE => curve!(OCTAVE),
            BITS => curve!(BITS),
            TEAR => curve!(TEAR),
            OFF => curve!(OFF),
            _ => curve!(SINE),
        }
    }

    /// The next frame, with what a kind remembers.
    #[inline]
    fn run(&self, memory: &mut Memory, x: f32) -> f32 {
        let [up, down, c, d, e] = self.poles;
        match self.kind {
            // Two stages that hand over nothing that stands still, and a supply that gives way when it gets loud.
            TUBE if !self.steady => {
                let [out, _, quick, slow, still, _] = memory;
                let loud = follow(quick, slow, (up, down), x.abs());
                let x = x / (1.0 + 0.52 * loud / (1.0 + 0.25 * loud));
                let first = self.grid(x + self.lean) - self.rest;
                *still = flush(*still + c * (first - *still));
                *out = flush(*out + d * (self.plate(first - *still) - *out));
                *out
            }
            // The head lifts the lows a little, and loud highs do not fit on the band.
            TAPE if !self.steady => {
                let [out, quick, slow, wide, deep, under] = memory;
                *wide = flush(*wide + c * (x - *wide));
                *deep = flush(*deep + d * (x - *deep));
                *under = flush(*under + e * (x - *under));
                let top = x - *under;
                let loud = follow(quick, slow, (up, down), top.abs());
                let x = *under + 1.07 * (*wide - *deep) + top / (1.0 + 2.5 * loud);
                *out = flush(*out + self.own * (self.still(x) - *out));
                *out
            }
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
    fn new(p: &[f32; PARAMS], room: Room) -> Self {
        let on = [p[ON_A] >= 0.5, p[ON_B] >= 0.5];
        let route = route_of(p[ROUTE]);
        let skew = 2.0 * p[SKEW] - 1.0;
        let lean = |drive: f32| skew * (0.3 + 0.25 * (USUAL * drive).powf(0.6));
        // What is off gives the sound on as it is: no drive, no lean.
        let make = |on: bool, kind: f32, drive: f32| match on {
            true => {
                let drive = gain(DRIVE_DB * drive);
                (drive, Bend::new(type_of(kind), p[SHAPE], lean(drive), room))
            }
            false => (1.0, Bend::new(OFF, 0.0, 0.0, room)),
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

impl Setup {
    /// What bending adds to the part `x` of `L` sides in every way but Mid - Side; `upper` is the part's upper half
    /// ([`LOW_HIGH`]).
    #[inline]
    fn bent<const L: usize>(
        &self,
        kinds: [&mut [Memory; 2]; L],
        mut x: [[f32; L]; OVER],
        upper: [[f32; L]; OVER],
    ) -> [[f32; L]; OVER] {
        let (a, b) = shares(self.blend);
        let [even_a, even_b, even_row] = self.even;
        let [drive_a, drive_b] = self.drive;
        let mut kinds = kinds;
        let mut go = |second: bool, x: &mut [[f32; L]; OVER]| {
            let memory = kinds.each_mut().map(|m| &mut m[usize::from(second)]);
            match second {
                false => self.a.through(memory, drive_a, x),
                true => self.b.through(memory, drive_b, x),
            }
        };
        match self.route {
            PARALLEL => {
                let mut y = [[0.0; L]; OVER];
                // Only what is heard is worked out.
                if self.blend < 1.0 {
                    let mut bent = x;
                    go(false, &mut bent);
                    add(&mut y, (1.0 - self.blend) * even_a, &bent);
                }
                if self.blend > 0.0 {
                    let mut bent = x;
                    go(true, &mut bent);
                    add(&mut y, self.blend * even_b, &bent);
                }
                add(&mut y, -1.0, &x);
                y
            }
            SERIES => {
                let mut one = x;
                go(false, &mut one);
                for (y, x) in one.as_flattened_mut().iter_mut().zip(x.as_flattened()) {
                    *y = x + a * (*y - x);
                }
                let mut two = one;
                go(true, &mut two);
                let both = one.as_flattened().iter().zip(two.as_flattened());
                for (x, (one, two)) in x.as_flattened_mut().iter_mut().zip(both) {
                    *x = even_row * (one + b * (two - one)) - *x;
                }
                x
            }
            _ => {
                let (mut low, mut high) = (x, upper);
                go(false, &mut low);
                go(true, &mut high);
                let high = high.as_flattened().iter().zip(upper.as_flattened());
                let bent = low.as_flattened().iter().zip(high);
                for (x, (low, (high, dry))) in x.as_flattened_mut().iter_mut().zip(bent) {
                    *x = even_a * low - *x + even_b * high - dry;
                }
                x
            }
        }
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
    let mut setup = Setup::new(
        &p,
        Room {
            rate: 48_000.0,
            key: None,
            steady: false,
        },
    );
    // As many steps to a turn as one can see.
    if kind == RATE {
        setup.a.own = (18.0 - 14.0 * shape) / n as f32;
    }
    let wave = |i: usize| sine((i as f32 + 0.5) / n as f32);
    let mut memory = FRESH;
    let scale = 0.72 / USUAL;
    let made: Vec<f32> = (0..n)
        .map(|i| {
            let x = setup.drive[0] * USUAL * wave(i);
            let y = match kind {
                TAPE | TUBE => setup.a.still(x),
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

/// A filter of two poles that gives low, high and what lies between at once, of both sides.
#[derive(Clone, Copy, Default, PartialEq)]
struct Cell([[f32; 2]; 2]);

impl Cell {
    #[inline]
    fn run(&mut self, g: f32, x: [f32; 2]) -> [[f32; 2]; 3] {
        const K: f32 = std::f32::consts::SQRT_2;
        let [first, second] = &mut self.0;
        let (mut low, mut mid, mut high) = ([0.0; 2], [0.0; 2], [0.0; 2]);
        for k in 0..2 {
            high[k] = (x[k] - (K + g) * first[k] - second[k]) / (1.0 + g * (g + K));
            mid[k] = g * high[k] + first[k];
            low[k] = g * mid[k] + second[k];
            first[k] = flush(2.0 * mid[k] - first[k]);
            second[k] = flush(2.0 * low[k] - second[k]);
        }
        [low, mid, high]
    }

    /// The turn of phase a [`Split`] makes, and nothing else.
    #[inline]
    fn turn(&mut self, g: f32, x: [f32; 2]) -> [f32; 2] {
        let [_, mid, _] = self.run(g, x);
        std::array::from_fn(|k| x[k] - 2.0 * std::f32::consts::SQRT_2 * mid[k])
    }

    /// Whether both sides remember the same.
    fn same(&self) -> bool {
        self.0.iter().all(|x| x[0] == x[1])
    }
}

/// Takes the sound apart at one pitch; both parts together are the sound again but for a turn of its phase.
#[derive(Clone, Copy, Default, PartialEq)]
struct Split([Cell; 3]);

impl Split {
    #[inline]
    fn run(&mut self, g: f32, x: [f32; 2]) -> [[f32; 2]; 2] {
        let [low, _, high] = self.0[0].run(g, x);
        [self.0[1].run(g, low)[0], self.0[2].run(g, high)[2]]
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
    fn rows(&mut self, [mut a, mut b]: [[f32; L]; 2]) -> [[f32; L]; 2] {
        // The breath keeps what fades from numbers that are slow to work with.
        let step = |c: f32, m: &mut [[f32; L]; 2], x: [f32; L]| -> [f32; L] {
            let [was, out] = *m;
            let y = std::array::from_fn(|k| (x[k] - out[k]) * c + was[k] + 1e-20);
            *m = [x, y];
            y
        };
        // The stages take turns: one for the one half, one for the other.
        let mut i = 0;
        while i < N {
            a = step(self.coefs[i], &mut self.memory[i], a);
            if i + 1 < N {
                b = step(self.coefs[i + 1], &mut self.memory[i + 1], b);
            }
            i += 2;
        }
        [a, b]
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
#[derive(Clone, Copy, PartialEq)]
struct Side {
    kinds: [Memory; 2],
    /// What takes out a height that stands still.
    still: f32,
}

impl Side {
    fn new() -> Self {
        Self {
            kinds: [FRESH; 2],
            still: 0.0,
        }
    }

    fn clear(&mut self) {
        (self.kinds, self.still) = ([FRESH; 2], 0.0);
    }
}

/// FEEDBACK: what the sound hears of itself, one turn of the key's pitch (an octave up) later, so that it sings along.
struct Ring {
    turns: [Vec<f32>; 2],
    at: usize,
    /// The turn's length in frames, as it is followed, and its goal.
    long: f32,
    goal: f32,
    /// The way back loses its highs and what stands still.
    poles: [f32; 2],
    memory: [[f32; 2]; 2],
    /// How loud the sound itself is: it sings as loud as it is played, and not alone.
    loud: [f32; 2],
    follows: (f32, f32),
}

impl Ring {
    fn new(rate: f32) -> Self {
        // Far below the keys: closer, it would pull the overtones out of tune.
        let poles = [pole(5300.0, rate), pole(8.0, rate)];
        let long = (rate / 40.0) as usize;
        let mut new = Self {
            turns: [vec![0.0; long], vec![0.0; long]],
            at: 0,
            long: 0.0,
            goal: 0.0,
            poles,
            memory: [[0.0; 2]; 2],
            loud: [0.0; 2],
            follows: (lag(0.004, rate), lag(0.15, rate)),
        };
        new.tune(220.0, rate);
        new.long = new.goal;
        new
    }

    fn tune(&mut self, key: f32, rate: f32) {
        let most = self.turns[0].len() as f32 - 3.0;
        let w = std::f32::consts::TAU * (2.0 * key).min(0.2 * rate) / rate;
        // What the two smoothers turn the phase by is part of the way round.
        let turn = |a: f32| (-(1.0 - a) * w.sin()).atan2(1.0 - (1.0 - a) * w.cos());
        let [a, b] = self.poles;
        let (re, im) = (1.0 - (1.0 - b) * w.cos(), (1.0 - b) * w.sin());
        // 1 - b / (re + i im)
        let size = re * re + im * im;
        let high = (b * im / size).atan2(1.0 - b * re / size);
        self.goal = ((std::f32::consts::TAU + turn(a) + high) / w).clamp(4.0, most);
    }

    fn clear(&mut self) {
        self.turns.iter_mut().for_each(|t| t.fill(0.0));
        (self.memory, self.loud, self.long) = ([[0.0; 2]; 2], [0.0; 2], self.goal);
    }

    #[inline]
    fn run(&mut self, x: [f32; 2], amount: f32) -> [f32; 2] {
        self.long += 0.002 * (self.goal - self.long);
        let n = self.turns[0].len();
        self.at = (self.at + 1) % n;
        let whole = self.long as usize;
        let rest = self.long - whole as f32;
        let back = 0.7 + 0.4 * amount;
        let [low, high] = self.poles;
        let [quick, slow] = &mut self.loud;
        let loud = follow(quick, slow, self.follows, x[0].abs().max(x[1].abs()));
        let sings = 0.7 * amount.sqrt() * (3.0 * loud).min(1.0);
        std::array::from_fn(|k| {
            let turn = &mut self.turns[k];
            let was = |d: usize| turn[(self.at + n - d) % n];
            let y = was(whole) + rest * (was(whole + 1) - was(whole));
            let [lows, still] = &mut self.memory[k];
            *lows = flush(*lows + low * (y - *lows));
            *still = flush(*still + high * (*lows - *still));
            let v = 1.3 * (1.5 * x[k] + back * (*lows - *still));
            turn[self.at] = soft(v.abs()).copysign(v) / 1.3;
            sings * y
        })
    }
}

/// `x` times `share` on top of `y`.
#[inline]
fn add<const L: usize>(y: &mut [[f32; L]; OVER], share: f32, x: &[[f32; L]; OVER]) {
    for (y, x) in y.as_flattened_mut().iter_mut().zip(x.as_flattened()) {
        *y += share * x;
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
    splits: [Split; 3],
    turns: [Cell; 2],
    /// Up: the whole sound of both sides, and the part of it that is bent; the upper half of that part ([`LOW_HIGH`]). Down.
    up_way: Way<4>,
    upper_way: Way<2>,
    down_way: Way<2>,
    /// What FEEDBACK adds, and its way up.
    ring: Ring,
    ring_way: Way<2>,
    /// The keys that sound, and the one it is tuned to.
    keys: u128,
    key: Option<u8>,
    steady: bool,
    /// Both sides are the same so far: then one is worked out.
    same: bool,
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
        Self::made(params, sample_rate, false)
    }

    /// With curves that stand still, for a voice whose sounds were made with them.
    pub(crate) fn steady(params: &[f32], sample_rate: f32) -> Self {
        Self::made(params, sample_rate, true)
    }

    fn made(params: &[f32], sample_rate: f32, steady: bool) -> Self {
        let params = taken(params);
        let mut new = Self {
            sample_rate,
            params,
            now: params,
            sides: [Side::new(), Side::new()],
            splits: Default::default(),
            turns: Default::default(),
            up_way: Way::new(),
            upper_way: Way::new(),
            down_way: Way::new(),
            ring: Ring::new(sample_rate),
            ring_way: Way::new(),
            keys: 0,
            key: None,
            steady,
            same: true,
            setup: Setup::default(),
            edges: edges(&params, sample_rate),
            tick: 0,
            up: 1.0,
            level: gain(2.0 * LEVEL_DB * params[LEVEL] - LEVEL_DB),
            mix: (1.0, 1.0),
            wet: 1.0,
            silent: 0,
        };
        new.numbers();
        new
    }

    /// The keys that sound on the track: RATE and FEEDBACK follow the newest one, the highest of a chord, and stay with
    /// the last.
    pub(crate) fn set_notes(&mut self, keys: u128) {
        let new = keys & !self.keys;
        let gone = self.key.is_some_and(|k| keys >> k & 1 == 0);
        self.keys = keys;
        let from = match (new != 0, gone) {
            (true, _) => new,
            (_, true) => keys,
            _ => return,
        };
        if from != 0 {
            self.key = Some(127 - from.leading_zeros() as u8);
            self.numbers();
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
        (self.splits, self.turns) = (Default::default(), Default::default());
        self.up_way.clear();
        self.upper_way.clear();
        self.down_way.clear();
        self.ring_way.clear();
        self.ring.clear();
    }

    fn numbers(&mut self) {
        let key = self
            .key
            .map(|k| 440.0 * 2.0_f32.powf((f32::from(k) - 69.0) / 12.0));
        let room = Room {
            rate: OVER as f32 * self.sample_rate,
            key,
            steady: self.steady,
        };
        self.setup = Setup::new(&self.now, room);
        self.ring.tune(key.unwrap_or(220.0), self.sample_rate);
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
        for i in [
            DRIVE, DRIVE_B, SHAPE, SKEW, BLEND, MIX, LEVEL, LOW, HIGH, FEEDBACK,
        ] {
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
            if self.now[FEEDBACK] > 0.0 && self.ring.loud[1] > 0.0 {
                self.ring.clear();
            }
            return (0.0, 0.0);
        } else {
            self.silent += 1;
        }
        if self.tick == 0 {
            self.work_out();
            self.tick = TICK;
            let mut cells = (self.splits.iter().flat_map(|s| &s.0)).chain(&self.turns);
            self.same = self.sides[0] == self.sides[1] && cells.all(Cell::same);
        }
        self.tick -= 1;
        self.wet += (self.mix.0 - self.wet) * 0.002;
        let s = self.setup;
        let [low, high, between] = self.edges;

        let sum = |a: [f32; 2], b: [f32; 2]| [a[0] + b[0], a[1] + b[1]];
        let [under, rest] = self.splits[0].run(low, [l, r]);
        let [mid, over] = self.splits[1].run(high, rest);
        let clean = sum(self.turns[0].turn(high, under), over);
        let (whole, mut part, above) = if s.route == LOW_HIGH {
            let [lower, upper] = self.splits[2].run(between, mid);
            let whole = sum(self.turns[1].turn(between, clean), lower);
            (sum(whole, upper), lower, upper)
        } else {
            (sum(clean, mid), mid, [0.0; 2])
        };
        // Where both sides hear the same, one stands for both.
        self.same &= l == r;
        let mono = self.same && s.route != MID_SIDE;
        let feedback = self.now[FEEDBACK];
        let sung = match feedback > 0.0 {
            true => {
                let ring = self.ring.run(sum(part, above), feedback);
                part[0] += ring[0];
                part[1] += ring[1];
                Some(self.ring_way.up(ring))
            }
            false => None,
        };
        let fast = self.up_way.up([whole[0], whole[1], part[0], part[1]]);
        let upper = match s.route {
            LOW_HIGH => self.upper_way.up(above),
            _ => [[0.0; 2]; OVER],
        };

        let [one, two] = &mut self.sides;
        let (a, b) = shares(s.blend);
        let [even_a, even_b, _] = s.even;
        // At 5 Hz: a wave that stands higher than it hangs is brought back to the middle.
        let slow = std::f32::consts::TAU * 5.0 / (OVER as f32 * self.sample_rate);
        let (mix, wet) = (self.now[MIX], self.wet);
        let level = self.level * self.up * self.mix.1;
        // What bending adds to each side's part. Kind by kind, all frames at once.
        let part = fast.map(|x| [x[2], x[3]]);
        let mut more = if s.route == MID_SIDE {
            let mid = part.map(|[l, r]| [0.5 * (l + r)]);
            let side = part.map(|[l, r]| [0.5 * (l - r)]);
            let (mut bent_mid, mut bent_side) = (mid, side);
            (s.a).through([&mut one.kinds[0]], s.drive[0], &mut bent_mid);
            (s.b).through([&mut two.kinds[1]], s.drive[1], &mut bent_side);
            std::array::from_fn(|i| {
                let mid = a * (even_a * bent_mid[i][0] - mid[i][0]);
                let side = b * (even_b * bent_side[i][0] - side[i][0]);
                [mid + side, mid - side]
            })
        } else if mono {
            let (part, upper) = (part.map(|x| [x[0]]), upper.map(|x| [x[0]]));
            s.bent([&mut one.kinds], part, upper).map(|[x]| [x, x])
        } else {
            s.bent([&mut one.kinds, &mut two.kinds], part, upper)
        };
        if let Some(sung) = &sung {
            for (more, sung) in more.iter_mut().zip(sung) {
                more[0] += sung[0];
                more[1] += sung[1];
            }
        }
        let mut out = [[0.0; 2]; OVER];
        let mut still = [one.still, two.still];
        for (i, out) in out.iter_mut().enumerate() {
            for k in 0..2 {
                let (dry, more) = (fast[i][k], more[i][k]);
                still[k] = flush(still[k] + slow * (more - still[k]));
                let made = level * (dry + mix * (more - still[k]));
                out[k] = dry + wet * (made - dry);
            }
        }
        [one.still, two.still] = still;
        if mono {
            self.sides[1] = self.sides[0];
        }
        self.down_way.down(&out).into()
    }
}

#[cfg(test)]
mod tests;
