//! What is behind the voices of the sampler and sounds on when they are over: the circle GRAINS' FEEDBACK sends the cloud
//! through, and SPECTRAL's SPACE, where every band of the sound rings and comes back for itself.

use super::spectral::{LONGEST, Pair, Plan, Scratch};
use super::voice::random;
use super::{BARS_HZ, LIVE_BARS};

/// Where the bends of the circle begin: under this it goes round as it is.
const SOFT: f32 = 0.7;

/// Two echoes one behind the other that feed themselves, the first one's length ever moving, so that the pitch of what
/// goes round is pulled up and down.
pub(super) struct Circle {
    rate: f32,
    lines: [Vec<[f32; 2]>; 2],
    at: usize,
    turn: f32,
    /// What the highs of each side stand at in the loop, and what is under its lowest tones.
    dull: [f32; 2],
    rest: [f32; 2],
    /// Frames it still sounds.
    left: usize,
}

/// Values of `x` bent softly towards 1, as they are under [`SOFT`].
fn eased(x: f32) -> f32 {
    let over = x.abs() - SOFT;
    match over > 0.0 {
        true => (SOFT + (1.0 - SOFT) * (over / (1.0 - SOFT)).tanh()).copysign(x),
        false => x,
    }
}

impl Circle {
    pub fn new(rate: f32) -> Self {
        let line = |ms: f32| vec![[0.0; 2]; (0.001 * ms * rate) as usize + 4];
        Self {
            rate,
            lines: [line(100.0), line(30.0)],
            at: 0,
            turn: 0.0,
            dull: [0.0; 2],
            rest: [0.0; 2],
            left: 0,
        }
    }

    pub fn reset(&mut self) {
        self.lines.iter_mut().for_each(|l| l.fill([0.0; 2]));
        (self.dull, self.rest, self.left) = ([0.0; 2], [0.0; 2], 0);
    }

    pub fn run(&mut self, amount: f32, left: &mut [f32], right: &mut [f32]) {
        if amount > 1e-3 {
            let loud = left.iter().chain(right.iter()).any(|v| v.abs() > 1e-5);
            // At its fullest it takes about ten seconds to die away.
            if loud {
                self.left = (12.0 * self.rate) as usize;
            }
        }
        if self.left == 0 {
            return;
        }
        self.left = self.left.saturating_sub(left.len());
        let back = 0.93 * amount.sqrt();
        let ms = 0.001 * self.rate;
        let pole = |hz: f32| 1.0 - (-std::f32::consts::TAU * hz / self.rate).exp();
        let (dull, rest) = (pole(5_200.0), pole(90.0));
        for (l, r) in left.iter_mut().zip(right.iter_mut()) {
            self.turn = (self.turn + 0.13 / self.rate).fract();
            let dry = [*l, *r];
            let mut heard = [0.0_f32; 2];
            let mut first: [f32; 2] = std::array::from_fn(|c| {
                let sway = (std::f32::consts::TAU * (self.turn + 0.31 * c as f32)).sin();
                let long = (75.0 + 11.0 * c as f32 + 5.0 * sway) * ms;
                self.read(0, long, c)
            });
            // A third of it crosses over: it goes round in the room, too.
            let crossed = [0, 1].map(|c| 0.7 * first[c] + 0.3 * first[1 - c]);
            for (c, first) in first.iter_mut().enumerate() {
                self.dull[c] += (crossed[c] - self.dull[c]) * dull;
                self.rest[c] += (self.dull[c] - self.rest[c]) * rest;
                *first = self.dull[c] - self.rest[c];
            }
            let second: [f32; 2] =
                std::array::from_fn(|c| self.read(1, (26.0 + 2.1 * c as f32) * ms, c));
            let (one, two) = (self.lines[0].len(), self.lines[1].len());
            for c in 0..2 {
                let round = eased(first[c]);
                self.lines[0][self.at % one][c] = tiny(dry[c] * amount + back * round);
                let into = round + 0.55 * second[c];
                self.lines[1][self.at % two][c] = tiny(into);
                heard[c] = second[c] - 0.55 * into;
            }
            self.at = self.at.wrapping_add(1);
            let wet = amount.sqrt();
            (*l, *r) = (dry[0] + wet * heard[0], dry[1] + wet * heard[1]);
        }
        if self.left == 0 {
            self.reset();
        }
    }

    fn read(&self, line: usize, long: f32, c: usize) -> f32 {
        let line = &self.lines[line];
        let n = line.len();
        let (whole, part) = (long as usize, long.fract());
        let at = |d: usize| line[(self.at + n * (1 + d / n) - d) % n][c];
        at(whole) + (at(whole + 1) - at(whole)) * part
    }
}

fn tiny(x: f32) -> f32 {
    if x.abs() < 1e-9 { 0.0 } else { x }
}

/// The frame of SPACE, how far apart they begin, its bins, and how many frames back it remembers.
const N: usize = 2048;
const HOP: usize = N / 4;
const BINS: usize = N / 2 + 1;
const BACK: usize = 64;

/// How SPACE stands.
pub(super) struct Set {
    /// How long a tone rings, and how late the latest band comes, in seconds.
    pub release: f32,
    pub delay: f32,
    /// −1 … 1: both for the low bands or for the high ones.
    pub tilt: f32,
    pub feedback: f32,
}

/// Every band of the sound rings on for itself and comes back after a time of its own. Only how loud a band is goes on,
/// each frame with turns nobody chose: a cloud in the sound's colour, and wide.
pub(super) struct Space {
    rate: f32,
    /// What came in, and what is still to go out.
    into: Vec<Pair>,
    out: Vec<Pair>,
    at: usize,
    due: usize,
    /// How loud each band was, frame by frame, left and right.
    past: Vec<Pair>,
    now: usize,
    held: Vec<Pair>,
    /// The part of the delay each band has, and how high it lies: 0 lowest, 1 highest.
    late: Vec<f32>,
    height: Vec<f32>,
    rng: u32,
    /// Frames it still sounds.
    left: usize,
}

impl Space {
    /// App thread.
    pub fn new(rate: f32) -> Self {
        let mut rng = 0x1234_5677;
        // Neighbours come at nearly the same time; how late is thrown for each part of the sound.
        let points: [f32; 41] = std::array::from_fn(|_| random(&mut rng));
        let height = |k: usize| (1.0 + k as f32).ln() / (BINS as f32).ln();
        let late = |k: usize| {
            let x = 40.0 * height(k);
            let i = (x as usize).min(39);
            0.05 + 0.95 * (points[i] + (points[i + 1] - points[i]) * (x - i as f32))
        };
        Self {
            rate,
            into: vec![[0.0; 2]; N],
            out: vec![[0.0; 2]; N],
            at: 0,
            due: HOP,
            past: vec![[0.0; 2]; BACK * BINS],
            now: 0,
            held: vec![[0.0; 2]; BINS],
            late: (0..BINS).map(late).collect(),
            height: (0..BINS).map(height).collect(),
            rng,
            left: 0,
        }
    }

    pub fn reset(&mut self) {
        for all in [
            &mut self.into,
            &mut self.out,
            &mut self.past,
            &mut self.held,
        ] {
            all.fill([0.0; 2]);
        }
        self.left = 0;
    }

    pub fn run(&mut self, set: Option<&Set>, s: &mut Scratch, left: &mut [f32], right: &mut [f32]) {
        let set = set.filter(|s| s.release > 0.0 || s.delay > 1e-3);
        if set.is_some() && left.iter().chain(right.iter()).any(|v| v.abs() > 1e-6) {
            self.left = (30.0 * self.rate) as usize;
        }
        if self.left == 0 {
            return;
        }
        self.left = self.left.saturating_sub(left.len());
        for (l, r) in left.iter_mut().zip(right.iter_mut()) {
            // What goes in once it is off is nothing: what is there rings out.
            self.into[self.at] = if set.is_some() { [*l, *r] } else { [0.0; 2] };
            let out = std::mem::take(&mut self.out[self.at]);
            (*l, *r) = (*l + out[0], *r + out[1]);
            self.at = (self.at + 1) % N;
            self.due -= 1;
            if self.due == 0 {
                self.due = HOP;
                self.frame(set, s);
            }
        }
        if self.left == 0 {
            self.reset();
        }
    }

    fn frame(&mut self, set: Option<&Set>, s: &mut Scratch) {
        let plan = Plan::of(N);
        let [re, im] = &mut s.now;
        for (k, window) in plan.window.iter().enumerate() {
            let x = self.into[(self.at + k) % N];
            (re[k], im[k]) = (x[0] * window, x[1] * window);
        }
        plan.run(&mut s.now, &mut s.work);
        self.now = (self.now + 1) % BACK;
        let hop = HOP as f32 / self.rate;
        let (release, delay, tilt, feedback) = set.map_or((0.05, 0.0, 0.0, 0.0), |s| {
            (s.release, s.delay, s.tilt, s.feedback)
        });
        // As much of the sound itself as rings; what only comes back is not heard twice at once.
        let own = 0.6 * (8.0 * release).min(1.0);
        let frames = delay / hop;
        let bars = LIVE_BARS as f32 / (BARS_HZ[1] / BARS_HZ[0]).ln();
        let (scale, per_bin) = (4.0 / N as f32, self.rate / N as f32);
        for k in 0..BINS {
            let z = |k: usize| [s.now[0][k], s.now[1][k]];
            let (a, b) = (z(k), z((N - k) % N));
            let loud = [
                0.5 * (a[0] + b[0]).hypot(a[1] - b[1]),
                0.5 * (a[1] + b[1]).hypot(b[0] - a[0]),
            ];
            let high = self.height[k];
            let part = match tilt >= 0.0 {
                true => high.powf(4.0 * tilt),
                false => (1.0 - high).max(0.0).powf(-2.0 * tilt),
            };
            // To a thousandth in RELEASE's time; at none a band is gone as soon as it came.
            let stays = (-6.9 * hop / (release * part).max(0.02)).exp();
            let late = (frames * part * self.late[k]).min((BACK - 1) as f32);
            let ago = |d: usize| self.past[((self.now + BACK - d.min(BACK - 1)) % BACK) * BINS + k];
            let (one, two, t) = (
                ago((late as usize).max(1)),
                ago((late as usize).max(1) + 1),
                late.fract(),
            );
            let comes = late >= 1.0;
            let held = &mut self.held[k];
            for c in 0..2 {
                let back = match comes {
                    true => one[c] + (two[c] - one[c]) * t,
                    false => 0.0,
                };
                self.past[self.now * BINS + k][c] = tiny(loud[c] + 0.9 * feedback * back);
                held[c] = tiny((held[c] * stays).max(own * loud[c]).max(back));
            }
            let band = (k as f32 * per_bin / BARS_HZ[0]).ln() * bars;
            if band >= 0.0 && band < LIVE_BARS as f32 {
                let bar = &mut s.bars[band as usize];
                *bar = bar.max(0.7 * held[0].max(held[1]) * scale);
            }
        }
        // Back into time, each band turned anyhow.
        let [re, im] = &mut s.now;
        for k in 0..BINS {
            let ends = k == 0 || k == N / 2;
            let [l, r] = [0, 1].map(|c| {
                let turn = std::f32::consts::TAU * random(&mut self.rng);
                let loud = if ends { 0.0 } else { self.held[k][c] };
                [loud * turn.cos(), loud * turn.sin()]
            });
            (re[k], im[k]) = (l[0] - r[1], -(l[1] + r[0]));
            let other = (N - k) % N;
            (re[other], im[other]) = (l[0] + r[1], l[1] - r[0]);
        }
        plan.run(&mut s.now, &mut s.work);
        // Four windows over each other, squared, are one and a half.
        let gain = 0.75 / (1.5 * N as f32);
        for (k, window) in plan.window.iter().enumerate() {
            let out = &mut self.out[(self.at + k) % N];
            out[0] += s.now[0][k] * window * gain;
            out[1] -= s.now[1][k] * window * gain;
        }
    }
}

/// The longest frame of [`Scratch`] holds one of SPACE's.
const _: () = assert!(N <= LONGEST);
