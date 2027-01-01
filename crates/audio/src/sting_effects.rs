//! Sting's effects, three places in a row. They stand in the instrument and not behind it in the rack because they know
//! what it plays: COMB and RING are tuned to the note and slide with it, and ACCENT throws an accent into each of them.
use std::f32::consts::{PI, TAU};

/// What a place can hold; the first is nothing.
pub const KINDS: [&str; 9] = [
    "Off",
    "Comb",
    "Phaser",
    "Formant",
    "Ring",
    "Shift",
    "Ensemble",
    "Widener",
    "Accent Echo",
];
pub const COMB: usize = 1;
pub const PHASER: usize = 2;
pub const FORMANT: usize = 3;
pub const RING: usize = 4;
pub const SHIFT: usize = 5;
pub const ENSEMBLE: usize = 6;
pub const WIDENER: usize = 7;
pub const ECHO: usize = 8;

/// The first two knobs of each; the other two are ACCENT and MIX everywhere.
pub const KNOBS: [[&str; 2]; 9] = [
    ["", ""],
    ["TUNE", "RING"],
    ["RATE", "FEEDBACK"],
    ["VOWEL", "TO"],
    ["TUNE", "FINE"],
    ["SHIFT", "APART"],
    ["RATE", "DEPTH"],
    ["FROM", "TURN"],
    ["TIME", "REPEAT"],
];

/// Where the four knobs stand when an effect is picked: as it was heard on the listening page.
pub const RESTS: [[f32; 4]; 9] = [
    [0.5; 4],
    [0.667, 0.842, 0.5, 0.5],
    [0.429, 0.611, 0.5, 0.9],
    [0.1, 0.8, 1.0, 0.9],
    [0.25, 0.5, 0.6, 0.6],
    [0.3, 1.0, 0.5, 0.8],
    [0.5, 0.6, 0.0, 0.8],
    [0.5, 0.5, 0.0, 0.8],
    [0.333, 0.579, 1.0, 0.6],
];

/// The semitones over the note COMB is tuned to, and what RING multiplies the note by.
pub fn comb_semitones(v: f32) -> f32 {
    (-12.0 + 36.0 * v).round()
}
pub const RING_TIMES: [f32; 9] = [1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 9.0, 11.0];
pub fn ring_times(v: f32) -> f32 {
    RING_TIMES[((v * 8.0).round() as usize).min(8)]
}
/// The phaser's turn in beats, from eight bars to an eighth.
pub const PHASER_BEATS: [f32; 8] = [32.0, 16.0, 12.0, 8.0, 4.0, 2.0, 1.0, 0.5];
pub fn phaser_beats(v: f32) -> f32 {
    PHASER_BEATS[((v * 7.0).round() as usize).min(7)]
}
/// SHIFT's Hz.
pub fn shift_hz(v: f32) -> f32 {
    100.0 * v * v
}
/// The echo's time in sixteenths, 1 … 7.
pub fn echo_steps(v: f32) -> f32 {
    (1.0 + 6.0 * v).round()
}
/// Where WIDENER begins.
pub fn wide_hz(v: f32) -> f32 {
    100.0 * 6.25_f32.powf(v)
}

/// A place's effect and its four knobs (0 … 1).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Setting {
    pub kind: usize,
    pub knobs: [f32; 4],
}

/// Nothing so small that it costs time, and nothing that is no number.
fn flat(x: f32) -> f32 {
    if x.abs() > 1e-15 && x.is_finite() {
        x
    } else {
        0.0
    }
}

struct Line {
    line: Vec<f32>,
    at: usize,
    now: f32,
}

impl Line {
    fn new(frames: f32) -> Self {
        Self {
            line: vec![0.0; (frames as usize + 8).next_power_of_two()],
            at: 0,
            now: 0.0,
        }
    }
    /// What went in `back` frames ago, by four points, so that a moving or tuned delay does not dull the highs.
    fn read(&self, back: f32) -> f32 {
        let mask = self.line.len() - 1;
        let back = back.clamp(1.0, mask as f32 - 3.0);
        let whole = back as usize;
        let f = back - whole as f32;
        let base = self.at + self.line.len() - whole;
        let v = |k: usize| self.line[(base + 1 - k) & mask];
        let (a, b, c, d) = (v(0), v(1), v(2), v(3));
        let c1 = 0.5 * (c - a);
        let c2 = a - 2.5 * b + 2.0 * c - 0.5 * d;
        let c3 = 0.5 * (d - a) + 1.5 * (b - c);
        ((c3 * f + c2) * f + c1) * f + b
    }
    fn put(&mut self, x: f32) {
        self.line[self.at] = flat(x);
        self.at = (self.at + 1) & (self.line.len() - 1);
    }
}

#[derive(Clone, Copy, Default)]
struct Pole(f32);

impl Pole {
    fn low(&mut self, x: f32, g: f32) -> f32 {
        let v = (x - self.0) * g;
        let y = v + self.0;
        self.0 = flat(y + v);
        y
    }
}

fn corner(hz: f32, fs: f32) -> f32 {
    let g = (PI * (hz / fs).min(0.49)).tan();
    g / (1.0 + g)
}

/// A band-pass, one at its centre.
#[derive(Clone, Copy, Default)]
struct Band(f32, f32);

impl Band {
    fn run(&mut self, x: f32, g: f32, q: f32) -> f32 {
        let k = 1.0 / q;
        let v = (self.0 + g * (x - self.1)) / (1.0 + g * (g + k));
        let low = self.1 + g * v;
        self.0 = flat(2.0 * v - self.0);
        self.1 = flat(2.0 * low - self.1);
        k * v
    }
}

/// An all-pass of the first order turned by `a`.
fn pass(z: &mut f32, x: f32, a: f32) -> f32 {
    let v = a * x + *z;
    *z = flat(x - a * v);
    v
}

fn turn_at(hz: f32, fs: f32) -> f32 {
    let t = (PI * (hz / fs).min(0.49)).tan();
    (t - 1.0) / (t + 1.0)
}

/// The formants of five vowels, from u over o, a and e to i.
const VOWELS: [[f32; 3]; 5] = [
    [300.0, 700.0, 2400.0],
    [450.0, 900.0, 2700.0],
    [750.0, 1250.0, 2800.0],
    [500.0, 1850.0, 2600.0],
    [300.0, 2250.0, 3000.0],
];

/// What an effect keeps. The knobs glide, and a new effect starts from nothing.
pub struct Place {
    fs: f32,
    short: [Line; 2],
    long: [Line; 2],
    passes: [[f32; 6]; 2],
    last: [f32; 2],
    poles: [Pole; 4],
    bands: [[Band; 3]; 2],
    turns: [f32; 2],
    hilbert: [[[f32; 4]; 8]; 2],
    held: [f32; 2],
    open: f32,
    now: [f32; 4],
    /// What hangs on the knobs, worked out every few frames.
    work: [f32; 7],
    tick: u32,
    fresh: bool,
    dirty: bool,
}

impl Place {
    /// App thread.
    pub fn new(fs: f32) -> Self {
        Self {
            fs,
            short: std::array::from_fn(|_| Line::new(0.06 * fs)),
            long: std::array::from_fn(|_| Line::new(1.3 * fs)),
            passes: [[0.0; 6]; 2],
            last: [0.0; 2],
            poles: [Pole::default(); 4],
            bands: [[Band::default(); 3]; 2],
            turns: [0.0; 2],
            hilbert: [[[0.0; 4]; 8]; 2],
            held: [0.0; 2],
            open: 0.0,
            now: [0.0; 4],
            work: [0.0; 7],
            tick: 0,
            fresh: true,
            dirty: false,
        }
    }

    pub fn clear(&mut self) {
        if !std::mem::take(&mut self.dirty) {
            return;
        }
        for line in self.short.iter_mut().chain(&mut self.long) {
            line.line.fill(0.0);
            line.now = 0.0;
        }
        (self.passes, self.last) = ([[0.0; 6]; 2], [0.0; 2]);
        self.poles = [Pole::default(); 4];
        self.bands = [[Band::default(); 3]; 2];
        self.hilbert = [[[0.0; 4]; 8]; 2];
        (self.turns, self.held, self.open) = ([0.0; 2], [0.0; 2], 0.0);
        (self.tick, self.fresh) = (0, true);
    }

    /// The sound and itself a quarter turn on.
    fn quarter(&mut self, ch: usize, x: f32) -> (f32, f32) {
        const A: [f32; 4] = [0.692_387_8, 0.936_065_4, 0.988_229_5, 0.998_748_8];
        const B: [f32; 4] = [0.402_192_1, 0.856_171_1, 0.972_291, 0.995_288_5];
        let mut run = |from: usize, x: f32, set: [f32; 4]| {
            let mut v = x;
            for (k, a) in set.into_iter().enumerate() {
                let m = &mut self.hilbert[ch][from + k];
                let y = flat(a * a * (v + m[3]) - m[1]);
                *m = [v, m[0], y, m[2]];
                v = y;
            }
            v
        };
        let i = run(0, x, A);
        let q = run(4, self.held[ch], B);
        self.held[ch] = x;
        (i, q)
    }

    /// A frame. `hz` is the note now, `accent` falls from 1 at an accent, `hit` is on while an accented note is held, and a
    /// sixteenth is `step` frames long.
    pub fn run(
        &mut self,
        set: &Setting,
        x: [f32; 2],
        hz: f32,
        accent: f32,
        hit: bool,
        step: f32,
    ) -> [f32; 2] {
        if set.kind == 0 || set.kind >= KINDS.len() {
            return x;
        }
        self.dirty = true;
        let fs = self.fs;
        if std::mem::take(&mut self.fresh) {
            self.now = set.knobs;
        }
        for (a, b) in self.now.iter_mut().zip(set.knobs) {
            *a += (b - *a) * 0.004;
        }
        let [one, two, acc, mix] = self.now;
        let accent = accent * acc;
        let work = self.tick == 0;
        self.tick = (self.tick + 1) % 8;
        match set.kind {
            COMB => {
                let over = comb_semitones(set.knobs[0]);
                // Two, a hair apart, for the two ears.
                if work {
                    for c in 0..2 {
                        let at = hz * ((over + [0.04, -0.04][c]) / 12.0).exp2();
                        self.work[c] = (fs / at).clamp(2.0, 0.056 * fs);
                    }
                    self.work[2] = corner(6500.0, fs);
                }
                let back = 0.95 * two;
                let keep = (1.0 - back * back).sqrt();
                let much = (mix + 0.5 * accent * (1.0 - mix)).min(1.0);
                std::array::from_fn(|c| {
                    let line = &mut self.short[c];
                    if line.now == 0.0 {
                        line.now = self.work[c];
                    }
                    line.now += (self.work[c] - line.now) * 0.003;
                    let echo = self.poles[c].low(line.read(line.now), self.work[2]);
                    let y = x[c] + back * echo;
                    line.put((y * 0.5).tanh() * 2.0);
                    x[c] + (y * keep - x[c]) * much
                })
            }
            PHASER => {
                let beats = phaser_beats(set.knobs[0]);
                self.turns[0] = (self.turns[0] + 1.0 / (beats * 4.0 * step)).fract();
                if work {
                    for c in 0..2 {
                        let sweep = (TAU * (self.turns[0] + 0.18 * c as f32)).sin();
                        self.work[c] = turn_at(700.0 * (1.5 * sweep + 1.6 * accent).exp2(), fs);
                    }
                }
                let back = 0.9 * two;
                std::array::from_fn(|c| {
                    let mut y = x[c] + back * self.last[c];
                    for z in &mut self.passes[c] {
                        y = pass(z, y, self.work[c]);
                    }
                    self.last[c] = y.tanh();
                    // What it takes away it gives back in level.
                    x[c] + mix * (0.5 * (x[c] + y) * (1.0 + 0.3 * back) - x[c])
                })
            }
            FORMANT => {
                if work {
                    let at = (4.0 * (one + (two - one) * accent)).clamp(0.0, 4.0);
                    let k = (at as usize).min(3);
                    let f = at - k as f32;
                    for ((w, a), b) in self.work.iter_mut().zip(VOWELS[k]).zip(VOWELS[k + 1]) {
                        *w = (PI * a * (b / a).powf(f) / fs).tan();
                    }
                    self.work[3] = corner(140.0, fs);
                }
                std::array::from_fn(|c| {
                    let mut y = 0.0;
                    for (n, band) in self.bands[c].iter_mut().enumerate() {
                        y += [3.0, 2.8, 1.6][n] * band.run(x[c], self.work[n], [4.0, 6.0, 7.0][n]);
                    }
                    // The bass goes round the mouth.
                    let low = self.poles[c].low(x[c], self.work[3]);
                    x[c] + mix * (low + y - x[c])
                })
            }
            RING => {
                let by = hz * ring_times(set.knobs[0]) * ((two - 0.5) * 2.0 / 12.0).exp2();
                self.turns[0] = (self.turns[0] + by / fs).fract();
                let much = mix * (1.0 - acc + accent);
                let turn = (TAU * self.turns[0]).sin();
                x.map(|v| v + much * (1.4 * v * turn - 0.5 * v))
            }
            SHIFT => {
                let by = shift_hz(one) * (1.0 + 2.0 * accent);
                self.turns[0] = (self.turns[0] + by / fs).fract();
                if work {
                    self.work[0] = corner(130.0, fs);
                }
                let (sin, cos) = (TAU * self.turns[0]).sin_cos();
                std::array::from_fn(|c| {
                    let low = self.poles[c].low(x[c], self.work[0]);
                    let (i, q) = self.quarter(c, x[c] - low);
                    // Up in one ear; in the other up as well, or down the further APART is open.
                    let side = if c == 0 { -1.0 } else { 2.0 * two - 1.0 };
                    let y = i * cos + side * q * sin;
                    x[c] + mix * (low + y - x[c])
                })
            }
            ENSEMBLE => {
                let speed = 4.0_f32.powf(2.0 * one - 1.0);
                self.turns[0] = (self.turns[0] + 0.55 * speed / fs).fract();
                self.turns[1] = (self.turns[1] + 3.1 * speed / fs).fract();
                if work {
                    self.work[0] = corner(160.0, fs);
                    for c in 0..2 {
                        let side = 0.5 * c as f32;
                        self.work[1 + c] = (TAU * (self.turns[0] + side)).sin()
                            + 0.35 * (TAU * (self.turns[1] + side)).sin();
                    }
                }
                let depth = two * (1.0 + 0.6 * accent);
                let ms = fs / 1000.0;
                std::array::from_fn(|c| {
                    let low = self.poles[c].low(x[c], self.work[0]);
                    let high = x[c] - low;
                    let slow = self.work[1 + c];
                    let line = &mut self.short[c];
                    // The places move in steps of eight frames, smoothed here.
                    self.last[c] += (depth * slow - self.last[c]) * 0.01;
                    line.put(high);
                    let a = line.read((7.0 + 2.6 * self.last[c]) * ms);
                    let b = line.read((11.0 - 2.2 * self.last[c]) * ms);
                    let wet = 0.75 * high + 0.62 * (a - 0.6 * b);
                    x[c] + mix * (low + wet - x[c])
                })
            }
            WIDENER => {
                const AT: [f32; 6] = [260.0, 480.0, 900.0, 1700.0, 3300.0, 6500.0];
                if work {
                    let by = (2.0 * two - 1.0).exp2();
                    for (a, hz) in self.work.iter_mut().zip(AT) {
                        *a = turn_at(hz * by, fs);
                    }
                    self.work[6] = corner(wide_hz(one), fs);
                }
                // The highs turned on their way, and the other way round in the other ear: one ear alone keeps the sound.
                let mut y = 0.5 * (x[0] + x[1]);
                for (z, a) in self.passes[0].iter_mut().zip(self.work) {
                    y = pass(z, y, a);
                }
                let side = y - self.poles[2].low(y, self.work[6]);
                let much = 0.7 * (mix + accent * (1.0 - mix));
                [x[0] + much * side, x[1] - much * side]
            }
            _ => {
                // At the top of ACCENT only accents are thrown in, at the bottom every note.
                let want = 1.0 - acc + acc * f32::from(u8::from(hit));
                self.open += (want - self.open) * 0.002;
                if work {
                    self.work[0] = corner(3200.0, fs);
                    self.work[1] = corner(220.0, fs);
                }
                let want = (echo_steps(set.knobs[0]) * step).min(1.25 * fs);
                let line = &mut self.long[0];
                if line.now == 0.0 {
                    line.now = want;
                }
                line.now += (want - line.now) * 0.0005;
                let at = line.now;
                let echo = [self.long[0].read(at), self.long[1].read(at)];
                let back = 0.95 * two;
                let mid = 0.5 * (x[0] + x[1]) * self.open;
                // From one ear to the other, darker each time.
                let a = self.poles[0].low(mid + back * echo[1], self.work[0]);
                let a = a - self.poles[1].low(a, self.work[1]);
                let b = self.poles[2].low(back.max(0.6) * echo[0], self.work[0]);
                self.long[0].put(a.tanh());
                self.long[1].put(b);
                [x[0] + mix * echo[0], x[1] + mix * echo[1]]
            }
        }
    }
}
