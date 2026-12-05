//! The Dual Filter: two filters in parallel on the same stereo signal, mixed by a balance and then against the dry
//! signal. A rack effect (type 1013) for the modular rack; the card follows the Wavetable Osc's layout.
//!
//! Stage 1 has the classic types (low pass, high pass, band pass, notch, peak, tilt); the analog models, the comb /
//! formant / resonator types and the filter table follow in later stages and take their slots in the type menus.
//!
//! This file holds the module's params and the filter math. The card's picture reads the same formulas
//! ([`Coefs::magnitude_db`]) as the audio does, so what is drawn is what is heard.

use std::f32::consts::PI;

/// The module's type id (the next after the FM Mod's 1012).
pub const DUAL_FILTER: u16 = 1013;

/// Params: Enable, the two type menus, then the knobs, the header fields and the envelope.
pub const PARAMS: usize = 22;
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

/// The type menu (the same for both filters), in the engine's order.
pub const TYPES: [&str; 6] = ["LP", "HP", "BP", "Notch", "Peak", "Tilt"];

/// The Link menu: both filters follow one cut-off, filter 2 follows it at an offset, or each has its own (Independent:
/// filter 2's cut-off is the Offset field's alone, in octaves from the middle).
pub const LINKS: [&str; 3] = ["Linked", "Offset", "Independent"];

/// The cut-off range in Hz (an exponential knob).
pub const CUTOFF_MIN: f32 = 20.0;
pub const CUTOFF_MAX: f32 = 20_000.0;

/// What the params start at: both filters low pass, cut-off 1 kHz, a little resonance, no drive, full wet.
pub const DEFAULTS: [f32; PARAMS] = [
    1.0, 0.0, 0.0, 0.566, 0.2, 0.0, 0.0, 0.5, 0.0, 0.0, 1.0, 0.0, 0.5, 0.0, 0.5, 0.5, 0.0, 0.0,
    0.5, 0.5, 0.3, 0.666_667,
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
        _ => CUTOFF_MIN * (CUTOFF_MAX / CUTOFF_MIN).powf((params[OFFSET]).clamp(0.0, 1.0)),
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

    /// The coefficients of type `kind` (an index of [`TYPES`]) at `hz`, with `q` and `gain_db` (peak and tilt only).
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
            2 => (alpha, 0.0, -alpha, 1.0 + alpha, -2.0 * cos, 1.0 - alpha),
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

/// The coefficients of filter `which` (0 or 1) for `params`, with the extra knob `var` as it applies to the type.
/// A low or high pass is 12 dB per octave below half of `var` and two stages in a row (24 dB) from there on, a band pass
/// or notch takes `var` as its narrowness, a peak or tilt as its boost (0 to 24 dB, 0 changing nothing).
pub fn filter_for(params: &[f32], which: usize, sample_rate: f32) -> [Coefs; 2] {
    let kind = type_of(params[if which == 0 { TYPE1 } else { TYPE2 }]);
    let var = params[if which == 0 { VAR1 } else { VAR2 }];
    let hz = cutoff_of(params, which);
    let q = q_of(params[RES]);
    match kind {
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
            // The resonance sets the width (a higher Q is narrower); `var` narrows it up to four times more.
            [
                Coefs::new(kind, hz, q * (1.0 + var * 3.0), 0.0, sample_rate),
                Coefs::THROUGH,
            ]
        }
        _ => [
            Coefs::new(kind, hz, q.min(4.0), var * 24.0, sample_rate),
            Coefs::THROUGH,
        ],
    }
}

/// The gains of the two weights of the parallel mix for a balance knob value `bal` (0…1, the middle is both at 1/2).
pub fn balance_gains(bal: f32) -> [f32; 2] {
    let b = bal.clamp(0.0, 1.0);
    [1.0 - b, b]
}

/// The complex gain of one filter (its two stages) at `hz`.
fn filter_response(params: &[f32], which: usize, hz: f32, sample_rate: f32) -> (f32, f32) {
    let mut acc = (1.0, 0.0);
    for c in filter_for(params, which, sample_rate) {
        let r = c.response(hz, sample_rate);
        acc = (acc.0 * r.0 - acc.1 * r.1, acc.0 * r.1 + acc.1 * r.0);
    }
    acc
}

fn db(re: f32, im: f32) -> f32 {
    10.0 * (re * re + im * im).max(1e-20).log10()
}

/// What the card draws at `hz`, in dB: filter 1, filter 2 and the whole module (the parallel mix against the dry
/// signal). The filters' drive and the key and envelope moves are not in it: it shows the knobs' own setting.
pub fn curves_db(params: &[f32], hz: f32, sample_rate: f32) -> [f32; 3] {
    let f1 = filter_response(params, 0, hz, sample_rate);
    let f2 = filter_response(params, 1, hz, sample_rate);
    let g = balance_gains(params[P_BAL]);
    let wet = (g[0] * f1.0 + g[1] * f2.0, g[0] * f1.1 + g[1] * f2.1);
    let mix = params[DRY_WET].clamp(0.0, 1.0);
    let all = ((1.0 - mix) + mix * wet.0, mix * wet.1);
    [db(f1.0, f1.1), db(f2.0, f2.1), db(all.0, all.1)]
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
        assert_eq!(type_of(DEFAULTS[TYPE1]), 0);
        assert_eq!(link_of(DEFAULTS[LINK]), 0);
        assert!((cutoff_hz(DEFAULTS[CUTOFF]) - 1000.0).abs() < 20.0);
        assert_eq!(cutoff_of(&DEFAULTS, 1), cutoff_of(&DEFAULTS, 0));
    }

    #[test]
    fn the_curves_match_the_math_and_the_mix_follows_balance_and_wet() {
        let mut p = DEFAULTS;
        p[TYPE2] = 1.0 / 5.0;
        // Balance fully on filter 1: the whole is filter 1.
        p[P_BAL] = 0.0;
        let c = curves_db(&p, 4000.0, SR);
        assert!((c[0] - c[2]).abs() < 0.01, "{c:?}");
        let direct = filter_for(&p, 0, SR)[0].magnitude_db(4000.0, SR);
        assert!(
            filter_for(&p, 0, SR)[1] == Coefs::THROUGH,
            "the default is the 12 dB slope"
        );
        assert!((c[0] - direct).abs() < 0.01);
        // Dry only: no filter at all.
        p[DRY_WET] = 0.0;
        assert!(curves_db(&p, 4000.0, SR)[2].abs() < 0.01);
    }

    #[test]
    fn offset_and_independent_move_filter_two() {
        let mut p = DEFAULTS;
        p[LINK] = 0.5;
        p[OFFSET] = 1.0;
        assert!(cutoff_of(&p, 1) > cutoff_of(&p, 0) * 8.0);
        p[LINK] = 1.0;
        p[OFFSET] = 0.0;
        assert!((cutoff_of(&p, 1) - CUTOFF_MIN).abs() < 1e-3);
        assert_eq!(cutoff_of(&p, 0), cutoff_hz(p[CUTOFF]));
    }
}
