//! The nine rooms of ROOM ONE ([`super::RoomOneState`]).
//!
//! Six of them are sixteen lines that feed each other behind four diffusers a side. SPRING is a wire that passes its highs
//! later than its lows. GATED and REVERSE are no rooms at all but a dense row of taps, flat and cut off, or rising.
//!
//! All of them come out about as loud whatever LENGTH says, so that LENGTH is only a length.

use std::f32::consts::{PI, TAU};

use super::{
    BACKWARDS, BRIGHT, CLEAR, DISTANCE, Dice, GATED, KIND, KINDS, LENGTH, MOTION, PARAMS, Pole,
    Ring, SHIMMER, SPRING, pole, secs, step,
};
use crate::biquad::flush;

const LINES: usize = 16;
/// Their lengths at 44.1 kHz and SIZE 1, primes or nearly.
const BASE: [f32; LINES] = [
    1009.0, 1153.0, 1327.0, 1483.0, 1657.0, 1831.0, 2011.0, 2203.0, 2399.0, 2617.0, 2843.0, 3067.0,
    3301.0, 3547.0, 3821.0, 4099.0,
];
const DIFFUSE: [[f32; 4]; 2] = [[142.0, 379.0, 107.0, 277.0], [151.0, 397.0, 113.0, 293.0]];
/// The first walls: how late in ms, and how loud.
const EARLY: [[(f32, f32); 5]; 2] = [
    [
        (3.1, 0.8),
        (7.9, -0.62),
        (13.3, 0.5),
        (19.9, 0.41),
        (28.7, -0.3),
    ],
    [
        (4.3, 0.76),
        (9.7, 0.58),
        (12.1, -0.52),
        (22.3, -0.38),
        (26.9, 0.33),
    ],
];
/// What makes a room its kind.
struct Make {
    size: f32,
    /// How much its highs fall, against BRIGHT.
    bright: f32,
    /// How thick it is from the start.
    dense: f32,
    /// How far the diffusers reach.
    soft: f32,
    motion: f32,
    /// How much the first walls are heard.
    early: f32,
    trim: f32,
}
const fn make(
    size: f32,
    bright: f32,
    dense: f32,
    soft: f32,
    motion: f32,
    early: f32,
    trim: f32,
) -> Make {
    Make {
        size,
        bright,
        dense,
        soft,
        motion,
        early,
        trim,
    }
}
const MAKES: [Make; KINDS.len()] = [
    make(0.42, 0.9, 0.6, 0.7, 0.5, 1.0, 0.55),
    make(0.68, 1.1, 0.62, 0.9, 0.5, 0.7, 0.62),
    make(0.75, 1.7, 0.7, 0.6, 0.7, 0.0, 0.7),
    make(1.4, 0.8, 0.62, 1.2, 1.0, 0.6, 1.0),
    make(1.0, 1.0, 0.6, 1.0, 0.6, 0.0, 0.7),
    make(1.7, 0.7, 0.74, 3.2, 2.4, 0.0, 1.5),
    make(1.4, 1.2, 0.7, 2.4, 1.6, 0.0, 1.2),
    make(1.0, 1.2, 0.62, 1.4, 0.5, 0.0, 1.1),
    make(1.0, 1.2, 0.62, 1.4, 0.5, 0.0, 1.1),
];
const SPRINGS: usize = 2;
const COILS: usize = 28;
const TAPS: usize = 40;

#[derive(Clone, Copy)]
struct Taps {
    at: [[u32; TAPS]; 2],
    by: [[f32; TAPS]; 2],
}

pub(super) struct Hall {
    rate: f32,
    kind: usize,
    /// The knobs as they glide, LENGTH … CLEAR.
    heard: [f32; 5],
    /// A new kind comes when the one before is gone.
    there: f32,
    leaving: bool,
    pre: [Ring; 2],
    blur: [Ring; 8],
    lines: [Ring; LINES],
    damp: [Pole; LINES],
    floor: [Pole; LINES],
    long: [f32; LINES],
    fall: [f32; LINES],
    sway: [f32; LINES],
    sway_by: [f32; LINES],
    turn: f32,
    lo: [Pole; 2],
    hi: [Pole; 2],
    /// The poles' numbers: the lines' highs and lows, what comes in, low and high.
    a: [f32; 4],
    late: f32,
    late_to: f32,
    even: f32,
    early: f32,
    /// SHIMMER: what it plays an octave up.
    up: Ring,
    slide: f32,
    lift: f32,
    lift_low: Pole,
    lift_high: Pole,
    spring: [[Ring; SPRINGS]; 2],
    coil: [[[[f32; 4]; COILS]; SPRINGS]; 2],
    spring_pole: [[Pole; 2]; 2],
    /// Two rows of taps, so that a new one can fade in.
    taps: [Taps; 2],
    blend: f32,
    tapped: f32,
    env: f32,
    peak: f32,
}

impl Hall {
    pub fn new(rate: f32) -> Self {
        let part = rate / 44_100.0;
        let far = |k: usize| (BASE[k] * 1.7 * part) as usize + 200;
        let mut new = Self {
            rate,
            kind: 0,
            heard: [0.5; 5],
            there: 1.0,
            leaving: false,
            pre: std::array::from_fn(|_| Ring::new((2.2 * rate) as usize)),
            blur: std::array::from_fn(|k| {
                Ring::new((DIFFUSE[k / 4][k % 4] * 3.4 * part) as usize + 8)
            }),
            lines: std::array::from_fn(|k| Ring::new(far(k))),
            damp: Default::default(),
            floor: Default::default(),
            long: [1.0; LINES],
            fall: [0.0; LINES],
            sway: [0.0; LINES],
            sway_by: [0.0; LINES],
            turn: 0.0,
            lo: Default::default(),
            hi: Default::default(),
            a: [0.0; 4],
            late: 1.0,
            late_to: 1.0,
            even: 1.0,
            early: 0.0,
            up: Ring::new((0.2 * rate) as usize),
            slide: 0.0,
            lift: 0.0,
            lift_low: Pole::default(),
            lift_high: Pole::default(),
            spring: std::array::from_fn(|_| {
                std::array::from_fn(|_| Ring::new((0.08 * rate) as usize))
            }),
            coil: [[[[0.0; 4]; COILS]; SPRINGS]; 2],
            spring_pole: Default::default(),
            taps: [Taps {
                at: [[1; TAPS]; 2],
                by: [[0.0; TAPS]; 2],
            }; 2],
            blend: 1.0,
            tapped: -1.0,
            env: 0.0,
            peak: 1e-9,
        };
        new.work_out();
        new
    }

    pub fn clear(&mut self) {
        self.pre.iter_mut().for_each(Ring::clear);
        self.blur.iter_mut().for_each(Ring::clear);
        self.lines.iter_mut().for_each(Ring::clear);
        self.up.clear();
        self.spring.iter_mut().flatten().for_each(Ring::clear);
        self.coil = [[[[0.0; 4]; COILS]; SPRINGS]; 2];
        self.spring_pole = Default::default();
        (self.damp, self.floor) = (Default::default(), Default::default());
        (self.lo, self.hi) = (Default::default(), Default::default());
        (self.lift_low, self.lift_high) = (Pole::default(), Pole::default());
        (self.env, self.peak) = (0.0, 1e-9);
    }

    /// Every few samples.
    pub fn set(&mut self, p: &[f32; PARAMS], fresh: bool) {
        let kind = step(p[KIND], KINDS.len());
        let to = [p[LENGTH], p[DISTANCE], p[BRIGHT], p[MOTION], p[CLEAR]];
        self.leaving = kind != self.kind && !fresh && self.there > 0.0;
        let mut moved = false;
        if kind != self.kind && !self.leaving {
            self.kind = kind;
            self.heard = to;
            self.tapped = -1.0;
            self.clear();
            moved = true;
        }
        for (h, v) in self.heard.iter_mut().zip(to) {
            if *h != v {
                *h = if fresh || (*h - v).abs() < 1e-4 {
                    v
                } else {
                    *h + 0.04 * (v - *h)
                };
                moved = true;
            }
        }
        if moved {
            self.work_out();
        }
        if fresh {
            self.late = self.late_to;
        }
        // Setting the same knobs again must not move it on: only the clock does.
        if !fresh && !matches!(self.kind, SPRING | GATED | BACKWARDS) {
            let every = super::CONTROL as f32;
            self.turn = (self.turn + every / self.rate) % 1000.0;
            let deep = self.rate / 44_100.0 * 9.0 * self.heard[3] * MAKES[self.kind].motion;
            for k in 0..LINES {
                let v = TAU * self.turn * (0.31 + 0.057 * k as f32) + 1.9 * k as f32;
                let to = 1.0 + deep * (1.0 + v.sin());
                self.sway_by[k] = (to - self.sway[k]) / every;
            }
        }
    }

    /// The knobs in numbers.
    fn work_out(&mut self) {
        let [length, far, bright, _, clear] = self.heard;
        let rate = self.rate;
        let make = &MAKES[self.kind];
        let long = secs(self.kind, length);
        for (k, base) in BASE.into_iter().enumerate() {
            self.long[k] = base * make.size * rate / 44_100.0;
            self.fall[k] = 10.0_f32.powf(-3.0 * self.long[k] / rate / long);
        }
        let highs = 1700.0 * 7.5_f32.powf(bright) * make.bright;
        self.a = [
            pole(highs, rate),
            pole(45.0, rate),
            // CLEAR keeps the mud out.
            pole(70.0 * 8.0_f32.powf(clear), rate),
            // Far away the highs are lost on the way.
            pole(18_000.0 * 0.3_f32.powf(far), rate),
        ];
        // Near, the walls answer later than the sound, and stand apart from it.
        self.late_to = rate * (0.004 + 0.034 * (1.0 - far));
        self.early = 0.7 * (1.0 - far) * make.early;
        self.even = 0.42 * make.trim / long.max(0.3).powf(0.38);
        let round = self.fall.iter().map(|g| g * g).sum::<f32>() / LINES as f32;
        self.lift = 0.5 * (1.0 - round).max(0.0).sqrt();
        if matches!(self.kind, GATED | BACKWARDS)
            && (self.tapped - length).abs() > 0.004
            && (self.blend >= 1.0 || self.tapped < 0.0)
        {
            self.blend = if self.tapped < 0.0 { 1.0 } else { 0.0 };
            self.tapped = length;
            self.taps[0] = self.taps[1];
            self.taps[1] = self.row(long);
        }
    }

    /// The taps over `long` seconds.
    fn row(&mut self, long: f32) -> Taps {
        let mut new = self.taps[1];
        for s in 0..2 {
            // The same every time, so that a turned LENGTH only stretches it.
            let mut dice = [Dice(0x3f1d_77a1), Dice(0x7a51_0c2b)][s];
            let mut power = 0.0;
            for k in 0..TAPS {
                let t = (k as f32 + dice.next()) / TAPS as f32;
                let sign = if dice.next() < 0.5 { -1.0 } else { 1.0 };
                let loud = if self.kind == GATED {
                    // Even, then shut.
                    1.0 - 0.35 * t
                } else {
                    (4.2 * (t - 1.0)).exp()
                };
                new.at[s][k] = (1.0 + t * long * self.rate) as u32;
                new.by[s][k] = sign * loud;
                power += loud * loud;
            }
            let even = 1.0 / power.sqrt();
            new.by[s].iter_mut().for_each(|v| *v *= even);
        }
        new
    }

    /// One sample of the room around `x`; `still`: nothing more comes in and nothing goes.
    pub fn go(&mut self, x: [f32; 2], still: bool) -> [f32; 2] {
        let fade = 1.0 / (0.02 * self.rate);
        let to = f32::from(!self.leaving);
        self.there = (self.there + (to - self.there).clamp(-fade, fade)).clamp(0.0, 1.0);
        self.late += 0.0004 * (self.late_to - self.late);
        let make = &MAKES[self.kind];
        let part = self.rate / 44_100.0 * make.soft;
        let row = matches!(self.kind, GATED | BACKWARDS);

        let mut into = [0.0; 2];
        let mut out = [0.0; 2];
        for s in 0..2 {
            let v = self.lo[s].high(x[s], self.a[2]);
            let v = self.hi[s].low(v, self.a[3]);
            let mut v = if row {
                v
            } else {
                self.pre[s].push(v);
                if self.early > 0.0 {
                    for (ms, loud) in EARLY[s] {
                        // A bigger room, farther walls.
                        let age = ms * make.size * 0.0015 * self.rate;
                        out[s] += self.early * loud * self.pre[s].whole(1 + age as usize);
                    }
                }
                self.pre[s].line(self.late)
            };
            for (ring, long) in self.blur[4 * s..].iter_mut().zip(DIFFUSE[s]) {
                let late = ring.whole((long * part) as usize);
                let new = v - make.dense * late;
                ring.push(new);
                v = late + make.dense * new;
            }
            into[s] = v;
        }
        let tail = match self.kind {
            GATED | BACKWARDS => self.row_of_taps(into),
            SPRING => self.springs(into),
            _ => self.lines(into, still),
        };
        // CLEAR also holds the tail back a little while the sound itself is there.
        let now = 0.5 * (x[0] * x[0] + x[1] * x[1]);
        let quick = if now > self.env { 0.01 } else { 0.0003 };
        self.env = flush(self.env + quick * (now - self.env));
        self.peak = (self.peak * (1.0 - 0.5 / self.rate))
            .max(self.env)
            .max(1e-10);
        let hide = 1.0 - 0.55 * self.heard[4] * (self.env / self.peak).sqrt();
        let loud = hide * self.there;
        std::array::from_fn(|s| (out[s] + tail[s]) * loud)
    }

    fn lines(&mut self, into: [f32; 2], still: bool) -> [f32; 2] {
        let mut m = [0.0; LINES];
        for (k, m) in m.iter_mut().enumerate() {
            self.sway[k] += self.sway_by[k];
            let v = self.lines[k].line(self.long[k] + self.sway[k]);
            *m = if still {
                v
            } else {
                let v = self.damp[k].low(v, self.a[0]);
                self.floor[k].high(v, self.a[1]) * self.fall[k]
            };
        }
        let mut y = [0.0; 2];
        for k in 0..LINES {
            y[k % 2] += if (k / 2) % 2 == 0 { m[k] } else { -m[k] };
        }
        // Each hears all the others.
        let mut step = 1;
        while step < LINES {
            for a in 0..LINES {
                if a & step == 0 {
                    let (p, q) = (m[a], m[a | step]);
                    (m[a], m[a | step]) = (p + q, p - q);
                }
            }
            step *= 2;
        }
        let mut into = if still { [0.0; 2] } else { into };
        if self.kind == SHIMMER && !still {
            // The room itself an octave up, back into the room.
            let one = 0.25 * (y[0] + y[1]);
            let one = self.lift_high.high(one, pole(250.0, self.rate));
            self.up
                .push(self.lift_low.low(one, pole(5000.0, self.rate)));
            let long = 0.11 * self.rate;
            self.slide = (self.slide + 1.0 / long).fract();
            let mut v = 0.0;
            for o in [0.0, 0.5] {
                let t = (self.slide + o).fract();
                let w = (PI * t).sin();
                v += w * w * self.up.line(2.0 + (1.0 - t) * long);
            }
            let v = v * self.lift;
            into = [into[0] + v, into[1] - v];
        }
        for k in 0..LINES {
            let feed = into[k % 2] * if k % 4 < 2 { 1.0 } else { -1.0 };
            self.lines[k].push(0.25 * m[k] + feed);
        }
        y.map(|v| v * self.even)
    }

    fn springs(&mut self, into: [f32; 2]) -> [f32; 2] {
        let long = secs(SPRING, self.heard[0]);
        let mut y = [0.0; 2];
        for s in 0..2 {
            for k in 0..SPRINGS {
                let wait = [[0.0371, 0.0473], [0.0397, 0.0451]][s][k];
                let sway = 1.0 + 0.004 * self.heard[3] * (TAU * 0.9 * self.turn + k as f32).sin();
                let mut v = self.spring[s][k].line(wait * sway * self.rate);
                // Through the coils, the highs last.
                let a = 0.62;
                for z in &mut self.coil[s][k] {
                    let out = a * v + z[3];
                    *z = [flush(v - a * out), z[0], z[1], z[2]];
                    v = out;
                }
                let loss = 10.0_f32.powf(-3.0 * (wait + 0.012) / long);
                let v = self.spring_pole[s][k].low(v, self.a[0].min(0.55));
                self.spring[s][k].push(into[s] - loss * v);
                y[s] += v;
            }
        }
        self.turn = (self.turn + 1.0 / self.rate) % 1000.0;
        y.map(|v| v * self.even * 2.1)
    }

    fn row_of_taps(&mut self, into: [f32; 2]) -> [f32; 2] {
        self.blend = (self.blend + 1.0 / (0.03 * self.rate)).min(1.0);
        std::array::from_fn(|s| {
            self.pre[s].push(into[s]);
            let ring = &self.pre[s];
            let sum = |t: &Taps| -> f32 {
                (t.at[s].iter().zip(&t.by[s]))
                    .map(|(&at, by)| by * ring.whole(at as usize))
                    .sum()
            };
            let new = sum(&self.taps[1]);
            let y = if self.blend < 1.0 {
                let old = sum(&self.taps[0]);
                old + self.blend * (new - old)
            } else {
                new
            };
            MAKES[self.kind].trim * self.damp[s].low(y, self.a[0].max(0.25))
        })
    }
}
