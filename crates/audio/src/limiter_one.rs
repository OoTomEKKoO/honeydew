//! Limiter One (module type [`LIMITER`]), Honeydew's own: loud without pumping, for the master as for a single track.
//!
//! The sound is driven (LOUD), its quiet parts are lifted (BODY), then three stages keep it under the ceiling, each with
//! the work it does best: a limiter that looks ahead and lets go in two speeds, lows and the rest apart, down to a few dB
//! over the ceiling; a soft clipper, four times oversampled, for the short peaks left; and a last limiter on the peaks
//! between the samples. What it is for (SAFE, STREAM, CLUB, MAX) and BITE say how the first two share the work (chosen by
//! the owner by ear, 1.1.).
//!
//! **AUTO** finds the drive by itself: it listens to how loud the limiter's own output is and moves LOUD until that is the
//! level of what it is for. Only the loud parts of a song count (within [`GATE`] of the loudest heard), so a break stays as
//! quiet as it is meant to be. What it found is kept with the song (LOUD and [`HEARD`]), so that an export starts with it.

use crate::analysis::analyzer::{Biquad, k_weighting, lufs};
use crate::biquad::flush;
use crate::halfband::{HalfBand, down_all, up_all};

mod parts;
pub mod view;
use parts::{Delay, Hold, Split};

pub const LIMITER: u16 = 1023;

pub const TARGET: usize = 1;
pub const AUTO: usize = 2;
pub const LOUD: usize = 3;
pub const BODY: usize = 4;
pub const BITE: usize = 5;
pub const CEILING: usize = 6;
/// How loud the loudest was that AUTO has heard (0: nothing yet); no knob.
pub const HEARD: usize = 7;
pub const PARAMS: usize = 8;

/// The setting that lets the sound be heard as it came: on the screen and in the engine, not in the song.
pub const BEFORE: u32 = 9002;

pub const TARGETS: [&str; 4] = ["SAFE", "STREAM", "CLUB", "MAX"];
pub const SAFE: usize = 0;
pub const STREAM: usize = 1;
pub const CLUB: usize = 2;
pub const MAX: usize = 3;
/// Where AUTO brings each, LUFS (SAFE: nowhere, it only catches what is too much).
pub const LEVELS: [Option<f32>; 4] = [None, Some(-14.0), Some(-8.0), Some(-5.5)];

/// A new module: for a club, with AUTO.
pub const DEFAULTS: [f32; PARAMS] = [1.0, 2.0 / 3.0, 1.0, 1.0 / 3.0, 0.25, 0.5, 0.95, 0.0];

/// How far under the loudest heard AUTO still listens, dB.
const GATE: f32 = 8.0;
/// AUTO does not drive on where this much is taken off already, dB.
const ENOUGH: f32 = 8.0;
/// AUTO listens in parts of this length, s; and that many parts after a start it goes fast.
const PART: f32 = 0.1;
const FIRST: u32 = 20;

pub fn target(v: f32) -> usize {
    (v.clamp(0.0, 1.0) * 3.0).round() as usize
}

pub fn target_value(k: usize) -> f32 {
    k as f32 / 3.0
}

/// The drive, dB.
pub fn loud_db(v: f32) -> f32 {
    36.0 * v - 12.0
}

pub fn loud_value(db: f32) -> f32 {
    ((db + 12.0) / 36.0).clamp(0.0, 1.0)
}

pub fn ceiling_db(v: f32) -> f32 {
    6.0 * v - 6.0
}

pub fn heard_value(db: f32) -> f32 {
    ((db + 60.0) / 70.0).clamp(0.001, 1.0)
}

fn heard_db(v: f32) -> f32 {
    70.0 * v - 60.0
}

/// How the work is shared: dB over the ceiling the first limiter leaves, how soon the strikes are held (ms), where the
/// clipper's curve begins (of the ceiling). BITE in its middle is what each target is made for; down there is no bite at
/// all, up there nearly all is the clipper's.
fn share(target: usize, bite: f32) -> [f32; 3] {
    const OWN: [f32; 4] = [0.0, 0.1, 0.5, 0.9];
    const CLEAN: [f32; 3] = [-0.35, 0.0, 0.97];
    const PUNCH: [f32; 3] = [1.5, 6.0, 0.72];
    const HARD: [f32; 3] = [6.0, 0.5, 0.85];
    let (own, b) = (OWN[target.min(3)], 2.0 * bite);
    let s = match target {
        SAFE => 0.0,
        _ if b < 1.0 => own * b,
        _ => own + (1.0 - own) * (b - 1.0),
    };
    let (from, to, t) = match s < 0.5 {
        true => (CLEAN, PUNCH, 2.0 * s),
        false => (PUNCH, HARD, 2.0 * s - 1.0),
    };
    std::array::from_fn(|k| from[k] + (to[k] - from[k]) * t)
}

fn gain(db: f32) -> f32 {
    (db * (std::f32::consts::LN_10 * 0.05)).exp()
}

fn db(x: f32) -> f32 {
    x.max(1e-9).ln() * (20.0 / std::f32::consts::LN_10)
}

/// A glide of `ms`, per frame.
fn pole(ms: f32, fs: f32) -> f32 {
    1.0 - (-1000.0 / (ms * fs)).exp()
}

/// AUTO: what it has heard and what it has found.
struct Ear {
    weigh: [[[Biquad; 2]; 2]; 2],
    /// Sums of the squares of the part that is heard now: in, out.
    sums: [f64; 2],
    frames: u32,
    part: u32,
    /// The last parts, 0.4 s of them.
    last: [[f64; 2]; 4],
    /// The loudest in, LUFS, and how many parts counted since it began anew.
    loudest: f32,
    counted: u32,
    /// The mean of what came out while it counted.
    out: f64,
    held: f32,
    found: f32,
    /// How loud it is now, for the eye: a mean of squares over about 1.5 s.
    now: f64,
}

/// Nothing heard yet, LUFS.
const SILENT: f32 = -60.0;

impl Ear {
    fn new(fs: f32) -> Self {
        Self {
            weigh: [[k_weighting(fs.into()); 2]; 2],
            sums: [0.0; 2],
            frames: 0,
            part: (fs * PART) as u32,
            last: [[0.0; 2]; 4],
            loudest: SILENT,
            counted: 0,
            out: 0.0,
            held: 0.0,
            found: 0.0,
            now: 0.0,
        }
    }

    /// A frame: what came in and what goes out. Once a part is whole it may move the drive.
    fn frame(&mut self, io: [[f32; 2]; 2], held: f32, want: Option<f32>) {
        for (k, frame) in io.iter().enumerate() {
            for (c, &x) in frame.iter().enumerate() {
                let [shelf, pass] = &mut self.weigh[k][c];
                let y = pass.run(shelf.run(x.into()));
                self.sums[k] += y * y;
            }
        }
        self.held = flush(self.held + (held - self.held) * 2e-5);
        self.frames += 1;
        if self.frames < self.part {
            return;
        }
        let part = self.sums.map(|s| s / f64::from(self.frames));
        (self.sums, self.frames) = ([0.0; 2], 0);
        self.now += (part[1] - self.now) * if part[1] > self.now { 0.12 } else { 0.065 };
        self.last.rotate_left(1);
        self.last[3] = part;
        let mean = |k: usize| self.last.iter().map(|p| p[k]).sum::<f64>() / 4.0;
        let came = lufs(mean(0)) as f32;
        self.loudest = (self.loudest - 0.02 * PART).max(came).max(SILENT);
        let Some(want) = want else {
            return;
        };
        if came < -50.0 || came < self.loudest - GATE {
            return;
        }
        self.counted += 1;
        let share = f64::from((1.0 / self.counted as f32).max(PART / 6.0));
        self.out += (part[1] - self.out) * share;
        let off = want - lufs(self.out) as f32;
        let (way, most) = match self.counted <= FIRST {
            true => (0.35, 3.0),
            false => (0.04, 0.15),
        };
        let mut step = (way * off).clamp(-most, most);
        if step > 0.0 && self.held > ENOUGH {
            step = 0.0;
        }
        let to = (self.found + step).clamp(loud_db(0.0), loud_db(1.0));
        // What was heard so far would have been as much louder.
        self.out *= f64::from((to - self.found) * 0.1)
            .exp2()
            .powf(std::f64::consts::LOG2_10);
        self.found = to;
    }
}

pub struct LimiterOneState {
    fs: f32,
    target: usize,
    auto: bool,
    /// What the knobs say: the drive in dB, body, the three of [`share`], the ceiling.
    to: [f32; 6],
    now: [f32; 6],
    heard: f32,
    ear: Ear,
    /// It has run since it was made: from then on AUTO knows better than the song.
    ran: bool,
    glide: f32,
    /// Of BODY: the level's rise and fall, what it has just been, the lift's fall and rise.
    poles: [f32; 6],
    level: [f32; 2],
    lift: f32,
    split: [Split; 2],
    g: f32,
    holds: [Hold; 2],
    delay: [Delay; 2],
    up: [[HalfBand; 2]; 2],
    down: [[HalfBand; 2]; 2],
    peek: [[HalfBand; 2]; 2],
    last: Hold,
    late: Delay,
    /// The sound as it came, as late as the limited one.
    plain: Delay,
    before: bool,
    /// Plain to limited, and the module's own gain, gliding.
    mixes: [f32; 2],
    mix: [f32; 2],
    /// dB taken off now.
    pub(crate) held: f32,
}

/// Half of what the two half bands are late, in frames, roughly: the last limiter's look ahead is longer.
const LATE: usize = 8;

impl LimiterOneState {
    pub fn new(params: &[f32], fs: f32) -> Self {
        let ahead = (0.004 * fs) as usize;
        let short = (0.0012 * fs) as usize;
        let hold = |scale, stay: f32| Hold::new(fs, ahead, (stay * fs) as usize, 0.3, scale);
        let mut state = Self {
            fs,
            target: CLUB,
            auto: true,
            to: [0.0; 6],
            now: [0.0; 6],
            heard: 0.0,
            ear: Ear::new(fs),
            ran: false,
            glide: pole(15.0, fs),
            poles: [3.0, 25.0, 15.0, 1500.0, 2.0, 20.0].map(|ms| pole(ms, fs)),
            level: [0.0; 2],
            lift: 0.0,
            split: Default::default(),
            g: (std::f32::consts::PI * 130.0 / fs).tan(),
            holds: [hold(1.6, 0.011), hold(1.0, 0.002)],
            delay: [Delay::new(ahead), Delay::new(ahead)],
            up: [[HalfBand::new(); 2]; 2],
            down: [[HalfBand::new(); 2]; 2],
            peek: [[HalfBand::new(); 2]; 2],
            last: Hold::new(fs, short, 0, 0.0, 1.0),
            // The peaks between the samples are known as late as the half bands are.
            late: Delay::new(short + LATE),
            plain: Delay::new(ahead + short + LATE + HALF_BANDS),
            before: false,
            mixes: [1.0; 2],
            mix: [1.0; 2],
            held: 0.0,
        };
        state.refresh(params, fs);
        state
    }

    pub fn refresh(&mut self, params: &[f32], _: f32) {
        let v = |k: usize| params.get(k).copied().unwrap_or(DEFAULTS[k]);
        let (target, auto) = (target(v(TARGET)), v(AUTO) >= 0.5);
        if self.ran && (target != self.target || (auto && !self.auto)) {
            // AUTO begins anew, and fast: it is asked for, or for something else.
            self.ear.counted = 0;
            if auto && !self.auto {
                self.ear.loudest = SILENT;
                self.ear.found = loud_db(v(LOUD));
            }
        }
        (self.target, self.auto) = (target, auto);
        let [over, strike, knee] = share(target, v(BITE));
        let body = if target == SAFE { 0.0 } else { v(BODY) };
        let drive = loud_db(v(LOUD));
        self.to = [drive, body, over, strike, knee, ceiling_db(v(CEILING))];
        self.heard = v(HEARD);
        if !self.ran {
            self.begin();
            self.now = self.goal();
        }
    }

    /// Where the sound is to go now: as the knobs say, but for the drive where AUTO has it.
    fn goal(&self) -> [f32; 6] {
        let mut to = self.to;
        if self.auto {
            to[0] = match self.target {
                SAFE => 0.0,
                _ => self.ear.found,
            };
        }
        to
    }

    /// AUTO goes on from what the song knows.
    fn begin(&mut self) {
        self.ear.found = self.to[0];
        (self.ear.loudest, self.ear.counted) = match self.heard > 0.0 {
            true => (heard_db(self.heard), FIRST),
            false => (SILENT, 0),
        };
        if self.ear.counted > 0
            && let Some(level) = LEVELS[self.target]
        {
            // As loud as it is to be: nothing moves until something else is heard.
            self.ear.out = 10f64.powf((f64::from(level) + 0.691) * 0.1);
        }
    }

    /// The sound as it came, for comparison.
    pub fn set_before(&mut self, on: bool) {
        self.before = on;
    }

    /// The WET and the gain every module has: it mixes itself, since the plain sound has to wait for the limited one.
    pub(crate) fn mixed(&mut self, wet: f32, gain: f32) {
        self.mix = [wet, gain];
    }

    /// What AUTO found, dB of drive, and the loudest it heard, LUFS; `None` where it is off or for SAFE.
    pub fn found(&self) -> Option<(f32, f32)> {
        (self.auto && self.target != SAFE && self.ear.counted > 0)
            .then_some((self.ear.found, self.ear.loudest))
    }

    /// How loud it is now, LUFS.
    pub(crate) fn loudness(&self) -> f32 {
        lufs(self.ear.now * f64::from(self.mixes[1] * self.mixes[1])).max(-70.0) as f32
    }

    pub fn latency(&self) -> usize {
        self.plain.len()
    }

    pub fn reset(&mut self) {
        let (ear, fs) = (&mut self.ear, self.fs);
        // What AUTO knows stays: it is the same song.
        *ear = Ear {
            loudest: ear.loudest,
            counted: ear.counted,
            out: ear.out,
            found: ear.found,
            held: ear.held,
            ..Ear::new(fs)
        };
        (self.level, self.lift, self.held) = ([0.0; 2], 0.0, 0.0);
        self.split = Default::default();
        self.holds.iter_mut().for_each(Hold::reset);
        self.last.reset();
        self.delay.iter_mut().for_each(Delay::reset);
        self.late.reset();
        self.plain.reset();
        for all in [&mut self.up, &mut self.down, &mut self.peek] {
            *all = [[HalfBand::new(); 2]; 2];
        }
        (self.now, self.mixes) = (self.goal(), self.mix);
    }

    pub fn process_frame(&mut self, l: f32, r: f32) -> (f32, f32) {
        self.ran = true;
        let want = LEVELS[self.target].filter(|_| self.auto);
        let to = self.goal();
        for (now, to) in self.now.iter_mut().zip(to) {
            *now += (to - *now) * self.glide;
        }
        let [drive, body, limit, strike, knee, ceiling] = self.now;
        let top = gain(ceiling);
        // From here on the ceiling is 1.
        let d = gain(drive - ceiling);
        let mut x = [l * d, r * d];
        if body > 0.001 {
            // What is quieter than it has just been comes up towards it, a room, a tail, a groove between the strikes;
            // silence stays silent.
            let [rise, fall, up, memory, down, back] = self.poles;
            let p = (x[0] * x[0] + x[1] * x[1]) * 0.5 + 1e-15;
            self.level[0] += (p - self.level[0]) * if p > self.level[0] { rise } else { fall };
            let now = self.level[0];
            self.level[1] += (now - self.level[1]) * if now > self.level[1] { up } else { memory };
            let ratio = 0.5 * db((self.level[1] + 1e-9) / (now + 1e-9));
            let want =
                (0.75 * (ratio - 1.0)).clamp(0.0, 12.0) * ((48.0 - ratio) / 12.0).clamp(0.0, 1.0);
            let way = if want < self.lift { down } else { back };
            self.lift = flush(self.lift + (want - self.lift) * way);
            let g = gain(self.lift * body);
            x = x.map(|v| v * g);
        }
        let mut bands = [[0.0; 2]; 2];
        for c in 0..2 {
            let (low, high) = self.split[c].run(x[c], self.g);
            (bands[0][c], bands[1][c]) = (low, high);
        }
        // Apart, each has nearly all the room for itself; what both are together over it the stages after take.
        let peak = |p: [f32; 2]| p[0].abs().max(p[1].abs());
        let whole = db(peak([bands[0][0] + bands[1][0], bands[0][1] + bands[1][1]])) - limit;
        let attack = match strike > 0.05 {
            true => (1000.0 / (strike * self.fs)).min(1.0),
            false => 1.0,
        };
        let mut out = [0.0; 2];
        let mut most = 0.0f32;
        for (b, room) in [(0, 1.5), (1, 1.0)] {
            let own = db(peak(bands[b])) + room - limit;
            let over = whole + (own.min(whole) - whole) * 0.6;
            let held = self.holds[b].push(over, attack);
            let g = gain(-held);
            most = most.max(held);
            let late = self.delay[b].push(bands[b]);
            out = [out[0] + late[0] * g, out[1] + late[1] * g];
        }
        // The clipper, four times as fast: straight up to the knee, then round up to the ceiling.
        for (c, v) in out.iter_mut().enumerate() {
            let mut fast = [0.0; 4];
            fast[0] = *v;
            up_all(&mut self.up[c], &mut fast);
            for x in &mut fast {
                let a = x.abs();
                if a > knee {
                    let t = (a - knee) / (1.0 - knee);
                    *x = (knee + (1.0 - knee) * t.tanh()).copysign(*x);
                }
            }
            *v = down_all(&mut self.down[c], &mut fast);
        }
        // The last one sees the peaks between the samples.
        let mut high = peak(out);
        for (c, &v) in out.iter().enumerate() {
            let mut fast = [0.0; 4];
            fast[0] = v;
            up_all(&mut self.peek[c], &mut fast);
            high = fast.iter().fold(high, |t, v| t.max(v.abs()));
        }
        let held = self.last.push(db(high) + 0.12, 1.0);
        let g = gain(-held) * top;
        // Nothing gets over the ceiling, whatever comes.
        let wet = self.late.push(out).map(|v| (v * g).clamp(-top, top));
        self.held = most + held;
        self.ear.frame([[l, r], wet], self.held, want);
        let plain = self.plain.push([l, r]);
        let share = if self.before { 0.0 } else { self.mix[0] };
        for (now, to) in self.mixes.iter_mut().zip([share, self.mix[1]]) {
            *now += (to - *now) * self.glide;
        }
        let [share, own] = self.mixes;
        let mix = |c: usize| (plain[c] + (wet[c] - plain[c]) * share) * own;
        (mix(0), mix(1))
    }
}

/// How late the clipper's half bands make the sound, in frames.
const HALF_BANDS: usize = 3;

#[cfg(test)]
mod tests;
