//! The sources of the MOD bar (Honeydew's own; owner, 28.12.): what moves knobs by itself, kept with a track, or with the
//! master for the whole song. A source moves up to [`MAX_TARGETS`] params of any channel, each by its own depth, from where
//! the knob or its automation stands. Beside the Modulator modules of a rack ([`super::Modulation`]), which stay as they are.
//!
//! Its knobs reach the playing engine as params of a pretended module, [`instance`], with the params of [`ModSource::set`].

use super::AutomationTarget;

pub mod shapes;

pub const MAX_TARGETS: usize = 8;
/// Sources a channel has at most.
pub const MAX_SOURCES: usize = 16;
/// Values of a drawn curve or a motion at most: as many as the longest motion has, 256 beats at [`PER_BEAT`] and its end.
pub const MAX_STEPS: usize = 4097;
/// Points of an MSEG at most.
pub const MAX_NODES: usize = 64;
/// The pretended modules' instance ids: over any a rack gives.
pub const INSTANCE: i32 = 1 << 24;

/// A motion's values a beat.
pub const PER_BEAT: usize = 16;

/// The instance id of source `id`'s knobs on its channel.
pub fn instance(id: i32) -> i32 {
    INSTANCE + id
}

/// The kinds; the discriminant is the file's.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ModKind {
    #[default]
    Lfo = 0,
    /// Drawn, over so many beats.
    Curve = 1,
    Steps = 2,
    /// The moves of a finger on a knob, over and over.
    Motion = 3,
    /// Attack, decay, sustain and release, on every note.
    Envelope = 4,
    /// How loud a track is.
    Follow = 5,
    Random = 6,
    /// A knob of its own, or how hard and how high the last note was.
    Touch = 7,
    /// A tone that bends an osc of its track ([`honeydew_audio::fm_tone`]); it moves no knob.
    Fm = 8,
}

impl ModKind {
    pub const ALL: [Self; 9] = [
        Self::Lfo,
        Self::Curve,
        Self::Steps,
        Self::Motion,
        Self::Envelope,
        Self::Follow,
        Self::Random,
        Self::Touch,
        Self::Fm,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Self::Lfo => "LFO",
            Self::Curve => "MSEG",
            Self::Steps => "STEPS",
            Self::Motion => "MOTION",
            Self::Envelope => "ENVELOPE",
            Self::Follow => "FOLLOW",
            Self::Random => "RANDOM",
            Self::Touch => "TOUCH",
            Self::Fm => "FM",
        }
    }
}

// The knobs' places in `params`. Some kinds use one for another thing.
/// How long a cycle or a step is ([`RATES`]); the envelope's attack; what FOLLOW hears louder by; TOUCH's own value; how
/// fast a motion goes ([`SPEEDS`]).
pub const RATE: usize = 0;
/// The envelope's decay; FOLLOW's attack; where the LFO's middle lies.
pub const SKEW: usize = 1;
/// The envelope's sustain.
pub const SUSTAIN: usize = 2;
/// The envelope's and FOLLOW's release.
pub const RELEASE: usize = 3;
pub const SMOOTH: usize = 4;
/// How slowly an LFO comes in after a note.
pub const FADE: usize = 5;
/// How much of every target's depth.
pub const DEPTH: usize = 6;
/// How the envelope bends; where RANDOM's throws fall most; what is too soft for FOLLOW ([`opens_at`]).
pub const BEND: usize = 7;
/// How often RANDOM throws anew.
pub const CHANCE: usize = 8;
/// The ENVELOPE's bends: BEND is its rise's, these are its fall's and its release's.
pub const BEND_FALL: usize = 9;
pub const BEND_OUT: usize = 10;
/// How long the ENVELOPE stays at its top ([`ModSource::times`]).
pub const HOLD: usize = 11;
pub const PARAMS: usize = 16;

// FM's, on the same places.
pub const FM_RATIO: usize = RATE;
pub const FM_FINE: usize = SKEW;
pub const FM_FEEDBACK: usize = SUSTAIN;
pub const FM_ATTACK: usize = RELEASE;
pub const FM_VELOCITY: usize = SMOOTH;
pub const FM_DECAY: usize = FADE;
pub const FM_AMOUNT: usize = DEPTH;
pub const FM_KEY: usize = BEND;
pub const FM_BITE: usize = CHANCE;
/// Where in its wavetable FM's tone is; how long its amount holds and where it stays; how that rises and falls.
pub const FM_POSITION: usize = 9;
pub const FM_HOLD: usize = 10;
pub const FM_SUSTAIN: usize = 11;
pub const FM_RISES: usize = 12;
pub const FM_FALLS: usize = 13;
/// HOLD's start: 10 ms, as long as a hit takes to be one (owner, 30.12.).
pub const HOLD_AT: f32 = honeydew_audio::wavetable_osc::HOLD_DEFAULT;

/// The param of FM's module in the engine ([`honeydew_audio::fm_tone`]) that its knob `index` sets.
pub fn fm_param(index: usize) -> Option<usize> {
    use honeydew_audio::fm_tone as f;
    Some(match index {
        FM_RATIO => f::RATIO,
        FM_FINE => f::FINE,
        FM_FEEDBACK => f::FEEDBACK,
        FM_ATTACK => f::ATTACK,
        FM_VELOCITY => f::VELOCITY,
        FM_DECAY => f::DECAY,
        FM_AMOUNT => f::AMOUNT,
        FM_KEY => f::KEY_TRACK,
        FM_BITE => f::BITE,
        FM_POSITION => f::POSITION,
        FM_HOLD => f::HOLD,
        FM_SUSTAIN => f::SUSTAIN,
        FM_RISES => f::BEND_UP,
        FM_FALLS => f::BEND_DOWN,
        _ => return None,
    })
}

// The choices' places in `picks`.
/// The LFO's form ([`SHAPES`]), and FM's wave.
pub const SHAPE: usize = 0;
/// Both ways from the knob, up only, or down only.
pub const SWINGS: usize = 1;
/// With the song, or on each note.
pub const STARTS: usize = 2;
/// What TOUCH takes: its own knob, how hard the last note was, how high.
pub const FROM: usize = 3;
/// How an MSEG goes round ([`PLAYING`]); RANDOM's way ([`THROWS`]); FM's multiplier.
pub const PLAYS: usize = 4;
/// What an MSEG's points snap to ([`SNAPS`]); FM's anti-alias.
pub const SNAP: usize = 5;

pub const SHAPES: [&str; 12] = [
    "SINE", "TRIANGLE", "FALLING", "RISING", "SQUARE", "PULSE", "BUMP", "DROP", "RAMP", "STAIRS",
    "DOUBLE", "WOBBLE",
];
pub const PLAYING: [&str; 3] = ["LOOP", "HOLD LOOP", "ONCE"];
pub const THROWS: [&str; 3] = ["STEPPED", "SMOOTH", "PER NOTE"];
/// Cells of an MSEG's cycle; 0: free.
pub const SNAPS: [(&str, usize); 5] = [
    ("FREE", 0),
    ("1/4", 4),
    ("1/8", 8),
    ("1/16", 16),
    ("1/32", 32),
];
pub const WAYS: [&str; 3] = ["BIPOLAR", "UNIPOLAR +", "UNIPOLAR -"];
/// [`STARTS`]: with the song, on each note, or on and on by itself, at a rate in Hz (owner, 29.12.).
pub const START: [&str; 3] = ["SYNC", "NOTE", "FREE"];
pub const FREERUN: u8 = 2;
/// [`STARTS`] of the ENVELOPE: on every note, or only on one that is played while no other is held.
pub const BEGINS: [&str; 2] = ["RETRIGGER", "LEGATO"];
pub const TOUCHES: [&str; 3] = ["KNOB", "HARD", "HIGH"];

/// A cycle's lengths, in beats.
pub const RATES: [(&str, f64); 14] = [
    ("16 BARS", 64.0),
    ("8 BARS", 32.0),
    ("4 BARS", 16.0),
    ("2 BARS", 8.0),
    ("1 BAR", 4.0),
    ("1/2", 2.0),
    ("1/4.", 1.5),
    ("1/4", 1.0),
    ("1/8.", 0.75),
    ("1/8", 0.5),
    ("1/8 T", 1.0 / 3.0),
    ("1/16", 0.25),
    ("1/16 T", 1.0 / 6.0),
    ("1/32", 0.125),
];
/// A motion's speeds.
pub const SPEEDS: [(&str, f64); 5] = [
    ("x 1/4", 0.25),
    ("x 1/2", 0.5),
    ("x 1", 1.0),
    ("x 2", 2.0),
    ("x 4", 4.0),
];

/// The entry of `list` a knob at `v` stands on.
pub fn chosen<T: Copy>(list: &[T], v: f32) -> T {
    list[(v.clamp(0.0, 1.0) * (list.len() - 1) as f32).round() as usize]
}

/// Where the knob stands for entry `k` of a list `n` long.
pub fn knob_at(k: usize, n: usize) -> f32 {
    k as f32 / (n - 1) as f32
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ModTarget {
    /// The channel's id.
    pub channel: i32,
    pub target: AutomationTarget,
    /// How far, −1 … 1 of the knob's way.
    pub depth: f32,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ModSource {
    /// Its own on its channel; never given twice while it is there.
    pub id: i32,
    pub kind: ModKind,
    pub on: bool,
    pub params: [f32; PARAMS],
    pub picks: [u8; 8],
    /// The channel FOLLOW hears, by its id; `None`: its own.
    pub hears: Option<i32>,
    /// A curve's or a motion's length in beats.
    pub beats: f32,
    /// The curve, the steps or the motion, 0 … 1; a motion's middle is where the knob stood.
    pub steps: Vec<f32>,
    /// An MSEG's points, by where they are: place and height, 0 … 1, and how the way to the next bends (½: straight).
    /// None: its curve is `steps`, as it was drawn once.
    pub nodes: Vec<[f32; 3]>,
    /// The part of an MSEG that goes round while a key is held.
    pub hold: [f32; 2],
    /// The module FM bends, by its instance id; `None`: the first there is.
    pub into: Option<i32>,
    /// FM's wavetable: one of ours by its item ([`honeydew_audio::fm_tables`]), or a file's.
    pub ours: u8,
    pub table: Option<super::TableData>,
    pub targets: Vec<ModTarget>,
}

impl ModSource {
    /// A new one of `kind` for the sources `all` of its channel.
    pub fn new(kind: ModKind, all: &[Self]) -> Self {
        let mut params = [0.0; PARAMS];
        params[DEPTH] = 1.0;
        params[SKEW] = 0.5;
        params[RATE] = knob_at(7, RATES.len());
        params[BEND] = 0.5;
        params[CHANCE] = 1.0;
        let mut picks = [0; 8];
        let mut nodes = Vec::new();
        let mut steps = Vec::new();
        match kind {
            ModKind::Lfo => {}
            ModKind::Curve => {
                params[RATE] = knob_at(4, RATES.len());
                // Up and down again.
                nodes = vec![[0.0, 0.0, 0.5], [0.5, 1.0, 0.5], [1.0, 0.0, 0.5]];
            }
            ModKind::Steps => {
                params[RATE] = knob_at(11, RATES.len());
                steps = vec![1.0, 0.2, 0.6, 0.0, 0.8, 0.4, 1.0, 0.2];
            }
            ModKind::Motion => params[RATE] = 0.5,
            ModKind::Envelope => {
                (params[RATE], params[SKEW]) = (0.0, 0.3);
                (params[SUSTAIN], params[RELEASE]) = (0.4, 0.2);
                params[HOLD] = HOLD_AT;
                (params[BEND_FALL], params[BEND_OUT]) = (0.5, 0.5);
                picks[SWINGS] = 1;
            }
            ModKind::Follow => {
                (params[RATE], params[SKEW], params[RELEASE]) = (0.5, 0.1, 0.3);
                params[BEND] = 0.0;
                picks[SWINGS] = 1;
            }
            ModKind::Random => params[RATE] = knob_at(9, RATES.len()),
            ModKind::Touch => {
                params[RATE] = 0.0;
                params[SMOOTH] = 0.1;
                picks[SWINGS] = 1;
            }
            ModKind::Fm => {
                params = [0.0; PARAMS];
                // As high as the note.
                (params[FM_RATIO], params[FM_FINE]) = (0.5, 0.5);
                (params[FM_AMOUNT], params[FM_DECAY]) = (0.3, 0.6);
                (params[FM_HOLD], params[FM_SUSTAIN]) = (HOLD_AT, 1.0);
                (params[FM_RISES], params[FM_FALLS]) = (0.5, 0.5);
                params[FM_BITE] = 0.35;
                picks[SNAP] = 2;
                picks[SHAPE] = honeydew_audio::fm_tone::TABLE as u8;
            }
        }
        Self {
            id: all.iter().map(|s| s.id).max().unwrap_or(0) + 1,
            kind,
            on: true,
            params,
            picks,
            hears: None,
            beats: 4.0,
            steps,
            nodes,
            hold: [0.25, 0.75],
            into: None,
            ours: honeydew_audio::fm_tables::BASIC as u8,
            table: None,
            targets: Vec::new(),
        }
    }

    /// Its depth on `target` of channel `channel`.
    pub fn depth_on(&self, channel: i32, target: AutomationTarget) -> Option<f32> {
        (self.targets.iter())
            .find(|t| (t.channel, t.target) == (channel, target))
            .map(|t| t.depth)
    }

    /// The signal at `phase` (0 … 1 of its cycle) as it is drawn, 0 … 1: what does not hang on what is played.
    pub fn at(&self, phase: f32) -> f32 {
        let phase = phase.rem_euclid(1.0);
        match self.kind {
            ModKind::Lfo => lfo(self.picks[SHAPE], skewed(phase, self.params[SKEW])),
            ModKind::Curve if !self.nodes.is_empty() => nodes(&self.nodes, phase),
            ModKind::Curve | ModKind::Motion => curve(&self.steps, phase),
            ModKind::Steps => {
                let n = self.steps.len();
                (self.steps.get((phase * n as f32) as usize))
                    .copied()
                    .unwrap_or(0.0)
            }
            ModKind::Random => self.throw(f64::from(phase) * 8.0),
            ModKind::Envelope => {
                let [a, h, d, held] = self.stages();
                let part = |from: f32, to: f32| (phase - from) / (to - from).max(1e-6);
                let sustain = self.params[SUSTAIN];
                match phase {
                    x if x < a => self.stage(0, part(0.0, a)),
                    x if x < h => 1.0,
                    x if x < d => 1.0 + (sustain - 1.0) * self.stage(1, part(h, d)),
                    x if x < held => sustain,
                    _ => sustain * (1.0 - self.stage(2, part(held, 1.0))),
                }
            }
            ModKind::Follow => {
                let beat = (phase * 4.0).fract();
                (0.15 + 0.8 * (-beat * (6.0 - 5.0 * self.params[RELEASE])).exp()).min(1.0)
            }
            ModKind::Touch => match self.picks[FROM] {
                0 => self.params[RATE],
                1 => [0.5, 0.9, 0.35, 0.7][(phase * 4.0) as usize % 4],
                _ => [0.2, 0.4, 0.6, 0.8][(phase * 4.0) as usize % 4],
            },
            ModKind::Fm => 0.5 + 0.5 * self.tone(2.0 * phase),
        }
    }

    /// How long the ENVELOPE rises, holds, falls and goes out, in seconds.
    pub fn times(&self) -> [f32; 4] {
        let knobs = [RATE, HOLD, SKEW, RELEASE];
        std::array::from_fn(|k| stage_secs(k, self.params[knobs[k]]))
    }

    /// Where the envelope's picture stops rising and holding, where it has fallen, and where the key goes up in it. The picture is to
    /// scale: every stage is as wide as it is long, with a fifth of that between them for the key held.
    pub fn stages(&self) -> [f32; 4] {
        let [a, h, d, r] = self.times();
        let all = 1.2 * (a + h + d + r);
        [a / all, (a + h) / all, (a + h + d) / all, 1.0 - r / all]
    }

    /// Where the envelope is in that picture, at `place` (whole numbers: rise, hold, fall, held, release).
    pub fn stage_at(&self, place: f32) -> f32 {
        let [a, h, d, held] = self.stages();
        let ends = [0.0, a, h, d, held, 1.0];
        let k = (place.max(0.0) as usize).min(4);
        ends[k] + (ends[k + 1] - ends[k]) * (place - k as f32).clamp(0.0, 1.0)
    }

    /// An MSEG that was drawn once (before Build 10) becomes points.
    pub fn pointed(&mut self) {
        if self.nodes.is_empty() {
            let n = self.steps.len().clamp(2, 33) - 1;
            self.nodes = (0..=n)
                .map(|k| k as f32 / n as f32)
                .map(|x| [x, curve(&self.steps, x.min(0.9999)), 0.5])
                .collect();
        }
    }

    /// FM's wavetable (app thread: it is built the first time).
    pub fn frames(&self) -> std::sync::Arc<honeydew_audio::wavetable::FrameTable> {
        let own = self.table.as_ref().and_then(|t| {
            honeydew_audio::gmsynth::custom_table(t.key, || {
                honeydew_audio::wavetable::FrameTable::from_cycles(&t.cycles())
            })
        });
        own.unwrap_or_else(|| honeydew_audio::fm_tables::table(usize::from(self.ours)))
    }

    /// FM's wave is a wavetable.
    pub fn tabled(&self) -> bool {
        usize::from(self.picks[SHAPE]) >= honeydew_audio::fm_tone::TABLE
    }

    /// How much of its way the ENVELOPE's stage `k` (rise, fall, release) has gone `t` (0 … 1) of its time in, bent by that
    /// stage's SKEW. The engine and the picture both read it here.
    pub fn stage(&self, k: usize, t: f32) -> f32 {
        bent_stage(k, self.params[[BEND, BEND_FALL, BEND_OUT][k]], t)
    }

    /// How many cycles its picture shows.
    pub fn shown_cycles(&self) -> f64 {
        if self.kind == ModKind::Lfo { 2.0 } else { 1.0 }
    }

    /// RANDOM's signal `at` throws in.
    pub fn throw(&self, at: f64) -> f32 {
        let n = at.floor();
        let one = |n: i64| {
            let chance = self.params[CHANCE];
            // One that is not thrown anew stays the one before.
            let kept = (0..32).find(|k| dice(n - k, self.id ^ 0x5a5a) < chance + 1e-6);
            let v = dice(n - kept.unwrap_or(32), self.id);
            bent(v, self.params[BEND])
        };
        match self.picks[PLAYS] {
            1 => {
                let t = (at - n) as f32;
                let (a, b) = (one(n as i64), one(n as i64 + 1));
                a + (b - a) * t * t * (3.0 - 2.0 * t)
            }
            _ => one(n as i64),
        }
    }

    /// FM's wave at `x` cycles, −1 … 1, leaning on itself as FEEDBACK has it.
    pub fn tone(&self, x: f32) -> f32 {
        use honeydew_audio::fm_tone::{edged, fed, wave};
        // A wavetable's shape is its window's own to draw ([`Self::frames`]).
        let (shape, mut at) = (usize::from(self.picks[SHAPE]), x);
        let shape = if self.tabled() { 0 } else { shape };
        // From far off it takes a few rounds more than from where it was last.
        for _ in 0..4 {
            at = fed(shape, x, self.params[FM_FEEDBACK], at).0;
        }
        edged(wave(shape, at), self.params[FM_BITE])
    }

    /// The picture of its signal over `cycles` cycles from cycle `from` on, in `n` steps, as it goes out: SMOOTH rounds
    /// it, a cycle taking `secs` seconds.
    pub fn trace(&self, (from, cycles): (f64, f64), secs: f32, n: usize) -> Vec<f32> {
        let at = |x: f64| match self.kind {
            ModKind::Random => self.throw(8.0 * x),
            _ => self.at(x.rem_euclid(1.0) as f32),
        };
        let place = |k: i64| from + cycles * k as f64 / n as f64;
        let tau = tau(self.params[SMOOTH]);
        if matches!(self.kind, ModKind::Envelope | ModKind::Fm) || self.params[SMOOTH] < 1e-3 {
            let last = (cycles / n as f64) * 1e-3;
            return (0..=n as i64)
                .map(|k| at(place(k) - if k == n as i64 { last } else { 0.0 }))
                .collect();
        }
        let way = 1.0 - (-(secs * cycles as f32 / n as f32) / tau).exp();
        // It comes in from the cycles before.
        let before = ((5.0 * tau / secs.max(1e-3)) as f64 / cycles * n as f64).min(6.0 * n as f64);
        let first = -(before as i64);
        let mut v = at(place(first));
        let mut out = Vec::with_capacity(n + 1);
        for k in first..=n as i64 {
            v += (at(place(k)) - v) * way;
            if k >= 0 {
                out.push(v);
            }
        }
        out
    }

    /// `v` (0 … 1) as it moves its targets: both ways round the knob, up or down.
    pub fn swing(&self, v: f32) -> f32 {
        swing(self.kind, self.picks[SWINGS], v)
    }

    /// It runs on by itself.
    pub fn freerun(&self) -> bool {
        self.picks[STARTS] == FREERUN && self.can_freerun()
    }

    pub fn can_freerun(&self) -> bool {
        matches!(
            self.kind,
            ModKind::Lfo | ModKind::Curve | ModKind::Steps | ModKind::Random
        )
    }

    /// How many seconds a cycle takes at `bpm`.
    pub fn cycle_secs(&self, bpm: f64) -> f64 {
        if !self.freerun() {
            return self.cycle() * 60.0 / bpm.max(1.0);
        }
        let parts = match self.kind {
            ModKind::Steps => self.steps.len().max(1) as f64,
            ModKind::Random => 8.0,
            _ => 1.0,
        };
        parts / f64::from(hertz(self.params[RATE]))
    }

    /// How many cells a cycle's grid has, 0 without one: as many of SNAP's as its length holds (owner, 2.1.), but at least
    /// four and no more than 64, each then so many times as short or long as it takes.
    pub fn cells(&self) -> usize {
        let snap = SNAPS[usize::from(self.picks[SNAP]).min(SNAPS.len() - 1)].1;
        if snap == 0 || self.freerun() {
            return snap;
        }
        let mut cells = self.cycle() * snap as f64 / 4.0;
        while cells < 3.99 {
            cells *= 2.0;
        }
        while cells > 64.0 {
            cells *= 0.5;
        }
        cells.round() as usize
    }

    /// How many beats a cycle takes.
    pub fn cycle(&self) -> f64 {
        let rate = chosen(&RATES, self.params[RATE]).1;
        match self.kind {
            ModKind::Steps => rate * self.steps.len().max(1) as f64,
            ModKind::Motion => {
                f64::from(self.beats.max(0.25)) / chosen(&SPEEDS, self.params[RATE]).1
            }
            ModKind::Random => rate * 8.0,
            _ => rate,
        }
    }
}

/// How long the smoothing takes for 63 % of its way at `v` of the knob, in seconds: a little always, so that no edge clicks.
pub fn tau(v: f32) -> f32 {
    0.002 + 0.6 * v * v
}

/// See [`ModSource::stage`]: stage `k` with its bend at `bend`.
pub fn bent_stage(k: usize, bend: f32, t: f32) -> f32 {
    let bend = bend - 0.5;
    // Straight up and quick at first down, where the ring is in the middle.
    let k = if k == 0 {
        12.0 * bend
    } else {
        4.0 - 16.0 * bend
    };
    let t = t.clamp(0.0, 1.0);
    match k.abs() < 1e-2 {
        true => t,
        false => (1.0 - (-k * t).exp()) / (1.0 - (-k).exp()),
    }
}

/// How long the ENVELOPE's rise (0), hold, fall and release (3) take with the knob at `v`.
pub fn stage_secs(k: usize, v: f32) -> f32 {
    match k {
        0 => time(v, 0.001, 3.0),
        1 if v <= 0.0 => 0.0,
        1 => time(v, 0.001, 5.0),
        _ => time(v, 0.005, 5.0),
    }
}

/// A knob's time in seconds: `low` … `high`, evenly by ear.
pub fn time(v: f32, low: f32, high: f32) -> f32 {
    low * (high / low).powf(v.clamp(0.0, 1.0))
}

/// The rate of a source that runs on by itself, in Hz: a round takes 50 seconds … 1/30.
pub fn hertz(v: f32) -> f32 {
    time(v, 0.02, 30.0)
}

/// `v` bent by a knob at `by`: ½ leaves it, less keeps it down, more lifts it.
pub fn bent(v: f32, by: f32) -> f32 {
    v.clamp(0.0, 1.0).powf((4.0 * (0.5 - by)).exp2())
}

/// What FOLLOW opens at, with the knob at `v`: a loudness, 0 for everything.
pub fn opens_at(v: f32) -> f32 {
    match v < 0.01 {
        true => 0.0,
        false => 10.0_f32.powf((60.0 * v - 60.0) / 20.0),
    }
}

/// How much of the way a bend has gone in the middle of its time.
pub fn middle(bend: f32) -> f32 {
    0.5_f32.powf((6.0 * (0.5 - bend)).exp2())
}

/// A way after the part `t` of its time. It bends evenly from its one end to the other (owner, 2.1.): a power of `t`, as it
/// was before, goes off upright where it is bent far. Backwards, or a part of it, is such a way too.
fn way(bend: f32, t: f32) -> f32 {
    let mid = middle(bend);
    let k = 2.0 * (mid / (1.0 - mid)).ln();
    match k.abs() < 1e-3 {
        true => t,
        false => (1.0 - (-k * t).exp()) / (1.0 - (-k).exp()),
    }
}

/// The curve through `all` ([`ModSource::nodes`]) at `x`.
pub fn nodes(all: &[[f32; 3]], x: f32) -> f32 {
    let k = all.partition_point(|n| n[0] <= x);
    let (Some(a), b) = (all.get(k.saturating_sub(1)), all.get(k)) else {
        return 0.5;
    };
    let Some(b) = b.filter(|_| k > 0) else {
        return a[1];
    };
    let t = (x - a[0]) / (b[0] - a[0]).max(1e-6);
    a[1] + (b[1] - a[1]) * way(a[2], t.clamp(0.0, 1.0))
}

/// See [`ModSource::swing`].
pub fn swing(kind: ModKind, way: u8, v: f32) -> f32 {
    match (kind, way) {
        (ModKind::Motion, _) | (_, 0) => 2.0 * v - 1.0,
        (_, 1) => v,
        _ => -v,
    }
}

/// `phase` with its middle at `skew`.
pub fn skewed(phase: f32, skew: f32) -> f32 {
    let s = skew.clamp(0.02, 0.98);
    match phase < s {
        true => 0.5 * phase / s,
        false => 0.5 + 0.5 * (phase - s) / (1.0 - s),
    }
}

pub fn lfo(shape: u8, x: f32) -> f32 {
    match shape {
        0 => 0.5 + 0.5 * (std::f32::consts::TAU * x).sin(),
        1 => {
            let x = (x + 0.25).fract();
            1.0 - (2.0 * x - 1.0).abs()
        }
        2 => 1.0 - x,
        3 => x,
        4 => f32::from(x < 0.5),
        5 => f32::from(x < 0.25),
        // Half a sine; one that falls off quickly; one that comes late.
        6 => (std::f32::consts::PI * x).sin(),
        7 => (1.0 - x).powi(3),
        8 => x * x * x,
        9 => (x * 4.0).floor() / 3.0,
        // A small swing after the large one.
        10 => match x < 0.5 {
            true => (std::f32::consts::TAU * x).sin(),
            false => 0.55 * (std::f32::consts::TAU * (x - 0.5)).sin(),
        },
        _ => {
            0.5 + 0.34 * (std::f32::consts::TAU * x).sin()
                + 0.16 * (3.0 * std::f32::consts::TAU * x).sin()
        }
    }
}

/// `values` at `phase`, straight from one to the next.
pub fn curve(values: &[f32], phase: f32) -> f32 {
    let Some(last) = values.len().checked_sub(1) else {
        return 0.5;
    };
    let x = phase.clamp(0.0, 1.0) * last as f32;
    let k = (x as usize).min(last);
    let (a, b) = (values[k], values[(k + 1).min(last)]);
    a + (b - a) * (x - k as f32)
}

/// Throw `n` of source `id`, 0 … 1: the same each time the song comes by.
pub fn dice(n: i64, id: i32) -> f32 {
    let mut x = (n as u64) ^ (id as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15);
    x = (x ^ (x >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    x = (x ^ (x >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    ((x ^ (x >> 31)) >> 40) as f32 / (1_u64 << 24) as f32
}
