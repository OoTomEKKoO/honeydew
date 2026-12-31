//! One note of the sampler: its way through the sound, its grains, and the shaper, filter and envelope behind them.

use super::cycles::Turns;
use super::source::Source;
use super::spectral::{Part, Scratch, Stretch, Work};
use super::*;
use crate::filter_models::{self, Run, Setup};
use crate::slicer::s_curve;
use crate::wavetable::{FramePair, FrameTable};
use crate::wavetable_osc::{fall, rise};

/// The grains a voice has, and the most of all voices together.
const GRAINS_EACH: usize = 40;
const GRAINS_ALL: usize = 192;
/// The most of one cloud, and of each of SWARM's four.
const CLOUD: f32 = 20.0;
const CLOUD_OF_FOUR: f32 = 9.0;
const CLOUDS: usize = 4;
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
    /// The notes of the song ([`super::LIVE_SCALE`]).
    pub scale: u16,
    pub env: Times,
}

/// How long the stages of the envelopes take, in frames.
#[derive(Clone, Copy)]
pub(super) struct Times {
    /// Attack, hold, decay and release.
    pub stages: [f32; 4],
    /// The filter's attack, hold and decay.
    pub filter: [f32; 3],
    pub pitch: f32,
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
    age: f32,
    long: u32,
    /// The parts of it that rise and fall.
    edges: [f32; 2],
    gains: [f32; 2],
    level: usize,
    pitch: f32,
    /// Frames until it begins.
    waits: u32,
    /// It falls ([`SHAPES`]: PLUCK) or rises (SWELL) as a struck string does, and not evenly.
    steep: bool,
    /// GLIDE: what its step is taken times with every frame.
    glide: f64,
    /// FILTER: its band ([`Band`]), and how much of it is heard.
    filter: f32,
    band: Band,
    /// FORMANT: how much faster than its pitch it is read, where it is between two of the note's turns, and how far it
    /// goes there a frame.
    formant: f64,
    turn: f32,
    turns: f32,
}

/// The filter of one grain: a band of its own height, as loud as what it is taken from.
#[derive(Clone, Copy, Default)]
struct Band {
    g: f32,
    k: f32,
    side: [[f32; 2]; 2],
    /// How loud it goes in and comes out, by what follows both.
    loud: [f32; 2],
}

impl Band {
    fn new(hz: f32, k: f32, rate: f32) -> Self {
        Self {
            g: (std::f32::consts::PI * (hz / rate).min(0.45)).tan(),
            k,
            ..Self::default()
        }
    }

    fn run(&mut self, x: [f32; 2]) -> [f32; 2] {
        let a = 1.0 / (1.0 + self.g * (self.g + self.k));
        let y: [f32; 2] = std::array::from_fn(|c| {
            let [one, two] = &mut self.side[c];
            let band = a * (*one + self.g * (x[c] - *two));
            let low = *two + self.g * band;
            (*one, *two) = (2.0 * band - *one, 2.0 * low - *two);
            band
        });
        let power = |v: [f32; 2]| v[0] * v[0] + v[1] * v[1];
        for (loud, now) in self.loud.iter_mut().zip([power(x), power(y)]) {
            *loud += (now - *loud) * 0.006;
        }
        let gain = ((self.loud[0] + 1e-9) / (self.loud[1] + 1e-9))
            .sqrt()
            .min(6.0);
        y.map(|v| v * gain)
    }
}

pub(super) fn smooth(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

impl Grain {
    fn window(&self, age: f32) -> f32 {
        let t = age / self.long as f32;
        let w = smooth(t / self.edges[0]) * smooth((1.0 - t) / self.edges[1]);
        if self.steep { w * w * w } else { w }
    }

    /// The sound where the grain is.
    #[inline]
    fn read(&mut self, source: &Source) -> [f32; 2] {
        if self.formant == 1.0 {
            let (l, r) = source.quick(self.level, self.at);
            return [l, r];
        }
        // Read faster or slower than its pitch, a turn of the note at a time and each run over into the next: the tone
        // stays and its colour moves.
        let mut out = [0.0; 2];
        for half in [0.0, 0.5] {
            let t = (self.turn + half).fract();
            let w = 0.5 - 0.5 * (std::f32::consts::TAU * t).cos();
            let off = f64::from((t - 0.5) / self.turns) * (self.formant - 1.0);
            let (l, r) = source.quick(self.level, self.at + self.step * off);
            (out[0], out[1]) = (out[0] + l * w, out[1] + r * w);
        }
        self.turn = (self.turn + self.turns).fract();
        out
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

/// How CYCLES reads its turns, as the knobs stand.
#[derive(Clone, Copy, PartialEq)]
struct Turning {
    /// PURE, SYNC or neither, and how much of it.
    kind: usize,
    warp: f32,
    /// WARP 2, as [`crate::wavetable_osc::warp`] knows it.
    kind2: usize,
    warp2: f32,
    level: usize,
    /// How loud the odd and the even partials are.
    odd: f32,
    even: f32,
}

/// And what of it glides from one piece to the next.
#[derive(Clone, Copy)]
struct Levels {
    /// The places in the sound: of the middle and to either side.
    at: [f32; 3],
    middle: f32,
    sides: f32,
    /// UNISON's voices, left and right.
    more: [[f32; 2]; 6],
    /// How deep the FM goes, how far FOLD and the character FOLD turn it up, and how much of each is heard.
    deep: f32,
    folds: [[f32; 2]; 2],
    gain: f32,
}

impl Levels {
    /// `t` of the way to `to`.
    fn towards(&self, to: &Self, t: f32) -> Self {
        let mix = |a: f32, b: f32| a + (b - a) * t;
        let two = |a: [f32; 2], b: [f32; 2]| [mix(a[0], b[0]), mix(a[1], b[1])];
        Self {
            at: std::array::from_fn(|k| mix(self.at[k], to.at[k])),
            middle: mix(self.middle, to.middle),
            sides: mix(self.sides, to.sides),
            more: std::array::from_fn(|k| two(self.more[k], to.more[k])),
            deep: mix(self.deep, to.deep),
            folds: [
                two(self.folds[0], to.folds[0]),
                two(self.folds[1], to.folds[1]),
            ],
            gain: mix(self.gain, to.gain),
        }
    }
}

impl Turning {
    /// The wave at `phase`, `mix` of the way from the pair's first turn to its second.
    fn read(&self, pair: &FramePair, phase: f64, mix: f32) -> f32 {
        let read = |x: f32| {
            let at = |x: f32| pair.at((x.rem_euclid(1.0) * 4_294_967_296.0) as u32, mix);
            let a = at(x);
            if self.odd == 1.0 && self.even == 1.0 {
                return a;
            }
            let b = at(x + 0.5);
            0.5 * (self.odd * (a - b) + self.even * (a + b))
        };
        let x = match self.warp2 > 1e-3 {
            true => {
                crate::wavetable_osc::warp(self.kind2, phase.rem_euclid(1.0) as f32, self.warp2)
            }
            false => phase.rem_euclid(1.0) as f32,
        };
        match self.kind {
            0 => read(bent_phase(x, self.warp)),
            1 if self.warp > 1e-3 => {
                let ratio = sync_turns(self.warp);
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
    }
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
    /// How far the stage is by itself, before its bend: up from 0, down from 1; and where the release began.
    way_in: f32,
    from: f32,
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
    /// How far a slice goes by a frame in its own time, whatever plays it.
    clock: f64,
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
    /// Frames until the next grain of each cloud, where its last one began and the frames since.
    next: [f32; CLOUDS],
    grain_from: [Option<(f64, f64)>; CLOUDS],
    /// Where FORMANT is between two of the note's turns: all grains go by one clock.
    formant_at: f32,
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
    /// Where POSITION puts the head beside the way it has gone, in frames; the head has not been set there yet.
    offset: f64,
    fresh: bool,
    /// How CYCLES read its turns at the end of the last piece.
    turned: Option<(Turning, Levels)>,
    /// PUNCH: how loud it is, followed quickly and slowly.
    struck: [f32; 2],
}

/// Whether a slice plays on when its key is let go; `all` is what the module says of those that leave it to it. One that
/// repeats plays all its repeats: of a short tap one would hear as many as fit it, never the number that is set.
pub(super) fn rings_on(set: &SliceSettings, fx: &SliceFx, all: bool) -> bool {
    match set.mode {
        SliceMode::Global => all || fx.roll > 1,
        mode => mode == SliceMode::OneShot,
    }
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
            way_in: 0.0,
            from: 0.0,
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
            clock: 1.0,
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
            next: [0.0; CLOUDS],
            grain_from: [None; CLOUDS],
            formant_at: 0.0,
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
            offset: 0.0,
            fresh: true,
            turned: None,
            struck: [0.0; 2],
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
        (self.offset, self.fresh, self.turned) = (0.0, true, None);
        self.struck = [0.0; 2];
        self.last = [0.0; 2];
        self.stage = Stage::Attack;
        (self.env, self.time, self.stage_time) = (0.0, 0.0, 0.0);
        (self.way_in, self.from) = (0.0, 0.0);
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
        // SWARM's others come in between those of the first.
        self.next = [0.0, 311.0, 733.0, 1_187.0];
        (self.grain_from, self.formant_at) = ([None; CLOUDS], 0.0);
        self.sides = [Side::default(); 2];
        (self.old_phase, self.crush_phase) = (1.0, 1.0);
        self.filter.iter_mut().for_each(Run::reset);
        self.slice_filter.iter_mut().for_each(Run::reset);
        self.gains = None;
    }

    pub fn slice(&self) -> Option<usize> {
        self.slice
    }

    /// Takes over what is set for its slice by now. `ends` is the part of the sound it is by its trims; `reverse` and
    /// `rings` are the module's own.
    pub fn follow(
        &mut self,
        set: &SliceSettings,
        fx: &SliceFx,
        ends: Option<(f64, f64)>,
        reverse: bool,
        rings: bool,
    ) {
        // About 3 ms to a new value: no step.
        let near = |now: f32, to: f32| match (to - now).abs() < 1e-3 {
            true => to,
            false => now + (to - now) * 0.2,
        };
        self.set = SliceSettings {
            fade_in: near(self.set.fade_in, set.fade_in),
            fade_out: near(self.set.fade_out, set.fade_out),
            gain: near(self.set.gain, set.gain),
            pan: near(self.set.pan, set.pan),
            ..*set
        };
        self.fx = SliceFx {
            filter: near(self.fx.filter, fx.filter),
            ..*fx
        };
        if let Some((lo, hi)) = ends {
            let near = |now: f64, to: f64| match (to - now).abs() < 32.0 {
                true => to,
                false => now + (to - now) * 0.2,
            };
            (self.lo, self.hi) = (near(self.lo, lo), near(self.hi, hi));
        }
        self.rings = rings_on(set, fx, rings);
        self.again = set.mode == SliceMode::Loop;
        let way = if reverse != set.reverse { -1.0 } else { 1.0 };
        if way != self.way {
            self.way = way;
            // The other way from where it is.
            self.gone = match way > 0.0 {
                true => self.pos - self.lo,
                false => self.hi - self.pos,
            }
            .max(0.0);
        }
        let part = (self.hi - self.lo) / f64::from(self.fx.roll.max(1));
        self.turn = (self.gone / part.max(1.0)) as u32;
        if fx.chance <= 0.0 {
            self.cut();
        }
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
            self.release();
        }
    }

    fn release(&mut self) {
        self.stage = Stage::Release;
        (self.way_in, self.from) = (1.0, self.env);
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
        (self.pos + self.offset).clamp(self.lo, self.hi)
    }

    pub fn level(&self) -> f32 {
        self.env * self.velocity
    }

    /// Where it is in the envelope of its level and in the filter's: whole numbers are the stages (rise, hold, fall, held,
    /// release), the rest the way in them.
    pub fn places(&self, s: &Times, filter_on: bool) -> [f32; 2] {
        let part = |t: f32| t.clamp(0.0, 0.999);
        let fallen = || part(-self.way_in.max(1e-6).ln() / 4.6);
        let level = match self.stage {
            Stage::Attack => part(self.way_in),
            Stage::Hold => 1.0 + part(self.stage_time / s.stages[1].max(1.0)),
            Stage::Decay => match fallen() {
                t if t < 0.99 => 2.0 + t,
                _ => 3.0,
            },
            Stage::Release => 4.0 + fallen(),
            Stage::Cut | Stage::Idle => -1.0,
        };
        let [attack, hold, decay] = s.filter;
        let after = self.time - attack - hold;
        let filter = match self.time {
            _ if !filter_on => -1.0,
            t if t < attack => t / attack,
            t if t < attack + hold => 1.0 + part((t - attack) / hold),
            _ if after < decay => 2.0 + part(after / decay),
            _ => 3.0,
        };
        [level, filter]
    }

    pub fn grains(&self) -> usize {
        self.grains.iter().filter(|g| g.on && self.sounds()).count()
    }

    pub fn each_grain(&self, mut tell: impl FnMut([f32; 4])) {
        for g in self.grains.iter().filter(|g| g.on) {
            let level = g.window(g.age) * self.env;
            let long = g.long as f64 * g.step.abs();
            tell([g.at as f32, long as f32, g.pitch, level]);
        }
    }

    /// Where each grain began.
    #[cfg(test)]
    pub fn each_grain_from(&self, mut tell: impl FnMut(f64)) {
        for g in self.grains.iter().filter(|g| g.on) {
            tell(g.at - g.step * f64::from(g.age));
        }
    }

    /// How urgently it needs a turn at the partials ([`Stretch::wants`]).
    pub fn wants(&self) -> Option<isize> {
        let stretch = self.stretch.as_ref()?;
        self.sounds().then(|| stretch.wants()).flatten()
    }

    /// Adds the voice to `left` and `right`, at most [`PIECE`] frames.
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
        self.clock = base * f64::from(s.beat_speed);
        let semitones = self.pitch(s, rng, n);
        let pitch = f64::from(ratio(semitones));
        let hz = 440.0 * ratio(s.root - 69.0 + semitones);
        let (mut l, mut r) = ([0.0_f32; PIECE], [0.0_f32; PIECE]);
        let turns = (mode == CYCLES).then(|| s.source.cycles()).flatten();
        let spectral = mode == SPECTRAL && self.stretch.is_some();
        let in_grains =
            !spectral && turns.is_none() && (matches!(mode, TEXTURE | GRAINS | SPECTRAL) || frozen);
        if let Some(turns) = turns {
            let speed = if frozen { 0.0 } else { cycles_speed(p) };
            let head = base * f64::from(speed * s.beat_speed);
            self.stand(p[C_POSITION], head);
            self.turns(s, turns, hz, head, &mut l[..n], &mut r[..n]);
        } else if spectral {
            let speed = if frozen { 0.0 } else { spectral_speed(p) };
            let head = base * f64::from(speed * s.beat_speed);
            self.stand(p[X_POSITION], head);
            let (step, pitch) = (base * pitch, pitch as f32);
            let (l, r) = (&mut l[..n], &mut r[..n]);
            self.partials(s, scratch, rng, (step, head, pitch, hz), l, r);
        } else if in_grains {
            let speed = match mode {
                _ if frozen => 0.0,
                TEXTURE => texture_speed(p[T_SPEED]),
                GRAINS => grains_speed(p),
                _ => 1.0,
            };
            let head = base * f64::from(speed * s.beat_speed);
            if mode == GRAINS {
                self.stand(p[G_POSITION], head);
            }
            self.cloud(
                s,
                rng,
                mode,
                (base, base * pitch, hz),
                head,
                &mut l[..n],
                &mut r[..n],
            );
        } else {
            let time = self.clock * f64::from(tape_speed(p[SPEED]));
            self.tape(s, (time * pitch, time), &mut l[..n], &mut r[..n]);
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
        let at = (self.pan + 0.5 * self.set.pan + p[PAN] - 0.5).clamp(0.0, 1.0);
        let to = [
            (2.0 - 2.0 * at).min(1.0) * level,
            (2.0 * at).min(1.0) * level,
        ];
        let from = self.gains.replace(to).unwrap_or(to);
        let punch = 3.0 * p[PUNCH];
        let fall = (-1.0 / (0.018 * s.rate)).exp();
        let mut hit = match punch > 0.0 {
            true => punch * (-self.time / (0.018 * s.rate)).exp(),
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
        let [attack, hold, decay, release] = s.env.stages;
        let bend = |k: usize| s.p[BENDS[k]];
        self.stage_time += 1.0;
        let falls = |time: f32| (4.6 / time).min(1.0);
        match self.stage {
            Stage::Attack => {
                self.way_in += 1.0 / attack.max(1.0);
                self.env = rise(self.way_in, bend(0));
                if self.way_in >= 1.0 {
                    self.env = 1.0;
                    (self.stage, self.stage_time) = (Stage::Hold, 0.0);
                }
            }
            Stage::Hold => {
                if s.p[HOLD] <= 0.0 || self.stage_time >= hold {
                    (self.stage, self.way_in) = (Stage::Decay, 1.0);
                }
            }
            Stage::Decay => {
                let to = s.p[SUSTAIN];
                self.way_in -= self.way_in * falls(decay);
                self.env = to + (1.0 - to) * fall(self.way_in, bend(1));
                // A note that fell to nothing under its key is over.
                if to <= 0.0 && self.env < SILENT {
                    self.release();
                }
            }
            // The least release is long enough not to click.
            Stage::Release => {
                self.way_in -= self.way_in * falls(release.max(0.004 * s.rate));
                self.env = self.from * fall(self.way_in, bend(2));
            }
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
        let fall = (-4.6 * self.time / s.env.pitch.max(1.0)).exp();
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

    /// Whether the slice goes by its own time, not by where the head is: repeated, or with a head that stands (`step` 0).
    fn rolls(&self, step: f64) -> bool {
        self.slice.is_some() && (self.fx.roll > 1 || step == 0.0)
    }

    /// REPEAT: the slice on by `time` frames of its own time, its head by `step`. The repeats share that time evenly,
    /// however high the slice is played: an octave up, twice is all of it two times.
    fn roll(&mut self, step: f64, time: f64) {
        let long = (self.hi - self.lo).max(1.0);
        let part = long / f64::from(self.fx.roll.max(1));
        let on = step * self.way;
        self.gone += time;
        // A sound that is over before its time waits at its end.
        let (lo, hi) = (self.lo - self.offset, self.hi - 1.0 - self.offset);
        self.pos = (self.pos + on).clamp(lo, hi.max(lo));
        let around = self.gone >= long;
        if around {
            if !self.again {
                self.over = true;
                return;
            }
            self.gone %= long;
            self.wrapped = true;
        }
        let turn = (self.gone / part) as u32;
        if (around || turn != self.turn) && step != 0.0 {
            let into = (self.gone - f64::from(turn) * part) * on / time.max(1e-9);
            let from = match on > 0.0 || self.offset > 0.0 {
                true => self.lo,
                false => self.hi - 1.0,
            };
            self.pos = from + into;
        }
        self.turn = turn;
    }

    /// [`Self::roll`] for `n` frames of a way to play whose head goes at its own speed. The time is the sound's own all the
    /// same: by that of a head that creeps, a second repeat would be minutes away.
    fn pass(&mut self, step: f64, n: usize) {
        self.roll(step, self.clock * n as f64);
    }

    /// The head on by `step` frames of the sound.
    fn advance(&mut self, step: f64, repeats: Option<(f64, bool)>) {
        self.pos += step * self.way;
        self.gone += step;
        let out = match self.way > 0.0 {
            true => self.pos >= self.hi,
            false => self.pos < repeats.map_or(self.lo, |r| r.0),
        };
        if !out {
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

    /// Puts the head of CYCLES or GRAINS where the knob POSITION stands, `head` being how far it goes a frame, below 0
    /// against its own way. It is where a note begins, and turned under a held one it takes the head with it.
    fn stand(&mut self, position: f32, head: f64) {
        self.offset = 0.999 * f64::from(position) * (self.hi - self.lo);
        if !std::mem::take(&mut self.fresh) {
            return;
        }
        // One that goes backwards from the very beginning would be over at once: it comes from the end.
        let back = (self.way < 0.0) != (head < 0.0);
        let at = match back && position < 1e-3 {
            true => self.hi - 1.0,
            false => (self.lo + self.offset).min(self.hi - 1.0),
        };
        self.pos = at - self.offset;
    }

    /// The head that POSITION has set on by `step` frames, below 0 against its way. `true` when it came to an end that is
    /// none of a loop, where it stays.
    fn travel(&mut self, step: f64, repeats: Option<(f64, bool)>) -> bool {
        self.gone += step.abs();
        // Pushed beyond an end by POSITION it goes on from there.
        let at = (self.pos + self.offset).clamp(self.lo, self.hi - 1.0) + step * self.way;
        let up = step * self.way > 0.0;
        let low = repeats.map_or(self.lo, |r| r.0);
        let over = if up { at - (self.hi - 1.0) } else { low - at };
        let (mut to, mut ended) = (at, false);
        if step != 0.0 && over > 0.0 && (up || repeats.is_none() || self.wrapped || at < self.lo) {
            let long = (self.hi - 1.0 - low).max(1.0);
            let past = over % long;
            (to, ended) = match (repeats, up) {
                (None, true) => (self.hi - 1.0, true),
                (None, false) => (self.lo, true),
                (Some((_, true)), true) => (self.hi - 1.0 - past, false),
                (Some((_, true)), false) => (low + past, false),
                (Some(_), true) => (low + past, false),
                (Some(_), false) => (self.hi - 1.0 - past, false),
            };
            self.wrapped = true;
            if repeats.is_some_and(|r| r.1) {
                self.way = -self.way;
            }
        }
        self.pos = to - self.offset;
        ended
    }

    /// How loud the slice or the part is at the head: its fades, and the way down to an end that is none of the sound's.
    /// `step` is how far the head goes a frame, below 0 against its way.
    fn dip(&self, step: f64, loops: bool) -> f32 {
        let long = self.hi - self.lo;
        let rise = match self.set.fade_in > 0.0 {
            true => s_curve(self.gone / (f64::from(self.set.fade_in) * 0.5 * long)),
            false => 1.0,
        };
        let short = 96.0 * if step == 0.0 { self.clock } else { step.abs() };
        let out = f64::from(self.set.fade_out) * 0.5;
        let at = self.pos + self.offset;
        let left = match step * self.way > 0.0 {
            true => self.hi - 1.0 - at,
            false => at - self.lo,
        };
        let mut fall = 1.0;
        if self.rolls(step) {
            // Each repeat ends as softly as the whole.
            let part = long / f64::from(self.fx.roll.max(1));
            let into = self.gone - f64::from(self.turn) * part;
            let edge = 96.0 * self.clock;
            fall = s_curve((part - into) / edge.min(0.5 * part).max(out * part));
            if self.turn > 0 {
                fall *= s_curve(into / (0.5 * edge).min(0.25 * part));
            }
            if step != 0.0 {
                fall *= s_curve(left / short);
            }
        } else if !loops {
            fall = s_curve(left / (out * long).max(short));
        }
        (rise * fall) as f32
    }

    /// The sound read straight on, as fast as its pitch is high.
    fn tape(&mut self, s: &Shared, (step, time): (f64, f64), left: &mut [f32], right: &mut [f32]) {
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
            match self.rolls(step) {
                true => self.roll(step, time),
                false => self.advance(step, repeats),
            }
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
        let punch = p[R_PUNCH];
        if fold.max(crush).max(ring).max(gate).max(punch) < 1e-3 {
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
        let pole = |ms: f32| 1.0 - (-1_000.0 / (ms * s.rate)).exp();
        // The quick one is there in half a millisecond, the slow one follows: between them is what was struck.
        let (rises, falls) = ([pole(0.5), pole(25.0)], [pole(40.0), pole(90.0)]);
        for i in 0..left.len() {
            self.held_phase += slow;
            let keeps = self.held_phase < 1.0;
            self.held_phase = self.held_phase.fract();
            self.ring = (self.ring + turn).fract();
            // At its first half it goes under the sound, at its second only the product is left.
            let wave = (TAU * self.ring).sin() as f32;
            let rung = 1.0 - ring + ring * wave * 1.4;
            let mut hit = 1.0;
            if punch > 1e-3 {
                let loud = left[i].abs().max(right[i].abs());
                for (k, now) in self.struck.iter_mut().enumerate() {
                    let pole = if loud > *now { rises[k] } else { falls[k] };
                    *now += (loud - *now) * pole;
                }
                let over = (self.struck[0] + 1e-4) / (self.struck[1] + 1e-4);
                // Up by at most 16 dB where it is struck, and what rings goes down by as much as 14.
                let most = over.clamp(0.2, 8.0).powf(2.2 * punch);
                hit = (most * (1.0 - 0.8 * punch)).clamp(0.05, 6.5);
            }
            let beat = ((self.time + i as f32) / sixteenth).fract();
            let to = if gate < 1e-3 || beat < open { 1.0 } else { 0.0 };
            self.gate += (to - self.gate) * quick;
            for (c, x) in [&mut left[i], &mut right[i]].into_iter().enumerate() {
                let mut y = *x * hit;
                if punch > 1e-3 && y.abs() > 0.6 {
                    // It gets dense, not only louder: soft from there on, never over 1.4.
                    y = (0.6 + 0.8 * ((y.abs() - 0.6) / 0.8).tanh()).copysign(y);
                }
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
        turns: &Turns,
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
        let room = above * (1.0 + 2.0 * warp2) * (1.0 + 3.0 * fm);
        let way = Turning {
            kind,
            warp: if kind == 2 { 0.0 } else { warp },
            kind2: WARP2_MODES[item(p[C_WARP2_KIND], WARPS2.len())],
            warp2,
            level: FrameTable::level_for(hz * room, s.rate),
            odd: (2.0 - 2.0 * p[C_EVEN]).min(1.0),
            even: (2.0 * p[C_EVEN]).min(1.0),
        };
        let frames = s.source.frames as f64;
        let apart = 0.04 * f64::from(wide) * (self.hi - self.lo);
        let place = |off: f64| ((self.place() + off).clamp(self.lo, self.hi - 1.0) / frames) as f32;
        let cents = 14.0 * wide;
        let steps =
            [0.0, -cents, cents].map(|c| f64::from(hz * (c / 1200.0).exp2()) / f64::from(s.rate));
        // UNISON's voices: to either side of the note, ever farther, and left and right by turns.
        let many = unison(p[C_UNISON]) - 1;
        let (far, stereo) = (100.0 * p[C_DETUNE] * p[C_DETUNE], p[C_STEREO]);
        let share = 1.0 / (1.0 + many as f32).sqrt();
        let middle = 0.5 * (1.0 - 0.35 * wide) * share;
        let mut others = [0.0_f64; 6];
        let mut more = [[0.0_f32; 2]; 6];
        for k in 0..6 {
            let side = if k % 2 == 0 { 1.0 } else { -1.0 };
            let off = side * (k / 2 + 1) as f32 / (many.div_ceil(2)).max(1) as f32;
            others[k] = f64::from(hz * (far * off / 1200.0).exp2()) / f64::from(s.rate);
            if k < many {
                let pan = off * stereo;
                more[k] = [(1.0 - pan).min(1.0), (1.0 + pan).min(1.0)].map(|to| to * middle);
            }
        }
        let fold = p[C_FOLD];
        let own = if kind == 2 { warp } else { 0.0 };
        let now = Levels {
            at: [0.0, -apart, apart].map(place),
            middle,
            sides: 0.42 * wide * share,
            more,
            deep: 0.9 * fm * fm,
            folds: [
                [1.0 + 11.0 * fold * fold, (6.0 * fold).min(1.0)],
                [1.0 + 5.0 * own, (8.0 * own).min(1.0)],
            ],
            gain: match self.slice {
                Some(_) => self.dip(head, repeats.is_some()),
                None => 1.0,
            },
        };
        // Every sample is a little nearer to how it is read now. Where only a place or a level moves, that glides by
        // itself; where the wave changes its shape or its turns, the old way of reading fades into the new one.
        let (was_way, was) = self.turned.unwrap_or((way, now));
        let mut now = now;
        // UNISON's voices come and go in a few milliseconds, and a far way through the sound takes as long.
        let near = |was: f32, to: f32| {
            if (to - was).abs() < 1e-4 {
                to
            } else {
                was + 0.2 * (to - was)
            }
        };
        now.middle = near(was.middle, now.middle);
        now.sides = near(was.sides, now.sides);
        for k in 0..6 {
            now.more[k] = std::array::from_fn(|c| near(was.more[k][c], now.more[k][c]));
        }
        now.at = std::array::from_fn(|k| near(was.at[k], now.at[k]));
        self.turned = Some((way, now));
        // Each side reads turns of its own, as many and at the same places.
        let tables = [&turns.left, turns.right.as_ref().unwrap_or(&turns.left)];
        let own = tables.map(|t| now.at.map(|at| t.pair(way.level, at)));
        let pairs = &own[0];
        let stereo = turns.right.is_some();
        let sides_from = turns.sides(was.at[0]);
        let sides_to = turns.sides(now.at[0]);
        let mixes: [Option<[f32; 2]>; 3] =
            std::array::from_fn(|k| Some([pairs[k].place_of(was.at[k])?, pairs[k].mix()]));
        let fades = was_way != way || mixes.iter().any(Option::is_none);
        let old = tables.map(|t| was.at.map(|at| t.pair(was_way.level, at)));
        let mixes = mixes.map(|m| m.unwrap_or([0.0; 2]));
        let sides = was.sides > 1e-6 || now.sides > 1e-6;
        // A little off twice the note: the colour never stands still.
        let fm_step = f64::from(2.0 * hz) * 1.0011 / f64::from(s.rate);
        let bends = was.deep > 1e-6 || now.deep > 1e-6;
        let each = 1.0 / left.len() as f32;
        for (i, (l, r)) in left.iter_mut().zip(right.iter_mut()).enumerate() {
            let t = (i + 1) as f32 * each;
            let now = was.towards(&now, t);
            let bend = match bends {
                true => {
                    self.fm = (self.fm + fm_step).fract();
                    f64::from(now.deep) * (std::f64::consts::TAU * self.fm).sin()
                }
                false => 0.0,
            };
            let one = |c: usize, k: usize, phase: f64| match fades {
                false => {
                    let [a, b] = mixes[k];
                    way.read(&own[c][k], phase, a + (b - a) * t)
                }
                true => {
                    let a = was_way.read(&old[c][k], phase, old[c][k].mix());
                    let b = way.read(&own[c][k], phase, own[c][k].mix());
                    a + (b - a) * t
                }
            };
            let both = |phase: f64| {
                let l = one(0, 0, phase);
                [l, if stereo { one(1, 0, phase) } else { l }]
            };
            let m = both(self.phases[0] + bend);
            (*l, *r) = (m[0] * now.middle, m[1] * now.middle);
            if sides {
                *l += one(0, 1, self.phases[1] + bend) * now.sides;
                *r += one(1, 2, self.phases[2] + bend) * now.sides;
            }
            for (k, (phase, to)) in self.more.iter_mut().zip(now.more).enumerate() {
                if to != [0.0; 2] {
                    let v = both(*phase + bend);
                    *l += v[0] * to[0];
                    *r += v[1] * to[1];
                }
                *phase = (*phase + others[k]).fract();
            }
            if stereo {
                *l *= sides_from[0] + (sides_to[0] - sides_from[0]) * t;
                *r *= sides_from[1] + (sides_to[1] - sides_from[1]) * t;
            }
            let [fold, own] = now.folds;
            if fold[1] > 1e-3 {
                let back = 0.7 * fold[0].powf(-0.3);
                for (x, shape) in [&mut *l, &mut *r].into_iter().zip(&mut self.folds) {
                    let y = back * shape.run(3, f64::from(*x * fold[0])) as f32;
                    *x += (y - *x) * fold[1];
                }
            }
            if own[1] > 1e-3 {
                for (x, side) in [&mut *l, &mut *r].into_iter().zip(&mut self.sides) {
                    let y = 0.6 * side.drive.run(3, f64::from(*x * own[0])) as f32;
                    *x += (y - *x) * own[1];
                }
            }
            (*l, *r) = (*l * now.gain, *r * now.gain);
            for (phase, step) in self.phases.iter_mut().zip(steps) {
                *phase = (*phase + step).fract();
            }
        }
        if !self.over {
            let step = head * left.len() as f64;
            if self.rolls(step) {
                self.pass(step, left.len());
            } else if self.travel(step, repeats) && self.slice.is_some() {
                // The last turn stays as long as the key: only a slice ends.
                self.over = true;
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
            life: p[X_LIFE],
            level: self.level(),
        };
        let part = Part {
            lo: self.lo,
            hi: self.hi,
            repeats,
            wrapped: self.wrapped,
        };
        let dip = self.dip(
            head,
            repeats.is_some() || (head == 0.0 && self.slice.is_none()),
        );
        let place = self.place();
        let Some(stretch) = &mut self.stretch else {
            return;
        };
        if !stretch.run(&work, part, place, scratch, rng, left, right) {
            return;
        }
        for x in left.iter_mut().chain(right.iter_mut()) {
            *x *= dip;
        }
        if self.over {
            return;
        }
        let step = head * left.len() as f64;
        match self.rolls(step) {
            true => self.pass(step, left.len()),
            false => self.over = self.travel(step, repeats),
        }
    }

    /// The sound in grains: the head goes its own way, and grains begin at it.
    #[allow(clippy::too_many_arguments)]
    fn cloud(
        &mut self,
        s: &Shared,
        rng: &mut u32,
        mode: usize,
        (base, step, hz): (f64, f64, f32),
        head: f64,
        left: &mut [f32],
        right: &mut [f32],
    ) {
        let n = left.len();
        let repeats = match head != 0.0 {
            true => self.repeats(s),
            false => None,
        };
        let was = self.pos;
        let mut sounding = s.sounding;
        // SWARM: three more clouds beside the first, each a little off it.
        let swarm = if mode == GRAINS { s.p[G_SWARM] } else { 0.0 };
        let clouds = if swarm > 1e-3 { CLOUDS } else { 1 };
        // Every grain that begins in this piece.
        for cloud in 0..clouds {
            let mut first = 0.0_f32;
            let cents = 14.0 * swarm * [0.0, -1.0, 0.8, 1.7][cloud];
            let detune = f64::from((cents / 1200.0).exp2());
            let set = Seed {
                mode,
                cloud,
                base: base * detune,
                step: step * detune,
                hz: hz * detune as f32,
                head,
            };
            while self.next[cloud] < n as f32 && !self.over {
                let at = self.next[cloud].max(first);
                let head_then = self.pos + self.offset + head * self.way * f64::from(at);
                // Since the last one, up to here.
                let goes_on = (self.grain_from[cloud])
                    .map(|(from, ago)| from + set.step * self.way * (ago + f64::from(at)));
                let (mut grain, wait) = self.grain(s, rng, &set, goes_on, head_then);
                if mode == GRAINS {
                    // Between two frames: a row of grains is a tone in tune.
                    let begins = at.ceil();
                    grain.waits = begins as u32;
                    grain.age = begins - at;
                    grain.at += grain.step * f64::from(grain.age);
                    grain.turn = (self.formant_at + begins * grain.turns).fract();
                }
                self.grain_from[cloud] =
                    self.grain_from[cloud].map(|(from, _)| (from, -f64::from(at)));
                self.next[cloud] += wait.max(16.0);
                first = at;
                if sounding < GRAINS_ALL
                    && let Some(free) = self.grains.iter_mut().find(|g| !g.on)
                {
                    *free = grain;
                    sounding += 1;
                }
            }
            self.next[cloud] -= n as f32;
            if let Some((_, ago)) = &mut self.grain_from[cloud] {
                *ago += n as f64;
            }
        }
        self.formant_at = (self.formant_at + n as f32 * formant_turns(s, step, hz)).fract();
        if mode == TEXTURE && item(s.p[CHARACTER], 3) == 2 && head > 0.0 && self.way > 0.0 {
            self.hit(s, step, was, was + head * n as f64);
        }
        // GRAINS' own have their ends: only a slice has fades beside them.
        let whole = mode == GRAINS && self.slice.is_none();
        let stands = head == 0.0 && self.slice.is_none();
        let dip = self.dip(head, whole || repeats.is_some() || stands);
        for g in self.grains.iter_mut().filter(|g| g.on) {
            let waits = std::mem::take(&mut g.waits) as usize;
            for (l, r) in left.iter_mut().zip(right.iter_mut()).skip(waits) {
                if g.age >= g.long as f32 {
                    g.on = false;
                    break;
                }
                let w = g.window(g.age) * dip;
                let mut x = g.read(s.source);
                if g.filter > 0.0 {
                    let y = g.band.run(x);
                    x = [0, 1].map(|c| x[c] + (y[c] - x[c]) * g.filter);
                }
                *l += x[0] * w * g.gains[0];
                *r += x[1] * w * g.gains[1];
                g.at += g.step;
                g.step *= g.glide;
                g.age += 1.0;
            }
        }
        if self.rolls(head) {
            self.pass(head * n as f64, n);
        } else if mode == GRAINS {
            self.over |= self.travel(head * n as f64, repeats);
        } else if head != 0.0 && !self.over {
            self.advance(head.abs() * n as f64, repeats);
        }
    }

    /// The next grain, with the head at `at` and the last one reading at `goes_on` by now, and the frames until the one
    /// after it.
    fn grain(
        &mut self,
        s: &Shared,
        rng: &mut u32,
        set: &Seed,
        goes_on: Option<f64>,
        at: f64,
    ) -> (Grain, f32) {
        let p = s.p;
        let (mode, head, mut step) = (set.mode, set.head, set.step);
        let kind = item(p[CHARACTER], 3);
        let (mut at, mut semis) = (at, 0.0_f32);
        let (seconds, wait, gain, wide);
        let mut edges;
        let mut steep = false;
        let (mut filter, mut band, mut formant, mut bends) = (0.0, Band::default(), 1.0, 0.0);
        let mut back = self.way < 0.0;
        if mode == GRAINS {
            let by = 3.0 * p[G_SIZE_RND] * both_ways(rng);
            let asked = (grain_seconds(p[G_SIZE]) * by.exp2()).clamp(0.003, 1.5);
            // Of one cloud as many as a voice has, of four a part of them each.
            let most = match p[G_SWARM] > 1e-3 {
                true => CLOUD_OF_FOUR,
                false => CLOUD,
            };
            let pack = match p[TO_BEAT] >= 0.5 {
                // On the beat there is a number of them again.
                true if item(p[G_PACK], PACKS.len()) == NO_GAPS => FREE,
                _ => item(p[G_PACK], PACKS.len()),
            };
            let by_key = pack == BY_KEY;
            let spacing = s.rate / set.hz.max(16.0);
            seconds = match by_key {
                true => asked.min((most - 1.0) * spacing / s.rate),
                false => asked,
            };
            let many = match pack {
                NO_GAPS => grains_over(p[G_OVERLAP]) / grain_seconds(p[G_SIZE]),
                BY_KEY => set.hz.max(16.0),
                _ => grains_a_second(p[DENSITY]),
            };
            // By the key the grains are read as fast as the sound itself is: the tone is how often they come.
            if by_key {
                step = set.base;
            }
            let colour = ratio(24.0 * p[G_FORMANT] - 12.0);
            if (colour - 1.0).abs() > 1e-3 {
                match by_key {
                    true => step *= f64::from(colour),
                    false => formant = f64::from(colour),
                }
            }
            // With TO BEAT they come on the beat, too.
            let kind = match p[TO_BEAT] >= 0.5 && !by_key {
                true => 1,
                false if by_key && kind == 1 => 0,
                false => kind,
            };
            let shape = item(p[G_SHAPE], SHAPES.len());
            let notes = item(p[G_NOTES], GRAIN_NOTES.len());
            let even = match kind {
                1 => {
                    let k = item(p[DENSITY], GRAIN_BEATS.len());
                    GRAIN_BEATS[k] * 60.0 / s.tempo.max(10.0) * s.rate
                }
                // TIMING: up to its middle ever more off the beat of its own, from there on as rain falls.
                _ => {
                    let t = match by_key {
                        // A tone holds until it is pushed off it.
                        true => (p[G_TIMING] - DEFAULTS[G_TIMING]).max(0.0) * 1.4,
                        false => 2.0 * p[G_TIMING],
                    };
                    // Where they fill each other's gaps they are off by less: it is not to pump.
                    let least = if pack == NO_GAPS { 0.35 } else { 0.9 };
                    let off = 1.0 + least * t.min(1.0) * both_ways(rng);
                    let rain = (-(1.0 - random(rng)).max(1e-4).ln()).min(6.0);
                    s.rate / many * (off + (rain - off) * (t - 1.0).max(0.0))
                }
            };
            // BURST: some of them right behind each other, then none for as long as they would have taken.
            let burst = p[G_BURST];
            // No more at once than a voice has.
            let even = even.max(seconds * s.rate / most);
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
            let long = seconds * s.rate;
            edges = match (kind, shape) {
                (1, 0) => [0.05, 0.6],
                _ => grain_edges(shape),
            };
            steep = shape == 1 || shape == 2;
            // EDGE: ever harder, down to a millisecond.
            let least = 0.001 * s.rate / long;
            edges = edges.map(|e| {
                (e * (0.02_f32).powf(p[G_EDGE]))
                    .max(least)
                    .min(0.5_f32.max(e))
            });
            let reach = f64::from(spray(p[G_SPREAD])) * (self.hi - self.lo);
            at += f64::from(both_ways(rng)) * reach;
            if set.cloud > 0 {
                // Each cloud hangs somewhere else around the head.
                let off = [0.0, -0.03, 0.045, 0.02][set.cloud] + 0.05 * both_ways(rng);
                at += f64::from(p[G_SWARM] * off) * s.source.rate;
            }
            at = at.clamp(self.lo, self.hi);
            let struck = p[G_HITS] >= 0.5 && !s.source.hits.is_empty();
            if struck {
                at = nearest(&s.source.hits, at).clamp(self.lo, self.hi);
                // Its hit is heard as it is.
                edges[0] = edges[0].min(0.0015 * s.rate / long).max(least.min(1.0));
            }
            semis = match kind {
                _ if notes == GRAIN_NOTES.len() - 1 => match random(rng) < p[G_PITCH] {
                    true => song_note(s, self.key, random(rng)),
                    false => 0.0,
                },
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
            // Where the grains lie over each other, each is set where the sound goes on as it does in the one before: a
            // tone stays a tone, and does not cancel itself.
            let over = long / even.max(1.0);
            bends = glide_span(p[G_GLIDE]);
            let joins = over > 1.2
                && semis == 0.0
                && !back
                && self.way > 0.0
                && bends.abs() < 0.1
                && !(by_key || struck);
            let mut like = 0.0;
            if joins && let Some(goes_on) = goes_on.filter(|g| (g - at).abs() > 1.5) {
                at = s.source.alike(goes_on, at, 0.008 * s.source.rate);
                like = s.source.likeness(goes_on, at);
            }
            // As loud with many as with few: joined they add up, others only by chance.
            let filled =
                (if steep { 0.3 } else { 0.5 }) + 0.4 * p[G_EDGE] * f32::from(!steep as u8);
            let once = (over * filled).max(1.0);
            let mut loud = 1.15 / once.powf(0.5 + 0.4 * like);
            if p[G_COLOR] > 1e-3 {
                // A height of its own, five octaves of them, ever narrower.
                let hz = 300.0 * (4.6 * random(rng)).exp2();
                band = Band::new(hz, 1.4 * 0.07_f32.powf(p[G_COLOR]), s.rate);
                filter = (3.0 * p[G_COLOR]).min(1.0);
            }
            // ECHO: a grain that was there already comes again.
            let made = self.grains_made;
            if made > 0 && random(rng) < 0.92 * p[G_ECHO] {
                let k = (random(rng) * made.min(8) as f32) as usize;
                (at, semis) = self.past[k.min(7)];
            }
            self.past[made % 8] = (at, semis);
            self.grains_made += 1;
            if p[G_EVEN] > 1e-3 {
                // What is quiet there comes up to how loud the sound is, what is loud goes down to it.
                let own = loud_at(s.source, at, f64::from(long) * step);
                let want = (s.source.loud / (own + 0.02 * s.source.loud + 1e-6)).clamp(0.2, 14.0);
                loud *= want.powf(p[G_EVEN]);
            }
            if p[G_SWARM] > 1e-3 {
                let others = (3.0 * p[G_SWARM]).min(1.0);
                loud *= if set.cloud > 0 { others } else { 1.0 };
                loud /= (1.0 + 3.0 * others * others).sqrt();
            }
            gain = loud;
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
        // What runs another way is none to go on from.
        if mode != GRAINS || (semis == 0.0 && !back) {
            self.grain_from[set.cloud] = Some((at, 0.0));
        }
        let step = step * f64::from(ratio(semis));
        let mut side = both_ways(rng) * wide;
        if set.cloud > 0 || (mode == GRAINS && p[G_SWARM] > 1e-3) {
            let to = [0.35, -1.0, -0.35, 1.0][set.cloud];
            side = (side + p[G_SWARM] * to).clamp(-1.0, 1.0);
        }
        let mut long = ((seconds * s.rate) as u32).max(32);
        // None reads beyond the sound, where it would break off: it is taken earlier, or is shorter.
        // GLIDE takes it through its pitch: at its fastest it is this much faster, and it goes so much farther.
        let fastest = f64::from(ratio(0.5 * bends.abs()));
        let widest = step * fastest * formant.max(1.0);
        // FORMANT reads to either side of it, by a turn of the note.
        let aside = match formant == 1.0 {
            true => 0.0,
            false => step * (formant - 1.0).abs() / f64::from(formant_turns(s, set.step, set.hz)),
        };
        let last = s.source.frames as f64 - 4.0 * widest.max(1.0) - aside;
        let first = 2.0 * widest.max(1.0) + aside;
        let goes = step * glide_mean(bends);
        if mode == GRAINS {
            let most = ((last - first) / goes).max(32.0) as u32;
            long = long.min(most);
            at = at.min(last - goes * f64::from(long)).max(first);
        } else if at < last && !back {
            long = long.min(((last - at) / step).max(32.0) as u32);
        }
        // One that runs backwards begins at its far end.
        let at = if back && mode == GRAINS {
            at + goes * f64::from(long)
        } else {
            at
        };
        let grain = Grain {
            on: true,
            at,
            step: (if back { -step } else { step }) * f64::from(ratio(-0.5 * bends)),
            age: 0.0,
            long,
            edges,
            gains: [gain * (1.0 - side.max(0.0)), gain * (1.0 + side.min(0.0))],
            level: s.source.level(widest),
            pitch: semis,
            waits: 0,
            steep,
            glide: f64::from(bends / (12.0 * long as f32)).exp2(),
            filter,
            band,
            formant,
            turn: 0.0,
            turns: formant_turns(s, set.step, set.hz),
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
            age: 0.0,
            long: (long as u32).max(64),
            edges: [(0.001 * s.rate / long as f32).min(0.5), 0.7],
            gains: [0.8; 2],
            level: s.source.level(step),
            glide: 1.0,
            formant: 1.0,
            ..Default::default()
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

    /// Where the filter's envelope is.
    fn filter_env(&self, s: &Shared) -> f32 {
        let p = s.p;
        let [attack, hold, decay] = s.env.filter;
        let attack = if p[F_ATTACK] > 0.0 { attack } else { 0.0 };
        let hold = if p[F_HOLD] > 0.0 { hold } else { 0.0 };
        if self.time < attack {
            return rise(self.time / attack, p[F_BENDS[0]]);
        }
        let down = (-4.6 * (self.time - attack - hold).max(0.0) / decay).exp();
        p[F_SUSTAIN] + (1.0 - p[F_SUSTAIN]) * fall(down, p[F_BENDS[1]])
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
        let env = self.filter_env(s);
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

/// What a grain is made for.
struct Seed {
    mode: usize,
    /// Which of SWARM's four clouds it is of.
    cloud: usize,
    /// Frames of the sound a frame at the sound's own pitch, and at the note's; the note in Hz.
    base: f64,
    step: f64,
    hz: f32,
    head: f64,
}

/// How far FORMANT goes a frame between two turns: a grain is read in pieces two of them long. They are those of the sound
/// read by `step`, and of the note `hz` for a sound that has none.
fn formant_turns(s: &Shared, step: f64, hz: f32) -> f32 {
    let turn = match s.source.tone {
        Some(tone) => (step / tone) as f32,
        None => hz / s.rate,
    };
    0.5 * turn.clamp(30.0 / s.rate, 0.1)
}

/// How much farther than without it a grain goes whose pitch GLIDE takes through `semitones`.
fn glide_mean(semitones: f32) -> f64 {
    let k = f64::from(semitones) / 12.0 * std::f64::consts::LN_2;
    match k.abs() < 1e-3 {
        true => 1.0,
        false => 2.0 * (0.5 * k).sinh() / k,
    }
}

/// The one of `hits` nearest to `at`.
fn nearest(hits: &[usize], at: f64) -> f64 {
    let k = hits.partition_point(|&h| (h as f64) < at);
    let near = [k.checked_sub(1), Some(k)];
    let near = near.into_iter().flatten().filter_map(|k| hits.get(k));
    (near.map(|&h| h as f64))
        .min_by(|a, b| (a - at).abs().total_cmp(&(b - at).abs()))
        .unwrap_or(at)
}

/// How loud `source` is over `span` frames from `at`, by a few of them.
fn loud_at(source: &Source, at: f64, span: f64) -> f32 {
    const MANY: usize = 48;
    let each = span / MANY as f64;
    // Not evenly far apart, or a tone could hide between them.
    let place = |k: usize| at + each * (k as f64 + 0.61 * (k as f64 * 0.618).fract());
    let power = |k: usize| {
        let (l, r) = source.quick(0, place(k));
        l * l + r * r
    };
    (0.5 / MANY as f32 * (0..MANY).map(power).sum::<f32>()).sqrt()
}

/// How far from `key` a note of the song's scale lies, thrown by `by` (0 … 1) among those from an octave below to two above.
fn song_note(s: &Shared, key: u8, by: f32) -> f32 {
    let there = |off: i32| s.scale >> (i32::from(key) + off).rem_euclid(12) & 1 == 1;
    let all = || (-12..=24).filter(|&off| off != 0 && there(off));
    let k = (by * all().count() as f32) as usize;
    all().nth(k).or_else(|| all().next_back()).unwrap_or(0) as f32
}

fn run(filter: &mut [Run; 2], setup: &Setup, left: &mut [f32], right: &mut [f32], gain: f32) {
    let back = 1.0 / gain.sqrt();
    for (side, xs) in filter.iter_mut().zip([left, right]) {
        for x in xs {
            *x = side.process(setup, *x * gain) * back;
        }
    }
}
