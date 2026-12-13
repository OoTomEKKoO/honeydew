//! Trance Gate (module type [`TRANCE_GATE`]), Honeydew's own effect: a step gate. The sound is opened and shut in time
//! with the song by a pattern of up to [`MAX_STEPS`] steps (the owner's wish after Kilohearts' Trance Gate and
//! Audiomodern's Gatelab 2).
//!
//! **Params**, normalized, in this order (the saved one): 0 Enable, [`RATE`], [`STEPS`], [`ATTACK`], [`RELEASE`], [`DEPTH`],
//! then [`MAX_STEPS`] step levels from [`LEVEL0`] and [`MAX_STEPS`] tie flags from [`TIE0`]. Post Gain, Mix and Wet Pan
//! are the rack's. The laws from `v`:
//! - Rate: a list (`1/32, 1/16, 1/8, 1/4, 1/16T, 1/8T`, see [`RATES`]) of how long one step is, in beats.
//! - Steps `1 + round(31v)`: how many steps the pattern has; the pattern then repeats.
//! - Attack and Release `0.5 · 100^v` ms (0.5 … 50 ms): how fast the gate opens and closes.
//! - Depth `v`: how deep a closed step cuts (0 leaves the sound alone, 1 is silent when the step is off).
//! - A step's level `v`: 0 is off, anything above its height (the gain of an open step is `1 − Depth · (1 − v)`).
//! - A tie flag above ½ joins a step to the one before it: it takes that step's level and the gate does not
//!   close in between (no gap and no new attack), so two or more steps make one long note.
//!
//! **Time.** The pattern is locked to the song: step `k` of the pattern is open while the song position in steps (beats
//! divided by the step's length) is in `[k, k+1)` modulo the number of steps. While the transport stands still the
//! pattern runs on its own from where it was (like the Tremolo's).
//!
//! Real-time safe: no allocation after `new`.

use crate::ProcessContext;
use crate::biquad::flush;

pub const TRANCE_GATE: u16 = 1016;

pub const RATE: usize = 1;
pub const STEPS: usize = 2;
pub const ATTACK: usize = 3;
pub const RELEASE: usize = 4;
pub const DEPTH: usize = 5;
/// The first step level and the first tie flag.
pub const LEVEL0: usize = 6;
pub const MAX_STEPS: usize = 32;
pub const TIE0: usize = LEVEL0 + MAX_STEPS;
pub const PARAMS: usize = TIE0 + MAX_STEPS;

/// The step lengths, in beats.
pub const RATES: [f64; 6] = [0.125, 0.25, 0.5, 1.0, 1.0 / 6.0, 1.0 / 3.0];

/// The pattern the module starts with: a classic trance gate over 16 steps.
const PATTERN: [f32; 16] = [
    1.0, 0.0, 0.7, 0.0, 1.0, 0.0, 0.7, 0.35, 1.0, 0.0, 0.7, 0.0, 1.0, 0.0, 0.7, 0.0,
];

const fn defaults() -> [f32; PARAMS] {
    let mut d = [0.0; PARAMS];
    d[0] = 1.0;
    d[RATE] = 0.2;
    d[STEPS] = 15.0 / 31.0;
    d[ATTACK] = 0.2;
    d[RELEASE] = 0.35;
    d[DEPTH] = 1.0;
    let mut i = 0;
    while i < PATTERN.len() {
        d[LEVEL0 + i] = PATTERN[i];
        i += 1;
    }
    d
}

pub const DEFAULTS: [f32; PARAMS] = defaults();

/// The index into [`RATES`] a Rate value `v` stands for.
pub fn rate_index(v: f32) -> usize {
    (((RATES.len() - 1) as f32 * v.clamp(0.0, 1.0)).round() as usize).min(RATES.len() - 1)
}

/// The number of steps a Steps value `v` stands for, 1…[`MAX_STEPS`].
pub fn steps_of(v: f32) -> usize {
    1 + ((MAX_STEPS - 1) as f32 * v.clamp(0.0, 1.0)).round() as usize
}

/// The Steps value for `n` steps.
pub fn steps_value(n: usize) -> f32 {
    (n.clamp(1, MAX_STEPS) - 1) as f32 / (MAX_STEPS - 1) as f32
}

/// Attack and Release times in ms.
pub fn time_ms(v: f32) -> f32 {
    0.5 * 100f32.powf(v.clamp(0.0, 1.0))
}

/// The level step `i` really has: a tied step takes the one before it (a chain of ties goes back to its head).
pub fn effective_levels(params: &[f32]) -> [f32; MAX_STEPS] {
    let mut out = [0.0; MAX_STEPS];
    for i in 0..MAX_STEPS {
        let level = params
            .get(LEVEL0 + i)
            .copied()
            .unwrap_or(0.0)
            .clamp(0.0, 1.0);
        let tied = i > 0 && params.get(TIE0 + i).copied().unwrap_or(0.0) > 0.5;
        out[i] = if tied { out[i - 1] } else { level };
    }
    out
}

pub struct TranceGateState {
    levels: [f32; MAX_STEPS],
    steps: usize,
    step_beats: f64,
    depth: f32,
    attack: f32,
    release: f32,
    /// The song position (beats) of the next frame and how far a frame moves it.
    beat: f64,
    beat_step: f64,
    gain: f32,
}

impl TranceGateState {
    pub fn new(params: &[f32], sample_rate: f32) -> Self {
        let mut state = Self {
            levels: [1.0; MAX_STEPS],
            steps: 16,
            step_beats: 0.25,
            depth: 1.0,
            attack: 0.0,
            release: 0.0,
            beat: 0.0,
            beat_step: 0.0,
            gain: 1.0,
        };
        state.refresh(params, sample_rate);
        state
    }

    /// Takes the params: no allocation.
    pub fn refresh(&mut self, params: &[f32], sample_rate: f32) {
        let v = |i: usize| params.get(i).copied().unwrap_or(DEFAULTS[i]);
        self.levels = effective_levels(params);
        self.steps = steps_of(v(STEPS));
        self.step_beats = RATES[rate_index(v(RATE))];
        self.depth = v(DEPTH).clamp(0.0, 1.0);
        let coef = |ms: f32| (-1000.0 / (ms * sample_rate)).exp();
        self.attack = coef(time_ms(v(ATTACK)));
        self.release = coef(time_ms(v(RELEASE)));
    }

    pub fn reset(&mut self) {
        self.gain = 1.0;
    }

    /// The block's tempo and, while the song plays, its place on the beat grid.
    pub fn prepare_block(&mut self, context: ProcessContext) {
        self.beat_step = f64::from(context.tempo_bpm) / (60.0 * f64::from(context.sample_rate));
        if context.start_beat >= 0.0 {
            self.beat = context.start_beat;
        }
    }

    /// The pattern position now, in steps (0 … steps), for the picture's playhead.
    pub fn position(&self) -> f32 {
        (self.beat / self.step_beats).rem_euclid(self.steps as f64) as f32
    }

    /// How many steps the pattern has now.
    pub fn steps(&self) -> usize {
        self.steps
    }

    pub fn process_frame(&mut self, l: f32, r: f32) -> (f32, f32) {
        let at = (self.beat / self.step_beats).rem_euclid(self.steps as f64);
        let step = (at as usize).min(self.steps - 1);
        let target = 1.0 - self.depth * (1.0 - self.levels[step]);
        let coef = if target > self.gain {
            self.attack
        } else {
            self.release
        };
        self.gain = flush(target + coef * (self.gain - target));
        self.beat += self.beat_step;
        (l * self.gain, r * self.gain)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::AudioEffect;

    const RATE_HZ: f32 = 48_000.0;

    /// The gain per step (the last frame's value of each) after running a constant signal at 120 BPM and the 1/4 rate
    /// (one step = half a second) with `set` params.
    fn gains(set: &[(usize, f32)], steps: usize) -> Vec<f32> {
        let mut effect = AudioEffect::new(TRANCE_GATE, RATE_HZ).unwrap();
        effect.set_parameter(RATE, 3.0 / 5.0).unwrap();
        for &(p, v) in set {
            effect.set_parameter(p, v).unwrap();
        }
        let per = 24_000;
        let mut left = vec![1.0f32; per * steps];
        let mut right = left.clone();
        for (i, (l, r)) in left.chunks_mut(480).zip(right.chunks_mut(480)).enumerate() {
            let context = ProcessContext {
                sample_rate: RATE_HZ,
                tempo_bpm: 120.0,
                start_beat: i as f64 * 480.0 / RATE_HZ as f64 * 2.0,
                playing: true,
            };
            effect.process(l, r, context).unwrap();
        }
        (0..steps).map(|k| left[(k + 1) * per - 1]).collect()
    }

    #[test]
    fn open_steps_pass_and_off_steps_cut() {
        let g = gains(
            &[
                (STEPS, steps_value(4)),
                (LEVEL0, 1.0),
                (LEVEL0 + 1, 0.0),
                (LEVEL0 + 2, 1.0),
                (LEVEL0 + 3, 0.0),
            ],
            4,
        );
        assert!(g[0] > 0.99 && g[2] > 0.99, "{g:?}");
        assert!(g[1] < 0.01 && g[3] < 0.01, "{g:?}");
    }

    #[test]
    fn a_level_between_is_a_partial_gain_scaled_by_depth() {
        let set = [(STEPS, steps_value(1)), (LEVEL0, 0.5)];
        let full = gains(&set, 1)[0];
        assert!((full - 0.5).abs() < 0.01, "{full}");
        let half = gains(&[(STEPS, steps_value(1)), (LEVEL0, 0.5), (DEPTH, 0.5)], 1)[0];
        assert!((half - 0.75).abs() < 0.01, "{half}");
        let none = gains(&[(STEPS, steps_value(1)), (LEVEL0, 0.0), (DEPTH, 0.0)], 1)[0];
        assert!(none > 0.99, "{none}");
    }

    #[test]
    fn a_tied_step_takes_the_level_before_it_and_does_not_close_in_between() {
        let params = {
            let mut p = DEFAULTS;
            p[LEVEL0] = 0.8;
            p[LEVEL0 + 1] = 0.0;
            p[TIE0 + 1] = 1.0;
            p
        };
        let levels = effective_levels(&params);
        assert_eq!(levels[0], 0.8);
        assert_eq!(levels[1], 0.8);
        // And in the sound: the second step is as open as the first.
        let g = gains(
            &[
                (STEPS, steps_value(2)),
                (LEVEL0, 0.8),
                (LEVEL0 + 1, 0.0),
                (TIE0 + 1, 1.0),
            ],
            2,
        );
        assert!(
            (g[0] - 0.8).abs() < 0.01 && (g[1] - 0.8).abs() < 0.01,
            "{g:?}"
        );
    }

    #[test]
    fn the_pattern_repeats_after_its_steps() {
        let g = gains(
            &[(STEPS, steps_value(2)), (LEVEL0, 1.0), (LEVEL0 + 1, 0.0)],
            4,
        );
        assert!(
            g[0] > 0.99 && g[1] < 0.01 && g[2] > 0.99 && g[3] < 0.01,
            "{g:?}"
        );
    }

    #[test]
    fn the_laws_round_trip() {
        for n in 1..=MAX_STEPS {
            assert_eq!(steps_of(steps_value(n)), n);
        }
        assert_eq!(rate_index(0.0), 0);
        assert_eq!(rate_index(1.0), 5);
        assert!((time_ms(0.0) - 0.5).abs() < 1e-6 && (time_ms(1.0) - 50.0).abs() < 1e-3);
    }

    #[test]
    fn it_does_not_blow_up_on_silence_or_extreme_params() {
        let mut state = TranceGateState::new(&[1.0; PARAMS], RATE_HZ);
        state.prepare_block(ProcessContext {
            sample_rate: RATE_HZ,
            tempo_bpm: 300.0,
            start_beat: -1.0,
            playing: false,
        });
        for _ in 0..10_000 {
            let (l, r) = state.process_frame(0.0, 0.0);
            assert!(l == 0.0 && r == 0.0);
        }
    }
}
