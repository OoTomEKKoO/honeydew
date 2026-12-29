//! One note of the sampler: its way through the sound, its grains, and the shaper, filter and envelope behind them.

use super::source::Source;
use super::spectral::{Part, Scratch, Stretch, Work};
use super::*;
use crate::filter_models::{self, Run, Setup};
use crate::slicer::s_curve;
use crate::wavetable::FrameTable;

/// The grains a voice has, and the most of all voices together.
const GRAINS_EACH: usize = 24;
const GRAINS_ALL: usize = 160;
/// Below this a voice that fades is over.
const SILENT: f32 = 1e-4;
/// The time a voice that is cut takes to be gone, in seconds.
const CUT_SECONDS: f32 = 0.003;
/// The machine the character 12 BIT is made after ran at this rate.
const OLD_RATE: f32 = 26_040.0;

/// A number from 0 to 1 (xorshift).
pub(super) fn random(state: &mut u32) -> f32 {
    let mut x = *state;
    x ^= x << 13;
    x ^= x >> 17;
    x ^= x << 5;
    *state = x;
    (x >> 8) as f32 / 16_777_216.0
}

fn both_ways(rng: &mut u32) -> f32 {
    2.0 * random(rng) - 1.0
}

fn ratio(semitones: f32) -> f32 {
    (semitones / 12.0).exp2()
}

/// What all voices of a piece have in common.
pub(super) struct Shared<'a> {
    pub p: &'a [f32; PARAMS],
    pub source: &'a Source,
    pub rate: f32,
    pub tempo: f32,
    pub beat_speed: f32,
    pub root: f32,
    pub bend: f32,
    /// The grains sounding in all voices.
    pub sounding: usize,
    /// The part that plays now, for the voices of no slice.
    pub whole: Option<(f64, f64)>,
    /// The times of attack, hold, decay and release, of the filter's attack and decay and of the pitch's decay, in frames.
    pub env: [f32; 7],
}

/// What a note begins with.
pub(super) struct Start {
    pub key: u8,
    pub from: u8,
    pub glide: f32,
    pub velocity: f32,
    pub pan: f32,
    pub lo: f64,
    pub hi: f64,
    pub reverse: bool,
    /// It plays on when its key is let go.
    pub rings: bool,
    /// Its slice begins again until then.
    pub again: bool,
    pub slice: Option<usize>,
    pub zone: usize,
    pub set: SliceSettings,
    pub fx: SliceFx,
    pub seed: f32,
}

#[derive(Clone, Copy, Default, PartialEq)]
enum Stage {
    #[default]
    Idle,
    Attack,
    Hold,
    Decay,
    Release,
    Cut,
}

#[derive(Clone, Copy, Default)]
struct Grain {
    on: bool,
    /// Where it reads, and how far it goes a frame (backwards below 0).
    at: f64,
    step: f64,
    age: u32,
    long: u32,
    /// The parts of it that rise and fall.
    edges: [f32; 2],
    gains: [f32; 2],
    level: usize,
    pitch: f32,
}

pub(super) fn smooth(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

impl Grain {
    fn window(&self, age: f32) -> f32 {
        let t = age / self.long as f32;
        smooth(t / self.edges[0]) * smooth((1.0 - t) / self.edges[1])
    }
}

/// What the shape `kind` ([`SHAPERS`]) makes of `x`.
pub(super) fn bent(kind: usize, x: f64) -> f64 {
    match kind {
        1 => x.tanh(),
        2 => x.clamp(-1.0, 1.0),
        _ => (x * std::f64::consts::FRAC_PI_2).sin(),
    }
}

/// A clipping shape integrated between two frames, so that it folds little back.
#[derive(Clone, Copy, Default)]
struct Shape {
    x: f64,
}

impl Shape {
    /// `kind` as in [`SHAPERS`].
    fn run(&mut self, kind: usize, x: f64) -> f64 {
        use std::f64::consts::{FRAC_PI_2, LN_2};
        let f = |x: f64| bent(kind, x);
        let area = |x: f64| match kind {
            1 => x.abs() + (-2.0 * x.abs()).exp().ln_1p() - LN_2,
            2 if x.abs() <= 1.0 => 0.5 * x * x,
            2 => x.abs() - 0.5,
            _ => -(x * FRAC_PI_2).cos() / FRAC_PI_2,
        };
        let was = std::mem::replace(&mut self.x, x);
        let way = x - was;
        match way.abs() < 1e-5 {
            true => f(0.5 * (x + was)),
            false => (area(x) - area(was)) / way,
        }
    }
}

/// What one side of the voice remembers between frames.
#[derive(Clone, Copy, Default)]
struct Side {
    drive: Shape,
    shape: Shape,
    dull: f32,
    tilt: f32,
    tone: f32,
    dc: f32,
    /// The frame an old machine holds, and the one CRUSH does.
    old: f32,
    crushed: f32,
}

pub(super) struct Voice {
    pub key: u8,
    pub age: u64,
    /// Which of the sounds it plays.
    pub zone: usize,
    /// The last frame it gave.
    pub last: [f32; 2],
    stage: Stage,
    env: f32,
    /// Frames since the note began, and since its stage did.
    time: f32,
    stage_time: f32,
    note: f32,
    glide: f32,
    velocity: f32,
    pan: f32,
    lo: f64,
    hi: f64,
    pos: f64,
    way: f64,
    /// How far it went since it began, in frames of the sound, and which repeat of a roll it is in.
    gone: f64,
    turn: u32,
    /// The head went over the end; only its grains still sound.
    over: bool,
    /// It has begun again from its end.
    wrapped: bool,
    looping: bool,
    rings: bool,
    again: bool,
    slice: Option<usize>,
    set: SliceSettings,
    fx: SliceFx,
    drift: [f32; 2],
    wobble: [f32; 2],
    grains: [Grain; GRAINS_EACH],
    next: f32,
    /// Where the last grain began and the frames since.
    grain_from: Option<(f64, f64)>,
    sides: [Side; 2],
    old_phase: f32,
    crush_phase: f32,
    filter: [Run; 2],
    slice_filter: [Run; 2],
    gains: Option<[f32; 2]>,
    /// Where CYCLES is in its turn: in the middle and to either side.
    phases: [f64; 3],
    /// Only some voices can play SPECTRAL.
    stretch: Option<Box<Stretch>>,
    /// CYCLES' voices of UNISON beside those, and the wave of its FM.
    more: [f64; 6],
    fm: f64,
    /// RING's wave, and how far GATE is open.
    ring: f64,
    gate: f32,
    /// The frame FORM's CRUSH holds, left and right.
    held: [f32; 2],
    held_phase: f32,
    folds: [Shape; 2],
    /// Where the last grains were taken and at which pitch, for ECHO.
    past: [(f64, f32); 8],
    /// How many grains came, and of a burst how many are left.
    grains_made: usize,
    burst: u32,
}

impl Voice {
    /// App thread.
    pub fn new(rate: f32, spectral: bool) -> Self {
        let line = (rate / 20.0) as usize + 8;
        Self {
            key: 0,
            age: 0,
            zone: 0,
            last: [0.0; 2],
            stage: Stage::Idle,
            env: 0.0,
            time: 0.0,
            stage_time: 0.0,
            note: 0.0,
            glide: 0.0,
            velocity: 0.0,
            pan: 0.5,
            lo: 0.0,
            hi: 0.0,
            pos: 0.0,
            way: 1.0,
            gone: 0.0,
            turn: 0,
            over: false,
            wrapped: false,
            looping: false,
            rings: false,
            again: false,
            slice: None,
            set: SliceSettings::default(),
            fx: SliceFx::default(),
            drift: [0.0; 2],
            wobble: [0.0; 2],
            grains: [Grain::default(); GRAINS_EACH],
            next: 0.0,
            grain_from: None,
            sides: [Side::default(); 2],
            old_phase: 1.0,
            crush_phase: 1.0,
            filter: [Run::new(line), Run::new(line)],
            slice_filter: [Run::new(8), Run::new(8)],
            gains: None,
            phases: [0.0; 3],
            stretch: spectral.then(|| Box::new(Stretch::new())),
            more: [0.0; 6],
            fm: 0.0,
            ring: 0.0,
            gate: 1.0,
            held: [0.0; 2],
            held_phase: 1.0,
            folds: [Shape::default(); 2],
            past: [(0.0, 0.0); 8],
            grains_made: 0,
            burst: 0,
        }
    }

    pub fn start(&mut self, age: u64, s: Start) {
        self.key = s.key;
        self.age = age;
        (self.zone, self.wrapped) = (s.zone, false);
        self.phases = [0.0, 0.33 * f64::from(s.seed), 0.71 * f64::from(s.seed)];
        if let Some(stretch) = &mut self.stretch {
            stretch.start();
        }
        self.more = std::array::from_fn(|k| (f64::from(s.seed) + 0.618 * (k + 1) as f64).fract());
        (self.fm, self.ring, self.gate) = (0.0, 0.0, 1.0);
        (self.held, self.held_phase) = ([0.0; 2], 1.0);
        self.folds = [Shape::default(); 2];
        (self.grains_made, self.burst) = (0, 0);
        self.last = [0.0; 2];
        self.stage = Stage::Attack;
        (self.env, self.time, self.stage_time) = (0.0, 0.0, 0.0);
        self.note = f32::from(s.from);
        self.go_to(s.key, s.glide);
        (self.velocity, self.pan) = (s.velocity, s.pan);
        (self.lo, self.hi) = (s.lo, s.hi);
        (self.pos, self.way) = match s.reverse {
            true => (s.hi - 1.0, -1.0),
            false => (s.lo, 1.0),
        };
        (self.gone, self.turn, self.over, self.looping) = (0.0, 0, false, false);
        (self.rings, self.again) = (s.rings, s.again);
        (self.slice, self.set, self.fx) = (s.slice, s.set, s.fx);
        self.drift = [2.0 * s.seed - 1.0; 2];
        self.wobble = [s.seed, (s.seed * 7.3).fract()];
        self.grains = [Grain::default(); GRAINS_EACH];
        (self.next, self.grain_from) = (0.0, None);
        self.sides = [Side::default(); 2];
        (self.old_phase, self.crush_phase) = (1.0, 1.0);
        self.filter.iter_mut().for_each(Run::reset);
        self.slice_filter.iter_mut().for_each(Run::reset);
        self.gains = None;
    }

    pub fn sounds(&self) -> bool {
        self.stage != Stage::Idle
    }

    pub fn is_held(&self) -> bool {
        matches!(self.stage, Stage::Attack | Stage::Hold | Stage::Decay)
    }

    pub fn stop(&mut self) {
        self.stage = Stage::Idle;
        self.last = [0.0; 2];
    }

    pub fn cut(&mut self) {
        if self.sounds() {
            self.stage = Stage::Cut;
        }
    }

    /// Its key is up: it fades, unless it rings on to its end (a loop has none).
    pub fn let_go(&mut self) {
        if self.is_held() && (!self.rings || self.looping) {
            self.stage = Stage::Release;
        }
    }

    pub fn go_to(&mut self, key: u8, glide: f32) {
        self.key = key;
        let to = f32::from(key);
        if glide < 1.0 {
            self.note = to;
        }
        self.glide = (to - self.note) / glide.max(1.0);
    }

    pub fn place(&self) -> f64 {
        self.pos.clamp(self.lo, self.hi)
    }

    pub fn level(&self) -> f32 {
        self.env * self.velocity
    }

    pub fn grains(&self) -> usize {
        self.grains.iter().filter(|g| g.on && self.sounds()).count()
    }

    pub fn each_grain(&self, mut tell: impl FnMut([f32; 4])) {
        for g in self.grains.iter().filter(|g| g.on) {
            let level = g.window(g.age as f32) * self.env;
            let long = g.long as f64 * g.step.abs();
            tell([g.at as f32, long as f32, g.pitch, level]);
        }
    }

    /// Adds the voice to `left` and `right`, at most [`PIECE`] frames.
    /// How urgently it needs a turn at the partials ([`Stretch::wants`]).
    pub fn wants(&self) -> Option<isize> {
        let stretch = self.stretch.as_ref()?;
        self.sounds().then(|| stretch.wants()).flatten()
    }

    pub fn render(
        &mut self,
        s: &Shared,
        scratch: &mut Scratch,
        rng: &mut u32,
        left: &mut [f32],
        right: &mut [f32],
    ) {
        let n = left.len();
        if let (None, Some((lo, hi))) = (self.slice, s.whole) {
            (self.lo, self.hi) = (lo, hi);
        }
        let p = s.p;
        let mode = item(p[MODE], MODES.len());
        let frozen = p[FREEZE] >= 0.5 && self.slice.is_none();
        let kind = item(p[LOOP], LOOPS.len());
        self.looping = match self.slice {
            Some(_) => self.again,
            // Turns have no end of their own.
            None => kind > 0 || frozen || mode == CYCLES,
        };
        let base = s.source.rate / f64::from(s.rate);
        let semitones = self.pitch(s, rng, n);
        let pitch = f64::from(ratio(semitones));
        let hz = 440.0 * ratio(s.root - 69.0 + semitones);
        let (mut l, mut r) = ([0.0_f32; PIECE], [0.0_f32; PIECE]);
        let turns = (mode == CYCLES).then(|| s.source.cycles()).flatten();
        let spectral = mode == SPECTRAL && self.stretch.is_some();
        let in_grains =
            !spectral && turns.is_none() && (matches!(mode, TEXTURE | GRAINS | SPECTRAL) || frozen);
        if let Some(turns) = turns {
            let speed = if frozen { 0.0 } else { 2.0 * p[C_SPEED] };
            let head = base * f64::from(speed * s.beat_speed);
            self.turns(s, turns, hz, head, &mut l[..n], &mut r[..n]);
        } else if spectral {
            let speed = if frozen {
                0.0
            } else {
                texture_speed(p[X_SPEED]) / stretch_times(p[X_STRETCH])
            };
            let head = base * f64::from(speed * s.beat_speed);
            let (step, pitch) = (base * pitch, pitch as f32);
            let (l, r) = (&mut l[..n], &mut r[..n]);
            self.partials(s, scratch, rng, (step, head, pitch, hz), l, r);
        } else if in_grains {
            let speed = match mode {
                _ if frozen => 0.0,
                TEXTURE => texture_speed(p[T_SPEED]),
                GRAINS => texture_speed(p[G_SPEED]),
                _ => 1.0,
            };
            let head = base * f64::from(speed * s.beat_speed);
            self.cloud(s, rng, mode, base * pitch, head, &mut l[..n], &mut r[..n]);
        } else {
            let step = base * pitch * f64::from(tape_speed(p[SPEED]) * s.beat_speed);
            self.tape(s, step, &mut l[..n], &mut r[..n]);
            self.colour(s, rng, &mut l[..n], &mut r[..n]);
        }
        if mode == REPITCH {
            self.form(s, hz, &mut l[..n], &mut r[..n]);
        }
        self.shape(s, &mut l[..n], &mut r[..n]);
        self.filter(s, &mut l[..n], &mut r[..n]);
        // The level: velocity, punch, the slice's own and where it stands between left and right.
        let quiet = 1.0 - p[VELOCITY] * (1.0 - self.velocity);
        let level = quiet * self.set.gain * (p[LEVEL] / 0.8).powi(2);
        let at = (self.pan + p[PAN] - 0.5).clamp(0.0, 1.0);
        let to = [
            (2.0 - 2.0 * at).min(1.0) * level,
            (2.0 * at).min(1.0) * level,
        ];
        let from = self.gains.replace(to).unwrap_or(to);
        let punch = 1.5 * p[PUNCH];
        let fall = (-1.0 / (0.012 * s.rate)).exp();
        let mut hit = match punch > 0.0 {
            true => punch * (-self.time / (0.012 * s.rate)).exp(),
            false => 0.0,
        };
        for i in 0..n {
            let env = self.envelope(s) * (1.0 + hit);
            hit *= fall;
            let t = (i + 1) as f32 / n as f32;
            self.last = [
                l[i] * env * (from[0] + (to[0] - from[0]) * t),
                r[i] * env * (from[1] + (to[1] - from[1]) * t),
            ];
            left[i] += self.last[0];
            right[i] += self.last[1];
        }
        self.time += n as f32;
        let done = self.over && !(in_grains && self.grains.iter().any(|g| g.on));
        if done || (matches!(self.stage, Stage::Release | Stage::Cut) && self.env < SILENT) {
            self.stop();
        }
    }

    /// The next frame of the envelope.
    fn envelope(&mut self, s: &Shared) -> f32 {
        let [attack, hold, decay, release, ..] = s.env;
        self.stage_time += 1.0;
        let falls = |time: f32| (4.6 / time).min(1.0);
        match self.stage {
            Stage::Attack => {
                self.env += 1.0 / attack.max(1.0);
                if self.env >= 1.0 {
                    self.env = 1.0;
                    (self.stage, self.stage_time) = (Stage::Hold, 0.0);
                }
            }
            Stage::Hold => {
                if s.p[HOLD] <= 0.0 || self.stage_time >= hold {
                    self.stage = Stage::Decay;
                }
            }
            Stage::Decay => {
                let to = s.p[SUSTAIN];
                self.env += (to - self.env) * falls(decay);
                // A note that fell to nothing under its key is over.
                if to <= 0.0 && self.env < SILENT {
                    self.stage = Stage::Release;
                }
            }
            // The least release is long enough not to click.
            Stage::Release => self.env -= self.env * falls(release.max(0.004 * s.rate)),
            Stage::Cut => self.env -= self.env * falls(CUT_SECONDS * s.rate),
            Stage::Idle => {}
        }
        self.env
    }

    /// Its pitch in semitones over the sound's own, and on by `n` frames.
    fn pitch(&mut self, s: &Shared, rng: &mut u32, n: usize) -> f32 {
        let p = s.p;
        let to = f32::from(self.key);
        let moved = self.note + self.glide * n as f32;
        self.note = match self.glide == 0.0 || (to - moved) * self.glide <= 0.0 {
            true => to,
            false => moved,
        };
        let key = match p[KEY] >= 0.5 && self.slice.is_none() {
            true => self.note - s.root,
            false => 0.0,
        };
        let tune = (48.0 * p[SEMI] - 24.0).round() + 2.0 * p[FINE] - 1.0;
        let fall = (-4.6 * self.time / s.env[6].max(1.0)).exp();
        let env = (48.0 * p[PITCH_ENV] - 24.0) * fall;
        let mut own = 0.0;
        if p[DRIFT] > 0.0 {
            if (self.drift[1] - self.drift[0]).abs() < 0.05 {
                self.drift[1] = both_ways(rng);
            }
            self.drift[0] += (self.drift[1] - self.drift[0]) * n as f32 / (0.35 * s.rate);
            own += self.drift[0] * 0.3 * p[DRIFT];
        }
        if p[WOBBLE] > 0.0 && item(p[MODE], MODES.len()) == REPITCH {
            // Slow from the reels, fast from the capstan.
            for (w, hz) in self.wobble.iter_mut().zip([0.7, 6.4]) {
                *w = (*w + hz * n as f32 / s.rate).fract();
            }
            let wave = |w: f32| (std::f32::consts::TAU * w).sin();
            own +=
                p[WOBBLE] * p[WOBBLE] * (0.6 * wave(self.wobble[0]) + 0.12 * wave(self.wobble[1]));
        }
        if self.slice.is_some() {
            let through = (self.gone / (self.hi - self.lo).max(1.0)).clamp(0.0, 1.0) as f32;
            own += self.fx.bend * through;
        }
        // Of its slice, or of its zone.
        own += self.set.pitch;
        key + tune + env + own + s.bend
    }

    /// Where a loop begins again, and whether it turns around at its ends; `None` without one.
    fn repeats(&self, s: &Shared) -> Option<(f64, bool)> {
        if self.slice.is_some() {
            return self.again.then_some((self.lo, false));
        }
        let kind = item(s.p[LOOP], LOOPS.len());
        let from = f64::from(s.p[LOOP_START]) * s.source.frames as f64;
        let from = from.clamp(self.lo, (self.hi - 32.0).max(self.lo));
        (kind > 0).then_some((from, kind == 2))
    }

    /// The head on by `step` frames of the sound.
    fn advance(&mut self, step: f64, repeats: Option<(f64, bool)>) {
        self.pos += step * self.way;
        self.gone += step;
        if self.fx.roll > 1 && self.slice.is_some() && !self.over {
            let part = (self.hi - self.lo) / f64::from(self.fx.roll);
            let turn = (self.gone / part) as u32;
            if turn != self.turn && turn < u32::from(self.fx.roll) {
                self.turn = turn;
                let into = self.gone - f64::from(turn) * part;
                self.pos = match self.way > 0.0 {
                    true => self.lo + into,
                    false => self.hi - 1.0 - into,
                };
            }
        }
        let out = match self.way > 0.0 {
            true => self.pos >= self.hi,
            false => self.pos < repeats.map_or(self.lo, |r| r.0),
        };
        let rolled = self.fx.roll > 1 && self.slice.is_some() && self.gone >= self.hi - self.lo;
        if !out && !rolled {
            return;
        }
        let Some((from, turns)) = repeats else {
            self.over = true;
            return;
        };
        (self.gone, self.turn) = (0.0, 0);
        self.wrapped = true;
        let long = (self.hi - from).max(1.0);
        if turns {
            let past = match self.way > 0.0 {
                true => self.pos - self.hi,
                false => from - self.pos,
            };
            let past = past.max(0.0) % long;
            self.pos = match self.way > 0.0 {
                true => self.hi - past - 1e-6,
                false => from + past,
            };
            self.way = -self.way;
        } else if self.way > 0.0 {
            self.pos = from + (self.pos - self.hi).max(0.0) % long;
        } else {
            self.pos = self.hi - 1e-6 - (from - self.pos).max(0.0) % long;
        }
    }

    /// How loud the slice or the part is at the head: its fades, and the way down to an end that is none of the sound's.
    fn dip(&self, step: f64, loops: bool) -> f32 {
        let long = self.hi - self.lo;
        let rise = match self.set.fade_in > 0.0 {
            true => s_curve(self.gone / (f64::from(self.set.fade_in) * 0.5 * long)),
            false => 1.0,
        };
        let short = 96.0 * step;
        // Each repeat of a roll ends as softly as the whole.
        let mut fall = 1.0;
        if self.fx.roll > 1 && self.slice.is_some() {
            let part = long / f64::from(self.fx.roll);
            let into = self.gone - f64::from(self.turn) * part;
            fall = s_curve((part - into) / short.min(0.5 * part));
            if self.turn > 0 {
                fall *= s_curve(into / (0.5 * short).min(0.25 * part));
            }
        }
        if !loops {
            let left = match self.way > 0.0 {
                true => self.hi - self.pos,
                false => self.pos - self.lo,
            };
            let window = (f64::from(self.set.fade_out) * 0.5 * long).max(short);
            fall *= s_curve(left / window);
        }
        (rise * fall) as f32
    }

    /// The sound read straight on, as fast as its pitch is high.
    fn tape(&mut self, s: &Shared, step: f64, left: &mut [f32], right: &mut [f32]) {
        let level = s.source.level(step);
        let repeats = self.repeats(s);
        // A loop's end runs over into what comes before its beginning.
        let fade = match repeats {
            Some((from, false)) if self.slice.is_none() => {
                (f64::from(s.p[LOOP_FADE]) * 0.5 * (self.hi - from)).min(from)
            }
            _ => 0.0,
        };
        for (l, r) in left.iter_mut().zip(right.iter_mut()) {
            if self.over {
                break;
            }
            (*l, *r) = s.source.fine(level, self.pos);
            if let Some((from, _)) = repeats
                && self.way > 0.0
                && self.pos > self.hi - fade
                && fade > 1.0
            {
                let t = ((self.pos - (self.hi - fade)) / fade) as f32;
                let (a, b) = ((1.0 - t).powf(0.7), t.powf(0.7));
                let (l2, r2) = s.source.fine(level, self.pos - (self.hi - from));
                (*l, *r) = (*l * a + l2 * b, *r * a + r2 * b);
            }
            let dip = self.dip(step, repeats.is_some());
            (*l, *r) = (*l * dip, *r * dip);
            self.advance(step, repeats);
        }
    }

    /// REPITCH's colour: its drive, the machine it comes from, its age and its tone.
    fn colour(&mut self, s: &Shared, rng: &mut u32, left: &mut [f32], right: &mut [f32]) {
        let p = s.p;
        let kind = item(p[CHARACTER], 3);
        let (drive, age, tone) = (p[DRIVE], p[AGE], 2.0 * p[TONE] - 1.0);
        let gain = f64::from((drive * drive * 30.0) + if kind == 1 { 0.35 } else { 0.0 });
        let back = (1.0 / (1.0 + 0.6 * gain).sqrt()) as f32;
        let pole = |hz: f32| 1.0 - (-std::f32::consts::TAU * hz / s.rate).exp();
        let dull = pole(20_000.0 * 0.1_f32.powf(age));
        let split = pole(800.0);
        let (low, high) = (10.0_f32.powf(-0.45 * tone), 10.0_f32.powf(0.45 * tone));
        let hiss = if kind == 1 { 0.004 * age * age } else { 0.0 };
        let slow = (OLD_RATE * (1.0 - 0.6 * age) / s.rate).min(1.0);
        for i in 0..left.len() {
            let keeps = kind == 2 && {
                self.old_phase += slow;
                let keeps = self.old_phase < 1.0;
                self.old_phase = self.old_phase.fract();
                keeps
            };
            let noise = if hiss > 0.0 {
                hiss * both_ways(rng)
            } else {
                0.0
            };
            for (x, side) in [&mut left[i], &mut right[i]]
                .into_iter()
                .zip(&mut self.sides)
            {
                let mut y = *x;
                if kind == 2 {
                    if !keeps {
                        side.old = (y * 2_048.0).round() / 2_048.0;
                    }
                    y = side.old;
                }
                if gain > 1e-6 {
                    let k = 1.0 + gain;
                    y = side.drive.run(1, f64::from(y) * k) as f32 * back;
                }
                if age > 1e-4 {
                    side.dull += (y - side.dull) * dull;
                    y = side.dull + noise;
                }
                if tone.abs() > 1e-3 {
                    side.tilt += (y - side.tilt) * split;
                    y = side.tilt * low + (y - side.tilt) * high;
                }
                *x = y;
            }
        }
    }

    /// REPITCH's page FORM: folded, crushed, rung and chopped, as much of it as MIX says.
    fn form(&mut self, s: &Shared, hz: f32, left: &mut [f32], right: &mut [f32]) {
        use std::f64::consts::TAU;
        let p = s.p;
        let (fold, crush, ring, gate) = (p[R_FOLD], p[R_CRUSH], p[R_RING], p[R_GATE]);
        if fold.max(crush).max(ring).max(gate) < 1e-3 {
            return;
        }
        let mix = p[R_MIX];
        let k = f64::from(1.0 + 14.0 * fold * fold);
        // The more it is turned up into the fold, the more of that is taken back after it.
        let back = 0.7 * k.powf(-0.35) as f32;
        let steps = 2.0_f32.powf(14.0 - 12.5 * crush);
        let slow = 0.012_f32.powf(crush);
        let hz = match item(p[R_RING_TO], RINGS.len()) {
            1 => 1.5 * hz,
            2 => 2.0 * hz,
            3 => 0.0625 * hz,
            4 => 1_733.0,
            _ => hz,
        };
        let turn = f64::from(hz / s.rate);
        // Sixteenths of the song, open for less and less of each.
        let sixteenth = 15.0 / s.tempo.max(10.0) * s.rate;
        let open = 1.0 - 0.94 * gate;
        let quick = 1.0 - (-1.0 / (0.0012 * s.rate)).exp();
        for i in 0..left.len() {
            self.held_phase += slow;
            let keeps = self.held_phase < 1.0;
            self.held_phase = self.held_phase.fract();
            self.ring = (self.ring + turn).fract();
            // At its first half it goes under the sound, at its second only the product is left.
            let wave = (TAU * self.ring).sin() as f32;
            let rung = 1.0 - ring + ring * wave * 1.4;
            let beat = ((self.time + i as f32) / sixteenth).fract();
            let to = if gate < 1e-3 || beat < open { 1.0 } else { 0.0 };
            self.gate += (to - self.gate) * quick;
            for (c, x) in [&mut left[i], &mut right[i]].into_iter().enumerate() {
                let mut y = *x;
                if fold > 1e-3 {
                    let bent = self.folds[c].run(3, f64::from(y) * k) as f32;
                    y += (back * bent - y) * (6.0 * fold).min(1.0);
                }
                if crush > 1e-3 {
                    if !keeps {
                        self.held[c] = (y * steps).round() / steps;
                    }
                    y = self.held[c];
                }
                *x += (y * rung * self.gate - *x) * mix;
            }
        }
    }

    /// CYCLES: the turns of the sound at the note's pitch, the head going through them.
    fn turns(
        &mut self,
        s: &Shared,
        turns: &FrameTable,
        hz: f32,
        head: f64,
        left: &mut [f32],
        right: &mut [f32],
    ) {
        let p = s.p;
        let repeats = self.repeats(s);
        let kind = item(p[CHARACTER], 3);
        let (warp, wide) = (p[C_WARP], p[C_WIDTH]);
        // What a bend or a sync adds above, the table is to leave room for.
        let above = match kind {
            0 => 1.0 + 1.9 * warp,
            1 => sync_turns(warp),
            _ => 1.0,
        };
        let (warp2, fm) = (p[C_WARP2], p[C_FM]);
        let kind2 = WARP2_MODES[item(p[C_WARP2_KIND], WARPS2.len())];
        let room = above * (1.0 + 2.0 * warp2) * (1.0 + 3.0 * fm);
        let level = FrameTable::level_for(hz * room, s.rate);
        let frames = s.source.frames as f64;
        let long = self.hi - self.lo;
        // POSITION goes over the part that plays and around at its end.
        let place = |off: f64| {
            let at = self.pos - self.lo + (f64::from(p[C_POSITION]) + off) * long;
            ((self.lo + at.rem_euclid(long.max(1.0))) / frames) as f32
        };
        let apart = 0.04 * f64::from(wide);
        let pairs = [0.0, -apart, apart].map(|off| turns.pair(level, place(off)));
        let cents = 14.0 * wide;
        let steps =
            [0.0, -cents, cents].map(|c| f64::from(hz * (c / 1200.0).exp2()) / f64::from(s.rate));
        let odd = (2.0 - 2.0 * p[C_EVEN]).min(1.0);
        let even = (2.0 * p[C_EVEN]).min(1.0);
        let ratio = above;
        let one = |pair: &crate::wavetable::FramePair, phase: f64| {
            let read = |x: f32| {
                let at = |x: f32| pair.read((x.rem_euclid(1.0) * 4_294_967_296.0) as u32);
                let a = at(x);
                if odd == 1.0 && even == 1.0 {
                    return a;
                }
                let b = at(x + 0.5);
                0.5 * (odd * (a - b) + even * (a + b))
            };
            let x = match warp2 > 1e-3 {
                true => crate::wavetable_osc::warp(kind2, phase.rem_euclid(1.0) as f32, warp2),
                false => phase as f32,
            };
            match kind {
                0 => read(bent_phase(x, warp)),
                1 if warp > 1e-3 => {
                    // Its last part runs over into its beginning: begun again without a step.
                    let over = smooth((x - 0.8) / 0.2);
                    let a = read(x * ratio) * (1.0 - over);
                    match over > 0.0 {
                        true => a + read((x - 1.0) * ratio) * over,
                        false => a,
                    }
                }
                _ => read(x),
            }
        };
        let (middle, sides) = (0.5 * (1.0 - 0.35 * wide), 0.42 * wide);
        let dip = match self.slice {
            Some(_) => self.dip(head.max(1e-6), repeats.is_some()),
            None => 1.0,
        };
        // UNISON's voices: to either side of the note, ever farther, and left and right by turns.
        let many = unison(p[C_UNISON]) - 1;
        let (far, stereo) = (100.0 * p[C_DETUNE] * p[C_DETUNE], p[C_STEREO]);
        let others: [(f64, [f32; 2]); 6] = std::array::from_fn(|k| {
            let side = if k % 2 == 0 { 1.0 } else { -1.0 };
            let off = side * (k / 2 + 1) as f32 / (many.div_ceil(2)).max(1) as f32;
            let step = f64::from(hz * (far * off / 1200.0).exp2()) / f64::from(s.rate);
            let pan = off * stereo;
            (step, [(1.0 - pan).min(1.0), (1.0 + pan).min(1.0)])
        });
        let share = 1.0 / (1.0 + many as f32).sqrt();
        // A little off twice the note: the colour never stands still.
        let fm_step = f64::from(2.0 * hz) * 1.0011 / f64::from(s.rate);
        let deep = 0.9 * f64::from(fm * fm);
        let fold = p[C_FOLD];
        for (l, r) in left.iter_mut().zip(right.iter_mut()) {
            let bend = match fm > 1e-3 {
                true => {
                    self.fm = (self.fm + fm_step).fract();
                    deep * (std::f64::consts::TAU * self.fm).sin()
                }
                false => 0.0,
            };
            let m = one(&pairs[0], self.phases[0] + bend) * middle;
            (*l, *r) = (m, m);
            if wide > 1e-3 {
                *l += one(&pairs[1], self.phases[1] + bend) * sides;
                *r += one(&pairs[2], self.phases[2] + bend) * sides;
            }
            if many > 0 {
                for (phase, (step, to)) in self.more[..many].iter_mut().zip(&others) {
                    let v = one(&pairs[0], *phase + bend) * middle;
                    *phase = (*phase + step).fract();
                    *l += v * to[0];
                    *r += v * to[1];
                }
                (*l, *r) = (*l * share, *r * share);
            }
            if fold > 1e-3 {
                let k = f64::from(1.0 + 11.0 * fold * fold);
                let back = 0.7 * k.powf(-0.3) as f32;
                let mix = (6.0 * fold).min(1.0);
                for (x, shape) in [&mut *l, &mut *r].into_iter().zip(&mut self.folds) {
                    let y = back * shape.run(3, f64::from(*x) * k) as f32;
                    *x += (y - *x) * mix;
                }
            }
            if kind == 2 && warp > 1e-3 {
                let k = f64::from(1.0 + 5.0 * warp);
                let mix = (8.0 * warp).min(1.0);
                for (x, side) in [&mut *l, &mut *r].into_iter().zip(&mut self.sides) {
                    let y = 0.6 * side.drive.run(3, f64::from(*x) * k) as f32;
                    *x += (y - *x) * mix;
                }
            }
            (*l, *r) = (*l * dip, *r * dip);
            for (phase, step) in self.phases.iter_mut().zip(steps) {
                *phase = (*phase + step).fract();
            }
        }
        if head > 0.0 && !self.over {
            self.advance(head * left.len() as f64, repeats);
            // The last turn stays as long as the key: only a slice ends.
            if self.over && self.slice.is_none() {
                self.over = false;
                self.pos = match self.way > 0.0 {
                    true => self.hi - 1.0,
                    false => self.lo,
                };
            }
        }
    }

    /// SPECTRAL: the sound by its partials ([`super::spectral`]).
    fn partials(
        &mut self,
        s: &Shared,
        scratch: &mut Scratch,
        rng: &mut u32,
        (step, head, pitch, hz): (f64, f64, f32, f32),
        left: &mut [f32],
        right: &mut [f32],
    ) {
        let p = s.p;
        let repeats = self.repeats(s);
        let work = Work {
            source: s.source,
            kind: item(p[CHARACTER], 3),
            step,
            head,
            way: self.way,
            pitch,
            hz,
            rate: s.rate,
            formant: ratio(formant_semitones(p[X_FORMANT])),
            bend: 2.0 * p[X_BEND] - 1.0,
            blur: p[X_BLUR],
            to_note: p[X_NOTE],
            shift: shift_hz(p[X_SHIFT]),
            gate: p[X_GATE],
            scatter: p[X_SCATTER],
            robot: p[X_ROBOT],
            mirror: p[X_MIRROR],
            keep: item(p[X_KEEP], KEEPS.len()),
            level: self.level(),
        };
        let part = Part {
            lo: self.lo,
            hi: self.hi,
            repeats,
            wrapped: self.wrapped,
        };
        let dip = self.dip(head.max(1e-6), repeats.is_some() || head == 0.0);
        let Some(stretch) = &mut self.stretch else {
            return;
        };
        if !stretch.run(&work, part, self.pos, scratch, rng, left, right) {
            return;
        }
        for x in left.iter_mut().chain(right.iter_mut()) {
            *x *= dip;
        }
        if head > 0.0 && !self.over {
            self.advance(head * left.len() as f64, repeats);
        }
    }

    /// The sound in grains: the head goes its own way, and grains begin at it.
    #[allow(clippy::too_many_arguments)]
    fn cloud(
        &mut self,
        s: &Shared,
        rng: &mut u32,
        mode: usize,
        step: f64,
        head: f64,
        left: &mut [f32],
        right: &mut [f32],
    ) {
        let n = left.len();
        let repeats = match head > 0.0 {
            true => self.repeats(s),
            false => None,
        };
        let was = self.pos;
        let mut sounding = s.sounding;
        let mut first = 0.0_f32;
        // Every grain that begins in this piece.
        while self.next < n as f32 && !self.over {
            let at = self.next.max(first);
            let head_then = self.pos + head * self.way * f64::from(at);
            // Since the last one, up to here.
            let goes_on =
                (self.grain_from).map(|(from, ago)| from + step * self.way * (ago + f64::from(at)));
            let (grain, wait) = self.grain(s, rng, mode, step, goes_on, head, head_then);
            self.grain_from = self.grain_from.map(|(from, _)| (from, -f64::from(at)));
            self.next += wait.max(16.0);
            first = at;
            if sounding < GRAINS_ALL
                && let Some(free) = self.grains.iter_mut().find(|g| !g.on)
            {
                *free = grain;
                sounding += 1;
            }
        }
        self.next -= n as f32;
        if let Some((_, ago)) = &mut self.grain_from {
            *ago += n as f64;
        }
        if mode == TEXTURE && item(s.p[CHARACTER], 3) == 2 && head > 0.0 && self.way > 0.0 {
            self.hit(s, step, was, was + head * n as f64);
        }
        let dip = self.dip(head.max(1e-6), repeats.is_some() || head == 0.0);
        for g in self.grains.iter_mut().filter(|g| g.on) {
            for (l, r) in left.iter_mut().zip(right.iter_mut()) {
                if g.age >= g.long {
                    g.on = false;
                    break;
                }
                let w = g.window(g.age as f32) * dip;
                let (a, b) = s.source.quick(g.level, g.at);
                *l += a * w * g.gains[0];
                *r += b * w * g.gains[1];
                g.at += g.step;
                g.age += 1;
            }
        }
        if head > 0.0 && !self.over {
            self.advance(head * n as f64, repeats);
        }
    }

    /// The next grain, with the head at `at` and the last one reading at `goes_on` by now, and the frames until the one
    /// after it.
    #[allow(clippy::too_many_arguments)]
    fn grain(
        &mut self,
        s: &Shared,
        rng: &mut u32,
        mode: usize,
        step: f64,
        goes_on: Option<f64>,
        head: f64,
        at: f64,
    ) -> (Grain, f32) {
        let p = s.p;
        let kind = item(p[CHARACTER], 3);
        let (mut at, mut semis) = (at, 0.0_f32);
        let (seconds, wait, gain, edges, wide);
        let mut back = self.way < 0.0;
        if mode == GRAINS {
            // POSITION is where they are taken, wherever the head has come to: turned by hand it goes through the sound.
            let long = (self.hi - self.lo).max(1.0);
            let on = at - self.lo + f64::from(0.999 * p[G_POSITION]) * long;
            at = self.lo + on.rem_euclid(long);
            let by = 3.0 * p[G_SIZE_RND] * both_ways(rng);
            seconds = (grain_seconds(p[G_SIZE]) * by.exp2()).clamp(0.003, 1.5);
            let many = grains_a_second(p[DENSITY]);
            // With TO BEAT they come on the beat, too.
            let kind = if p[TO_BEAT] >= 0.5 { 1 } else { kind };
            let shape = item(p[G_SHAPE], SHAPES.len());
            let notes = item(p[G_NOTES], GRAIN_NOTES.len());
            let even = match kind {
                1 => {
                    let k = item(p[DENSITY], GRAIN_BEATS.len());
                    GRAIN_BEATS[k] * 60.0 / s.tempo.max(10.0) * s.rate
                }
                // About even, but never in step.
                _ => s.rate / many * (1.0 + 0.7 * both_ways(rng)),
            };
            // BURST: some of them right behind each other, then none for as long as they would have taken.
            let burst = p[G_BURST];
            wait = match burst > 1e-3 {
                true if self.burst > 0 => {
                    self.burst -= 1;
                    even * (1.0 - 0.93 * burst)
                }
                true => {
                    self.burst = 2 + (14.0 * burst * random(rng)) as u32;
                    even * (1.0 + 0.93 * burst * self.burst as f32)
                }
                false => even,
            };
            let at_once = (seconds * s.rate / even.max(1.0)).max(seconds * many * 0.5);
            gain = 0.9 / (0.375 * at_once).max(1.0).sqrt();
            edges = match (kind, shape) {
                (1, 0) => [0.05, 0.6],
                _ => grain_edges(shape),
            };
            let off = f64::from(both_ways(rng) * p[G_SPREAD]) * 0.5 * (self.hi - self.lo);
            at = (at + off).clamp(self.lo, self.hi);
            semis = match kind {
                _ if notes > 0 => {
                    let steps: &[f32] = match notes {
                        1 => &[12.0, -12.0, 24.0],
                        2 => &[7.0, 12.0, -5.0, 19.0],
                        3 => &[3.0, 7.0, 12.0, -5.0, 15.0],
                        4 => &[4.0, 7.0, 12.0, -5.0, 16.0],
                        _ => &[3.0, 5.0, 7.0, 10.0, 12.0, -2.0],
                    };
                    let k = (random(rng) * steps.len() as f32) as usize;
                    match random(rng) < p[G_PITCH] {
                        true => steps[k.min(steps.len() - 1)],
                        false => 0.0,
                    }
                }
                2 => {
                    const STEPS: [f32; 5] = [12.0, 7.0, -12.0, -5.0, 19.0];
                    let k = (random(rng) * 5.0) as usize;
                    if random(rng) < p[G_PITCH] {
                        STEPS[k.min(4)]
                    } else {
                        0.0
                    }
                }
                1 => (12.0 * p[G_PITCH] * both_ways(rng)).round(),
                _ => 12.0 * p[G_PITCH] * p[G_PITCH] * both_ways(rng),
            };
            back ^= random(rng) < p[G_REVERSE];
            wide = p[G_STEREO];
            // ECHO: a grain that was there already comes again.
            let made = self.grains_made;
            if made > 0 && random(rng) < 0.92 * p[G_ECHO] {
                let k = (random(rng) * made.min(8) as f32) as usize;
                (at, semis) = self.past[k.min(7)];
            }
            self.past[made % 8] = (at, semis);
            self.grains_made += 1;
        } else {
            // TEXTURE, and any way to play whose head stands still.
            let own = mode == TEXTURE;
            seconds = if own { grain_seconds(p[T_SIZE]) } else { 0.12 };
            let scatter = if own { p[T_SCATTER] } else { 0.0 };
            let rough = own && kind == 1;
            let hop = seconds * s.rate / if rough { 2.0 } else { 4.0 };
            wait = hop * (1.0 + 0.6 * scatter * both_ways(rng));
            gain = match rough {
                true => 0.67,
                false => 0.5 + 0.25 * scatter,
            };
            edges = if rough { [0.2, 0.2] } else { [0.5, 0.5] };
            if let Some(goes_on) = goes_on.filter(|g| (g - at).abs() > 1.5)
                && !rough
                && self.way > 0.0
            {
                let reach = 0.007 * s.source.rate * f64::from(1.0 - scatter);
                at = s.source.alike(goes_on, at, reach);
            }
            at += f64::from(scatter * both_ways(rng) * seconds) * s.source.rate;
            if own && kind == 2 && head > 0.0 {
                at = self.between_hits(s, at, f64::from(seconds * s.rate) * step);
            }
            if own && random(rng) < 0.5 * p[T_SHIMMER] {
                semis = 12.0;
            }
            wide = if own {
                p[T_WIDTH] * scatter.max(0.3)
            } else {
                0.0
            };
        }
        self.grain_from = Some((at, 0.0));
        let step = step * f64::from(ratio(semis));
        let side = both_ways(rng) * wide;
        let long = ((seconds * s.rate) as u32).max(32);
        // One that runs backwards begins at its far end.
        let at = if back && mode == GRAINS {
            at + step * f64::from(long)
        } else {
            at
        };
        let grain = Grain {
            on: true,
            at,
            step: if back { -step } else { step },
            age: 0,
            long,
            edges,
            gains: [gain * (1.0 - side.max(0.0)), gain * (1.0 + side.min(0.0))],
            level: s.source.level(step),
            pitch: semis,
        };
        (grain, wait)
    }

    /// `at`, moved so that a grain reading `span` frames from there has no hit in it: those come by themselves
    /// ([`Self::hit`]).
    fn between_hits(&self, s: &Shared, at: f64, span: f64) -> f64 {
        let hits = &s.source.hits;
        let k = hits.partition_point(|&h| h as f64 <= at);
        let body = 0.02 * s.source.rate;
        let lowest = k.checked_sub(1).map_or(at, |k| hits[k] as f64 + body);
        let next = hits.get(k).map_or(f64::MAX, |&h| h as f64);
        at.min(next - span).max(lowest)
    }

    /// Plays the hit the head goes over between `from` and `to`, once, as hard as it is.
    fn hit(&mut self, s: &Shared, step: f64, from: f64, to: f64) {
        let hits = &s.source.hits;
        let k = hits.partition_point(|&h| (h as f64) < from);
        let Some(&hit) = hits.get(k).filter(|&&h| (h as f64) < to) else {
            return;
        };
        let next = hits.get(k + 1).map_or(s.source.frames, |&h| h);
        let long = ((next - hit) as f64 / step).min(0.18 * f64::from(s.rate));
        let Some(free) = self.grains.iter_mut().find(|g| !g.on) else {
            return;
        };
        *free = Grain {
            on: true,
            at: hit as f64,
            step,
            age: 0,
            long: (long as u32).max(64),
            edges: [(0.001 * s.rate / long as f32).min(0.5), 0.7],
            gains: [0.8; 2],
            level: s.source.level(step),
            pitch: 0.0,
        };
    }

    fn shape(&mut self, s: &Shared, left: &mut [f32], right: &mut [f32]) {
        let p = s.p;
        let kind = item(p[SHAPER], SHAPERS.len());
        if kind == 0 {
            return;
        }
        let gain = 10.0_f64.powf(1.8 * f64::from(p[S_DRIVE]));
        let back = 1.0 / gain.powf(0.4) as f32;
        let bias = f64::from(p[S_BIAS] - 0.5) * 1.2;
        let (crush, mix) = (p[S_CRUSH], p[S_MIX]);
        let steps = (2.0_f32).powf(15.0 - 12.5 * crush);
        let slow = 0.03_f32.powf(crush);
        let hz = 300.0 * 66.0_f32.powf(p[S_TONE]);
        let tone = 1.0 - (-std::f32::consts::TAU * hz / s.rate).exp();
        for i in 0..left.len() {
            self.crush_phase += slow;
            let keeps = self.crush_phase < 1.0;
            self.crush_phase = self.crush_phase.fract();
            for (x, side) in [&mut left[i], &mut right[i]]
                .into_iter()
                .zip(&mut self.sides)
            {
                let mut y = side.shape.run(kind, f64::from(*x) * gain + bias) as f32 * back;
                if bias.abs() > 1e-3 {
                    side.dc += (y - side.dc) * 0.0008;
                    y -= side.dc;
                }
                if crush > 1e-3 {
                    if !keeps {
                        side.crushed = (y * steps).round() / steps;
                    }
                    y = side.crushed;
                }
                if p[S_TONE] < 0.999 {
                    side.tone += (y - side.tone) * tone;
                    y = side.tone;
                }
                *x += (y - *x) * mix;
            }
        }
    }

    fn filter(&mut self, s: &Shared, left: &mut [f32], right: &mut [f32]) {
        let p = s.p;
        if self.fx.filter.abs() > 0.01 {
            let t = self.fx.filter.abs();
            // From the top down to 60 Hz, or from the bottom up to 8 kHz.
            let (hz, variant) = match self.fx.filter < 0.0 {
                true => (18_000.0 * (60.0_f32 / 18_000.0).powf(t), 0.0),
                false => (20.0 * 400.0_f32.powf(t), 1.0),
            };
            let setup = filter_models::build(filter_models::SVF, hz, 0.25, variant, s.rate, 8.0);
            run(&mut self.slice_filter, &setup, left, right, 1.0);
        }
        let Some((model, variant)) = filter_model(item(p[FILTER], FILTERS.len())) else {
            return;
        };
        let [.., attack, decay, _] = s.env;
        let env = match self.time < attack && p[F_ATTACK] > 0.0 {
            true => self.time / attack,
            false => (-4.6 * (self.time - attack).max(0.0) / decay).exp(),
        };
        let octaves = 8.0 * (2.0 * p[F_ENV] - 1.0) * env + p[F_KEY] * (self.note - 60.0) / 12.0
            - 4.0 * p[F_VELOCITY] * (1.0 - self.velocity);
        let hz = (cutoff_hz(p[CUTOFF]) * octaves.exp2()).clamp(20.0, 0.45 * s.rate);
        let setup = filter_models::build(model, hz, p[RESO], variant, s.rate, s.rate / 20.0);
        run(
            &mut self.filter,
            &setup,
            left,
            right,
            1.0 + 5.0 * p[F_DRIVE],
        );
    }
}

fn run(filter: &mut [Run; 2], setup: &Setup, left: &mut [f32], right: &mut [f32], gain: f32) {
    let back = 1.0 / gain.sqrt();
    for (side, xs) in filter.iter_mut().zip([left, right]) {
        for x in xs {
            *x = side.process(setup, *x * gain) * back;
        }
    }
}
