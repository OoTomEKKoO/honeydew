//! The Dual Filter: two filters in parallel on the same stereo signal, mixed by a balance and then against the dry
//! signal. A rack effect (type 1013) for the modular rack; the card follows the Wavetable Osc's layout.
//!
//! Stage 1 has the classic types (low pass, high pass, band pass, notch, peak, tilt); the analog models, the comb /
//! formant / resonator types and the filter table follow in later stages and take their slots in the type menus.
//!
//! This file holds the module's params and the filter math. The card's picture reads the same formulas
//! ([`Coefs::magnitude_db`]) as the audio does, so what is drawn is what is heard.

use std::f32::consts::PI;

use crate::filter_models;
pub use crate::filter_models::{Run, Setup};

/// The module's type id (the next after the FM Mod's 1012).
pub const DUAL_FILTER: u16 = 1013;

/// Params: Enable, the two type menus, then the knobs, the header fields and the envelope.
pub const PARAMS: usize = 28;
pub const ENABLE: usize = 0;
pub const TYPE1: usize = 1;
pub const TYPE2: usize = 2;
pub const CUTOFF: usize = 3;
pub const RES: usize = 4;
pub const DRIVE: usize = 5;
pub const FAT: usize = 6;
pub const PAN: usize = 7;
/// What the type's extra knob does: the slope of a low or high pass, the width of a band pass or notch, the gain of
/// a peak or tilt.
pub const VAR1: usize = 8;
pub const VAR2: usize = 9;
pub const DRY_WET: usize = 10;
pub const LINK: usize = 11;
pub const P_BAL: usize = 12;
pub const KEY: usize = 13;
pub const ENV_AMOUNT: usize = 14;
/// Filter 2's cut-off offset from filter 1 in semitones, while Link is Offset.
pub const OFFSET: usize = 15;
pub const DRIFT: usize = 16;
pub const ATTACK: usize = 17;
pub const DECAY: usize = 18;
pub const SUSTAIN: usize = 19;
pub const RELEASE: usize = 20;
/// The output gain, -24 to +12 dB (0 dB in the middle of the knob's travel at 2/3).
pub const LEVEL: usize = 21;
/// Filter 2's own cut-off, resonance and drive (the card's knobs show the filter that is selected); the cut-off is
/// used while Link is Independent, else filter 2 follows [`CUTOFF`].
pub const CUTOFF2: usize = 22;
pub const RES2: usize = 23;
pub const DRIVE2: usize = 24;
/// The skew of the envelope's attack, decay and release (0.5 is straight, see [`crate::wavetable_osc::skew_exponent`]).
pub const ATTACK_SKEW: usize = 25;
pub const DECAY_SKEW: usize = 26;
pub const RELEASE_SKEW: usize = 27;

/// The type menu (the same for both filters), in the engine's order.
pub const TYPES: [&str; 14] = [
    "Off",
    "LP",
    "HP",
    "BP",
    "Notch",
    "Peak",
    "Tilt",
    "Ladder",
    "Diode",
    "Sallen-Key",
    "SVF",
    "Comb",
    "Formant",
    "Resonator",
];

/// The Link menu: both filters follow one cut-off, filter 2 follows it at an offset, or each has its own (Independent:
/// filter 2's cut-off is its own [`CUTOFF2`] knob).
pub const LINKS: [&str; 3] = ["Linked", "Offset", "Independent"];

/// The cut-off range in Hz (an exponential knob).
pub const CUTOFF_MIN: f32 = 20.0;
pub const CUTOFF_MAX: f32 = 20_000.0;

/// What the params start at: both filters low pass, cut-off 1 kHz, a little resonance, no drive, full wet.
pub const DEFAULTS: [f32; PARAMS] = [
    // Enable, Type 1 (LP), Type 2 (Off), Cutoff, Res, Drive, Fat, Pan, Var 1, Var 2, Dry/Wet, Link, Balance (all on
    // filter 1), Key, Env, Offset, Drift, Attack, Decay, Sustain, Level, Release comes last of the ADSR below.
    1.0,
    1.0 / 13.0,
    0.0,
    0.566,
    0.2,
    0.0,
    0.0,
    0.5,
    0.0,
    0.0,
    1.0,
    0.0,
    0.0,
    0.0,
    0.5,
    0.5,
    0.0,
    0.0,
    0.5,
    0.5,
    0.3,
    0.666_667,
    0.566,
    0.2,
    0.0,
    // Attack, decay and release skew: straight.
    0.5,
    0.5,
    0.5,
];

/// The cut-off in Hz of a normalised knob value (an exponential law: 20 Hz to 20 kHz).
pub fn cutoff_hz(v: f32) -> f32 {
    CUTOFF_MIN * (CUTOFF_MAX / CUTOFF_MIN).powf(v.clamp(0.0, 1.0))
}

/// The type of a menu value.
pub fn type_of(v: f32) -> usize {
    ((v.clamp(0.0, 1.0) * (TYPES.len() - 1) as f32).round() as usize).min(TYPES.len() - 1)
}

/// The link of a menu value.
pub fn link_of(v: f32) -> usize {
    ((v.clamp(0.0, 1.0) * (LINKS.len() - 1) as f32).round() as usize).min(LINKS.len() - 1)
}

/// The cut-off of filter `which` (0 or 1) in Hz: the knob, moved by the Link mode and the Offset field.
pub fn cutoff_of(params: &[f32], which: usize) -> f32 {
    let base = cutoff_hz(params[CUTOFF]);
    if which == 0 {
        return base;
    }
    let semitones = (params[OFFSET] * 2.0 - 1.0) * 48.0;
    let hz = match link_of(params[LINK]) {
        0 => base,
        1 => base * (semitones / 12.0).exp2(),
        _ => cutoff_hz(params[CUTOFF2]),
    };
    hz.clamp(CUTOFF_MIN, CUTOFF_MAX)
}

/// One biquad's coefficients (Audio EQ Cookbook forms, `a0` divided out).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Coefs {
    pub b0: f32,
    pub b1: f32,
    pub b2: f32,
    pub a1: f32,
    pub a2: f32,
}

impl Coefs {
    /// The filter that passes everything.
    pub const THROUGH: Self = Self {
        b0: 1.0,
        b1: 0.0,
        b2: 0.0,
        a1: 0.0,
        a2: 0.0,
    };

    /// The coefficients of type `kind` (an index of [`TYPES`]) at `hz`, with `q` and `gain_db` (band pass, peak and tilt only).
    pub fn new(kind: usize, hz: f32, q: f32, gain_db: f32, sample_rate: f32) -> Self {
        let w = 2.0 * PI * hz.clamp(10.0, sample_rate * 0.49) / sample_rate;
        let (sin, cos) = w.sin_cos();
        let alpha = sin / (2.0 * q.max(0.05));
        let a = 10.0_f32.powf(gain_db / 40.0);
        let (b0, b1, b2, a0, a1, a2) = match kind {
            0 => (
                (1.0 - cos) / 2.0,
                1.0 - cos,
                (1.0 - cos) / 2.0,
                1.0 + alpha,
                -2.0 * cos,
                1.0 - alpha,
            ),
            1 => (
                (1.0 + cos) / 2.0,
                -(1.0 + cos),
                (1.0 + cos) / 2.0,
                1.0 + alpha,
                -2.0 * cos,
                1.0 - alpha,
            ),
            // Band pass: the peak gain is `gain_db` (0 dB for the plain form; the resonance lifts it above 0).
            2 => {
                let peak = 10.0_f32.powf(gain_db / 20.0);
                (
                    alpha * peak,
                    0.0,
                    -alpha * peak,
                    1.0 + alpha,
                    -2.0 * cos,
                    1.0 - alpha,
                )
            }
            3 => (1.0, -2.0 * cos, 1.0, 1.0 + alpha, -2.0 * cos, 1.0 - alpha),
            4 => (
                1.0 + alpha * a,
                -2.0 * cos,
                1.0 - alpha * a,
                1.0 + alpha / a,
                -2.0 * cos,
                1.0 - alpha / a,
            ),
            // Tilt: a low shelf by `gain_db`, turned about the middle by scaling it to +g/2 below and -g/2 above.
            _ => {
                let beta = 2.0 * a.sqrt() * alpha;
                let level = 1.0 / a;
                (
                    level * a * ((a + 1.0) - (a - 1.0) * cos + beta),
                    level * 2.0 * a * ((a - 1.0) - (a + 1.0) * cos),
                    level * a * ((a + 1.0) - (a - 1.0) * cos - beta),
                    (a + 1.0) + (a - 1.0) * cos + beta,
                    -2.0 * ((a - 1.0) + (a + 1.0) * cos),
                    (a + 1.0) + (a - 1.0) * cos - beta,
                )
            }
        };
        Self {
            b0: b0 / a0,
            b1: b1 / a0,
            b2: b2 / a0,
            a1: a1 / a0,
            a2: a2 / a0,
        }
    }

    /// The complex gain at `hz` as (real, imaginary).
    pub fn response(&self, hz: f32, sample_rate: f32) -> (f32, f32) {
        let w = 2.0 * PI * hz / sample_rate;
        let (c1, s1) = (w.cos(), w.sin());
        let (c2, s2) = ((2.0 * w).cos(), (2.0 * w).sin());
        let num = (
            self.b0 + self.b1 * c1 + self.b2 * c2,
            -(self.b1 * s1 + self.b2 * s2),
        );
        let den = (
            1.0 + self.a1 * c1 + self.a2 * c2,
            -(self.a1 * s1 + self.a2 * s2),
        );
        let d = (den.0 * den.0 + den.1 * den.1).max(1e-20);
        (
            (num.0 * den.0 + num.1 * den.1) / d,
            (num.1 * den.0 - num.0 * den.1) / d,
        )
    }

    /// The gain in dB at `hz`.
    pub fn magnitude_db(&self, hz: f32, sample_rate: f32) -> f32 {
        let w = 2.0 * PI * hz / sample_rate;
        let (c1, s1) = (w.cos(), w.sin());
        let (c2, s2) = ((2.0 * w).cos(), (2.0 * w).sin());
        let num = ((self.b0 + self.b1 * c1 + self.b2 * c2).powi(2)
            + (self.b1 * s1 + self.b2 * s2).powi(2))
        .max(1e-20);
        let den = ((1.0 + self.a1 * c1 + self.a2 * c2).powi(2)
            + (self.a1 * s1 + self.a2 * s2).powi(2))
        .max(1e-20);
        10.0 * (num / den).log10()
    }
}

/// The resonance knob (0…1) as a Q: 0.5 (soft) to 12 (ringing), on an exponential law, so the middle is musical.
pub fn q_of(res: f32) -> f32 {
    0.5 * 24.0_f32.powf(res.clamp(0.0, 1.0))
}

/// The setup of filter `which` (0 or 1) for `params` with its cut-off moved `octaves` by the envelope, key and drift: what
/// the audio runs and the card's picture draws. `max_delay` is the longest comb delay in samples. The type's extra knob
/// `var` works as the type says: a low or high pass is 12 dB per octave below half of it and two stages in a row (24 dB)
/// from there on, a band pass or notch takes it as its narrowness, a peak or tilt as its boost (0 to 24 dB); the
/// models' are in [`filter_models::build`].
pub fn setup_for(
    params: &[f32],
    which: usize,
    octaves: f32,
    sample_rate: f32,
    max_delay: f32,
) -> Setup {
    let menu = type_of(params[if which == 0 { TYPE1 } else { TYPE2 }]);
    // Off: the filter passes everything (its share of the balance is the dry signal).
    if menu == 0 {
        return Setup::Off;
    }
    let var = params[if which == 0 { VAR1 } else { VAR2 }];
    let hz = (cutoff_of(params, which) * octaves.exp2()).clamp(CUTOFF_MIN, CUTOFF_MAX);
    let res = params[if which == 0 { RES } else { RES2 }];
    if menu >= filter_models::LADDER {
        return filter_models::build(menu, hz, res, var, sample_rate, max_delay);
    }
    let kind = menu - 1;
    let q = q_of(res);
    Setup::Series(match kind {
        0 | 1 => {
            // The second stage, at a fixed gentle Q, makes the slope 24 dB per octave.
            let second = if var >= 0.5 {
                Coefs::new(kind, hz, 0.707, 0.0, sample_rate)
            } else {
                Coefs::THROUGH
            };
            [Coefs::new(kind, hz, q, 0.0, sample_rate), second]
        }
        2 | 3 => {
            // The resonance sets the width (a higher Q is narrower); `var` narrows it up to four times more. A band
            // pass peaks at the resonance's Q (above 0 dB, as a low pass's resonance does).
            let peak_db = if kind == 2 {
                20.0 * q.max(1.0).log10()
            } else {
                0.0
            };
            [
                Coefs::new(kind, hz, q * (1.0 + var * 3.0), peak_db, sample_rate),
                Coefs::THROUGH,
            ]
        }
        _ => [
            Coefs::new(kind, hz, q.min(4.0), var * 24.0, sample_rate),
            Coefs::THROUGH,
        ],
    })
}

/// The coefficients of a classic filter `which` (the biquads of a [`Setup::Series`]; the rest pass everything).
pub fn filter_for(params: &[f32], which: usize, sample_rate: f32) -> [Coefs; 2] {
    match setup_for(params, which, 0.0, sample_rate, 0.0) {
        Setup::Series(coefs) => coefs,
        _ => [Coefs::THROUGH; 2],
    }
}

/// Whether filter `which` is switched off (its type is Off).
pub fn is_off(params: &[f32], which: usize) -> bool {
    type_of(params[if which == 0 { TYPE1 } else { TYPE2 }]) == 0
}

/// The output gain in dB.
pub fn level_db(params: &[f32]) -> f32 {
    -24.0 + 36.0 * params[LEVEL].clamp(0.0, 1.0)
}

/// The gains of the two weights of the parallel mix for a balance knob value `bal` (0…1, the middle is both at 1/2).
pub fn balance_gains(bal: f32) -> [f32; 2] {
    let b = bal.clamp(0.0, 1.0);
    [1.0 - b, b]
}

/// The longest comb delay in samples at `sample_rate` (a 20 Hz cut-off).
fn max_delay(sample_rate: f32) -> usize {
    (sample_rate / CUTOFF_MIN) as usize + 8
}

fn db(re: f32, im: f32) -> f32 {
    10.0 * (re * re + im * im).max(1e-20).log10()
}

/// The curves the card draws, built once for a set of params: filter 1, filter 2 and the whole module (the parallel
/// mix against the dry signal), each with the Level on top, the cut-offs moved by `moves` (octaves, from
/// [`DualFilterState::moves`]; 0 shows the knobs' own setting). The filters' drive is not in them.
pub struct Curves {
    setups: [Setup; 2],
    gains: [f32; 2],
    mix: f32,
    level: f32,
    sample_rate: f32,
}

impl Curves {
    pub fn new(params: &[f32; PARAMS], moves: [f32; 2], sample_rate: f32) -> Self {
        let delay = max_delay(sample_rate) as f32;
        Self {
            setups: [0, 1].map(|which| setup_for(params, which, moves[which], sample_rate, delay)),
            gains: balance_gains(params[P_BAL]),
            mix: params[DRY_WET].clamp(0.0, 1.0),
            level: level_db(params),
            sample_rate,
        }
    }

    /// The gains in dB at `hz`: filter 1, filter 2 and the whole.
    pub fn at(&self, hz: f32) -> [f32; 3] {
        let f1 = self.setups[0].response(hz, self.sample_rate);
        let f2 = self.setups[1].response(hz, self.sample_rate);
        let g = self.gains;
        let wet = (g[0] * f1.0 + g[1] * f2.0, g[0] * f1.1 + g[1] * f2.1);
        let all = ((1.0 - self.mix) + self.mix * wet.0, self.mix * wet.1);
        [
            db(f1.0, f1.1) + self.level,
            db(f2.0, f2.1) + self.level,
            db(all.0, all.1) + self.level,
        ]
    }
}

/// [`Curves`] at one frequency.
pub fn curves_db(params: &[f32; PARAMS], moves: [f32; 2], hz: f32, sample_rate: f32) -> [f32; 3] {
    Curves::new(params, moves, sample_rate).at(hz)
}

/// Frames between two recalculations of the coefficients: the envelope, the key and the drift move the cut-off slowly
/// enough that a step of this size is not heard, and it keeps the trigonometry off the per-sample path.
const UPDATE_FRAMES: usize = 16;
/// How many octaves the envelope at full depth moves the cut-off.
pub const ENV_OCTAVES: f32 = 5.0;
/// How far Drift sways the cut-offs (octaves) and how fast (Hz) for filter 1 and filter 2.
pub const DRIFT_OCTAVES: f32 = 0.25;
const DRIFT_HZ: [f32; 2] = [0.13, 0.21];
/// The corner of Fat's low-end bypass (Hz).
const FAT_HZ: f32 = 140.0;

/// The Dual Filter's state: both filters on both channels, the envelope and the notes the host reported.
pub struct DualFilterState {
    sample_rate: f32,
    params: [f32; PARAMS],
    /// Per filter, what it is now.
    setups: [Setup; 2],
    /// Per channel, per filter, its memory.
    runs: [[Run; 2]; 2],
    /// The longest comb delay (samples).
    max_delay: f32,
    countdown: usize,
    /// The filter envelope (0…1), whether it is still rising, and whether a key is down.
    env: f32,
    attacking: bool,
    gate: bool,
    /// The envelope's state when the last key went up (the release's skew bends from it).
    released_from: f32,
    /// A key was struck since the last frame: the envelope starts over.
    hit: bool,
    /// The host's strike counter at the last report (none before the first), to tell a new strike from the same one.
    seen_hits: Option<u32>,
    /// The lowest key sounding, kept after release so that the tail follows the last note.
    key: f32,
    drift_phase: [f32; 2],
    fat: [f32; 2],
    /// Per filter, how many octaves the envelope, key and drift move its cut-off now, and whether it is off.
    moves: [f32; 2],
}

impl DualFilterState {
    pub fn new(params: &[f32], sample_rate: f32) -> Self {
        let mut state = Self {
            sample_rate,
            params: DEFAULTS,
            setups: [Setup::Off; 2],
            runs: std::array::from_fn(|_| {
                std::array::from_fn(|_| Run::new(max_delay(sample_rate)))
            }),
            max_delay: max_delay(sample_rate) as f32,
            countdown: 0,
            env: 0.0,
            attacking: false,
            released_from: 0.0,
            gate: false,
            hit: false,
            seen_hits: None,
            key: 60.0,
            drift_phase: [0.0, 1.7],
            fat: [0.0; 2],
            moves: [0.0; 2],
        };
        state.refresh(params, sample_rate);
        state
    }

    /// Takes the params (a copy: no allocation).
    pub fn refresh(&mut self, params: &[f32], sample_rate: f32) {
        self.sample_rate = sample_rate;
        for (i, slot) in self.params.iter_mut().enumerate() {
            *slot = params
                .get(i)
                .copied()
                .unwrap_or(DEFAULTS[i])
                .clamp(0.0, 1.0);
        }
        self.countdown = 0;
    }

    pub fn reset(&mut self) {
        self.runs.iter_mut().flatten().for_each(Run::reset);
        self.fat = [0.0; 2];
        self.moves = [0.0; 2];
        (self.env, self.attacking, self.gate, self.hit) = (0.0, false, false, false);
        self.released_from = 0.0;
        self.seen_hits = None;
    }

    /// The host's report of the keys at the filter's channel for its next block: a bit per key sounding (`sounding`) and
    /// the host's running count of strikes (a change is a new strike). Key tracking follows the lowest key; the
    /// envelope starts at a strike and releases when no key is down.
    pub fn set_notes(&mut self, sounding: u128, hits: u32) {
        let hit = self.seen_hits.is_some_and(|seen| seen != hits);
        self.seen_hits = Some(hits);
        if self.gate && sounding == 0 {
            self.released_from = self.env;
        }
        self.gate = sounding != 0;
        self.hit |= hit && self.gate;
        if sounding != 0 {
            self.key = sounding.trailing_zeros() as f32;
        }
    }

    /// How many octaves the cut-offs are moved now, per filter (the card's picture follows them).
    pub fn moves(&self) -> [f32; 2] {
        self.moves
    }

    /// The coefficients for the next [`UPDATE_FRAMES`] frames: the knobs' cut-offs moved by envelope, key and drift.
    fn update(&mut self) {
        let sr = self.sample_rate;
        let p = self.params;
        let level = crate::wavetable_osc::shaped_level(
            self.env,
            self.attacking,
            self.gate,
            self.released_from,
            p[SUSTAIN],
            [p[ATTACK_SKEW], p[DECAY_SKEW], p[RELEASE_SKEW]],
        );
        let env_oct = (p[ENV_AMOUNT] * 2.0 - 1.0) * ENV_OCTAVES * level;
        let key_oct = (self.key - 60.0) / 12.0 * p[KEY];
        let drift = p[DRIFT] * DRIFT_OCTAVES;
        for which in 0..2 {
            let octaves = env_oct + key_oct + drift * self.drift_phase[which].sin();
            self.moves[which] = octaves;
            self.setups[which] = setup_for(&p, which, octaves, sr, self.max_delay);
        }
    }

    /// One frame: drive, both filters in parallel, balance, Fat, Pan, dry/wet and Level.
    pub fn process_frame(&mut self, l: f32, r: f32) -> (f32, f32) {
        if self.countdown == 0 {
            self.update();
            self.countdown = UPDATE_FRAMES;
        }
        self.countdown -= 1;
        self.step_envelope();
        let p = &self.params;
        let drive = [p[DRIVE], p[DRIVE2]];
        let gains = balance_gains(p[P_BAL]);
        let fat = p[FAT] * 0.9;
        let fat_coef = 1.0 - (-2.0 * PI * FAT_HZ / self.sample_rate).exp();
        let mut wet = [0.0_f32; 2];
        for (c, x) in [l, r].into_iter().enumerate() {
            let mut mix = 0.0;
            for (which, gain) in gains.iter().enumerate() {
                // A filter the balance leaves out costs nothing; its memory is cleared so that it starts clean.
                if *gain == 0.0 {
                    self.runs[c][which].clear();
                    continue;
                }
                let d = if self.setups[which] == Setup::Off {
                    0.0
                } else {
                    drive[which]
                };
                let g = 1.0 + d * 9.0;
                let mut y = if d > 0.001 {
                    (x * g).tanh() / g.sqrt()
                } else {
                    x
                };
                y = self.runs[c][which].process(&self.setups[which], y);
                mix += gain * y;
            }
            self.fat[c] = crate::biquad::flush(self.fat[c] + fat_coef * (x - self.fat[c]));
            wet[c] = mix + fat * self.fat[c];
        }
        // Pan the wet signal (equal power, 1 at the middle).
        let theta = p[PAN] * 0.5 * PI;
        let (pl, pr) = (
            std::f32::consts::SQRT_2 * theta.cos().clamp(0.0, 1.0),
            std::f32::consts::SQRT_2 * theta.sin().clamp(0.0, 1.0),
        );
        let mixv = p[DRY_WET];
        let level = 10.0_f32.powf(level_db(p) / 20.0);
        (
            (l * (1.0 - mixv) + wet[0] * pl * mixv) * level,
            (r * (1.0 - mixv) + wet[1] * pr * mixv) * level,
        )
    }

    fn step_envelope(&mut self) {
        let sr = self.sample_rate;
        let secs = |v: f32| crate::wavetable_osc::envelope_seconds(v) * sr;
        if self.hit {
            self.hit = false;
            self.attacking = true;
        }
        self.env = if !self.gate {
            self.attacking = false;
            (self.env - 1.0 / secs(self.params[RELEASE])).max(0.0)
        } else if self.attacking {
            let rising = self.env + 1.0 / secs(self.params[ATTACK]);
            self.attacking = rising < 1.0;
            rising.min(1.0)
        } else {
            let sustain = self.params[SUSTAIN];
            let rate = (4.6 / secs(self.params[DECAY])).min(1.0);
            self.env + (sustain - self.env) * rate
        };
        for (phase, hz) in self.drift_phase.iter_mut().zip(DRIFT_HZ) {
            *phase += 2.0 * PI * hz / sr;
            if *phase > 2.0 * PI {
                *phase -= 2.0 * PI;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SR: f32 = 48_000.0;

    #[test]
    fn a_low_pass_passes_the_bass_and_cuts_the_treble() {
        let c = Coefs::new(0, 1000.0, 0.707, 0.0, SR);
        assert!(c.magnitude_db(50.0, SR).abs() < 0.1);
        assert!(c.magnitude_db(1000.0, SR) < -2.5 && c.magnitude_db(1000.0, SR) > -3.5);
        assert!(c.magnitude_db(8000.0, SR) < -30.0);
    }

    #[test]
    fn a_high_pass_is_the_mirror_and_a_notch_has_a_hole() {
        let hp = Coefs::new(1, 1000.0, 0.707, 0.0, SR);
        assert!(hp.magnitude_db(8000.0, SR).abs() < 0.2);
        assert!(hp.magnitude_db(100.0, SR) < -30.0);
        let notch = Coefs::new(3, 1000.0, 2.0, 0.0, SR);
        assert!(notch.magnitude_db(1000.0, SR) < -40.0);
        assert!(notch.magnitude_db(100.0, SR).abs() < 0.5);
    }

    #[test]
    fn a_peak_has_its_gain_at_the_centre_and_a_tilt_turns_about_it() {
        let peak = Coefs::new(4, 1000.0, 1.0, 12.0, SR);
        assert!((peak.magnitude_db(1000.0, SR) - 12.0).abs() < 0.2);
        let tilt = Coefs::new(5, 1000.0, 0.707, 12.0, SR);
        assert!(tilt.magnitude_db(60.0, SR) > 4.5);
        assert!(tilt.magnitude_db(16_000.0, SR) < -4.5);
    }

    #[test]
    fn the_defaults_are_a_plain_low_pass_pair() {
        assert!(DEFAULTS.iter().all(|v| (0.0..=1.0).contains(v)));
        // Filter 1 a low pass, filter 2 off, all the balance on filter 1.
        assert_eq!(type_of(DEFAULTS[TYPE1]), 1);
        assert!(is_off(&DEFAULTS, 1) && !is_off(&DEFAULTS, 0));
        assert_eq!(balance_gains(DEFAULTS[P_BAL]), [1.0, 0.0]);
        assert_eq!(link_of(DEFAULTS[LINK]), 0);
        assert!((cutoff_hz(DEFAULTS[CUTOFF]) - 1000.0).abs() < 20.0);
        assert_eq!(cutoff_of(&DEFAULTS, 1), cutoff_of(&DEFAULTS, 0));
    }

    #[test]
    fn the_curves_match_the_math_and_the_mix_follows_balance_and_wet() {
        let mut p = DEFAULTS;
        p[TYPE2] = 2.0 / 13.0;
        // Balance fully on filter 1: the whole is filter 1.
        p[P_BAL] = 0.0;
        let c = curves_db(&p, [0.0; 2], 4000.0, SR);
        assert!((c[0] - c[2]).abs() < 0.01, "{c:?}");
        let direct = filter_for(&p, 0, SR)[0].magnitude_db(4000.0, SR);
        assert!(
            filter_for(&p, 0, SR)[1] == Coefs::THROUGH,
            "the default is the 12 dB slope"
        );
        assert!((c[0] - direct).abs() < 0.01);
        // Dry only: no filter at all.
        p[DRY_WET] = 0.0;
        assert!(curves_db(&p, [0.0; 2], 4000.0, SR)[2].abs() < 0.01);
    }

    #[test]
    fn offset_and_independent_move_filter_two() {
        let mut p = DEFAULTS;
        p[LINK] = 0.5;
        p[OFFSET] = 1.0;
        assert!(cutoff_of(&p, 1) > cutoff_of(&p, 0) * 8.0);
        p[LINK] = 1.0;
        p[CUTOFF2] = 0.0;
        assert!((cutoff_of(&p, 1) - CUTOFF_MIN).abs() < 1e-3);
        assert_eq!(cutoff_of(&p, 0), cutoff_hz(p[CUTOFF]));
    }

    /// The RMS of a sine at `hz` after `state` has settled.
    fn gain_at(state: &mut DualFilterState, hz: f32) -> f32 {
        let (mut sum_in, mut sum_out) = (0.0f64, 0.0f64);
        for n in 0..24_000 {
            let x = (std::f32::consts::TAU * hz * n as f32 / SR).sin() * 0.5;
            let (l, _) = state.process_frame(x, x);
            if n >= 12_000 {
                sum_in += f64::from(x * x);
                sum_out += f64::from(l * l);
            }
        }
        (sum_out / sum_in).sqrt() as f32
    }

    #[test]
    fn the_default_low_pass_cuts_8_khz_and_passes_100_hz() {
        let mut state = DualFilterState::new(&DEFAULTS, SR);
        let low = gain_at(&mut state, 100.0);
        let mut state = DualFilterState::new(&DEFAULTS, SR);
        let high = gain_at(&mut state, 8000.0);
        assert!(low > 0.3, "bass level {low}");
        assert!(high < low * 0.1, "treble {high} vs bass {low}");
    }

    #[test]
    fn every_type_stays_finite_at_the_extremes() {
        for kind in 0..TYPES.len() {
            let mut params = DEFAULTS;
            params[TYPE1] = kind as f32 / 13.0;
            params[TYPE2] = kind as f32 / 13.0;
            params[P_BAL] = 0.5;
            params[RES2] = 1.0;
            params[DRIVE2] = 1.0;
            params[RES] = 1.0;
            params[DRIVE] = 1.0;
            params[FAT] = 1.0;
            params[KEY] = 1.0;
            params[ENV_AMOUNT] = 1.0;
            let mut state = DualFilterState::new(&params, SR);
            state.set_notes(1 << 100, 1);
            state.set_notes(1 << 100, 2);
            for cutoff in [0.0, 0.5, 1.0] {
                params[CUTOFF] = cutoff;
                state.refresh(&params, SR);
                for n in 0..4_000 {
                    let x = if n % 97 == 0 { 1.0 } else { -0.3 };
                    let (l, r) = state.process_frame(x, -x);
                    assert!(
                        l.is_finite() && r.is_finite(),
                        "type {kind} cutoff {cutoff}"
                    );
                    assert!(l.abs() < 50.0 && r.abs() < 50.0, "blow-up {l} {r}");
                }
            }
        }
    }

    #[test]
    fn a_dry_mix_passes_the_input_through() {
        let mut params = DEFAULTS;
        params[DRY_WET] = 0.0;
        let mut a = DualFilterState::new(&params, SR);
        let mut b = DualFilterState::new(&params, SR);
        params[CUTOFF] = 0.1;
        b.refresh(&params, SR);
        for n in 0..2_000 {
            let x = (n as f32 * 0.05).sin() * 0.4;
            assert_eq!(a.process_frame(x, x), b.process_frame(x, x));
        }
    }

    #[test]
    fn a_strike_opens_the_cut_off_with_the_envelope() {
        let mut params = DEFAULTS;
        params[CUTOFF] = 0.3;
        params[ENV_AMOUNT] = 1.0;
        let mut quiet = DualFilterState::new(&params, SR);
        let mut struck = DualFilterState::new(&params, SR);
        struck.set_notes(1 << 60, 0);
        struck.set_notes(1 << 60, 1);
        let plain = gain_at(&mut quiet, 3000.0);
        let opened = gain_at(&mut struck, 3000.0);
        assert!(opened > plain * 1.5, "{opened} vs {plain}");
    }

    #[test]
    fn key_tracking_raises_the_cut_off_for_high_keys() {
        let mut params = DEFAULTS;
        params[CUTOFF] = 0.3;
        params[KEY] = 1.0;
        let mut low = DualFilterState::new(&params, SR);
        let mut high = DualFilterState::new(&params, SR);
        low.set_notes(1 << 24, 0);
        high.set_notes(1 << 100, 0);
        let (a, b) = (gain_at(&mut low, 3000.0), gain_at(&mut high, 3000.0));
        assert!(b > a * 1.5, "{b} vs {a}");
    }

    #[test]
    fn off_passes_the_signal_and_is_not_drawn() {
        let mut p = DEFAULTS;
        p[TYPE1] = 0.0;
        assert_eq!(filter_for(&p, 0, SR), [Coefs::THROUGH; 2]);
        let c = curves_db(&p, [0.0; 2], 4000.0, SR);
        assert!(c[0].abs() < 0.001, "{c:?}");
    }

    #[test]
    fn a_band_pass_peaks_above_zero_with_resonance() {
        let mut p = DEFAULTS;
        p[TYPE1] = 3.0 / 13.0;
        p[RES] = 1.0;
        let hz = cutoff_of(&p, 0);
        let c = curves_db(&p, [0.0; 2], hz, SR);
        assert!(c[0] > 12.0, "peak {} dB", c[0]);
        p[RES] = 0.0;
        assert!(curves_db(&p, [0.0; 2], hz, SR)[0] < 1.0);
    }

    #[test]
    fn the_level_lifts_the_curves_and_the_moves_shift_the_cut_off() {
        let mut p = DEFAULTS;
        let flat = curves_db(&p, [0.0; 2], 100.0, SR);
        p[LEVEL] = 1.0;
        let lifted = curves_db(&p, [0.0; 2], 100.0, SR);
        assert!(
            (lifted[0] - flat[0] - 12.0).abs() < 0.01,
            "{flat:?} {lifted:?}"
        );
        let p = DEFAULTS;
        let shut = curves_db(&p, [0.0; 2], 4000.0, SR)[0];
        let open = curves_db(&p, [2.0, 0.0], 4000.0, SR)[0];
        assert!(open > shut + 10.0, "{shut} {open}");
    }

    #[test]
    fn a_strike_is_published_as_a_move() {
        let mut params = DEFAULTS;
        params[ENV_AMOUNT] = 1.0;
        let mut state = DualFilterState::new(&params, SR);
        state.set_notes(1 << 60, 0);
        state.set_notes(1 << 60, 1);
        for _ in 0..4_800 {
            state.process_frame(0.1, 0.1);
        }
        assert!(state.moves()[0] > 1.0, "{:?}", state.moves());
    }
}
