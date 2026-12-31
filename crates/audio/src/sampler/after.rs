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
const N: usize = 4096;
const HOP: usize = N / 4;
const BINS: usize = N / 2 + 1;
const BACK: usize = 96;
/// The bands that come back each at a time and a place of its own, and between which pitches they lie (Hz).
const BANDS: usize = 16;
const FROM_TO: [f32; 2] = [90.0, 14_000.0];
/// How loud a cloud comes out of its frames.
const OUT: f32 = 0.75;
/// How loud what comes back is made at first, and between which bounds that is found as it plays.
const LIFTED: f32 = 1.6;
const LIFTS: [f32; 2] = [0.4, 4.0];

/// How SPACE stands.
pub(super) struct Set {
    /// How long a tone rings, in seconds.
    pub release: f32,
    /// The sixteenths over which the bands are spread, and how long one is in seconds.
    pub delay: usize,
    pub sixteenth: f32,
    /// −1 … 1: both for the low bands or for the high ones.
    pub tilt: f32,
    pub feedback: f32,
}

/// Every band of the sound comes back for itself, on a sixteenth and at a side of its own, and rings (owner, 31.12.). Only how
/// loud a band is goes on, each frame with turns nobody chose: a cloud in the sound's colour, and wide. In all it is as
/// loud as the sound itself.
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
    /// Which band each bin is in, and how high it lies: 0 lowest, 1 highest.
    band: Vec<u8>,
    height: Vec<f32>,
    /// The turn of each band to come back, and how loud it is left and right.
    turn: [usize; BANDS],
    sides: [Pair; BANDS],
    /// How much there was lately of the sound and of what comes back, and what makes the two alike.
    power: [f32; 2],
    lift: f32,
    rng: u32,
    /// Frames it still sounds.
    left: usize,
}

impl Space {
    /// App thread.
    pub fn new(rate: f32) -> Self {
        let mut rng = 0x1234_5677;
        let height = |k: usize| (1.0 + k as f32).ln() / (BINS as f32).ln();
        let way = (FROM_TO[1] / FROM_TO[0]).ln() / (BANDS - 2) as f32;
        let band = |k: usize| {
            let hz = k as f32 * rate / N as f32;
            let at = 1.0 + (hz.max(1.0) / FROM_TO[0]).ln() / way;
            at.clamp(0.0, (BANDS - 1) as f32) as u8
        };
        // Shuffled, so that neighbours come at different times and all times have as many.
        let mut turn: [usize; BANDS] = std::array::from_fn(|b| b);
        for k in (1..BANDS).rev() {
            turn.swap(k, (random(&mut rng) * (k + 1) as f32) as usize % (k + 1));
        }
        let sides = std::array::from_fn(|_| {
            let side = 0.15 + 0.7 * random(&mut rng);
            [(2.0 * (1.0 - side)).sqrt(), (2.0 * side).sqrt()]
        });
        Self {
            rate,
            into: vec![[0.0; 2]; N],
            out: vec![[0.0; 2]; N],
            at: 0,
            due: HOP,
            past: vec![[0.0; 2]; BACK * BINS],
            now: 0,
            held: vec![[0.0; 2]; BINS],
            band: (0..BINS).map(band).collect(),
            height: (0..BINS).map(height).collect(),
            turn,
            sides,
            power: [0.0; 2],
            lift: LIFTED,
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
        (self.power, self.lift, self.left) = ([0.0; 2], LIFTED, 0);
    }

    pub fn run(&mut self, set: Option<&Set>, s: &mut Scratch, left: &mut [f32], right: &mut [f32]) {
        let set = set.filter(|s| s.release > 0.0 || s.delay > 0);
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
        let (release, delay, tilt, feedback) = set.map_or((0.05, 0, 0.0, 0.0), |s| {
            (s.release, s.delay, s.tilt, s.feedback)
        });
        // Without DELAY the sound itself rings; with it only what comes back does, or it would be heard twice at once.
        let own = if delay > 0 {
            0.0
        } else {
            0.6 * (8.0 * release).min(1.0)
        };
        let sixteenth = set.map_or(0.0, |s| s.sixteenth / hop);
        let (mut heard, mut comes) = (0.0, 0.0);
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
            let band = usize::from(self.band[k]);
            // Its own sixteenth, fewer of them where TILT has less.
            let spread = ((delay as f32 * part.min(1.0)).ceil() as usize).max(1);
            let late = sixteenth * (1 + self.turn[band] % spread) as f32;
            let (at, bin) = (self.now, k);
            let ago = |past: &[Pair], late: f32| -> Pair {
                let late = late.min((BACK - 2) as f32);
                let (d, t) = (late as usize, late.fract());
                let of = |d: usize| past[((at + BACK - d) % BACK) * BINS + bin];
                let (one, two) = (of(d), of(d + 1));
                std::array::from_fn(|c| one[c] + (two[c] - one[c]) * t)
            };
            let again = match delay > 0 && part > 1e-3 {
                true => ago(&self.past, late.max(1.0)),
                false => [0.0; 2],
            };
            let now = std::array::from_fn(|c| tiny(loud[c] + 0.8 * feedback * again[c]));
            self.past[self.now * BINS + k] = now;
            // What goes out now is heard a frame later: it is taken that much sooner.
            let back = match delay > 0 && part > 1e-3 {
                true => ago(&self.past, (late - (N / HOP) as f32).max(0.0)),
                false => [0.0; 2],
            };
            let held = &mut self.held[k];
            for c in 0..2 {
                held[c] = tiny((held[c] * stays).max(own * loud[c]).max(back[c]));
                heard += loud[c] * loud[c];
                comes += (held[c] * self.sides[band][c]).powi(2);
            }
            let bar_at = (k as f32 * per_bin / BARS_HZ[0]).ln() * bars;
            if bar_at >= 0.0 && bar_at < LIVE_BARS as f32 {
                let bar = &mut s.bars[bar_at as usize];
                *bar = bar.max(0.7 * held[0].max(held[1]) * scale);
            }
        }
        // As much of it as of the sound itself, found slowly, and only while there is sound: a tail is left alone.
        if delay == 0 {
            self.lift = 1.0;
        } else if heard > 0.05 * self.power[0] && heard > 1e-6 && comes > 0.0 {
            let way = hop / 1.5;
            self.power[0] += (heard - self.power[0]) * way;
            self.power[1] += (comes - self.power[1]) * way;
            let to = (self.power[0] / self.power[1].max(1e-9)).sqrt() / OUT;
            self.lift += (to.clamp(LIFTS[0], LIFTS[1]) - self.lift) * (hop / 1.5);
        }
        // Back into time, each band turned anyhow.
        let [re, im] = &mut s.now;
        for k in 0..BINS {
            let ends = k == 0 || k == N / 2;
            let [l, r] = [0, 1].map(|c| {
                let turn = std::f32::consts::TAU * random(&mut self.rng);
                let side = match delay {
                    0 => 1.0,
                    _ => self.lift * self.sides[usize::from(self.band[k])][c],
                };
                let loud = if ends { 0.0 } else { side * self.held[k][c] };
                [loud * turn.cos(), loud * turn.sin()]
            });
            (re[k], im[k]) = (l[0] - r[1], -(l[1] + r[0]));
            let other = (N - k) % N;
            (re[other], im[other]) = (l[0] + r[1], l[1] - r[0]);
        }
        plan.run(&mut s.now, &mut s.work);
        // Four windows over each other, squared, are one and a half.
        let gain = OUT / (1.5 * N as f32);
        for (k, window) in plan.window.iter().enumerate() {
            let out = &mut self.out[(self.at + k) % N];
            out[0] += s.now[0][k] * window * gain;
            out[1] -= s.now[1][k] * window * gain;
        }
    }
}

/// The longest frame of [`Scratch`] holds one of SPACE's.
const _: () = assert!(N <= LONGEST);
