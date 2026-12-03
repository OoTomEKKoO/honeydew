//! MSEG (module type [`MSEG`]), Honeydew's own multi-segment envelope generator: its audio passes through unchanged, and
//! it makes a modulation signal that the host adds to another param of the song, its one target
//! ([`crate::AudioEffect::modulation`], as the Modulator does, `audio_engine::modulation`).
//!
//! **The curve** is up to [`MAX_POINTS`] points (`x` 0…1 of a cycle, `y` 0…1) joined by cubic Bezier segments. A segment
//! from point `i` to `i + 1` has two handles, set by four numbers in 0…1 ([`SEGMENT`] params): handle 1 sits at
//! `x₀ + a·Δx` and `y₀ + b·Δy`, handle 2 at `x₀ + c·Δx` and `y₀ + d·Δy`. With `a ≤ c` the curve never turns back in x,
//! so `y` is a function of `x` (solved with a fixed number of Newton steps: no allocation, no loop that can run long).
//! The first point is at x = 0 and the last at x = 1 whatever their params say; a straight segment is
//! `a = c₁ = ⅓`, `b = ⅓`, `c = ⅔`, `d = ⅔`.
//!
//! **Params**, normalized, in this order (the saved one): 0 Enable, [`MODE`], [`TRIGGER`], [`RATE`], [`AMOUNT`],
//! [`POLARITY`], [`THRESHOLD`], [`GRID`] (the editor's, not read here), [`COUNT`], then the [`POINT`]s (x, y each) and
//! the [`SEGMENT`]s (a, b, c, d each). The laws from `v`:
//! - Mode `round(v)`: 0 Loop (an LFO: the curve runs round), 1 One-Shot (an envelope: it runs once and holds its end).
//! - Trigger `round(2v)`: 0 Sync (the cycle is the song beat's, so it lands on the beat wherever playback starts; a
//!   One-Shot runs from the start of playback), 1 Audio (the cycle restarts when the key's level crosses Threshold
//!   upwards: a transient), 2 MIDI (reserved: restarts at a note on, which the host will feed in a later step; it runs
//!   as Sync until then).
//! - Rate `round(10v)` of [`DIVISIONS`], a cycle's length in beats, 4 bars to 1/32 with triplets.
//! - Amount `−1 + 2v` (−100 … +100 %). Polarity `round(v)`: 0 Unipolar (the offset is Amount × y), 1 Bipolar (Amount ×
//!   (2y − 1), so the curve's middle is no change).
//! - Threshold `v` of the key's envelope (0…1).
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
/// Point `i`'s x is param `POINT + 2i`, its y the next.
pub const POINT: usize = 9;
pub const MAX_POINTS: usize = 16;
/// Segment `i`'s (from point `i` to `i + 1`) a, b, c, d are params `SEGMENT + 4i` to `+ 3`.
pub const SEGMENT: usize = POINT + 2 * MAX_POINTS;
pub const PARAMS: usize = SEGMENT + 4 * (MAX_POINTS - 1);

/// The cycle lengths in beats, with their names: 4 bars to 1/32, and triplets.
pub const DIVISIONS: [(f64, &str); 11] = [
    (16.0, "4 bars"),
    (8.0, "2 bars"),
    (4.0, "1 bar"),
    (2.0, "1/2"),
    (1.0, "1/4"),
    (0.5, "1/8"),
    (0.25, "1/16"),
    (0.125, "1/32"),
    (2.0 / 3.0, "1/4T"),
    (1.0 / 3.0, "1/8T"),
    (1.0 / 6.0, "1/16T"),
];

/// The editor's grid divisions of a cycle, as a count of columns (0: off), with their names.
pub const GRIDS: [(u32, &str); 7] = [
    (0, "Off"),
    (4, "1/4"),
    (8, "1/8"),
    (16, "1/16"),
    (32, "1/32"),
    (12, "1/8T"),
    (24, "1/16T"),
];

/// A new module's curve: a ramp down (a sidechain-style duck's shape) over a cycle of one bar, Loop, synced, +100 %,
/// Unipolar.
pub fn defaults() -> Vec<f32> {
    let mut p = vec![0.0; PARAMS];
    p[0] = 1.0;
    p[RATE] = 0.2; // 1 bar
    p[AMOUNT] = 1.0;
    p[THRESHOLD] = 0.3;
    p[GRID] = 2.0 / 6.0; // 1/8, the third of seven
    set_curve(&mut p, &presets::ramp_down());
    p
}

/// A curve as the editor holds it: points and the four handle numbers of each segment between them.
#[derive(Clone, Debug, PartialEq)]
pub struct Curve {
    pub points: Vec<(f32, f32)>,
    pub segments: Vec<[f32; 4]>,
}

/// The straight segment's handles.
pub const STRAIGHT: [f32; 4] = [1.0 / 3.0, 1.0 / 3.0, 2.0 / 3.0, 2.0 / 3.0];

impl Curve {
    /// Straight lines through `points` (x ascending, the first at 0 and the last at 1).
    pub fn lines(points: &[(f32, f32)]) -> Self {
        let n = points.len().clamp(2, MAX_POINTS);
        Self {
            points: points[..n].to_vec(),
            segments: vec![STRAIGHT; n - 1],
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
    for (i, s) in curve.segments.iter().take(n - 1).enumerate() {
        params[SEGMENT + 4 * i..SEGMENT + 4 * i + 4].copy_from_slice(s);
    }
}

/// The curve held in `params`.
pub fn curve_of(params: &[f32]) -> Curve {
    let v = |i: usize| params.get(i).copied().unwrap_or(0.0);
    let n = point_count(params);
    let points = (0..n)
        .map(|i| (v(POINT + 2 * i), v(POINT + 2 * i + 1)))
        .collect();
    let segments = (0..n - 1)
        .map(|i| std::array::from_fn(|k| v(SEGMENT + 4 * i + k)))
        .collect();
    Curve { points, segments }
}

/// How many points the curve has: 2 to [`MAX_POINTS`].
pub fn point_count(params: &[f32]) -> usize {
    let v = params.get(COUNT).copied().unwrap_or(0.0).clamp(0.0, 1.0);
    2 + (v * (MAX_POINTS - 2) as f32).round() as usize
}

/// Quick shapes for the touch screen.
pub mod presets {
    use super::{Curve, STRAIGHT};

    /// 1 → 0 straight down.
    pub fn ramp_down() -> Curve {
        Curve::lines(&[(0.0, 1.0), (1.0, 0.0)])
    }
    /// 0 → 1 straight up.
    pub fn ramp_up() -> Curve {
        Curve::lines(&[(0.0, 0.0), (1.0, 1.0)])
    }
    /// A sidechain duck: down at once, then back up in a curve to 1 by the middle of the cycle.
    pub fn duck() -> Curve {
        Curve {
            points: vec![(0.0, 1.0), (0.02, 0.0), (0.5, 1.0), (1.0, 1.0)],
            segments: vec![STRAIGHT, [0.45, 0.0, 0.8, 0.45], STRAIGHT],
        }
    }
    /// On for the first half, off for the second.
    pub fn gate() -> Curve {
        Curve::lines(&[(0.0, 1.0), (0.5, 1.0), (0.5, 0.0), (1.0, 0.0)])
    }
}

/// One cubic Bezier segment's y at `x` (0…1 of the cycle), by its end points and its four handle numbers.
fn segment_y(p0: (f32, f32), p1: (f32, f32), h: [f32; 4], x: f32) -> f32 {
    let (dx, dy) = (p1.0 - p0.0, p1.1 - p0.1);
    if dx <= 1e-6 {
        return p1.1;
    }
    let (a, c) = (
        h[0].clamp(0.0, 1.0),
        h[2].clamp(0.0, 1.0).max(h[0].clamp(0.0, 1.0)),
    );
    // The x of the curve at t (the control x's are at a and c of the way), normalized to 0…1 over the segment.
    let bx = |t: f32| {
        let s = 1.0 - t;
        3.0 * s * s * t * a + 3.0 * s * t * t * c + t * t * t
    };
    let by = |t: f32| {
        let s = 1.0 - t;
        3.0 * s * s * t * h[1].clamp(0.0, 1.0) + 3.0 * s * t * t * h[3].clamp(0.0, 1.0) + t * t * t
    };
    let u = ((x - p0.0) / dx).clamp(0.0, 1.0);
    // Newton from the straight guess, then a bisection fallback on a flat spot: fixed work either way.
    let mut t = u;
    for _ in 0..6 {
        let s = 1.0 - t;
        let slope = 3.0 * s * s * a + 6.0 * s * t * (c - a) + 3.0 * t * t * (1.0 - c);
        if slope.abs() < 1e-4 {
            break;
        }
        t = (t - (bx(t) - u) / slope).clamp(0.0, 1.0);
    }
    let (mut lo, mut hi) = (0.0_f32, 1.0_f32);
    if (bx(t) - u).abs() > 1e-3 {
        for _ in 0..12 {
            t = 0.5 * (lo + hi);
            if bx(t) < u {
                lo = t;
            } else {
                hi = t;
            }
        }
    }
    p0.1 + dy * by(t)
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
            let h = std::array::from_fn(|k| v(SEGMENT + 4 * (i - 1) + k));
            return segment_y(p0, p1, h, phase);
        }
        p0 = p1;
    }
    p0.1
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
    /// The signal (y, 0…1) as the last block left it.
    signal: f32,
    /// The blocks' frames, for the phase and the envelope over a block.
    frames: usize,
    block_peak: f32,
    tempo: f32,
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
            signal: 0.0,
            frames: 0,
            block_peak: 0.0,
            tempo: 120.0,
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
        self.phase = 0.0;
        self.running = false;
        self.env = 0.0;
        self.armed = true;
    }

    fn one_shot(&self) -> bool {
        self.p(MODE) >= 0.5
    }

    fn trigger(&self) -> u8 {
        (2.0 * self.p(TRIGGER)).round() as u8
    }

    /// The cycle's length in beats.
    fn cycle(&self) -> f64 {
        let i = (10.0 * self.p(RATE)).round().clamp(0.0, 10.0) as usize;
        DIVISIONS[i].0
    }

    /// The start of a block: the phase for the block, from the song beat (Sync, MIDI until it has notes) or from the
    /// running cycle (Audio), and the transient check on the last block's peak.
    pub fn prepare_block(&mut self, context: ProcessContext) {
        self.tempo = context.tempo_bpm.max(1.0);
        let beats_per_frame = f64::from(self.tempo) / 60.0 / f64::from(self.sample_rate);
        let block_beats = self.frames as f64 * beats_per_frame;
        match (self.trigger(), context.playing) {
            (1, _) => {
                // Audio: a transient restarts the cycle; between, it runs on at the tempo.
                if self.running {
                    self.phase += (block_beats / self.cycle()) as f32;
                    if self.phase >= 1.0 {
                        self.phase = if self.one_shot() {
                            1.0
                        } else {
                            self.phase.fract()
                        };
                        self.running = !self.one_shot();
                    }
                }
            }
            (_, true) => {
                let beat = context.start_beat;
                let phase = beat / self.cycle();
                self.phase = if self.one_shot() {
                    phase.min(1.0) as f32
                } else {
                    phase.fract() as f32
                };
                self.running = true;
            }
            (_, false) => self.running = false,
        }
        let y = eval(&self.params, self.phase);
        self.signal = flush(y);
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
                self.phase = 0.0;
                self.running = true;
            } else if self.env < 0.5 * threshold {
                self.armed = true;
            }
        }
        (l, r)
    }

    /// The offset for the host: Amount × the curve (Unipolar) or × its distance from the middle (Bipolar).
    pub fn offset(&self) -> f32 {
        let amount = 2.0f32.mul_add(self.p(AMOUNT), -1.0);
        match self.p(POLARITY) >= 0.5 {
            true => amount * (2.0 * self.signal - 1.0),
            false => amount * self.signal,
        }
    }

    /// The curve's value as the last block left it, 0…1: what the panel's dot rides.
    pub fn signal(&self) -> f32 {
        self.signal
    }

    /// Where in its cycle it stands, 0…1: the editor's playhead.
    pub fn phase(&self) -> f32 {
        self.phase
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
    fn a_handle_bends_the_segment_but_never_turns_it_back() {
        // An exponential-looking ramp: handles low at the start.
        let curve = Curve {
            points: vec![(0.0, 0.0), (1.0, 1.0)],
            segments: vec![[0.6, 0.0, 0.9, 0.2]],
        };
        let p = params(|p| set_curve(p, &curve));
        let mid = eval(&p, 0.5);
        assert!(mid < 0.35, "bent below the straight 0.5: {mid}");
        let samples: Vec<f32> = (0..=64).map(|i| eval(&p, i as f32 / 64.0)).collect();
        assert!(
            samples.windows(2).all(|w| w[1] >= w[0] - 1e-4),
            "{samples:?}"
        );
        assert!(samples.iter().all(|y| (0.0..=1.0).contains(y)));
    }

    #[test]
    fn presets_are_in_range_and_the_gate_steps() {
        for curve in [
            presets::ramp_down(),
            presets::ramp_up(),
            presets::duck(),
            presets::gate(),
        ] {
            let p = params(|p| set_curve(p, &curve));
            assert_eq!(curve_of(&p), curve);
            for i in 0..=100 {
                let y = eval(&p, i as f32 / 100.0);
                assert!((0.0..=1.0).contains(&y), "{y}");
            }
        }
        let gate = params(|p| set_curve(p, &presets::gate()));
        assert!(eval(&gate, 0.25) > 0.99 && eval(&gate, 0.75) < 0.01);
        let duck = params(|p| set_curve(p, &presets::duck()));
        assert!(eval(&duck, 0.0) > 0.99 && eval(&duck, 0.02) < 0.01 && eval(&duck, 0.9) > 0.99);
    }

    #[test]
    fn a_synced_loop_follows_the_song_beat_and_a_one_shot_holds_its_end() {
        let mut s = MsegState::default();
        // A ramp up over one bar (4 beats), Loop, Unipolar +100 %.
        let up = params(|p| {
            set_curve(p, &presets::ramp_up());
            p[RATE] = 0.2;
        });
        s.refresh(&up, 48_000.0);
        s.prepare_block(ctx(1.0, true));
        assert!((s.offset() - 0.25).abs() < 1e-3, "{}", s.offset());
        s.prepare_block(ctx(5.0, true));
        assert!((s.offset() - 0.25).abs() < 1e-3, "it loops: {}", s.offset());
        let one = params(|p| {
            set_curve(p, &presets::ramp_up());
            p[RATE] = 0.2;
            p[MODE] = 1.0;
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
            set_curve(p, &presets::ramp_up());
            p[RATE] = 0.2;
            p[POLARITY] = 1.0;
            p[AMOUNT] = 0.25; // −50 %
        });
        s.refresh(&p, 48_000.0);
        s.prepare_block(ctx(2.0, true)); // the middle of the cycle: y = 0.5
        assert!(s.offset().abs() < 1e-3);
        s.prepare_block(ctx(4.0 - 1e-3, true)); // the end: y = 1, offset −50 % of +1
        assert!((s.offset() + 0.5).abs() < 1e-2, "{}", s.offset());
    }

    #[test]
    fn a_transient_restarts_an_audio_triggered_cycle_and_it_rests_before() {
        let mut s = MsegState::default();
        let p = params(|p| {
            set_curve(p, &presets::ramp_down());
            p[TRIGGER] = 0.5; // Audio
            p[MODE] = 1.0;
            p[RATE] = 0.5; // 1/8
            p[THRESHOLD] = 0.3;
        });
        s.refresh(&p, 48_000.0);
        for _ in 0..4 {
            s.prepare_block(ctx(0.0, true));
            for _ in 0..256 {
                s.process_frame(0.0, 0.0, (0.0, 0.0));
            }
        }
        assert_eq!(s.phase(), 0.0);
        s.prepare_block(ctx(0.0, true));
        for _ in 0..256 {
            s.process_frame(0.0, 0.0, (0.9, 0.9));
        }
        s.prepare_block(ctx(0.0, true));
        assert!(s.running && s.phase() < 0.2, "{}", s.phase());
        // It runs on at the tempo and, a One-Shot, ends at its end: 1/8 = 0.25 s = 12000 frames at 120 BPM.
        for _ in 0..60 {
            s.prepare_block(ctx(0.0, true));
            for _ in 0..256 {
                s.process_frame(0.0, 0.0, (0.0, 0.0));
            }
        }
        assert!(!s.running && s.phase() == 1.0);
        assert!(
            s.offset() < 1e-3,
            "the ramp down ended at 0: {}",
            s.offset()
        );
    }
}
