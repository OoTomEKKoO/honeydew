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
//! After those come [`MODE`] (the order the steps play in: [`MODES`]), [`REGEN`] (a new random pattern every 1, 2, 4 or 8
//! rounds, or never: [`REGENS`]), [`DENSITY`] (how many steps a random pattern switches on) and [`SWING`] (how far every
//! second step is held back, up to a third of a step).
//!
//! **Time.** The pattern is locked to the song while the transport plays: the song position in steps (beats divided by the
//! step's length) decides which step sounds. While the transport stands still the pattern runs on from its own clock,
//! which restarts at step 1 when the first key goes down (a key held while an Arpeggiator plays counts as one, so the
//! pattern does not start over with each of its notes), so that a held note starts on the pattern's first step.
//!
//! **Random.** [`random_pattern`] writes a pattern from a seed. With [`REGEN`] on, the module makes a new one whenever
//! a group of rounds begins, from the song position, so the same bar sounds the same every time you play it, and shows it
//! (the card draws the pattern the engine plays). The pattern in the params is then left alone.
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
/// Added later (so the earlier params keep their places): the play mode, the random pattern's renewal, its density, the swing.
pub const MODE: usize = TIE0 + MAX_STEPS;
pub const REGEN: usize = MODE + 1;
pub const DENSITY: usize = MODE + 2;
pub const SWING: usize = MODE + 3;
/// Added after those: [`LANES`] (0 linked: one pattern for both channels; above ½ split: the left channel has the pattern
/// above, the right channel its own from [`R_LEVEL0`] and [`R_TIE0`], laid out as the left one).
pub const LANES: usize = MODE + 4;
pub const R_LEVEL0: usize = LANES + 1;
pub const R_TIE0: usize = R_LEVEL0 + MAX_STEPS;
pub const PARAMS: usize = R_TIE0 + MAX_STEPS;

/// The play modes: forward, backward, ping-pong (the ends sound twice), pendulum (the ends once), random, drunk (one step
/// either way or stay).
pub const MODES: [&str; 6] = [
    "Forward",
    "Backward",
    "Ping-Pong",
    "Pendulum",
    "Random",
    "Drunk",
];
/// How many rounds a random pattern lasts with [`REGEN`]: never renewed, then every 1, 2, 4, 8.
pub const REGENS: [usize; 5] = [0, 1, 2, 4, 8];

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
    d[DENSITY] = 0.55;
    let mut i = 0;
    while i < PATTERN.len() {
        d[LEVEL0 + i] = PATTERN[i];
        d[R_LEVEL0 + i] = PATTERN[i];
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

/// The fixed second smoothing stage's time constant, in ms (see `TranceGateState::out`).
const SOFT_MS: f32 = 0.8;

/// Attack and Release times in ms: 2…50, never shorter (a ramp of under 2 ms clicks on low notes).
pub fn time_ms(v: f32) -> f32 {
    2.0 * 25f32.powf(v.clamp(0.0, 1.0))
}

/// The index into [`MODES`] a Mode value `v` stands for.
pub fn mode_index(v: f32) -> usize {
    (((MODES.len() - 1) as f32 * v.clamp(0.0, 1.0)).round() as usize).min(MODES.len() - 1)
}

/// The index into [`REGENS`] a Regen value `v` stands for.
pub fn regen_index(v: f32) -> usize {
    (((REGENS.len() - 1) as f32 * v.clamp(0.0, 1.0)).round() as usize).min(REGENS.len() - 1)
}

/// How far (in steps) a swing value `v` holds every second step back: up to a third.
pub fn swing_steps(v: f32) -> f64 {
    f64::from(v.clamp(0.0, 1.0)) / 3.0
}

/// A hash of `x`, 0…1 (a small integer mixer; the same everywhere, so the card and the engine agree).
fn unit(x: u64) -> f32 {
    let mut z = x.wrapping_add(0x9E37_79B9_7F4A_7C15);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^= z >> 31;
    (z >> 40) as f32 / (1u64 << 24) as f32
}

/// A random pattern of `levels.len()` steps from `seed`: about `density` of the steps on (a fifth of those softer), a
/// quarter of the on steps tied to the one before. At least one step stays on. No allocation.
pub fn random_pattern(seed: u64, density: f32, levels: &mut [f32], ties: &mut [bool]) {
    let mut k = 0u64;
    let mut next = || {
        k += 1;
        unit(seed.wrapping_mul(0x2545_F491_4F6C_DD1D).wrapping_add(k))
    };
    for i in 0..levels.len() {
        let on = next() < density;
        let tie = on && i > 0 && levels[i - 1] > 0.0 && next() < 0.25;
        let soft = on && !tie && next() < 0.2;
        levels[i] = match (on, tie, soft) {
            (false, _, _) => 0.0,
            (true, true, _) => levels[i - 1],
            (true, false, true) => 0.6,
            (true, false, false) => 1.0,
        };
        ties[i] = tie;
    }
    if !levels.is_empty() && levels.iter().all(|&l| l == 0.0) {
        levels[0] = 1.0;
    }
}

/// The step the pattern plays at step count `k` of the song's clock, for `n` steps in `mode`; `drunk` is the last step
/// of that mode (the walk continues from it). Also the length of the mode's round in steps.
pub fn sequence_len(mode: usize, n: usize) -> usize {
    match mode {
        2 => 2 * n,
        3 => (2 * n).saturating_sub(2).max(1),
        _ => n,
    }
}

fn step_for(mode: usize, n: usize, k: i64) -> usize {
    let len = sequence_len(mode, n) as i64;
    let j = k.rem_euclid(len) as usize;
    match mode {
        1 => n - 1 - j,
        2 => {
            if j < n {
                j
            } else {
                2 * n - 1 - j
            }
        }
        3 => {
            if j < n {
                j
            } else {
                2 * n - 2 - j
            }
        }
        4 => (unit(k as u64 ^ 0xA5A5) * n as f32) as usize % n,
        _ => j,
    }
}

/// The level step `i` really has: a tied step takes the one before it (a chain of ties goes back to its head).
pub fn effective_levels(params: &[f32]) -> [f32; MAX_STEPS] {
    effective_levels_at(params, LEVEL0, TIE0)
}

/// [`effective_levels`] of the lane whose levels start at `level0` and ties at `tie0`.
pub fn effective_levels_at(params: &[f32], level0: usize, tie0: usize) -> [f32; MAX_STEPS] {
    let mut out = [0.0; MAX_STEPS];
    for i in 0..MAX_STEPS {
        let level = params
            .get(level0 + i)
            .copied()
            .unwrap_or(0.0)
            .clamp(0.0, 1.0);
        let tied = i > 0 && params.get(tie0 + i).copied().unwrap_or(0.0) > 0.5;
        out[i] = if tied { out[i - 1] } else { level };
    }
    out
}

pub struct TranceGateState {
    /// The pattern of the params (with the ties' levels taken), and the one that plays now: the same unless
    /// [`REGEN`] makes new ones.
    base_levels: [f32; MAX_STEPS],
    base_ties: [bool; MAX_STEPS],
    levels: [f32; MAX_STEPS],
    ties: [bool; MAX_STEPS],
    /// The right lane's, the same as the left one's unless the lanes are split.
    base_levels_r: [f32; MAX_STEPS],
    base_ties_r: [bool; MAX_STEPS],
    levels_r: [f32; MAX_STEPS],
    ties_r: [bool; MAX_STEPS],
    split: bool,
    steps: usize,
    step_beats: f64,
    mode: usize,
    regen: usize,
    density: f32,
    swing: f64,
    depth: f32,
    attack: f32,
    release: f32,
    /// The clock, in beats: the song's while it plays, else its own (restarted by the first key).
    beat: f64,
    beat_step: f64,
    gain: [f32; 2],
    /// The second smoothing stage: `gain` followed by a fixed one-pole, so the curve has no kink at an edge (a single
    /// one-pole starts with its steepest slope, which clicks with short times).
    out: [f32; 2],
    soft: f32,
    /// A key went down with none held: the clock restarts at the next block (while the transport stands still).
    restart: bool,
    keys_down: bool,
    /// The step counter of the last frame, the step it played, the Drunk walk's position, and the renewal group the
    /// pattern in `levels` was made for.
    last_k: i64,
    step: usize,
    walk: usize,
    group: Option<i64>,
    dirty: bool,
}

impl TranceGateState {
    pub fn new(params: &[f32], sample_rate: f32) -> Self {
        let mut state = Self {
            base_levels: [1.0; MAX_STEPS],
            base_ties: [false; MAX_STEPS],
            levels: [1.0; MAX_STEPS],
            ties: [false; MAX_STEPS],
            base_levels_r: [1.0; MAX_STEPS],
            base_ties_r: [false; MAX_STEPS],
            levels_r: [1.0; MAX_STEPS],
            ties_r: [false; MAX_STEPS],
            split: false,
            steps: 16,
            step_beats: 0.25,
            mode: 0,
            regen: 0,
            density: 0.55,
            swing: 0.0,
            depth: 1.0,
            attack: 0.0,
            release: 0.0,
            beat: 0.0,
            beat_step: 0.0,
            gain: [1.0; 2],
            out: [1.0; 2],
            soft: 0.0,
            restart: false,
            keys_down: false,
            last_k: i64::MIN,
            step: 0,
            walk: 0,
            group: None,
            dirty: true,
        };
        state.refresh(params, sample_rate);
        state
    }

    /// Takes the params: no allocation.
    pub fn refresh(&mut self, params: &[f32], sample_rate: f32) {
        let v = |i: usize| params.get(i).copied().unwrap_or(DEFAULTS[i]);
        self.base_levels = effective_levels(params);
        for i in 0..MAX_STEPS {
            self.base_ties[i] = i > 0 && v(TIE0 + i) > 0.5;
        }
        self.split = v(LANES) > 0.5;
        if self.split {
            self.base_levels_r = effective_levels_at(params, R_LEVEL0, R_TIE0);
            for i in 0..MAX_STEPS {
                self.base_ties_r[i] = i > 0 && v(R_TIE0 + i) > 0.5;
            }
        } else {
            self.base_levels_r = self.base_levels;
            self.base_ties_r = self.base_ties;
        }
        self.steps = steps_of(v(STEPS));
        self.step_beats = RATES[rate_index(v(RATE))];
        self.mode = mode_index(v(MODE));
        self.regen = REGENS[regen_index(v(REGEN))];
        self.density = v(DENSITY).clamp(0.0, 1.0);
        self.swing = swing_steps(v(SWING));
        self.depth = v(DEPTH).clamp(0.0, 1.0);
        let coef = |ms: f32| (-1000.0 / (ms * sample_rate)).exp();
        self.attack = coef(time_ms(v(ATTACK)));
        self.release = coef(time_ms(v(RELEASE)));
        self.soft = coef(SOFT_MS);
        // What plays follows the params until a renewal replaces it.
        if self.regen == 0 {
            self.levels = self.base_levels;
            self.ties = self.base_ties;
            self.levels_r = self.base_levels_r;
            self.ties_r = self.base_ties_r;
            self.group = None;
        }
        self.dirty = true;
    }

    pub fn reset(&mut self) {
        self.gain = [1.0; 2];
        self.out = [1.0; 2];
        self.last_k = i64::MIN;
        self.group = None;
    }

    /// The keys held at the channel's input (an Arpeggiator's held key is one): the first key after none restarts the
    /// clock, if the transport stands still.
    pub fn set_notes(&mut self, sounding: u128) {
        let down = sounding != 0;
        if down && !self.keys_down {
            self.restart = true;
        }
        self.keys_down = down;
    }

    /// The block's tempo and its place on the beat grid while the song plays; stopped, the clock runs on its own and
    /// starts again from 0 at a first key.
    pub fn prepare_block(&mut self, context: ProcessContext) {
        self.beat_step = f64::from(context.tempo_bpm) / (60.0 * f64::from(context.sample_rate));
        if context.playing && context.start_beat >= 0.0 {
            self.beat = context.start_beat;
        } else if self.restart {
            self.beat = 0.0;
            self.last_k = i64::MIN;
        }
        self.restart = false;
    }

    /// The step that sounds now and the pattern that plays, for the card: step, length, levels, ties.
    pub fn shown(&self, slab: &mut [f32]) {
        if slab.len() < 2 + 4 * MAX_STEPS {
            return;
        }
        slab[0] = self.step as f32;
        slab[1] = self.steps as f32;
        for i in 0..MAX_STEPS {
            slab[2 + i] = self.levels[i];
            slab[2 + MAX_STEPS + i] = if self.ties[i] { 1.0 } else { 0.0 };
            slab[2 + 2 * MAX_STEPS + i] = self.levels_r[i];
            slab[2 + 3 * MAX_STEPS + i] = if self.ties_r[i] { 1.0 } else { 0.0 };
        }
    }

    /// The clock in steps, swung: every second step begins later by the swing.
    fn counter(&self) -> i64 {
        let at = self.beat / self.step_beats;
        let pair = (at / 2.0).floor();
        let x = at - 2.0 * pair;
        2 * pair as i64 + i64::from(x >= 1.0 + self.swing)
    }

    /// A new random pattern for the group that `k` is in, if the group changed.
    fn renew(&mut self, k: i64) {
        if self.regen == 0 {
            return;
        }
        let round = sequence_len(self.mode, self.steps) as i64 * self.regen as i64;
        let group = k.div_euclid(round);
        if self.group == Some(group) && !self.dirty {
            return;
        }
        self.group = Some(group);
        let n = self.steps;
        random_pattern(
            group as u64,
            self.density,
            &mut self.levels[..n],
            &mut self.ties[..n],
        );
        for i in n..MAX_STEPS {
            self.levels[i] = 0.0;
            self.ties[i] = false;
        }
        if self.split {
            // The right lane has a pattern of its own, from another seed.
            random_pattern(
                group as u64 ^ 0x0052_4947_4854,
                self.density,
                &mut self.levels_r[..n],
                &mut self.ties_r[..n],
            );
            for i in n..MAX_STEPS {
                self.levels_r[i] = 0.0;
                self.ties_r[i] = false;
            }
        } else {
            self.levels_r = self.levels;
            self.ties_r = self.ties;
        }
        self.dirty = false;
    }

    pub fn process_frame(&mut self, l: f32, r: f32) -> (f32, f32) {
        let k = self.counter();
        if k != self.last_k {
            self.renew(k);
            let n = self.steps;
            self.step = if self.mode == 5 {
                // Drunk: one step either way or stay, from the last step; a jump starts the walk anew.
                self.walk = if k == self.last_k.wrapping_add(1) {
                    let turn = unit(k as u64 ^ 0x5EED);
                    let at = self.walk.min(n - 1);
                    if turn < 0.33 {
                        (at + n - 1) % n
                    } else if turn < 0.66 {
                        at
                    } else {
                        (at + 1) % n
                    }
                } else {
                    (unit(k as u64) * n as f32) as usize % n
                };
                self.walk
            } else {
                step_for(self.mode, n, k)
            };
            self.last_k = k;
        }
        let at = self.step.min(MAX_STEPS - 1);
        let levels = [self.levels[at], self.levels_r[at]];
        for (gain, level) in self.gain.iter_mut().zip(levels) {
            let target = 1.0 - self.depth * (1.0 - level);
            let coef = if target > *gain {
                self.attack
            } else {
                self.release
            };
            *gain = flush(target + coef * (*gain - target));
        }
        // The second stage rounds the corner of every edge, whatever the times: no click at a wrap, a restart or a
        // jump, nor with the shortest attack or release.
        for (out, gain) in self.out.iter_mut().zip(self.gain) {
            *out = flush(gain + self.soft * (*out - gain));
        }
        self.beat += self.beat_step;
        (l * self.out[0], r * self.out[1])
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
    fn the_gain_never_jumps_even_with_the_shortest_times_and_a_wrap() {
        let mut effect = AudioEffect::new(TRANCE_GATE, RATE_HZ).unwrap();
        effect.set_parameter(RATE, 0.0).unwrap(); // 1/32: very short steps
        effect.set_parameter(STEPS, steps_value(2)).unwrap();
        effect.set_parameter(ATTACK, 0.0).unwrap();
        effect.set_parameter(RELEASE, 0.0).unwrap();
        effect.set_parameter(LEVEL0, 1.0).unwrap();
        effect.set_parameter(LEVEL0 + 1, 0.0).unwrap();
        let mut left = vec![1.0f32; 48_000];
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
        let worst = left
            .windows(2)
            .map(|w| (w[1] - w[0]).abs())
            .fold(0.0, f32::max);
        assert!(worst < 0.03, "a jump of {worst} between two samples");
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
        assert!((time_ms(0.0) - 2.0).abs() < 1e-6 && (time_ms(1.0) - 50.0).abs() < 1e-3);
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

    #[test]
    fn the_play_modes_order_the_steps() {
        let order = |mode: usize, n: usize| -> Vec<usize> {
            (0..2 * n as i64 + 2)
                .map(|k| step_for(mode, n, k))
                .collect()
        };
        assert_eq!(order(0, 3), [0, 1, 2, 0, 1, 2, 0, 1]);
        assert_eq!(order(1, 3), [2, 1, 0, 2, 1, 0, 2, 1]);
        assert_eq!(order(2, 3), [0, 1, 2, 2, 1, 0, 0, 1]);
        assert_eq!(order(3, 3), [0, 1, 2, 1, 0, 1, 2, 1]);
        assert!(order(4, 5).iter().all(|&s| s < 5));
        assert_eq!(sequence_len(2, 4), 8);
        assert_eq!(sequence_len(3, 4), 6);
        assert_eq!(sequence_len(3, 1), 1);
    }

    #[test]
    fn a_first_key_restarts_the_clock_only_while_stopped_and_not_with_each_arpeggiator_note() {
        let mut params = DEFAULTS;
        params[STEPS] = steps_value(4);
        let mut state = TranceGateState::new(&params, RATE_HZ);
        let stopped = ProcessContext {
            sample_rate: RATE_HZ,
            tempo_bpm: 120.0,
            start_beat: 0.0,
            playing: false,
        };
        state.prepare_block(stopped);
        for _ in 0..10_000 {
            state.process_frame(1.0, 1.0);
        }
        let running = state.beat;
        assert!(running > 0.0);
        // A key goes down: the clock starts again from 0.
        state.set_notes(1 << 60);
        state.prepare_block(stopped);
        assert_eq!(state.beat, 0.0);
        for _ in 0..1000 {
            state.process_frame(1.0, 1.0);
        }
        // The key stays down while an Arpeggiator plays: no restart.
        state.set_notes(1 << 60);
        let at = state.beat;
        state.prepare_block(stopped);
        assert_eq!(state.beat, at);
        // The key lifts and goes down again: restart.
        state.set_notes(0);
        state.set_notes(1 << 61);
        state.prepare_block(stopped);
        assert_eq!(state.beat, 0.0);
        // While the song plays, the song's beat rules whatever the keys do.
        state.set_notes(0);
        state.set_notes(1);
        state.prepare_block(ProcessContext {
            playing: true,
            start_beat: 3.5,
            ..stopped
        });
        assert_eq!(state.beat, 3.5);
    }

    #[test]
    fn a_renewing_pattern_changes_each_round_and_is_the_same_every_time_the_bar_is_played() {
        let mut params = DEFAULTS;
        params[STEPS] = steps_value(8);
        params[REGEN] = 0.25; // every round
        let run = |from_beat: f64| -> Vec<[f32; MAX_STEPS]> {
            let mut state = TranceGateState::new(&params, RATE_HZ);
            let mut out = Vec::new();
            for round in 0..3 {
                state.prepare_block(ProcessContext {
                    sample_rate: RATE_HZ,
                    tempo_bpm: 120.0,
                    start_beat: from_beat + round as f64 * 2.0,
                    playing: true,
                });
                state.process_frame(1.0, 1.0);
                let mut slab = [0.0; 2 + 4 * MAX_STEPS];
                state.shown(&mut slab);
                let mut levels = [0.0; MAX_STEPS];
                levels.copy_from_slice(&slab[2..2 + MAX_STEPS]);
                out.push(levels);
            }
            out
        };
        let a = run(0.0);
        assert_ne!(a[0], a[1], "{a:?}");
        assert_eq!(a, run(0.0));
        // Past the last step the pattern is silent.
        assert!(a[0][8..].iter().all(|&l| l == 0.0));
    }

    #[test]
    fn swing_holds_every_second_step_back() {
        let mut params = DEFAULTS;
        params[SWING] = 1.0;
        let mut state = TranceGateState::new(&params, RATE_HZ);
        state.step_beats = 1.0;
        state.beat = 1.2;
        assert_eq!(
            state.counter(),
            0,
            "still the first step: it is held to 1.33"
        );
        state.beat = 1.4;
        assert_eq!(state.counter(), 1);
        state.beat = 2.0;
        assert_eq!(state.counter(), 2);
    }

    #[test]
    fn a_random_pattern_has_something_on_and_follows_its_density() {
        let (mut levels, mut ties) = ([0.0f32; 32], [false; 32]);
        random_pattern(1, 0.0, &mut levels, &mut ties);
        assert_eq!(levels.iter().filter(|&&l| l > 0.0).count(), 1);
        random_pattern(1, 1.0, &mut levels, &mut ties);
        assert!(levels.iter().all(|&l| l > 0.0));
        for i in 1..32 {
            assert!(!ties[i] || levels[i - 1] > 0.0);
        }
    }

    #[test]
    fn split_lanes_gate_the_channels_with_their_own_patterns() {
        let mut params = DEFAULTS;
        params[STEPS] = steps_value(1);
        params[LANES] = 1.0;
        params[LEVEL0] = 1.0;
        params[R_LEVEL0] = 0.0;
        let mut state = TranceGateState::new(&params, RATE_HZ);
        state.prepare_block(ProcessContext {
            sample_rate: RATE_HZ,
            tempo_bpm: 120.0,
            start_beat: 0.0,
            playing: true,
        });
        let mut last = (0.0, 0.0);
        for _ in 0..20_000 {
            last = state.process_frame(1.0, 1.0);
        }
        assert!(last.0 > 0.99 && last.1 < 0.01, "{last:?}");
        // Linked: the right channel follows the left pattern.
        params[LANES] = 0.0;
        state.refresh(&params, RATE_HZ);
        for _ in 0..20_000 {
            last = state.process_frame(1.0, 1.0);
        }
        assert!(last.0 > 0.99 && last.1 > 0.99, "{last:?}");
    }
}
