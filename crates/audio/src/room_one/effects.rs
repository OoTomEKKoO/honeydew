//! What happens to the echoes ([`super::RoomOneState`]): twelve effects, two of them at a time.
//!
//! Four of them play the echoes in another order: they read the line, and since an echo has long been in it when it is
//! heard, they may read on ahead. That is why none of them is late. The others change the sound that comes by.

use std::f32::consts::{PI, TAU};

use super::{
    BLUR, BUILD, CHORUS, COUNTS, CRUSH, Cut, DICE, Dice, FILTER, GRAINS, OFF, PARTS, PHASER, PITCH,
    Pole, REVERSE, Ring, SECOND, SHIFT, STEPS, STUTTER, Svf, TAPE, TUBE, TURNS, gain, pole, step,
};
use crate::biquad::flush;

const GRAIN_COUNT: usize = 4;
/// Two all-pass chains a quarter turn apart (Niemitalo's).
const TURNED: [[f32; 4]; 2] = [
    [0.692_387_8, 0.936_065_4, 0.988_229_5, 0.998_748_8],
    [0.402_192_1, 0.856_171_1, 0.972_291, 0.995_288_5],
];

#[derive(Clone, Copy, Default)]
struct Grain {
    /// How far it is, 0 … 1, and a sample's part of it.
    at: f32,
    by: f32,
    /// Where it reads, beside where the echo is, in samples, and how much that moves with a sample.
    off: f32,
    run: f32,
    side: [f32; 2],
    window: f32,
}

/// One effect.
pub(super) struct Slot {
    rate: f32,
    kind: usize,
    when: usize,
    knobs: [f32; 3],
    /// The knobs as they glide.
    heard: [f32; 3],
    /// How much of it is there now, and what for: an echo it leaves out, or a new effect.
    on: f32,
    takes: bool,
    dice: Dice,
    roll: f32,
    phase: f32,
    ring: [Ring; 2],
    blur: [Ring; 8],
    poles: [[Pole; 2]; 3],
    filters: [Svf; 2],
    cut: Cut,
    all: [[f32; 2]; 6],
    all_a: [f32; 2],
    back: [f32; 2],
    turned: [[[[f32; 4]; 4]; 2]; 2],
    late: [f32; 2],
    held: [f32; 2],
    keep: f32,
    was: [f32; 2],
    is: [f32; 2],
    before: [(f64, f64); 2],
    /// PITCH's place in its window.
    slide: f32,
    grains: [Grain; GRAIN_COUNT],
    a: [f32; 4],
    turn: f32,
    drop: f32,
}

impl Slot {
    pub fn new(rate: f32, seed: u32) -> Self {
        Self {
            rate,
            kind: OFF,
            when: 0,
            knobs: [0.5; 3],
            heard: [0.5; 3],
            on: 0.0,
            takes: true,
            dice: Dice(seed),
            roll: 0.0,
            phase: 0.0,
            ring: std::array::from_fn(|_| Ring::new((0.06 * rate) as usize)),
            blur: std::array::from_fn(|_| Ring::new((0.11 * rate) as usize)),
            poles: Default::default(),
            filters: Default::default(),
            cut: Cut::default(),
            all: Default::default(),
            all_a: [0.0; 2],
            back: [0.0; 2],
            turned: Default::default(),
            late: [0.0; 2],
            held: [0.0; 2],
            keep: 0.0,
            was: [1e-8; 2],
            is: [1e-8; 2],
            before: Default::default(),
            slide: 0.0,
            grains: Default::default(),
            a: [0.0; 4],
            turn: 0.0,
            drop: 1.0,
        }
    }

    pub fn clear(&mut self) {
        self.ring.iter_mut().for_each(Ring::clear);
        self.blur.iter_mut().for_each(Ring::clear);
        self.poles = Default::default();
        self.filters = Default::default();
        self.all = Default::default();
        self.back = [0.0; 2];
        self.turned = Default::default();
        self.late = [0.0; 2];
        (self.held, self.keep) = ([0.0; 2], 0.0);
        (self.was, self.is) = ([1e-8; 2], [1e-8; 2]);
        self.before = Default::default();
        self.grains = Default::default();
        self.drop = 1.0;
    }

    /// Its five params. Another effect comes when the one before is gone.
    pub fn set(&mut self, p: &[f32], fresh: bool) {
        let kind = step(p[0], super::EFFECTS.len());
        if kind != self.kind && (fresh || self.on <= 0.0) {
            self.kind = kind;
            self.heard = [p[1], p[2], p[3]];
            self.clear();
        }
        if kind != self.kind {
            self.knobs[2] = -1.0;
            return;
        }
        self.knobs = [p[1], p[2], p[3]];
        self.when = step(p[4], super::WHENS.len());
        if fresh {
            self.heard = self.knobs;
        }
    }

    fn there(&self) -> bool {
        self.kind != OFF && self.on > 0.0
    }

    /// Whether what goes round goes through it.
    pub fn builds(&self) -> bool {
        self.kind != OFF && self.when == BUILD
    }

    fn cuts(&self) -> bool {
        matches!(self.kind, PITCH | REVERSE | GRAINS | STUTTER)
    }

    /// A new echo: whether it takes this one, and how the dice fell.
    pub fn new_echo(&mut self, count: i64) {
        self.roll = self.dice.next();
        self.takes = match self.when {
            SECOND => count.rem_euclid(2) == 0,
            DICE => self.dice.next() < 0.6,
            _ => true,
        };
    }

    /// Every few samples: the knobs glide, and what sways sways. `clock` counts echoes.
    pub fn control(&mut self, clock: f32) {
        let every = super::CONTROL as f32;
        let gone = self.knobs[2] < 0.0;
        if !gone {
            for (h, k) in self.heard.iter_mut().zip(self.knobs) {
                *h += 0.05 * (k - *h);
            }
        }
        let to = f32::from(self.kind != OFF && self.takes && !gone);
        let by = every / (0.006 * self.rate);
        self.on = (self.on + (to - self.on).clamp(-by, by)).clamp(0.0, 1.0);
        let [a, b, c] = self.heard;
        let rate = self.rate;
        let sway = |hz: f32, turn: f32| (turn + hz * every / rate).fract();
        match self.kind {
            TUBE => {
                self.a[0] = gain(4.0 + 32.0 * a);
                self.a[1] = pole(700.0 * 25.0_f32.powf(b), rate);
            }
            TAPE => {
                self.turn = (self.turn + every / rate) % 100.0;
                let t = TAU * self.turn;
                let sway = 0.5 + 0.32 * (0.7 * t).sin() + 0.12 * (1.9 * t).sin();
                self.a[0] = 2.0 + rate * a * a * (0.011 * sway + 0.0004 * (7.0 * t).sin());
                self.a[1] = pole(15_000.0 * 0.11_f32.powf(b), rate);
                self.a[2] = pole(25.0 * 14.0_f32.powf(b), rate);
                // Now and then a worn place.
                if self.dice.next() < 0.004 * b {
                    self.a[3] = 1.0 - 0.75 * b * self.dice.next();
                } else if self.dice.next() < 0.06 {
                    self.a[3] = 1.0;
                }
            }
            FILTER => {
                let turns = TURNS[step(self.knobs[1], TURNS.len())];
                // Open on the beat.
                let shut = 0.5 - 0.5 * (TAU * (clock * turns).fract()).cos();
                let hz = 13_000.0 * 2.0_f32.powf(-6.6 * a * shut);
                self.cut = Cut::new(hz, 0.6 + 7.0 * c * c, rate);
            }
            CHORUS | PHASER => {
                self.turn = sway(0.06 * 80.0_f32.powf(b), self.turn);
                for s in 0..2 {
                    let v = (TAU * (self.turn + 0.25 * s as f32)).sin();
                    if self.kind == CHORUS {
                        self.a[s] = rate * (0.011 + 0.0065 * a * v);
                        let w = (TAU * (self.turn + 0.5 + 0.25 * s as f32)).sin();
                        self.a[2 + s] = rate * (0.017 + 0.0065 * a * w);
                    } else {
                        let hz = 750.0 * 2.0_f32.powf(2.6 * a * v);
                        let t = (PI * hz / rate).tan();
                        self.all_a[s] = (t - 1.0) / (t + 1.0);
                    }
                }
            }
            SHIFT => {
                let hz = 900.0 * a * a * a + 2.0 * a;
                self.a[0] = hz / rate;
                self.a[1] = hz * (1.0 - 2.0 * b) / rate;
            }
            CRUSH => {
                self.a[0] = 2.0_f32.powf(6.5 - 5.3 * a);
                self.a[1] = 1.0 / (1.0 + 45.0 * b * b * rate / 48_000.0);
            }
            _ => {}
        }
    }

    /// How much of it is mixed in.
    fn wet(&self) -> f32 {
        let mix = match self.kind {
            FILTER | PHASER => 1.0,
            _ => self.heard[2],
        };
        self.on * mix
    }

    /// One sample on, for those that read the line.
    fn go_on(&mut self, (part, time): (f32, f32)) {
        self.phase = part;
        match self.kind {
            PITCH => {
                let mut to = (2.0 * self.knobs[0] - 1.0) * STEPS;
                to = to.round();
                if self.when == DICE && self.roll > 0.66 {
                    to = -to;
                }
                let glide = 0.8 * self.heard[1];
                if part < glide {
                    let t = part / glide;
                    to *= t * t * (3.0 - 2.0 * t);
                }
                let by = 2.0_f32.powf(to / 12.0) - 1.0;
                self.slide = (self.slide + by / self.window()).rem_euclid(1.0);
                // As played, it comes from the middle of one window alone.
                if to.abs() < 0.01 {
                    self.slide += 0.0005 * (0.5 - self.slide);
                }
            }
            GRAINS => {
                let long = self.rate * 0.012 * 16.0_f32.powf(self.heard[0]);
                let spray = self.heard[1];
                for k in 0..GRAIN_COUNT {
                    let g = &mut self.grains[k];
                    g.at += g.by;
                    if g.at >= 1.0 || g.by == 0.0 {
                        let fresh = g.by == 0.0;
                        let r = [(); 4].map(|_| self.dice.next());
                        // One after the other from the start on, not all at once.
                        g.at = if fresh {
                            k as f32 / GRAIN_COUNT as f32
                        } else {
                            0.0
                        };
                        g.by = 1.0 / (long * (1.0 + 0.4 * spray * (r[0] - 0.5)));
                        g.off = (r[1] - 0.5) * spray * (0.9 * time).min(0.3 * self.rate);
                        g.run = if r[2] < 0.35 * spray { 1.0 } else { 0.0 };
                        let pan = spray * (2.0 * r[3] - 1.0);
                        g.side = [1.0 - pan.max(0.0), 1.0 + pan.min(0.0)];
                    }
                    g.off += g.run;
                    let s = (PI * g.at).sin();
                    // On top of each other they add up, scattered they do not.
                    g.window = (0.5 + 0.42 * spray.sqrt()) * s * s;
                }
            }
            _ => {}
        }
    }

    fn window(&self) -> f32 {
        0.064 * self.rate
    }

    /// Side `c` at place `q` of the running echo, as this one plays it; `read` is the echo itself.
    fn read(&self, c: usize, read: &dyn Fn(f32) -> f32, q: f32, time: f32, seam: f32) -> f32 {
        let wet = self.wet() * if self.kind == PITCH { 1.0 } else { seam };
        if wet <= 0.0 {
            return read(q);
        }
        // A fade at both ends of a piece, in samples.
        let edges = |at: f32, long: f32, up: f32, down: f32| {
            (at / up.max(1.0))
                .min((long - at) / down.max(1.0))
                .clamp(0.0, 1.0)
        };
        let ms = 0.001 * self.rate;
        let new = match self.kind {
            PITCH => {
                let long = self.window();
                let mut y = 0.0;
                for o in [0.0, 0.5] {
                    let t = (self.slide + o).fract();
                    let w = (PI * t).sin();
                    y += w * w * read(q + (t - 0.5) * long);
                }
                y
            }
            GRAINS => {
                let mut y = 0.0;
                for g in self.grains {
                    y += g.window * g.side[c] * read(q + g.off);
                }
                y
            }
            REVERSE => {
                let part = if self.when == DICE {
                    self.roll
                } else {
                    self.knobs[0]
                };
                let long = time * PARTS[step(part, PARTS.len())];
                let first = (q / long).floor() * long;
                let at = q - first;
                // It swells: that is what makes it sound backwards.
                // Going round it would swell again and again, until nothing is left of the hits.
                let fade = if self.when == BUILD { 0.06 } else { 0.9 };
                let up = (0.03 + fade * self.heard[1]) * long;
                read(first + long - at) * edges(at, long, up, (4.0 * ms).min(0.2 * long))
            }
            STUTTER => {
                let n = if self.when == DICE {
                    COUNTS[(self.roll * COUNTS.len() as f32) as usize % COUNTS.len()]
                } else {
                    COUNTS[step(self.knobs[0], COUNTS.len())]
                };
                // Each shorter than the one before, by SHORT.
                let less = 1.0 - 0.4 * self.heard[1];
                let whole = if less > 0.999 {
                    n as f32
                } else {
                    (1.0 - less.powi(n as i32)) / (1.0 - less)
                };
                let (mut first, mut long) = (0.0, time / whole);
                for _ in 1..n {
                    if q < first + long {
                        break;
                    }
                    first += long;
                    long *= less;
                }
                let at = q - first;
                0.85 * read(at) * edges(at, long, 0.7 * ms, (5.0 * ms).min(0.3 * long))
            }
            _ => return read(q),
        };
        let old = read(q);
        if matches!(self.kind, PITCH | GRAINS) {
            return apart(old, new, wet);
        }
        old + wet * (new - old)
    }

    /// The echo `x` after it; `part` of the way through, TIME `time` samples.
    pub fn go(&mut self, x: [f32; 2], (part, time): (f32, f32)) -> [f32; 2] {
        if self.cuts() {
            self.go_on((part, time));
            return x;
        }
        if !self.there() {
            return x;
        }
        let wet = self.wet();
        let mut y = x;
        let c = self.heard[2];
        match self.kind {
            TUBE => {
                for s in 0..2 {
                    // The curve's area, not its height, between two samples: no false tones.
                    let v = f64::from(self.a[0] * x[s]) + 0.25;
                    let area = |v: f64| v.abs() + (-2.0 * v.abs()).exp().ln_1p();
                    let (last, was) = self.before[s];
                    let now = area(v);
                    let bent = if (v - last).abs() < 1e-3 {
                        (0.5 * (v + last)).tanh()
                    } else {
                        (now - was) / (v - last)
                    };
                    self.before[s] = (v, now);
                    let bent = self.poles[0][s].high(bent as f32, pole(18.0, self.rate));
                    y[s] = self.as_loud(s, x[s], bent);
                    y[s] = self.poles[1][s].low(y[s], self.a[1]);
                }
            }
            TAPE => {
                self.keep += 0.002 * (self.a[0] - self.keep);
                self.drop += 0.003 * (self.a[3].clamp(0.2, 1.0) - self.drop);
                for s in 0..2 {
                    self.ring[s].push(x[s]);
                    let v = self.ring[s].at(self.keep + 1.0);
                    let v = self.poles[0][s].low(v, self.a[1]);
                    let v = self.poles[1][s].high(v, self.a[2]);
                    y[s] = super::press(v, 0.3 + 0.7 * self.heard[1], 0.0) * self.drop;
                }
            }
            FILTER => {
                for s in 0..2 {
                    y[s] = self.filters[s].go(x[s], self.cut).0;
                }
            }
            CHORUS => {
                for s in 0..2 {
                    self.ring[s].push(x[s]);
                    y[s] = 0.7 * (self.ring[s].line(self.a[s]) + self.ring[s].line(self.a[2 + s]));
                    // Beside the echo, not in its place.
                    y[s] = x[s] * 0.75 + 0.75 * y[s];
                }
            }
            PHASER => {
                for s in 0..2 {
                    let a = self.all_a[s];
                    let mut v = x[s] + 0.8 * c * self.back[s];
                    for z in &mut self.all {
                        let out = a * v + z[s];
                        z[s] = flush(v - a * out);
                        v = out;
                    }
                    self.back[s] = v.clamp(-4.0, 4.0);
                    y[s] = 0.7 * (x[s] + v);
                }
            }
            SHIFT => {
                for s in 0..2 {
                    self.late[s] = (self.late[s] + self.a[s]).rem_euclid(1.0);
                    let two: [f32; 2] = std::array::from_fn(|k| {
                        let mut v = x[s];
                        for (a, z) in TURNED[k].iter().zip(&mut self.turned[s][k]) {
                            let a = a * a;
                            let out = a * (v + z[3]) - z[1];
                            *z = [v, z[0], out, z[2]].map(flush);
                            // y[n] = a (x[n] + y[n-2]) - x[n-2]
                            v = out;
                        }
                        v
                    });
                    // The first chain a sample late.
                    let late = std::mem::replace(&mut self.held[s], two[0]);
                    let (sin, cos) = (TAU * self.late[s]).sin_cos();
                    y[s] = late * cos + two[1] * sin;
                }
            }
            CRUSH => {
                self.keep += self.a[1];
                let new = self.keep >= 1.0;
                if new {
                    self.keep -= 1.0;
                }
                for s in 0..2 {
                    let loud = 0.004 * (x[s] * x[s] - self.back[s]);
                    self.back[s] = flush(self.back[s] + loud).max(0.0);
                    if new {
                        // Coarse against how loud it is, not against the digital full.
                        let top = 2.5 * self.back[s].sqrt() + 1e-5;
                        let n = self.a[0];
                        self.held[s] = ((x[s] / top * n).round() / n * top).clamp(-top, top);
                    }
                    y[s] = self.as_loud(s, x[s], self.held[s]);
                }
            }
            BLUR => {
                let size = 0.12 + 0.88 * self.heard[0];
                let much = 0.35 + 0.37 * self.heard[1];
                let long = [
                    [0.0231, 0.0377, 0.0592, 0.0911],
                    [0.0257, 0.0349, 0.0633, 0.0869],
                ];
                for s in 0..2 {
                    let mut v = x[s];
                    for k in 0..4 {
                        let ring = &mut self.blur[4 * s + k];
                        let late = ring.line(long[s][k] * size * self.rate);
                        let new = v - much * late;
                        ring.push(new);
                        v = late + much * new;
                    }
                    y[s] = v;
                }
            }
            _ => return x,
        }
        if self.kind == SHIFT {
            return std::array::from_fn(|s| apart(x[s], y[s], wet));
        }
        std::array::from_fn(|s| x[s] + wet * (y[s] - x[s]))
    }

    /// `y` as loud as `x` was, side `s`.
    fn as_loud(&mut self, s: usize, x: f32, y: f32) -> f32 {
        let by = 1.0 / (0.02 * self.rate);
        self.was[s] = (self.was[s] + by * (x * x - self.was[s])).max(1e-10);
        self.is[s] = (self.is[s] + by * (y * y - self.is[s])).max(1e-10);
        y * (self.was[s] / self.is[s]).sqrt().min(4.0)
    }
}

/// Two sounds that have nothing to do with each other any more: as loud half way as at the ends.
fn apart(old: f32, new: f32, wet: f32) -> f32 {
    let less = 1.0 - wet;
    old * (1.0 - wet * wet).max(0.0).sqrt() + new * (1.0 - less * less).max(0.0).sqrt()
}

/// Side `c` of the running echo as those of `fx` play it that read the line: those that BUILD, or the others. `clean` is
/// what it is without them.
pub(super) fn cut_up(
    fx: &[Slot; 2],
    read: &dyn Fn(f32) -> f32,
    (c, at, time): (usize, f32, f32),
    seam: f32,
    clean: f32,
    builds: bool,
) -> f32 {
    let on = |s: &Slot| s.cuts() && s.there() && s.builds() == builds;
    match [on(&fx[0]), on(&fx[1])] {
        [false, false] => clean,
        [true, false] => fx[0].read(c, read, at, time, seam),
        [false, true] => fx[1].read(c, read, at, time, seam),
        [true, true] => {
            let first = |q: f32| fx[0].read(c, read, q, time, seam);
            fx[1].read(c, &first, at, time, seam)
        }
    }
}
