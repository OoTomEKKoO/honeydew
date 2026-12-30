//! ROOM ONE (type 1021): echo, what happens to the echoes, the room they stand in, and what keeps it all out of the way.
//! It takes the place of the delays and reverbs in the browser (owner, 30.12.).
//!
//! What makes it clean:
//! - The first echo comes as loud as ECHO says; REPEATS only says how much of it goes round again, and nothing that goes
//!   round comes back louder than it was.
//! - TIME is counted from the song's own beat, and a new TIME fades in rather than bending the pitch.
//! - An effect works on the echoes as they are *heard*: each of them once, however long they go on. Only BUILD sends them
//!   through it again and again.
//! - DUCK hears how far the sound stands out of its own loudness, so it works alike on quiet and loud tracks.

mod effects;
mod hall;

use crate::ProcessContext;
use crate::biquad::flush;

use effects::Slot;
use hall::Hall;

pub const ROOM_ONE: u16 = 1021;

pub const TIME: usize = 1;
/// REPEATS: how much of an echo goes round again.
pub const BACK: usize = 2;
/// L - R: how far the right side's time is from the left's.
pub const LEAN: usize = 3;
pub const TONE: usize = 4;
pub const WIDTH: usize = 5;
pub const ECHO: usize = 6;
pub const SOUND: usize = 7;
pub const SIDES: usize = 8;
pub const HOLD: usize = 9;
/// The two effects: which, its three knobs, and which echoes it takes.
pub const FX_1: usize = 10;
pub const FX_2: usize = 15;
/// From an effect's first param to its knobs, and to which echoes it takes.
pub const KNOBS: usize = 1;
pub const WHEN: usize = 4;
pub const LENGTH: usize = 20;
pub const DISTANCE: usize = 21;
pub const BRIGHT: usize = 22;
pub const MOTION: usize = 23;
pub const CLEAR: usize = 24;
pub const ROOM: usize = 25;
pub const KIND: usize = 26;
pub const PLACE: usize = 27;
pub const DUCK: usize = 28;
pub const RETURN: usize = 29;
pub const LOW: usize = 30;
pub const HIGH: usize = 31;
pub const SPREAD: usize = 32;
pub const MIX: usize = 33;
pub const DUCKED: usize = 34;
pub const PARAMS: usize = 35;

pub const TIMES: [&str; 14] = [
    "1/32", "1/16 T", "1/16", "1/8 T", "1/16 D", "1/8", "1/4 T", "1/8 D", "1/4", "1/2 T", "1/4 D",
    "1/2", "1/2 D", "1/1",
];
const BEATS: [f32; 14] = [
    0.125,
    1.0 / 6.0,
    0.25,
    1.0 / 3.0,
    0.375,
    0.5,
    2.0 / 3.0,
    0.75,
    1.0,
    4.0 / 3.0,
    1.5,
    2.0,
    3.0,
    4.0,
];
pub const SOUNDS: [&str; 4] = ["Clean", "Tape", "Analog", "Lo-Fi"];
/// Each side its own; first left, then right; a side's echo goes to the other one.
pub const SIDE_ITEMS: [&str; 3] = ["Stereo", "Ping Pong", "Cross"];
pub const EFFECTS: [&str; 13] = [
    "Off", "Tube", "Tape", "Filter", "Pitch", "Reverse", "Grains", "Chorus", "Phaser", "Shift",
    "Crush", "Stutter", "Blur",
];
pub const OFF: usize = 0;
pub const TUBE: usize = 1;
pub const TAPE: usize = 2;
pub const FILTER: usize = 3;
pub const PITCH: usize = 4;
pub const REVERSE: usize = 5;
pub const GRAINS: usize = 6;
pub const CHORUS: usize = 7;
pub const PHASER: usize = 8;
pub const SHIFT: usize = 9;
pub const CRUSH: usize = 10;
pub const STUTTER: usize = 11;
pub const BLUR: usize = 12;
/// Every echo; each second one; each more than the one before; as the dice fall.
pub const WHENS: [&str; 4] = ["All", "2nd", "Build", "Dice"];
pub const ALL: usize = 0;
pub const SECOND: usize = 1;
pub const BUILD: usize = 2;
pub const DICE: usize = 3;
pub const KINDS: [&str; 9] = [
    "Room", "Chamber", "Plate", "Hall", "Spring", "Cloud", "Shimmer", "Gated", "Reverse",
];
pub const SPRING: usize = 4;
pub const CLOUD: usize = 5;
pub const SHIMMER: usize = 6;
pub const GATED: usize = 7;
pub const BACKWARDS: usize = 8;
/// The room behind the echoes, beside them, or in their way round.
pub const PLACES: [&str; 3] = ["After Echo", "Beside", "In Loop"];
pub const DUCKS: [&str; 3] = ["Echo", "Room", "Both"];
pub const RETURNS: [&str; 6] = ["1/32", "1/16", "1/8", "1/4", "1/2", "1/1"];
const RETURN_BEATS: [f32; 6] = [0.125, 0.25, 0.5, 1.0, 2.0, 4.0];
/// PITCH's steps, STUTTER's counts, REVERSE's shares of an echo, FILTER's turns in one.
pub const STEPS: f32 = 12.0;
pub const COUNTS: [usize; 7] = [2, 3, 4, 6, 8, 12, 16];
pub const PARTS: [f32; 4] = [0.125, 0.25, 0.5, 1.0];
pub const TURNS: [f32; 8] = [0.125, 0.25, 0.5, 1.0, 1.5, 2.0, 3.0, 4.0];

/// ECHO's and ROOM's reach: silent at 0, 0 dB at three quarters, then up to this.
pub const LEVEL_DB: f32 = 12.0;
/// DUCK's most.
pub const DUCK_DB: f32 = 24.0;

const fn at(item: usize, count: usize) -> f32 {
    item as f32 / (count - 1) as f32
}

pub const DEFAULTS: [f32; PARAMS] = {
    let mut p = [0.0; PARAMS];
    p[0] = 1.0;
    p[TIME] = at(7, TIMES.len());
    p[BACK] = 0.45;
    p[LEAN] = 0.5;
    p[TONE] = 0.42;
    p[WIDTH] = 1.0;
    p[ECHO] = 0.6;
    p[SIDES] = at(1, SIDE_ITEMS.len());
    let mut k = 0;
    while k < 2 {
        let first = [FX_1, FX_2][k];
        p[first + KNOBS] = 0.5;
        p[first + KNOBS + 1] = 0.5;
        p[first + KNOBS + 2] = 1.0;
        k += 1;
    }
    p[LENGTH] = 0.45;
    p[DISTANCE] = 0.4;
    p[BRIGHT] = 0.5;
    p[MOTION] = 0.35;
    p[CLEAR] = 0.4;
    p[ROOM] = 0.55;
    p[KIND] = at(2, KINDS.len());
    p[DUCK] = 0.2;
    p[RETURN] = at(2, RETURNS.len());
    p[LOW] = 0.0;
    p[HIGH] = 1.0;
    p[SPREAD] = 0.5;
    p[MIX] = 0.5;
    p[DUCKED] = 1.0;
    p
};

/// Where an effect's three knobs stand when it is picked, so that it is worth hearing at once.
pub fn start(effect: usize) -> [f32; 3] {
    match effect {
        TUBE => [0.45, 0.5, 1.0],
        TAPE => [0.4, 0.45, 1.0],
        FILTER => [0.65, at(3, TURNS.len()), 0.45],
        // An octave up.
        PITCH => [1.0, 0.0, 0.8],
        REVERSE => [1.0, 0.5, 1.0],
        GRAINS => [0.35, 0.5, 0.8],
        CHORUS => [0.45, 0.3, 0.6],
        PHASER => [0.7, 0.25, 0.5],
        SHIFT => [0.35, 0.5, 0.7],
        CRUSH => [0.45, 0.4, 0.8],
        STUTTER => [at(2, COUNTS.len()), 0.3, 1.0],
        BLUR => [0.5, 0.6, 0.9],
        _ => [0.5, 0.5, 1.0],
    }
}

pub fn step(v: f32, count: usize) -> usize {
    (v.clamp(0.0, 1.0) * (count - 1) as f32).round() as usize
}

/// How many beats TIME is.
pub fn beats(v: f32) -> f32 {
    BEATS[step(v, BEATS.len())]
}

/// The right side's time as a share of the left's: a little is wide, the ends are half as long again and two thirds.
pub fn lean(v: f32) -> f32 {
    1.5_f32.powf(2.0 * v.clamp(0.0, 1.0) - 1.0)
}

/// How much of an echo goes round again.
pub fn back(v: f32) -> f32 {
    0.98 * v.clamp(0.0, 1.0)
}

/// ECHO's and ROOM's gain.
pub fn level(v: f32) -> f32 {
    let v = v.clamp(0.0, 1.0);
    if v >= 0.75 {
        gain(LEVEL_DB * (v - 0.75) / 0.25)
    } else {
        (v / 0.75).powi(2)
    }
}

/// How long the room of `kind` rings: every kind has its own reach, so that no place of LENGTH is out of place for it.
pub fn secs(kind: usize, v: f32) -> f32 {
    let (a, b): (f32, f32) = [
        (0.15, 1.5),
        (0.4, 3.0),
        (0.5, 6.0),
        (1.0, 15.0),
        (0.6, 5.0),
        (2.0, 40.0),
        (2.0, 25.0),
        (0.1, 0.8),
        (0.2, 2.0),
    ][kind.min(KINDS.len() - 1)];
    a * (b / a).powf(v.clamp(0.0, 1.0))
}

/// [`secs`] back.
pub fn length(kind: usize, long: f32) -> f32 {
    let (a, b) = (secs(kind, 0.0), secs(kind, 1.0));
    ((long / a).ln() / (b / a).ln()).clamp(0.0, 1.0)
}

/// LOW CUT and HIGH CUT; at the ends they are not there.
pub fn low_hz(v: f32) -> f32 {
    20.0 * 50.0_f32.powf(v)
}
pub fn high_hz(v: f32) -> f32 {
    1000.0 * 20.0_f32.powf(v)
}

pub(crate) fn gain(db: f32) -> f32 {
    10.0_f32.powf(db / 20.0)
}

/// Lets a usual sound through as it is and holds what runs away.
fn within(x: f32) -> f32 {
    let a = x.abs();
    if a <= 1.5 {
        x
    } else {
        (1.5 + 1.5 * ((a - 1.5) / (a + 1.5))).copysign(x)
    }
}

/// The last samples of one side.
#[derive(Clone)]
pub(crate) struct Ring {
    b: Vec<f32>,
    w: usize,
    /// How much of it was written since it was last cleared.
    used: usize,
}

impl Ring {
    pub fn new(samples: usize) -> Self {
        Self {
            b: vec![0.0; samples.max(8).next_power_of_two()],
            w: 0,
            used: 0,
        }
    }

    pub fn push(&mut self, x: f32) {
        let mask = self.b.len() - 1;
        self.b[self.w & mask] = flush(x);
        self.w = self.w.wrapping_add(1);
        self.used = (self.used + 1).min(self.b.len());
    }

    /// The most [`Self::at`] reaches back.
    pub fn reach(&self) -> f32 {
        (self.b.len() - 4) as f32
    }

    /// What was pushed `age` whole samples ago (1: the last one).
    pub fn whole(&self, age: usize) -> f32 {
        self.b[self.w.wrapping_sub(age) & (self.b.len() - 1)]
    }

    /// The same between two samples, over a straight line: for what is soft already.
    pub fn line(&self, age: f32) -> f32 {
        let age = age.clamp(1.0, self.reach());
        let k = age as usize;
        let t = age - k as f32;
        let a = self.whole(k);
        a + t * (self.whole(k + 1) - a)
    }

    /// The same over a curve through four, that keeps the highs.
    pub fn at(&self, age: f32) -> f32 {
        let age = age.clamp(1.0, self.reach());
        let k = age as usize;
        let t = age - k as f32;
        let q = self.whole(k);
        if t < 1e-4 {
            return q;
        }
        let (p, r, s) = (
            self.whole(k.max(2) - 1),
            self.whole(k + 1),
            self.whole(k + 2),
        );
        let (a, b, c) = (
            0.5 * (r - p),
            p - 2.5 * q + 2.0 * r - 0.5 * s,
            0.5 * (s - p) + 1.5 * (q - r),
        );
        ((c * t + b) * t + a) * t + q
    }

    pub fn clear(&mut self) {
        let mask = self.b.len() - 1;
        if self.used == self.b.len() {
            self.b.fill(0.0);
        } else {
            for k in 1..=self.used {
                self.b[self.w.wrapping_sub(k) & mask] = 0.0;
            }
        }
        self.used = 0;
    }
}

/// One pole.
#[derive(Clone, Copy, Default)]
pub(crate) struct Pole(f32);

impl Pole {
    pub fn low(&mut self, x: f32, a: f32) -> f32 {
        self.0 = flush(self.0 + a * (x - self.0));
        self.0
    }
    pub fn high(&mut self, x: f32, a: f32) -> f32 {
        x - self.low(x, a)
    }
}

/// [`Pole`]'s number for the edge `hz`.
pub(crate) fn pole(hz: f32, rate: f32) -> f32 {
    1.0 - (-std::f32::consts::TAU * hz.min(0.49 * rate) / rate).exp()
}

/// Two poles; low and high pass at once.
#[derive(Clone, Copy, Default)]
pub(crate) struct Svf(f32, f32);

/// [`Svf`]'s numbers.
#[derive(Clone, Copy, Default)]
pub(crate) struct Cut {
    g: f32,
    k: f32,
    a: f32,
}

impl Cut {
    pub fn new(hz: f32, q: f32, rate: f32) -> Self {
        let g = (std::f32::consts::PI * (hz / rate).min(0.45)).tan();
        let k = 1.0 / q;
        Self {
            g,
            k,
            a: 1.0 / (1.0 + g * (g + k)),
        }
    }
}

impl Svf {
    /// Low and high.
    pub fn go(&mut self, x: f32, c: Cut) -> (f32, f32) {
        let v3 = x - self.1;
        let v1 = c.a * (self.0 + c.g * v3);
        let v2 = self.1 + c.g * v1;
        self.0 = flush(2.0 * v1 - self.0);
        self.1 = flush(2.0 * v2 - self.1);
        (v2, x - c.k * v1 - v2)
    }
}

/// A small, quick random row.
#[derive(Clone, Copy)]
pub(crate) struct Dice(pub u32);

impl Dice {
    /// 0 … 1.
    pub fn next(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        (self.0 >> 8) as f32 / 16_777_216.0
    }
}

/// Where a side reads its line: a new place fades in.
#[derive(Clone, Copy)]
struct Head {
    now: f32,
    next: f32,
    fade: f32,
}

/// Every so many samples what the knobs say is worked out again.
const CONTROL: usize = 16;
/// The seconds a new place, sound or effect takes to come in.
const FADE: f32 = 0.03;

/// What the knobs say, worked out.
#[derive(Clone, Copy, Default)]
struct Says {
    back: f32,
    echo: f32,
    width: f32,
    room: f32,
    duck: f32,
    dry: f32,
    wet: f32,
    spread: f32,
    /// The way round: TONE's two edges and the sound's own.
    thin: f32,
    dark: Cut,
    low: Cut,
    high: Cut,
    /// How far tape drifts, in samples; how much it is pressed; how coarse.
    wobble: f32,
    press: f32,
    coarse: f32,
}

pub struct RoomOneState {
    rate: f32,
    p: [f32; PARAMS],
    /// The knobs as heard: they glide.
    heard: [f32; PARAMS],
    says: Says,
    line: [Ring; 2],
    heads: [Head; 2],
    fx: [Slot; 2],
    hall: Hall,
    /// The place in the running echo, 0 … 1, how far a sample goes, and which echo it is.
    phase: f64,
    step: f64,
    count: i64,
    /// How long TIME is, in samples.
    time: f32,
    tempo: f32,
    /// After a jump the effects that cut echoes to pieces come back over this.
    seam: f32,
    tick: usize,
    turn: f32,
    hold: f32,
    thin: [Pole; 2],
    dark: [Svf; 2],
    even: [Pole; 2],
    low: [Svf; 2],
    high: [Svf; 2],
    /// How loud an echo was before and after what it went through.
    was: f32,
    is: f32,
    /// DUCK's ear.
    env: f32,
    peak: f32,
    gain: f32,
    /// How long nothing came in or went out, in samples.
    quiet: f32,
    fresh: bool,
}

impl RoomOneState {
    pub fn new(params: &[f32], sample_rate: f32) -> Self {
        // A whole note at 60 BPM, half as long again, and read back over one more.
        let line = (11.0 * sample_rate) as usize;
        let mut new = Self {
            rate: sample_rate,
            p: DEFAULTS,
            heard: DEFAULTS,
            says: Says::default(),
            line: std::array::from_fn(|_| Ring::new(line)),
            heads: [Head {
                now: 1.0,
                next: 1.0,
                fade: 1.0,
            }; 2],
            fx: std::array::from_fn(|k| Slot::new(sample_rate, 0x5eed_1234 + 77 * k as u32)),
            hall: Hall::new(sample_rate),
            phase: 0.0,
            step: 0.0,
            count: 0,
            time: 1.0,
            tempo: 120.0,
            seam: 1.0,
            tick: 0,
            turn: 0.0,
            hold: 0.0,
            thin: Default::default(),
            dark: Default::default(),
            even: Default::default(),
            low: Default::default(),
            high: Default::default(),
            was: 1e-9,
            is: 1e-9,
            env: 0.0,
            peak: 1e-6,
            gain: 1.0,
            quiet: 0.0,
            fresh: true,
        };
        new.refresh(params, sample_rate);
        new.set_time();
        new
    }

    pub fn refresh(&mut self, params: &[f32], _: f32) {
        let p = std::array::from_fn(|i| params.get(i).copied().unwrap_or(DEFAULTS[i]));
        if p == self.p && !self.fresh {
            return;
        }
        self.p = p;
        if self.fresh {
            self.heard = self.p;
            self.work_out();
            for (slot, first) in self.fx.iter_mut().zip([FX_1, FX_2]) {
                slot.set(&self.p[first..first + 5], true);
            }
            self.hall.set(&self.p, true);
        }
        self.set_time();
        // A turned knob wakes nothing that is silent, but what is held is heard again.
        self.quiet = 0.0;
    }

    pub fn reset(&mut self) {
        self.line.iter_mut().for_each(Ring::clear);
        self.fx.iter_mut().for_each(Slot::clear);
        self.hall.clear();
        (self.thin, self.dark, self.even) =
            (Default::default(), Default::default(), Default::default());
        (self.low, self.high) = (Default::default(), Default::default());
        (self.was, self.is) = (1e-9, 1e-9);
        (self.env, self.peak, self.gain) = (0.0, 1e-6, 1.0);
        (self.hold, self.quiet, self.fresh) = (0.0, 0.0, true);
        self.heard = self.p;
        self.work_out();
        for head in &mut self.heads {
            (head.now, head.fade) = (head.next, 1.0);
        }
    }

    fn set_time(&mut self) {
        let beat = 60.0 / self.tempo * self.rate;
        // As long as the line holds: longer than a slow song's whole note, half of it, and so on.
        let mut time = beats(self.p[TIME]) * beat;
        while time * 2.55 > self.line[0].reach() {
            time *= 0.5;
        }
        self.time = time.max(32.0);
        self.step = 1.0 / f64::from(self.time);
        for (head, share) in self.heads.iter_mut().zip([1.0, lean(self.p[LEAN])]) {
            let to = (self.time * share).round();
            if self.fresh {
                (head.now, head.fade) = (to, 1.0);
            }
            if head.fade >= 1.0 {
                head.fade = if to == head.now { 1.0 } else { 0.0 };
                head.next = to;
            }
        }
    }

    pub fn prepare_block(&mut self, context: ProcessContext) {
        if context.tempo_bpm != self.tempo {
            self.tempo = context.tempo_bpm;
            self.set_time();
        }
        if context.playing && context.start_beat >= 0.0 {
            let beat = f64::from(60.0 / self.tempo * self.rate);
            let echoes = context.start_beat * beat * self.step;
            let (count, phase) = (echoes.floor(), echoes.fract());
            let off = (self.count as f64 + self.phase - echoes).abs();
            // A little is only counting; more is a jump.
            if off > 4.0 * self.step {
                self.seam = 0.0;
                (self.count, self.phase) = (count as i64, phase);
                self.new_echo();
            } else if self.count == count as i64 {
                self.phase = phase;
            }
        }
    }

    fn new_echo(&mut self) {
        for slot in &mut self.fx {
            slot.new_echo(self.count);
        }
    }

    /// The knobs as heard, in numbers.
    fn work_out(&mut self) {
        let (p, rate) = (&self.heard, self.rate);
        let tone = 2.0 * p[TONE] - 1.0;
        let sound = step(self.p[SOUND], SOUNDS.len());
        // (highs, lows, drift, press, coarse)
        let (top, bottom, wobble, press, coarse): (f32, f32, f32, f32, f32) = [
            (19_000.0, 18.0, 0.0, 0.0, 0.0),
            (9_500.0, 45.0, 0.0011, 0.5, 0.0),
            (5_200.0, 70.0, 0.0004, 0.35, 0.0),
            (4_300.0, 160.0, 0.0, 0.2, 1.0),
        ][sound];
        let dark = (-tone).max(0.0);
        let thin = tone.max(0.0);
        let mix = p[MIX];
        self.says = Says {
            back: back(p[BACK]),
            echo: level(p[ECHO]),
            width: p[WIDTH],
            room: level(p[ROOM]),
            duck: DUCK_DB * p[DUCK],
            dry: (2.0 * (1.0 - mix)).min(1.0),
            wet: (2.0 * mix).min(1.0),
            spread: 2.0 * p[SPREAD],
            thin: pole(bottom.max(20.0 * 60.0_f32.powf(thin)), rate),
            dark: Cut::new(top * (450.0 / top).powf(dark), 0.6, rate),
            low: Cut::new(low_hz(p[LOW]), 0.707, rate),
            high: Cut::new(high_hz(p[HIGH]), 0.707, rate),
            wobble: wobble * rate,
            press,
            coarse,
        };
    }

    fn control(&mut self) {
        let glide = 1.0 - (-(CONTROL as f32) / (0.012 * self.rate)).exp();
        let mut moved = false;
        for (heard, to) in self.heard.iter_mut().zip(&self.p) {
            if *heard != *to {
                *heard += glide * (to - *heard);
                if (*heard - to).abs() < 1e-4 {
                    *heard = *to;
                }
                moved = true;
            }
        }
        if moved {
            self.work_out();
        }
        for head in &mut self.heads {
            if head.fade >= 1.0 && head.now != head.next {
                head.now = head.next;
            }
        }
        if self.heads.iter().any(|h| h.fade >= 1.0) {
            self.set_time();
        }
        for (slot, first) in self.fx.iter_mut().zip([FX_1, FX_2]) {
            slot.set(&self.p[first..first + 5], false);
            slot.control(self.phase as f32 + self.count.rem_euclid(1024) as f32);
        }
        self.hall.set(&self.p, false);
    }

    pub fn process_frame(&mut self, l: f32, r: f32) -> (f32, f32) {
        self.fresh = false;
        let x = [l, r];
        // Asleep: nothing came for longer than anything rings.
        if l.abs().max(r.abs()) > 1e-6 {
            self.quiet = 0.0;
        } else if self.quiet > 3.0 * self.time + self.rate {
            self.pass();
            return (l * self.says.dry, r * self.says.dry);
        }
        if self.tick == 0 {
            self.control();
            self.tick = CONTROL;
        }
        self.tick -= 1;
        let says = self.says;
        let fade = 1.0 / (FADE * self.rate);
        let hold = f32::from(self.p[HOLD] >= 0.5);
        self.hold = (self.hold + (hold - self.hold).clamp(-2.0 * fade, 2.0 * fade)).clamp(0.0, 1.0);
        self.seam = (self.seam + 4.0 * fade).min(1.0);
        // Within a hundred seconds, after which all the drifts are round.
        self.turn = (self.turn + 1.0 / self.rate) % 100.0;

        // What comes round.
        let drift = says.wobble * (1.0 - self.hold);
        let wobble = if drift > 0.0 {
            let t = std::f32::consts::TAU * self.turn;
            drift * (1.0 + 0.85 * (0.55 * t).sin() + 0.13 * (6.3 * t).sin())
        } else {
            0.0
        };
        let into_echo = self.phase as f32 * self.time;
        let mut came = [0.0; 2];
        let mut heard = [0.0; 2];
        for c in 0..2 {
            let head = &mut self.heads[c];
            let new = if head.fade < 1.0 {
                head.fade = (head.fade + fade).min(1.0);
                Some(0.5 - 0.5 * (std::f32::consts::PI * head.fade).cos())
            } else {
                None
            };
            let line = &self.line[c];
            let read = |q: f32| {
                // Place `q` of the echo that runs, wherever in it we are.
                let off = into_echo - q + wobble;
                let a = line.at(head.now + off);
                match new {
                    Some(t) => a + t * (line.at(head.next + off) - a),
                    None => a,
                }
            };
            came[c] = read(into_echo);
            heard[c] = effects::cut_up(
                &self.fx,
                &read,
                (c, into_echo, self.time),
                self.seam,
                came[c],
                false,
            );
        }
        // Its own sound, each time round.
        let colour = |s: &mut Self, v: [f32; 2]| {
            std::array::from_fn(|c| {
                let v = s.thin[c].high(v[c], says.thin);
                let v = s.dark[c].go(v, says.dark).0;
                press(v, says.press, says.coarse)
            })
        };
        let plain: [f32; 2] = colour(self, came);
        // As it is heard: what the effects make of it; what goes round only where they BUILD.
        let builds = self.fx.iter().any(Slot::builds);
        let cut = [heard[0] - came[0], heard[1] - came[1]];
        let mut out = [plain[0] + cut[0], plain[1] + cut[1]];
        let mut round = plain;
        if builds {
            for c in 0..2 {
                let (line, head) = (&self.line[c], self.heads[c]);
                let read = |q: f32| line.at(head.now + into_echo - q + wobble);
                round[c] += effects::cut_up(
                    &self.fx,
                    &read,
                    (c, into_echo, self.time),
                    self.seam,
                    came[c],
                    true,
                ) - came[c];
            }
        }
        let place = (into_echo / self.time, self.time);
        for slot in &mut self.fx {
            if slot.builds() {
                // The first echo is as played, each after it once more through it.
                round = slot.go(round, place);
            } else {
                out = slot.go(out, place);
            }
        }

        // The room, where it stands.
        let input = [x[0] * (1.0 - self.hold), x[1] * (1.0 - self.hold)];
        let spread = |v: [f32; 2], w: f32| {
            let (m, s) = (0.5 * (v[0] + v[1]), 0.5 * w * (v[0] - v[1]));
            [m + s, m - s]
        };
        let echo = spread(out, says.width).map(|v| v * says.echo);
        let where_ = step(self.p[PLACE], PLACES.len());
        let still = self.hold > 0.5;
        let mut room = [0.0; 2];
        if says.room > 1e-4 || where_ == 2 {
            let feed = match where_ {
                0 => [input[0] + echo[0], input[1] + echo[1]],
                1 => input,
                _ => [input[0] + round[0], input[1] + round[1]],
            };
            room = self.hall.go(feed, still);
            if where_ == 2 {
                for c in 0..2 {
                    round[c] = 0.6 * round[c] + 0.75 * room[c];
                }
            }
        }

        // Round again, and never louder than it came; nor does what BUILDs die of it.
        let power = |v: [f32; 2]| 0.5 * (v[0] * v[0] + v[1] * v[1]);
        let slow = 1.0 / (0.25 * self.rate);
        self.was = (self.was + slow * (power(came) - self.was)).max(1e-9);
        self.is = (self.is + slow * (power(round) - self.is)).max(1e-9);
        let over = (self.was / self.is)
            .sqrt()
            .min(if builds { 1.6 } else { 1.0 });
        let kept = says.back * over;
        for c in 0..2 {
            let v = round[c] * kept;
            round[c] = v + self.hold * (came[c] - v);
        }
        let back = match step(self.p[SIDES], SIDE_ITEMS.len()) {
            1 => {
                let one = 0.6 * (input[0] + input[1]);
                [one + round[1], round[0]]
            }
            2 => [input[0] + round[1], input[1] + round[0]],
            _ => [input[0] + round[0], input[1] + round[1]],
        };
        // Held, each side keeps its own.
        for c in 0..2 {
            let held = input[c] + round[c];
            self.line[c].push(within(back[c] + self.hold * (held - back[c])));
        }

        // DUCK: by how far the sound stands out of its own loudness.
        let now = power(x);
        let quick = if now > self.env { 0.02 } else { 0.0006 };
        self.env = flush(self.env + quick * (now - self.env));
        self.peak = (self.peak * (1.0 - 0.3 / self.rate))
            .max(self.env)
            .max(1e-9);
        let mut duck = [1.0; 2];
        if says.duck > 0.05 {
            let stands = 10.0 * (self.env / self.peak).max(1e-6).log10();
            let over = ((stands + 22.0) / 14.0).clamp(0.0, 1.0);
            let want = gain(-says.duck * over);
            let beat = 60.0 / self.tempo * self.rate;
            let long = RETURN_BEATS[step(self.p[RETURN], RETURNS.len())] * beat;
            // Back within RETURN; down within a few milliseconds.
            let rate = if want < self.gain {
                1.0 / (0.006 * self.rate)
            } else {
                2.5 / long
            };
            self.gain += rate.min(1.0) * (want - self.gain);
            duck = match step(self.p[DUCKED], DUCKS.len()) {
                0 => [self.gain, 1.0],
                1 => [1.0, self.gain],
                _ => [self.gain; 2],
            };
        } else {
            self.gain = 1.0;
        }

        let both = std::array::from_fn(|c| echo[c] * duck[0] + room[c] * says.room * duck[1]);
        let both = spread(both, says.spread);
        let mut y = x.map(|v| v * says.dry);
        let mut loud = 0.0_f32;
        for c in 0..2 {
            let mut v = both[c];
            // At their ends they are not there.
            if self.heard[LOW] > 0.0 {
                v = self.low[c].go(v, says.low).1;
            }
            if self.heard[HIGH] < 1.0 {
                v = self.high[c].go(v, says.high).0;
            }
            v = self.even[c].high(v, 5.0 / self.rate * std::f32::consts::TAU);
            loud = loud.max(v.abs());
            y[c] += v * says.wet;
        }
        self.quiet = if loud > 1e-5 || power(came) > 1e-10 {
            0.0
        } else {
            self.quiet + 1.0
        };
        self.pass();
        (y[0], y[1])
    }

    /// The clock goes on.
    fn pass(&mut self) {
        self.phase += self.step;
        if self.phase >= 1.0 {
            self.phase -= 1.0;
            self.count += 1;
            self.new_echo();
        }
    }
}

/// Pressed like tape: a quiet sound stays, a loud one leans over.
fn press(v: f32, much: f32, coarse: f32) -> f32 {
    let mut v = v;
    if much > 0.0 {
        let k = v * (1.0 + much);
        let bent = k / (1.0 + 0.45 * k * k).sqrt() / (1.0 + much);
        v += much * (bent - v);
    }
    if coarse > 0.0 {
        // Steps that follow how loud it is, as an old sampler's ten bits do.
        let unit = (0.004 + 0.03 * v.abs()) * coarse;
        v = (v / unit).round() * unit;
    }
    v
}

#[cfg(test)]
mod tests;
