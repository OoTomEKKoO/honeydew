//! The sources of the MOD bar (Honeydew's own; owner, 28.12.): what moves knobs by itself, kept with a track, or with the
//! master for the whole song. A source moves up to [`MAX_TARGETS`] params of any channel, each by its own depth, from where
//! the knob or its automation stands. Beside the Modulator modules of a rack ([`super::Modulation`]), which stay as they are.
//!
//! Its knobs reach the playing engine as params of a pretended module, [`instance`], with the params of [`ModSource::set`].

use super::AutomationTarget;

pub const MAX_TARGETS: usize = 8;
/// Sources a channel has at most.
pub const MAX_SOURCES: usize = 8;
/// Values of a drawn curve or a motion at most: more than the longest motion has, 32 beats at [`PER_BEAT`] and its end.
pub const MAX_STEPS: usize = 1024;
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
}

impl ModKind {
    pub const ALL: [Self; 8] = [
        Self::Lfo,
        Self::Curve,
        Self::Steps,
        Self::Motion,
        Self::Envelope,
        Self::Follow,
        Self::Random,
        Self::Touch,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Self::Lfo => "LFO",
            Self::Curve => "CURVE",
            Self::Steps => "STEPS",
            Self::Motion => "MOTION",
            Self::Envelope => "ENVELOPE",
            Self::Follow => "FOLLOW",
            Self::Random => "RANDOM",
            Self::Touch => "TOUCH",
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
pub const PARAMS: usize = 8;

// The choices' places in `picks`.
/// The LFO's form ([`SHAPES`]).
pub const SHAPE: usize = 0;
/// Both ways from the knob, up only, or down only.
pub const SWINGS: usize = 1;
/// With the song, or on each note.
pub const STARTS: usize = 2;
/// What TOUCH takes: its own knob, how hard the last note was, how high.
pub const FROM: usize = 3;

pub const SHAPES: [&str; 5] = ["SINE", "TRIANGLE", "FALLING", "RISING", "SQUARE"];
pub const WAYS: [&str; 3] = ["BOTH WAYS", "UP", "DOWN"];
pub const START: [&str; 2] = ["SONG", "ON NOTE"];
pub const TOUCHES: [&str; 3] = ["KNOB", "HARD", "HIGH"];

/// A cycle's lengths, in beats.
pub const RATES: [(&str, f64); 13] = [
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
    pub picks: [u8; 4],
    /// The channel FOLLOW hears, by its id; `None`: its own.
    pub hears: Option<i32>,
    /// A curve's or a motion's length in beats.
    pub beats: f32,
    /// The curve, the steps or the motion, 0 … 1; a motion's middle is where the knob stood.
    pub steps: Vec<f32>,
    pub targets: Vec<ModTarget>,
}

impl ModSource {
    /// A new one of `kind` for the sources `all` of its channel.
    pub fn new(kind: ModKind, all: &[Self]) -> Self {
        let mut params = [0.0; PARAMS];
        params[DEPTH] = 1.0;
        params[SKEW] = 0.5;
        params[RATE] = knob_at(6, RATES.len());
        let mut picks = [0; 4];
        let mut steps = Vec::new();
        match kind {
            ModKind::Lfo => {}
            ModKind::Curve => {
                params[RATE] = knob_at(3, RATES.len());
                // Up and down again.
                steps = (0..=32_u16)
                    .map(|k| 1.0 - (f32::from(k) / 16.0 - 1.0).abs())
                    .collect();
            }
            ModKind::Steps => {
                params[RATE] = knob_at(10, RATES.len());
                steps = vec![1.0, 0.2, 0.6, 0.0, 0.8, 0.4, 1.0, 0.2];
            }
            ModKind::Motion => params[RATE] = 0.5,
            ModKind::Envelope => {
                (params[RATE], params[SKEW]) = (0.0, 0.3);
                (params[SUSTAIN], params[RELEASE]) = (0.4, 0.2);
                picks[SWINGS] = 1;
            }
            ModKind::Follow => {
                (params[RATE], params[SKEW], params[RELEASE]) = (0.5, 0.1, 0.3);
                picks[SWINGS] = 1;
            }
            ModKind::Random => params[RATE] = knob_at(8, RATES.len()),
            ModKind::Touch => {
                params[RATE] = 0.0;
                params[SMOOTH] = 0.1;
                picks[SWINGS] = 1;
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
            ModKind::Curve | ModKind::Motion => curve(&self.steps, phase),
            ModKind::Steps => {
                let n = self.steps.len();
                (self.steps.get((phase * n as f32) as usize))
                    .copied()
                    .unwrap_or(0.0)
            }
            ModKind::Random => {
                let at = phase * 8.0;
                dice(at as i64, self.id)
            }
            ModKind::Envelope => {
                let (a, d) = (
                    0.02 + 0.2 * self.params[RATE],
                    0.05 + 0.4 * self.params[SKEW],
                );
                let (s, r) = (self.params[SUSTAIN], 0.02 + 0.25 * self.params[RELEASE]);
                let held = 0.72;
                let top = |x: f32| match x {
                    x if x < a => x / a,
                    x => s + (1.0 - s) * (-(x - a) * 4.0 / d).exp(),
                };
                match phase < held {
                    true => top(phase),
                    false => top(held) * (-(phase - held) * 4.0 / r).exp(),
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
        }
    }

    /// `v` (0 … 1) as it moves its targets: both ways round the knob, up or down.
    pub fn swing(&self, v: f32) -> f32 {
        swing(self.kind, self.picks[SWINGS], v)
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
        _ => f32::from(x < 0.5),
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
