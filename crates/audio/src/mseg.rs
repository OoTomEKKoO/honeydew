//! MSEG (module type [`MSEG`]), Honeydew's own multi-segment envelope generator: its audio passes through unchanged, and
//! it makes a modulation signal that the host adds to another param of the song, its one target
//! ([`crate::AudioEffect::modulation`], as the Modulator does, `audio_engine::modulation`).
//!
//! **The curve** is up to [`MAX_POINTS`] points (`x` 0…1 of a cycle, `y` 0…1) joined by one segment each. A segment
//! from point `i` to `i + 1` is a straight line bent by its **skew** (a [`SEGMENT`] param, 0…1, ½ = straight): with
//! `u` the way along the segment, `y` follows `u^k` with `k = 8^(1 − 2·skew)`, so a skew below ½ starts slow and ends
//! fast, one above ½ starts fast and ends slow. It never turns back, whatever the skew. The first point is at x = 0
//! and the last at x = 1 whatever their params say.
//!
//! **Params**, normalized, in this order (the saved one): 0 Enable, [`MODE`], [`TRIGGER`], [`RATE`], [`AMOUNT`],
//! [`POLARITY`], [`THRESHOLD`], [`GRID`] (the editor's, not read here), [`COUNT`], [`SMOOTH`], [`PHASE`], [`COLOR`]
//! (the editor's), [`SKEW`] (the editor's knob for the selected segment, not read here), then the [`POINT`]s (x, y
//! each) and the [`SEGMENT`]s' skews. The laws from `v`:
//! - Mode `round(2v)`: 0 Loop (an LFO: the curve runs round, always Sync), 1 One-Shot (it runs once and holds its end;
//!   a trigger starts it, and while it runs, others are ignored), 2 Envelope (as One-Shot, but every trigger starts it
//!   again at once; it has no Sync and takes MIDI for it).
//! - Trigger `round(2v)`: 0 Sync (the cycle is the song beat's, so it lands on the beat wherever playback starts; a
//!   One-Shot runs from the start of playback; it needs the transport), 1 Audio (a start when the key's level crosses
//!   Threshold upwards: a transient), 2 MIDI (a start at a note on, which the host reports with [`MsegState::set_notes`]).
//!   Audio and MIDI run without the transport ([`MsegState::free_running`]).
//! - Rate `round(12v)` of [`DIVISIONS`], a cycle's length in beats, 16 bars to 1/32 with triplets.
//! - Amount `−1 + 2v` (−100 … +100 %). Polarity `round(v)`: 0 Unipolar (the offset is Amount × y: 100 % sweeps the
//!   whole travel one way), 1 Bipolar (½ · Amount × (2y − 1): the curve's middle is no change, and 100 % from the middle
//!   of a knob reaches both its ends).
//! - Threshold `v` of the key's envelope (0…1).
//! - Smooth `v`: rounds the corners by a one-pole glide of the signal along the cycle, with a time constant of `v²` ×
//!   20 % of a cycle (so it looks the same at any tempo and the editor can draw it, [`shape`]).
//! - Phase `v`: a Loop starts `v` of a cycle later (a shift of the whole curve; a One-Shot ignores it).
//! - Color `round(5v)`: the editor's colour of this MSEG and of its ring on the target (see the panel).
//!
//! Nothing allocates while it runs.

use crate::ProcessContext;
use crate::biquad::flush;

/// The module type: Honeydew's own id (1005 Modulator, 1006 De-esser, 1007 Denoise, 1008 Half Time, 1009 Snake).
pub const MSEG: u16 = 1010;

pub const MODE: usize = 1;
pub const TRIGGER: usize = 2;
pub const RATE: usize = 3;
pub const AMOUNT: usize = 4;
pub const POLARITY: usize = 5;
pub const THRESHOLD: usize = 6;
pub const GRID: usize = 7;
pub const COUNT: usize = 8;
pub const SMOOTH: usize = 9;
pub const PHASE: usize = 10;
pub const COLOR: usize = 11;
pub const SKEW: usize = 12;
/// Point `i`'s x is param `POINT + 2i`, its y the next.
pub const POINT: usize = 13;
pub const MAX_POINTS: usize = 16;
/// Segment `i`'s (from point `i` to `i + 1`) skew is param `SEGMENT + i`.
pub const SEGMENT: usize = POINT + 2 * MAX_POINTS;
/// The rate multiplier (a step of [`MULTIPLIERS`]) for the Sync, Audio and MIDI triggers, and the speed in Hz of a free
/// Loop (`0.01 … 50 Hz`, exponential).
pub const MULT: usize = SEGMENT + (MAX_POINTS - 1);
pub const HZ: usize = MULT + 1;
pub const PARAMS: usize = HZ + 1;

/// The steps of the rate multiplier, as the Arpeggiator's: a cycle runs this many times as fast.
pub const MULTIPLIERS: [(f64, &str); 11] = [
    (1.0 / 8.0, "x 1/8"),
    (1.0 / 6.0, "x 1/6"),
    (1.0 / 4.0, "x 1/4"),
    (1.0 / 3.0, "x 1/3"),
    (1.0 / 2.0, "x 1/2"),
    (2.0 / 3.0, "x 2/3"),
    (1.0, "x 1"),
    (3.0 / 2.0, "x 3/2"),
    (2.0, "x 2"),
    (3.0, "x 3"),
    (4.0, "x 4"),
];
/// The multiplier's step that is x 1.
pub const MULT_ONE: usize = 6;

/// A free Loop's speed in Hz for the Hz param `v` (0…1).
pub fn hz_of(v: f32) -> f64 {
    0.01 * 5000.0f64.powf(f64::from(v.clamp(0.0, 1.0)))
}

/// The Hz param for `hz`.
pub fn hz_param(hz: f64) -> f32 {
    ((hz / 0.01).ln() / 5000.0f64.ln()).clamp(0.0, 1.0) as f32
}
/// How many colours the editor offers.
pub const COLORS: usize = 10;

/// A module holds this many MSEGs, its pages: each a full set of [`PARAMS`] params (the page's own on/off switch first),
/// one after another from param 1 (param 0 is the module's own switch).
pub const PAGES: usize = 3;
/// The module's param count.
pub const MODULE_PARAMS: usize = 1 + PAGES * PARAMS;

/// Where page `k`'s params start in the module's.
pub const fn page_base(k: usize) -> usize {
    1 + k * PARAMS
}

/// Page `k`'s params in the module's.
pub fn page(params: &[f32], k: usize) -> &[f32] {
    let at = page_base(k.min(PAGES - 1)).min(params.len());
    &params[at..(at + PARAMS).min(params.len())]
}

/// The cycle lengths in beats, with their names, longest first (the triplets in their place by length): 16 bars to
/// 1/32.
pub const DIVISIONS: [(f64, &str); 13] = [
    (64.0, "16 bars"),
    (32.0, "8 bars"),
    (16.0, "4 bars"),
    (8.0, "2 bars"),
    (4.0, "1 bar"),
    (2.0, "1/2"),
    (1.0, "1/4"),
    (2.0 / 3.0, "1/4T"),
    (0.5, "1/8"),
    (1.0 / 3.0, "1/8T"),
    (0.25, "1/16"),
    (1.0 / 6.0, "1/16T"),
    (0.125, "1/32"),
];

/// The Rate param's normalized value for the `i`th of [`DIVISIONS`].
pub const fn rate(i: usize) -> f32 {
    i as f32 / (DIVISIONS.len() - 1) as f32
}

/// The editor's grid divisions of a cycle, as a count of columns (0: off), with their names. The same count of rows
/// divides the height.
pub const GRIDS: [(u32, &str); 7] = [
    (0, "Off"),
    (4, "1/4"),
    (8, "1/8"),
    (16, "1/16"),
    (32, "1/32"),
    (12, "1/8T"),
    (24, "1/16T"),
];

/// A new page's params: a triangle with its peak at the top in the middle, over a cycle of one bar, Loop, synced,
/// +100 %, Unipolar.
pub fn defaults() -> Vec<f32> {
    let mut p = vec![0.0; PARAMS];
    p[0] = 1.0;
    p[RATE] = rate(4); // 1 bar
    p[AMOUNT] = 1.0;
    p[THRESHOLD] = 0.3;
    p[GRID] = 2.0 / 6.0; // 1/8, the third of seven
    p[SKEW] = 0.5;
    p[MULT] = MULT_ONE as f32 / (MULTIPLIERS.len() - 1) as f32;
    p[HZ] = hz_param(1.0);
    set_curve(&mut p, &Curve::lines(&[(0.0, 0.0), (0.5, 1.0), (1.0, 0.0)]));
    p
}

/// The colour each page starts with, as the palette's indices: green, blue, red.
pub const PAGE_COLORS: [usize; PAGES] = [0, 1, 3];

/// A new module's params: the module on, then each page as [`defaults`] with its own colour, and only the first page on.
pub fn module_defaults() -> Vec<f32> {
    let mut p = vec![1.0];
    for (k, &color) in PAGE_COLORS.iter().enumerate() {
        let mut page = defaults();
        page[0] = if k == 0 { 1.0 } else { 0.0 };
        page[COLOR] = color as f32 / (COLORS - 1) as f32;
        p.extend(page);
    }
    p
}

// The Random modulator ([`RANDOM`]) is this module's machinery with another source of the wave: the rate, trigger, polarity,
// amount, smooth, phase and colour params are the MSEG's, and the curve's point params (unused there) hold its own.
/// The module type id of the Random modulator.
pub const RANDOM: u16 = 1014;

/// Whether module type `id` is built on the MSEG's machinery (an MSEG or a Random modulator).
pub const fn is_mseg_like(id: u16) -> bool {
    id == MSEG || id == RANDOM
}
/// Page-relative params of the Random modulator, in the place of the MSEG's first curve points.
pub const R_SHAPE: usize = POINT;
pub const R_CHAOS: usize = POINT + 1;
pub const R_STEPS: usize = POINT + 2;
pub const R_SEED: usize = POINT + 3;
/// The shapes, in the Shape dropdown's order.
pub const R_SHAPES: [&str; 7] = [
    "Glide",
    "Sample & Hold",
    "Smooth Sine",
    "Note Random",
    "Walk",
    "Steps",
    "Drift",
];

/// A new Random modulator's params: the MSEG's as [`module_defaults`] with page 0 on a quarter-note Glide at full Chaos.
pub fn random_defaults() -> Vec<f32> {
    let mut p = module_defaults();
    let at = page_base(0);
    p[at + RATE] = rate(6); // 1/4
    p[at + COLOR] = 3.0 / (COLORS - 1) as f32; // red
    p[at + R_CHAOS] = 1.0;
    p[at + R_STEPS] = 0.3;
    p[at + R_SEED] = 0.0;
    p[at + AMOUNT] = 1.0;
    p
}

/// Random number `n` of seed `seed`, 0…1 (a hash: the same numbers every run, nothing to allocate or keep).
fn rnd(seed: u32, n: u32) -> f32 {
    let mut x =
        seed.wrapping_mul(0x9E37_79B1) ^ n.wrapping_mul(0x85EB_CA6B).wrapping_add(0x1B87_3593);
    x ^= x >> 15;
    x = x.wrapping_mul(0x2C1B_3C6D);
    x ^= x >> 12;
    x = x.wrapping_mul(0x297A_2D39);
    x ^= x >> 15;
    (x >> 8) as f32 / 16_777_216.0
}

/// The Random modulator's value (0…1) at `phase` of cycle number `cycle`, `notes` notes struck so far (the Note Random
/// shape holds one value per note). Chaos is how far the values stray from the middle; Steps the levels of the Steps shape.
pub fn random_y(params: &[f32], cycle: u32, notes: u32, phase: f32) -> f32 {
    let v = |i: usize| params.get(i).copied().unwrap_or(0.0);
    let shape = (((R_SHAPES.len() - 1) as f32) * v(R_SHAPE).clamp(0.0, 1.0)).round() as usize;
    // The knob's travel is bent (a square root) so that the first half of it already strays far from the middle.
    let chaos = v(R_CHAOS).clamp(0.0, 1.0).sqrt();
    let seed = (v(R_SEED).clamp(0.0, 1.0) * 255.0).round() as u32 + 1;
    let value = |n: u32| 0.5 + (rnd(seed, n) - 0.5) * chaos;
    let phase = phase.clamp(0.0, 1.0);
    let ease = |x: f32| x * x * (3.0 - 2.0 * x);
    let y = match shape {
        // Glide: eased from this cycle's value to the next.
        0 => {
            let (a, b) = (value(cycle), value(cycle.wrapping_add(1)));
            a + (b - a) * ease(phase)
        }
        // Sample & Hold: one value a cycle.
        1 => value(cycle),
        // Smooth Sine: a sine whose height changes every cycle.
        2 => {
            let height = 1.0 - 0.8 * chaos * rnd(seed, cycle);
            0.5 + 0.5 * height * (std::f32::consts::TAU * phase).sin()
        }
        // Note Random: one value a note, held to the next.
        3 => value(notes),
        // Walk: small steps from where the last ones left it, eased.
        4 => {
            let at = |n: u32| {
                let mut sum = 0.5;
                for k in 0..8 {
                    sum += (rnd(seed, n.wrapping_sub(k)) - 0.5) * 0.7 * chaos;
                }
                sum.clamp(0.0, 1.0)
            };
            let (a, b) = (at(cycle), at(cycle.wrapping_add(1)));
            a + (b - a) * ease(phase)
        }
        // Steps: Sample & Hold on a few levels.
        5 => {
            let levels = 2.0 + (14.0 * v(R_STEPS).clamp(0.0, 1.0)).round();
            let q = (rnd(seed, cycle) * levels).floor().min(levels - 1.0) / (levels - 1.0);
            0.5 + (q - 0.5) * chaos
        }
        // Drift: slow noise over four cycles with a little of the quick one on it.
        _ => {
            let q = (cycle % 4) as f32 + phase;
            let base = (cycle / 4) * 4;
            let (a, b) = (value(base), value(base.wrapping_add(4)));
            let slow = a + (b - a) * ease(q / 4.0);
            let (c, d) = (value(cycle), value(cycle.wrapping_add(1)));
            0.75 * slow + 0.25 * (c + (d - c) * ease(phase))
        }
    };
    y.clamp(0.0, 1.0)
}

/// A curve as the editor holds it: points and the skew of each segment between them.
#[derive(Clone, Debug, PartialEq)]
pub struct Curve {
    pub points: Vec<(f32, f32)>,
    pub skews: Vec<f32>,
}

/// The straight segment's skew.
pub const STRAIGHT: f32 = 0.5;

impl Curve {
    /// Straight lines through `points` (x ascending, the first at 0 and the last at 1).
    pub fn lines(points: &[(f32, f32)]) -> Self {
        let n = points.len().clamp(2, MAX_POINTS);
        Self {
            points: points[..n].to_vec(),
            skews: vec![STRAIGHT; n - 1],
        }
    }
}

/// Writes `curve` into the module's `params`.
pub fn set_curve(params: &mut [f32], curve: &Curve) {
    let n = curve.points.len().clamp(2, MAX_POINTS);
    params[COUNT] = (n - 2) as f32 / (MAX_POINTS - 2) as f32;
    for (i, &(x, y)) in curve.points.iter().take(n).enumerate() {
        params[POINT + 2 * i] = x;
        params[POINT + 2 * i + 1] = y;
    }
    for (i, &s) in curve.skews.iter().take(n - 1).enumerate() {
        params[SEGMENT + i] = s;
    }
}

/// The curve held in `params`.
pub fn curve_of(params: &[f32]) -> Curve {
    let v = |i: usize| params.get(i).copied().unwrap_or(0.0);
    let n = point_count(params);
    let points = (0..n)
        .map(|i| (v(POINT + 2 * i), v(POINT + 2 * i + 1)))
        .collect();
    let skews = (0..n - 1).map(|i| v(SEGMENT + i)).collect();
    Curve { points, skews }
}

/// How many points the curve has: 2 to [`MAX_POINTS`].
pub fn point_count(params: &[f32]) -> usize {
    let v = params.get(COUNT).copied().unwrap_or(0.0).clamp(0.0, 1.0);
    2 + (v * (MAX_POINTS - 2) as f32).round() as usize
}

/// The shape of a skewed segment: `u` (0…1 along it) to 0…1, `u^k` with `k = 8^(1 − 2·skew)`.
pub fn skewed(u: f32, skew: f32) -> f32 {
    let u = u.clamp(0.0, 1.0);
    if (skew - STRAIGHT).abs() < 1e-4 {
        return u;
    }
    u.powf(8.0_f32.powf(1.0 - 2.0 * skew.clamp(0.0, 1.0)))
}

/// One segment's y at `x` (0…1 of the cycle), by its end points and its skew.
pub fn segment_y(p0: (f32, f32), p1: (f32, f32), skew: f32, x: f32) -> f32 {
    let dx = p1.0 - p0.0;
    if dx <= 1e-6 {
        return p1.1;
    }
    p0.1 + (p1.1 - p0.1) * skewed((x - p0.0) / dx, skew)
}

/// The curve in `params` evaluated at `phase` (0…1 of the cycle): y in 0…1.
pub fn eval(params: &[f32], phase: f32) -> f32 {
    let v = |i: usize| params.get(i).copied().unwrap_or(0.0);
    let n = point_count(params);
    let phase = phase.clamp(0.0, 1.0);
    let point = |i: usize| {
        let x = match i {
            0 => 0.0,
            i if i == n - 1 => 1.0,
            i => v(POINT + 2 * i).clamp(0.0, 1.0),
        };
        (x, v(POINT + 2 * i + 1).clamp(0.0, 1.0))
    };
    let mut p0 = point(0);
    for i in 1..n {
        let p1 = point(i);
        if phase <= p1.0 || i == n - 1 {
            return segment_y(p0, p1, v(SEGMENT + i - 1), phase);
        }
        p0 = p1;
    }
    p0.1
}

/// The mode in `params`: 0 Loop, 1 One-Shot, 2 Envelope.
pub fn mode_of(params: &[f32]) -> u8 {
    (2.0 * params.get(MODE).copied().unwrap_or(0.0).clamp(0.0, 1.0)).round() as u8
}

/// The trigger in effect for `params`, from the Trigger param's own (0 Sync, 1 Audio, 2 MIDI, 3 Free): a Loop is Sync or
/// Free (0 or 3), an Envelope has no Sync and no Free and takes MIDI (2) for them, a One-Shot has no Free.
pub fn trigger_of(params: &[f32]) -> u8 {
    let own = (3.0 * params.get(TRIGGER).copied().unwrap_or(0.0).clamp(0.0, 1.0)).round() as u8;
    match (mode_of(params), own) {
        (0, 3) => 3,
        (0, _) => 0,
        (2, 0 | 3) => 2,
        (_, 3) => 0,
        (_, t) => t,
    }
}

/// The rate multiplier in effect for `params`.
pub fn multiplier_of(params: &[f32]) -> f64 {
    let last = (MULTIPLIERS.len() - 1) as f32;
    let v = params.get(MULT).copied().unwrap_or(0.0).clamp(0.0, 1.0);
    MULTIPLIERS[(last * v).round() as usize].0
}

/// How far a one-pole glide follows in `step` cycles at Smooth `v`: 1 (all the way) without Smooth.
pub fn glide(step: f32, smooth: f32) -> f32 {
    let tau = 0.2 * smooth.clamp(0.0, 1.0).powi(2);
    if tau < 1e-4 {
        1.0
    } else {
        1.0 - (-step.max(0.0) / tau).exp()
    }
}

/// The curve as it runs at the ascending `xs` (0…1 of the cycle), y in 0…1, Smooth applied: a Loop's glide is in its
/// steady state (the cycle after one that came before it), a One-Shot's starts from the first point. What the editor
/// draws; `xs` should hold each point's x, so that no peak falls between two samples.
pub fn shape_at(params: &[f32], xs: &[f32]) -> Vec<f32> {
    let smooth = params.get(SMOOTH).copied().unwrap_or(0.0);
    let one_shot = mode_of(params) != 0;
    let step = |i: usize| match i {
        0 => 0.0,
        i => (xs[i] - xs[i - 1]).max(0.0),
    };
    let mut y = eval(params, xs.first().copied().unwrap_or(0.0));
    let glides = glide(1.0, smooth) < 1.0 && !xs.is_empty();
    if !one_shot && glides {
        // Two warm-up cycles, so that the wrap from the end to the start is smoothed too.
        for _ in 0..2 {
            for (i, &x) in xs.iter().enumerate() {
                y += (eval(params, x) - y) * glide(step(i), smooth);
            }
        }
    }
    xs.iter()
        .enumerate()
        .map(|(i, &x)| {
            y += (eval(params, x) - y) * glide(step(i), smooth);
            y
        })
        .collect()
}

/// [`shape_at`] at `n + 1` evenly spaced samples.
pub fn shape(params: &[f32], n: usize) -> Vec<f32> {
    let n = n.max(1);
    let xs: Vec<f32> = (0..=n).map(|i| i as f32 / n as f32).collect();
    shape_at(params, &xs)
}

/// The state of one MSEG: the cycle's phase and the key's envelope.
pub struct MsegState {
    params: Vec<f32>,
    sample_rate: f32,
    /// Where in the cycle it stands (0…1; One-Shot holds 1).
    phase: f32,
    /// A One-Shot or an audio trigger is running (else it rests at its last value).
    running: bool,
    env: f32,
    armed: bool,
    /// The keys: any down, and one struck since the host's last report ([`Self::set_notes`]).
    held: bool,
    hit: bool,
    /// The signal (y, 0…1) as the last block left it.
    signal: f32,
    /// The curve's phase as shown (the Phase shift applied), for the dot and the playhead.
    shown: f32,
    /// Smooth's glide state: the curve's value after the glide, and whether it has a value to glide from.
    glided: f32,
    gliding: bool,
    /// The blocks' frames, for the phase and the envelope over a block.
    frames: usize,
    block_peak: f32,
    tempo: f32,
    /// A Random modulator ([`RANDOM`]): the wave comes from [`random_y`], by the cycle's number and the notes struck.
    random: bool,
    cycle_no: u32,
    notes: u32,
}

impl Default for MsegState {
    fn default() -> Self {
        Self {
            params: defaults(),
            sample_rate: 48_000.0,
            phase: 0.0,
            running: false,
            env: 0.0,
            armed: true,
            held: false,
            hit: false,
            signal: 0.0,
            shown: 0.0,
            glided: 0.0,
            gliding: false,
            frames: 0,
            block_peak: 0.0,
            tempo: 120.0,
            random: false,
            cycle_no: 0,
            notes: 0,
        }
    }
}

impl MsegState {
    fn p(&self, i: usize) -> f32 {
        self.params.get(i).copied().unwrap_or(0.0)
    }

    /// Takes the module's params (a copy into the preallocated vector: its length never changes).
    pub fn refresh(&mut self, params: &[f32], sample_rate: f32) {
        self.sample_rate = sample_rate;
        let n = params.len().min(self.params.len());
        self.params[..n].copy_from_slice(&params[..n]);
    }

    pub fn reset(&mut self) {
        self.cycle_no = 0;
        self.phase = 0.0;
        self.running = false;
        self.env = 0.0;
        self.armed = true;
        self.gliding = false;
    }

    /// The mode: 0 Loop, 1 One-Shot, 2 Envelope.
    fn mode(&self) -> u8 {
        mode_of(&self.params)
    }

    /// A One-Shot or an Envelope runs once and holds its end; a Loop goes round.
    fn one_shot(&self) -> bool {
        self.mode() != 0
    }

    /// The trigger in effect ([`trigger_of`]).
    fn trigger(&self) -> u8 {
        trigger_of(&self.params)
    }

    /// Whether it runs without the transport: its trigger is a note or a transient, not the song's beat.
    pub fn free_running(&self) -> bool {
        self.trigger() != 0
    }

    /// The host's report of the keys at this MSEG's channel for the next block: whether any is down, and whether one
    /// was struck since the last report. A hit restarts an Envelope, and a One-Shot that is not running.
    pub fn set_notes(&mut self, held: bool, hit: bool) {
        self.held = held;
        self.hit |= hit;
        // A Random modulator draws a new value for every note struck (the keys the arpeggiator plays count too).
        if hit {
            self.notes = self.notes.wrapping_add(1);
        }
    }

    /// The value at `phase` of the cycle: the curve, or for a Random modulator its wave.
    fn curve(&self, phase: f32) -> f32 {
        if self.random {
            random_y(&self.params, self.cycle_no, self.notes, phase)
        } else {
            eval(&self.params, phase)
        }
    }

    /// A trigger arrived (a note on or a transient): an Envelope starts again at once, a One-Shot only when it is
    /// not running, a Loop never (it is Sync).
    fn start(&mut self) {
        if self.mode() == 2 || (self.mode() == 1 && !self.running) {
            self.phase = 0.0;
            self.running = true;
        }
    }

    /// The cycle's length in beats.
    fn cycle(&self) -> f64 {
        let last = (DIVISIONS.len() - 1) as f32;
        let i = (last * self.p(RATE)).round().clamp(0.0, last) as usize;
        // A cycle of the Rate's length at the multiplier's speed.
        DIVISIONS[i].0 / multiplier_of(&self.params)
    }

    /// A free Loop's speed in cycles a second.
    fn hz(&self) -> f64 {
        hz_of(self.p(HZ))
    }

    /// The start of a block: the phase for the block, from the song beat (Sync, MIDI until it has notes) or from the
    /// running cycle (Audio), and the transient check on the last block's peak.
    pub fn prepare_block(&mut self, context: ProcessContext) {
        self.tempo = context.tempo_bpm.max(1.0);
        let beats_per_frame = f64::from(self.tempo) / 60.0 / f64::from(self.sample_rate);
        let block_beats = self.frames as f64 * beats_per_frame;
        let block_secs = self.frames as f64 / f64::from(self.sample_rate);
        // How far the cycle goes in this block: its share of the cycle, for Smooth's glide.
        let share = match self.trigger() {
            3 => block_secs * self.hz(),
            _ => block_beats / self.cycle(),
        };
        match (self.trigger(), context.playing) {
            // Free: a Loop at its own speed in Hz, with no tempo and no transport.
            (3, _) => {
                let next = f64::from(self.phase) + block_secs * self.hz();
                self.cycle_no = self.cycle_no.wrapping_add(next.floor() as u32);
                self.phase = next.fract() as f32;
                self.running = true;
            }
            (t, _) if t != 0 => {
                // A note or a transient starts the cycle; between, it runs on at the tempo, to its end, where it holds.
                // It needs no transport.
                if std::mem::take(&mut self.hit) && t == 2 {
                    self.start();
                }
                if self.running {
                    self.phase += (block_beats / self.cycle()) as f32;
                    if self.phase >= 1.0 {
                        self.phase = 1.0;
                        self.running = false;
                    }
                }
            }
            (_, true) => {
                let beat = context.start_beat;
                let phase = beat / self.cycle();
                self.cycle_no = phase.floor().max(0.0) as u32;
                self.phase = if self.one_shot() {
                    phase.min(1.0) as f32
                } else {
                    phase.fract() as f32
                };
                self.running = true;
            }
            (_, false) => self.running = false,
        }
        // Phase shifts a Loop's whole curve; a One-Shot and an Envelope start at their start.
        self.shown = if self.one_shot() {
            self.phase
        } else {
            (self.phase + self.p(PHASE).clamp(0.0, 1.0)).fract()
        };
        let y = self.curve(self.shown);
        // Smooth: a one-pole glide along the cycle, per block; the first block after a rest starts from its value.
        let step = share as f32;
        if !self.gliding {
            self.glided = y;
        } else {
            self.glided += (y - self.glided) * glide(step, self.p(SMOOTH));
        }
        self.gliding = true;
        self.signal = flush(self.glided);
        self.block_peak = 0.0;
        self.frames = 0;
    }

    /// One frame: passes the audio on and follows the key's level for the transient trigger.
    pub fn process_frame(&mut self, l: f32, r: f32, key: (f32, f32)) -> (f32, f32) {
        self.frames += 1;
        let level = key.0.abs().max(key.1.abs());
        // A fast follower: rises at once, falls over about 20 ms.
        let fall = (-1.0 / (0.02 * self.sample_rate)).exp();
        self.env = if level > self.env {
            level
        } else {
            flush(self.env * fall)
        };
        let threshold = self.p(THRESHOLD).clamp(0.01, 1.0);
        if self.trigger() == 1 {
            if self.armed && self.env >= threshold {
                self.armed = false;
                self.start();
            } else if self.env < 0.5 * threshold {
                self.armed = true;
            }
        }
        (l, r)
    }

    /// The offset for the host: Amount × the curve (Unipolar) or × its distance from the middle (Bipolar).
    pub fn offset(&self) -> f32 {
        let amount = 2.0f32.mul_add(self.p(AMOUNT), -1.0);
        // 100 % is the whole travel one way: a unipolar curve sweeps a knob from its base to its end at 100 %, and a
        // bipolar one swings ±½ the travel round the base, so a knob at its middle (Pan) is filled from end to end.
        match self.p(POLARITY) >= 0.5 {
            true => 0.5 * amount * (2.0 * self.signal - 1.0),
            false => amount * self.signal,
        }
    }

    /// A One-Shot or an Envelope that does not run (before its trigger, or after its end): its dots wait at the start.
    fn at_rest(&self) -> bool {
        self.mode() != 0 && !self.running
    }

    /// The curve's value as the last block left it, 0…1: what the panel's dot rides. At rest (see `at_rest`) the start's.
    pub fn signal(&self) -> f32 {
        match self.at_rest() {
            true => flush(self.curve(0.0)),
            false => self.signal,
        }
    }

    /// Where in its cycle it stands, 0…1: the editor's playhead. At rest the start.
    pub fn shown_phase(&self) -> f32 {
        match self.at_rest() {
            true => 0.0,
            false => self.shown,
        }
    }

    /// The offset the dot on the target's ring shows: [`Self::offset`], but at rest from the curve's start (the target
    /// itself keeps the value the cycle ended on).
    pub fn display_offset(&self) -> f32 {
        let amount = 2.0f32.mul_add(self.p(AMOUNT), -1.0);
        let signal = self.signal();
        match self.p(POLARITY) >= 0.5 {
            true => 0.5 * amount * (2.0 * signal - 1.0),
            false => amount * signal,
        }
    }
}

/// The module's MSEGs, one [`MsegState`] a page: each runs only while its page is on.
pub struct MsegBank {
    pages: [MsegState; PAGES],
    on: [bool; PAGES],
}

impl Default for MsegBank {
    fn default() -> Self {
        Self {
            pages: Default::default(),
            on: [true, false, false],
        }
    }
}

impl MsegBank {
    /// A bank for the Random modulator ([`RANDOM`]): every page's wave is random.
    pub fn random() -> Self {
        let mut bank = Self::default();
        bank.pages.iter_mut().for_each(|state| state.random = true);
        bank
    }

    /// Takes the module's params: each page its own part.
    pub fn refresh(&mut self, params: &[f32], sample_rate: f32) {
        for (k, state) in self.pages.iter_mut().enumerate() {
            let own = page(params, k);
            state.refresh(own, sample_rate);
            self.on[k] = own.first().is_some_and(|&on| on >= 0.5);
        }
    }

    pub fn reset(&mut self) {
        self.pages.iter_mut().for_each(MsegState::reset);
    }

    pub fn set_notes(&mut self, held: bool, hit: bool) {
        self.pages
            .iter_mut()
            .for_each(|state| state.set_notes(held, hit));
    }

    /// Whether a page that is on runs without the transport.
    pub fn free_running(&self) -> bool {
        (0..PAGES).any(|k| self.on[k] && self.pages[k].free_running())
    }

    /// The start of a block: only the pages that are on move.
    pub fn prepare_block(&mut self, context: ProcessContext) {
        for k in 0..PAGES {
            if self.on[k] {
                self.pages[k].prepare_block(context);
            }
        }
    }

    pub fn process_frame(&mut self, l: f32, r: f32, key: (f32, f32)) -> (f32, f32) {
        for k in 0..PAGES {
            if self.on[k] {
                self.pages[k].process_frame(l, r, key);
            }
        }
        (l, r)
    }

    /// Page `k`'s offset for its target: 0 while it is off.
    pub fn offset(&self, k: usize) -> f32 {
        match self.on.get(k) {
            Some(true) => self.pages[k].offset(),
            _ => 0.0,
        }
    }

    /// Page `k`'s offset for the dot on its target's ring: 0 while it is off.
    pub fn display_offset(&self, k: usize) -> f32 {
        match self.on.get(k) {
            Some(true) => self.pages[k].display_offset(),
            _ => 0.0,
        }
    }

    /// Page `k`'s curve value and place in its cycle, for the panel.
    pub fn shown(&self, k: usize) -> (f32, f32) {
        self.pages
            .get(k)
            .map_or((0.0, 0.0), |s| (s.signal(), s.shown_phase()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ctx(beat: f64, playing: bool) -> ProcessContext {
        ProcessContext {
            sample_rate: 48_000.0,
            tempo_bpm: 120.0,
            start_beat: beat,
            playing,
        }
    }

    fn params(f: impl FnOnce(&mut Vec<f32>)) -> Vec<f32> {
        let mut p = defaults();
        f(&mut p);
        p
    }

    fn up() -> Curve {
        Curve::lines(&[(0.0, 0.0), (1.0, 1.0)])
    }

    fn down() -> Curve {
        Curve::lines(&[(0.0, 1.0), (1.0, 0.0)])
    }

    /// A Random modulator's params with shape `i` of [`R_SHAPES`].
    fn random(i: usize) -> Vec<f32> {
        let mut p = defaults();
        p[R_SHAPE] = i as f32 / (R_SHAPES.len() - 1) as f32;
        p[R_CHAOS] = 1.0;
        p[R_STEPS] = 0.3;
        p
    }

    #[test]
    fn every_random_shape_stays_in_range_and_repeats_for_the_same_cycle() {
        for shape in 0..R_SHAPES.len() {
            let p = random(shape);
            for cycle in [0, 1, 7, 1000] {
                for k in 0..=20 {
                    let phase = k as f32 / 20.0;
                    let y = random_y(&p, cycle, 3, phase);
                    assert!((0.0..=1.0).contains(&y), "shape {shape}: {y}");
                    assert_eq!(y, random_y(&p, cycle, 3, phase));
                }
            }
        }
    }

    #[test]
    fn glide_is_continuous_from_one_cycle_to_the_next_and_hold_steps() {
        let glide = random(0);
        let end = random_y(&glide, 4, 0, 1.0);
        let start = random_y(&glide, 5, 0, 0.0);
        assert!((end - start).abs() < 1e-5, "{end} {start}");
        let hold = random(1);
        assert_eq!(random_y(&hold, 4, 0, 0.1), random_y(&hold, 4, 0, 0.9));
        assert_ne!(random_y(&hold, 4, 0, 0.5), random_y(&hold, 5, 0, 0.5));
    }

    #[test]
    fn note_random_changes_with_each_note_and_not_with_the_cycle() {
        let p = random(3);
        assert_eq!(random_y(&p, 1, 2, 0.3), random_y(&p, 9, 2, 0.8));
        assert_ne!(random_y(&p, 1, 2, 0.3), random_y(&p, 1, 3, 0.3));
    }

    #[test]
    fn the_seed_changes_the_values_and_no_chaos_holds_the_middle() {
        let mut a = random(1);
        let mut b = random(1);
        b[R_SEED] = 0.5;
        assert_ne!(random_y(&a, 3, 0, 0.5), random_y(&b, 3, 0, 0.5));
        a[R_CHAOS] = 0.0;
        assert!((random_y(&a, 3, 0, 0.5) - 0.5).abs() < 1e-6);
    }

    #[test]
    fn a_random_modulator_counts_its_cycles_and_follows_notes() {
        let mut state = MsegState {
            random: true,
            ..MsegState::default()
        };
        let mut p = random(1);
        p[TRIGGER] = 1.0; // Free
        p[HZ] = hz_param(2.0);
        state.refresh(&p, 48_000.0);
        state.frames = 48_000; // a second of frames: two cycles at 2 Hz
        state.prepare_block(ctx(0.0, false));
        assert_eq!(state.cycle_no, 2);
        let before = state.notes;
        state.set_notes(true, true);
        assert_eq!(state.notes, before + 1);
    }

    #[test]
    fn a_new_module_holds_a_triangle_with_its_peak_at_the_top_in_the_middle() {
        let p = defaults();
        assert_eq!(point_count(&p), 3);
        assert!(eval(&p, 0.0) < 1e-4 && eval(&p, 1.0) < 1e-4);
        assert!((eval(&p, 0.5) - 1.0).abs() < 1e-4);
        assert!((eval(&p, 0.25) - 0.5).abs() < 1e-3);
    }

    #[test]
    fn straight_segments_are_lines_and_the_ends_are_pinned() {
        let p = params(|p| set_curve(p, &Curve::lines(&[(0.1, 0.2), (0.5, 1.0), (0.9, 0.0)])));
        // The first point is at x = 0 and the last at 1 whatever they say.
        assert!((eval(&p, 0.0) - 0.2).abs() < 1e-4);
        assert!((eval(&p, 1.0) - 0.0).abs() < 1e-4);
        assert!((eval(&p, 0.5) - 1.0).abs() < 1e-3, "{}", eval(&p, 0.5));
        assert!((eval(&p, 0.25) - 0.6).abs() < 1e-2, "{}", eval(&p, 0.25));
    }

    #[test]
    fn a_skew_bends_the_segment_but_never_turns_it_back() {
        for skew in [0.0, 0.2, 0.8, 1.0] {
            let mut curve = up();
            curve.skews = vec![skew];
            let p = params(|p| set_curve(p, &curve));
            let samples: Vec<f32> = (0..=64).map(|i| eval(&p, i as f32 / 64.0)).collect();
            assert!(
                samples.windows(2).all(|w| w[1] >= w[0] - 1e-4),
                "{skew}: {samples:?}"
            );
            assert!(samples.iter().all(|y| (0.0..=1.0).contains(y)));
            let mid = eval(&p, 0.5);
            // Below the middle: slow start; above: fast start. Both ends stay put.
            assert_eq!(mid < 0.5, skew < 0.5, "{skew}: {mid}");
            assert!(eval(&p, 0.0) < 1e-4 && (eval(&p, 1.0) - 1.0).abs() < 1e-4);
        }
        // A falling segment bends the same way round (slow start: it stays up longer).
        let mut curve = down();
        curve.skews = vec![0.0];
        let p = params(|p| set_curve(p, &curve));
        assert!(eval(&p, 0.5) > 0.5);
    }

    #[test]
    fn the_curve_round_trips_through_the_params() {
        let curve = Curve {
            points: vec![(0.0, 0.1), (0.3, 0.9), (1.0, 0.4)],
            skews: vec![0.2, 0.7],
        };
        let p = params(|p| set_curve(p, &curve));
        assert_eq!(curve_of(&p), curve);
    }

    #[test]
    fn a_synced_loop_follows_the_song_beat_and_a_one_shot_holds_its_end() {
        let mut s = MsegState::default();
        // A ramp up over one bar (4 beats), Loop, Unipolar +100 %.
        let ramp = params(|p| {
            set_curve(p, &up());
            p[RATE] = rate(4);
        });
        s.refresh(&ramp, 48_000.0);
        s.prepare_block(ctx(1.0, true));
        assert!((s.offset() - 0.25).abs() < 1e-3, "{}", s.offset());
        s.prepare_block(ctx(5.0, true));
        assert!((s.offset() - 0.25).abs() < 1e-3, "it loops: {}", s.offset());
        let one = params(|p| {
            set_curve(p, &up());
            p[RATE] = rate(4);
            p[MODE] = 0.5;
        });
        s.refresh(&one, 48_000.0);
        s.prepare_block(ctx(9.0, true));
        assert!(
            (s.offset() - 1.0).abs() < 1e-3,
            "it holds its end: {}",
            s.offset()
        );
    }

    #[test]
    fn bipolar_amount_scales_around_the_middle_and_a_negative_amount_flips_it() {
        let mut s = MsegState::default();
        let p = params(|p| {
            set_curve(p, &up());
            p[RATE] = rate(4);
            p[POLARITY] = 1.0;
            p[AMOUNT] = 0.25; // −50 %
        });
        s.refresh(&p, 48_000.0);
        s.prepare_block(ctx(2.0, true)); // the middle of the cycle: y = 0.5
        assert!(s.offset().abs() < 1e-3);
        s.prepare_block(ctx(4.0 - 1e-3, true)); // the end: y = 1, offset −50 % of +1
        assert!((s.offset() + 0.25).abs() < 1e-2, "{}", s.offset());
    }

    #[test]
    fn a_transient_restarts_an_audio_triggered_cycle_and_it_rests_before() {
        let mut s = MsegState::default();
        let p = params(|p| {
            set_curve(p, &down());
            p[TRIGGER] = 1.0 / 3.0; // Audio
            p[MODE] = 0.5;
            p[RATE] = rate(8); // 1/8
            p[THRESHOLD] = 0.3;
        });
        s.refresh(&p, 48_000.0);
        for _ in 0..4 {
            s.prepare_block(ctx(0.0, true));
            for _ in 0..256 {
                s.process_frame(0.0, 0.0, (0.0, 0.0));
            }
        }
        assert_eq!(s.shown_phase(), 0.0);
        s.prepare_block(ctx(0.0, true));
        for _ in 0..256 {
            s.process_frame(0.0, 0.0, (0.9, 0.9));
        }
        s.prepare_block(ctx(0.0, true));
        assert!(s.running && s.shown_phase() < 0.2, "{}", s.shown_phase());
        // It runs on at the tempo and, a One-Shot, ends at its end: 1/8 = 0.25 s = 12000 frames at 120 BPM.
        for _ in 0..60 {
            s.prepare_block(ctx(0.0, true));
            for _ in 0..256 {
                s.process_frame(0.0, 0.0, (0.0, 0.0));
            }
        }
        assert!(!s.running && s.shown == 1.0);
        assert!(
            s.offset() < 1e-3,
            "the ramp down ended at 0: {}",
            s.offset()
        );
    }

    #[test]
    fn shape_with_smooth_rounds_the_corner_and_without_it_is_the_curve() {
        let p = params(|p| {
            set_curve(
                p,
                &Curve::lines(&[(0.0, 0.0), (0.5, 0.0), (0.5, 1.0), (1.0, 1.0)]),
            );
        });
        let sharp = shape(&p, 100);
        assert!((sharp[100] - 1.0).abs() < 1e-4 && sharp[10] < 1e-4);
        let soft = params(|q| {
            q.copy_from_slice(&p);
            q[SMOOTH] = 1.0;
        });
        let round = shape(&soft, 100);
        assert!(round[55] > 0.01 && round[55] < 0.9, "{}", round[55]);
        assert!(round.windows(2).all(|w| w[1] >= w[0] - 0.3));
    }

    #[test]
    fn phase_shifts_a_loop_and_smooth_glides_towards_the_curve() {
        let mut s = MsegState::default();
        let shifted = params(|p| {
            set_curve(p, &up());
            p[RATE] = rate(4);
            p[PHASE] = 0.5;
        });
        s.refresh(&shifted, 48_000.0);
        s.prepare_block(ctx(0.0, true));
        assert!((s.offset() - 0.5).abs() < 1e-3, "{}", s.offset());
        assert!((s.shown_phase() - 0.5).abs() < 1e-3);
        // Smooth: after a jump of the curve the signal only partly follows within one block.
        let mut g = MsegState::default();
        let smooth = params(|p| {
            set_curve(
                p,
                &Curve::lines(&[(0.0, 0.0), (0.5, 0.0), (0.5, 1.0), (1.0, 1.0)]),
            );
            p[RATE] = rate(4);
            p[SMOOTH] = 1.0;
        });
        g.refresh(&smooth, 48_000.0);
        g.prepare_block(ctx(0.0, true));
        assert!(g.offset() < 1e-3);
        for _ in 0..256 {
            g.process_frame(0.0, 0.0, (0.0, 0.0));
        }
        g.prepare_block(ctx(2.5, true));
        assert!(g.offset() < 0.5, "glides: {}", g.offset());
    }

    /// A one-shot, envelope or audio-triggered MSEG's params: ramp up over `1/8`, no Sync.
    fn triggered(mode: f32, trigger: f32) -> Vec<f32> {
        params(|p| {
            set_curve(p, &up());
            p[RATE] = rate(8); // 1/8 = 0.25 s at 120 BPM
            p[MODE] = mode;
            p[TRIGGER] = trigger;
        })
    }

    /// `n` blocks of 256 frames with the transport stopped.
    fn run(s: &mut MsegState, n: usize) {
        for _ in 0..n {
            s.prepare_block(ctx(0.0, false));
            for _ in 0..256 {
                s.process_frame(0.0, 0.0, (0.0, 0.0));
            }
        }
    }

    /// The Trigger param of item `i` of its four (Sync, Audio, MIDI, Free).
    const fn item(i: usize) -> f32 {
        i as f32 / 3.0
    }

    #[test]
    fn a_loop_is_sync_or_free_and_an_envelope_has_no_sync_and_no_free() {
        // Mode: 0 Loop, 0.5 One-Shot, 1 Envelope.
        assert_eq!(trigger_of(&triggered(0.0, item(1))), 0, "a Loop is Sync");
        assert_eq!(trigger_of(&triggered(0.0, item(2))), 0, "a Loop is Sync");
        assert_eq!(
            trigger_of(&triggered(0.0, item(3))),
            3,
            "a Loop may be Free"
        );
        assert_eq!(
            trigger_of(&triggered(0.5, item(1))),
            1,
            "a One-Shot may be Audio"
        );
        assert_eq!(
            trigger_of(&triggered(0.5, item(0))),
            0,
            "a One-Shot may be Sync"
        );
        assert_eq!(trigger_of(&triggered(0.5, item(2))), 2);
        assert_eq!(
            trigger_of(&triggered(0.5, item(3))),
            0,
            "a One-Shot is not Free"
        );
        assert_eq!(
            trigger_of(&triggered(1.0, item(0))),
            2,
            "an Envelope's Sync is MIDI"
        );
        assert_eq!(
            trigger_of(&triggered(1.0, item(3))),
            2,
            "an Envelope is not Free"
        );
        assert_eq!(trigger_of(&triggered(1.0, item(1))), 1);
    }

    #[test]
    fn an_idle_envelope_shows_its_dots_at_the_start_and_keeps_the_end_for_its_target() {
        let mut s = MsegState::default();
        s.refresh(&triggered(1.0, item(2)), 48_000.0); // Envelope, MIDI
        run(&mut s, 2);
        assert_eq!(
            (s.shown_phase(), s.signal()),
            (0.0, 0.0),
            "waits before a trigger"
        );
        s.set_notes(true, true);
        run(&mut s, 400); // past its end: 1/8 is 0.25 s at 120 BPM
        assert!(!s.running);
        assert_eq!(s.shown, 1.0, "the cycle ended at its end");
        assert!(s.offset() > 0.9, "the target holds the end");
        assert_eq!(
            (s.shown_phase(), s.signal()),
            (0.0, 0.0),
            "the dots wait at the start"
        );
        assert_eq!(s.display_offset(), 0.0);
    }

    #[test]
    fn a_free_loop_runs_at_its_hz_without_the_transport_and_the_multiplier_speeds_the_others() {
        // Free Loop at 2 Hz: a cycle in half a second, whatever the tempo and with the transport stopped.
        let mut s = MsegState::default();
        let free = triggered(0.0, item(3));
        let mut p = free.clone();
        p[HZ] = hz_param(2.0);
        s.refresh(&p, 48_000.0);
        assert!(s.free_running());
        run(&mut s, 24); // 24 blocks of 256 frames, about an eighth of a second: a quarter of a cycle
        assert!((s.shown_phase() - 0.25).abs() < 0.05, "{}", s.shown_phase());
        // The Hz law: 0.01 to 50, 1 Hz at its default.
        assert!((hz_of(0.0) - 0.01).abs() < 1e-9 && (hz_of(1.0) - 50.0).abs() < 1e-6);
        assert!((hz_of(defaults()[HZ]) - 1.0).abs() < 1e-3);
        // The multiplier: x 2 halves the cycle, x 1 (the default) leaves it.
        let mut q = triggered(0.0, item(0));
        assert_eq!(multiplier_of(&q), 1.0);
        q[MULT] = 8.0 / 10.0;
        assert_eq!(multiplier_of(&q), 2.0);
        s.refresh(&q, 48_000.0);
        assert_eq!(s.cycle(), DIVISIONS[8].0 / 2.0);
    }

    #[test]
    fn a_note_starts_an_envelope_without_the_transport_and_every_note_starts_it_again() {
        let mut s = MsegState::default();
        s.refresh(&triggered(1.0, item(2)), 48_000.0); // Envelope, MIDI
        assert!(s.free_running());
        run(&mut s, 4);
        assert_eq!(s.shown_phase(), 0.0, "it rests before a note");
        s.set_notes(true, true);
        run(&mut s, 1);
        run(&mut s, 20); // 20 blocks of 256 frames: about 0.107 s of the 0.25 s cycle
        let early = s.shown_phase();
        assert!(early > 0.2 && early < 0.7, "{early}");
        // Another note, mid-run: it starts again from the beginning.
        s.set_notes(true, true);
        run(&mut s, 1);
        assert!(s.shown_phase() < early, "{} < {early}", s.shown_phase());
        // Left alone it runs to its end and holds it.
        run(&mut s, 100);
        assert_eq!(s.shown, 1.0);
        assert!(!s.running);
    }

    #[test]
    fn a_one_shot_ignores_notes_while_it_runs_and_plays_again_after_it_ended() {
        let mut s = MsegState::default();
        s.refresh(&triggered(0.5, item(2)), 48_000.0); // One-Shot, MIDI
        s.set_notes(true, true);
        run(&mut s, 21);
        let at = s.shown_phase();
        assert!(at > 0.2, "{at}");
        s.set_notes(true, true);
        run(&mut s, 1);
        assert!(s.shown_phase() > at, "not interrupted: {}", s.shown_phase());
        run(&mut s, 100);
        assert_eq!(s.shown, 1.0);
        s.set_notes(true, true);
        run(&mut s, 1);
        assert!(s.shown_phase() < 0.1, "it plays again: {}", s.shown_phase());
    }
}
