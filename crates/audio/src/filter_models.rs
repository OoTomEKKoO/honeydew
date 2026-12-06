//! The Dual Filter's filter models beyond the plain biquads: the analog models (a Moog-style ladder, a diode ladder, a
//! Sallen-Key and a state variable filter with drive) and the comb, formant and resonator types.
//!
//! A filter is one [`Setup`] (what its coefficients are now) run by one [`Run`] per channel (its memory). The card's
//! picture reads [`Setup::response`], the same numbers the audio runs on: what is drawn is what is heard, as far as a
//! linear picture can show the saturation of the analog models.
//!
//! Nothing here allocates while it runs: the comb's delay line is made with the [`Run`].

use std::f32::consts::PI;

use crate::biquad::flush;
use crate::dual_filter::Coefs;

/// The menu indices of the models (after Off, LP, HP, BP, Notch, Peak and Tilt, which the biquads in `dual_filter` run).
pub const LADDER: usize = 7;
pub const DIODE: usize = 8;
pub const SALLEN_KEY: usize = 9;
pub const SVF: usize = 10;
pub const COMB: usize = 11;
pub const FORMANT: usize = 12;
pub const RESONATOR: usize = 13;

/// The names the type menu shows for them, in order.
pub const NAMES: [&str; 7] = [
    "Ladder",
    "Diode",
    "Sallen-Key",
    "SVF",
    "Comb",
    "Formant",
    "Resonator",
];

/// How hard the models' inputs are squeezed (a soft clip that leaves small signals alone).
const INPUT_CLIP: f32 = 0.7;
/// The most the resonance feedback of a comb takes.
const COMB_FEEDBACK: f32 = 0.97;
/// How fast a comb's delay follows its cut-off (a fraction of the distance per sample): a moving cut-off glides.
const DELAY_GLIDE: f32 = 0.002;

type Complex = (f32, f32);

fn mul(a: Complex, b: Complex) -> Complex {
    (a.0 * b.0 - a.1 * b.1, a.0 * b.1 + a.1 * b.0)
}

fn add(a: Complex, b: Complex) -> Complex {
    (a.0 + b.0, a.1 + b.1)
}

fn div(a: Complex, b: Complex) -> Complex {
    let d = (b.0 * b.0 + b.1 * b.1).max(1e-20);
    ((a.0 * b.0 + a.1 * b.1) / d, (a.1 * b.0 - a.0 * b.1) / d)
}

/// One biquad stage's memory (transposed direct form II).
#[derive(Clone, Copy, Default)]
pub(crate) struct Stage {
    z1: f32,
    z2: f32,
}

impl Stage {
    #[inline]
    pub(crate) fn run(&mut self, c: &Coefs, x: f32) -> f32 {
        let y = c.b0 * x + self.z1;
        self.z1 = flush(c.b1 * x - c.a1 * y + self.z2);
        self.z2 = flush(c.b2 * x - c.a2 * y);
        y
    }
}

/// What one filter is now: its type's coefficients at the cut-off as the knobs, the envelope, the key and the drift
/// leave it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Setup {
    /// Off: everything passes.
    Off,
    /// Up to two biquads in a row (the classic types).
    Series([Coefs; 2]),
    /// A four-pole ladder: `big_g` is the pole's gain (g/(1+g)), `k` the resonance feedback, `taps` the weights of the
    /// four poles' outputs (the slope), and `diode` makes the clip lopsided.
    Ladder {
        cutoff: f32,
        big_g: f32,
        k: f32,
        taps: [f32; 4],
        diode: bool,
    },
    /// A two-pole state variable filter: `g` the integrator gain, `r2` the damping (1/Q), `mix` the weights of its
    /// low, band and high pass outputs and `sat` how hard its memory is clipped.
    TwoPole {
        cutoff: f32,
        g: f32,
        r2: f32,
        mix: [f32; 3],
        sat: f32,
    },
    /// A feedback comb: the delay in samples, the feedback (negative for notches) and the gain that keeps the level.
    Comb { delay: f32, fb: f32, gain: f32 },
    /// Band passes in parallel (a formant filter's three, a resonator's four) with their weights; a weight of 0 is unused.
    Parallel {
        bands: [Coefs; 4],
        weights: [f32; 4],
    },
}

impl Setup {
    /// The complex gain at `hz`.
    pub fn response(&self, hz: f32, sample_rate: f32) -> (f32, f32) {
        match self {
            Self::Off => (1.0, 0.0),
            Self::Series(stages) => stages
                .iter()
                .fold((1.0, 0.0), |acc, c| mul(acc, c.response(hz, sample_rate))),
            Self::Ladder {
                cutoff, k, taps, ..
            } => {
                let a = (1.0, hz / cutoff);
                let mut pole = a;
                let mut sum = (0.0, 0.0);
                for tap in taps {
                    sum = add(sum, mul((*tap, 0.0), div((1.0, 0.0), pole)));
                    pole = mul(pole, a);
                }
                // `pole` is now A^5: the four poles are A^4.
                let a2 = mul(a, a);
                let a4 = mul(a2, a2);
                let feedback = div((1.0, 0.0), add((1.0, 0.0), div((*k, 0.0), a4)));
                mul(sum, feedback)
            }
            Self::TwoPole {
                cutoff, r2, mix, ..
            } => {
                let x = hz / cutoff;
                let s2 = (-x * x, 0.0);
                let den = (1.0 + s2.0, r2 * x);
                let low = div((1.0, 0.0), den);
                let band = div((0.0, r2 * x), den);
                let high = div(s2, den);
                add(
                    add(mul((mix[0], 0.0), low), mul((mix[1], 0.0), band)),
                    mul((mix[2], 0.0), high),
                )
            }
            Self::Comb { delay, fb, gain } => {
                let phase = -2.0 * PI * hz * delay / sample_rate;
                let den = (1.0 - fb * phase.cos(), -fb * phase.sin());
                div((*gain, 0.0), den)
            }
            Self::Parallel { bands, weights } => {
                let mut sum = (0.0, 0.0);
                for (band, w) in bands.iter().zip(weights) {
                    if *w != 0.0 {
                        sum = add(sum, mul((*w, 0.0), band.response(hz, sample_rate)));
                    }
                }
                sum
            }
        }
    }
}

/// The soft clip of an input: `tanh` scaled so that small signals pass at gain 1.
fn clip(x: f32) -> f32 {
    (x * INPUT_CLIP).tanh() / INPUT_CLIP
}

/// The diode ladder's lopsided clip: a little harder on the negative half.
fn clip_diode(x: f32) -> f32 {
    if x >= 0.0 {
        clip(x)
    } else {
        (0.75 * x * INPUT_CLIP).tanh() / (0.75 * INPUT_CLIP)
    }
}

/// One channel of one filter: the memory every [`Setup`] needs.
#[derive(Clone)]
pub struct Run {
    stages: [Stage; 4],
    ladder: [f32; 4],
    pole: [f32; 2],
    line: Vec<f32>,
    at: usize,
    delay_now: f32,
}

impl Run {
    /// A filter whose comb can delay up to `max_delay` samples.
    pub fn new(max_delay: usize) -> Self {
        Self {
            stages: [Stage::default(); 4],
            ladder: [0.0; 4],
            pole: [0.0; 2],
            line: vec![0.0; max_delay.max(8)],
            at: 0,
            delay_now: 0.0,
        }
    }

    pub fn reset(&mut self) {
        self.stages = [Stage::default(); 4];
        self.ladder = [0.0; 4];
        self.pole = [0.0; 2];
        self.line.fill(0.0);
        self.delay_now = 0.0;
    }

    /// The memory of the stages only (a filter that the balance leaves out starts clean when it comes back).
    pub fn clear(&mut self) {
        self.stages = [Stage::default(); 4];
        self.ladder = [0.0; 4];
        self.pole = [0.0; 2];
    }

    /// One sample through `setup`.
    #[inline]
    pub fn process(&mut self, setup: &Setup, x: f32) -> f32 {
        match setup {
            Setup::Off => x,
            Setup::Series(coefs) => {
                let mut y = x;
                for (stage, c) in self.stages.iter_mut().zip(coefs) {
                    y = stage.run(c, y);
                }
                y
            }
            Setup::Ladder {
                big_g,
                k,
                taps,
                diode,
                ..
            } => {
                let g = *big_g;
                let [s1, s2, s3, s4] = self.ladder;
                let g2 = g * g;
                // The pole chain's memory seen at the output, so that the feedback is solved without a delay.
                let memory = (1.0 - g) * (g2 * g * s1 + g2 * s2 + g * s3 + s4);
                let u = (x - k * memory) / (1.0 + k * g2 * g2);
                let u = if *diode { clip_diode(u) } else { clip(u) };
                let v1 = (u - s1) * g;
                let y1 = v1 + s1;
                let v2 = (y1 - s2) * g;
                let y2 = v2 + s2;
                let v3 = (y2 - s3) * g;
                let y3 = v3 + s3;
                let v4 = (y3 - s4) * g;
                let y4 = v4 + s4;
                self.ladder = [
                    flush(y1 + v1),
                    flush(y2 + v2),
                    flush(y3 + v3),
                    flush(y4 + v4),
                ];
                taps[0] * y1 + taps[1] * y2 + taps[2] * y3 + taps[3] * y4
            }
            Setup::TwoPole {
                g, r2, mix, sat, ..
            } => {
                let [s1, s2] = self.pole;
                let high = (x - (r2 + g) * s1 - s2) / (1.0 + r2 * g + g * g);
                let band = g * high + s1;
                let low = g * band + s2;
                let squeeze = 1.0 + 2.0 * sat;
                let next1 = g * high + band;
                self.pole = [
                    flush((next1 * squeeze).tanh() / squeeze),
                    flush(g * band + low),
                ];
                mix[0] * low + mix[1] * r2 * band + mix[2] * high
            }
            Setup::Comb { delay, fb, gain } => {
                let n = self.line.len();
                let target = delay.min((n - 2) as f32);
                self.delay_now += (target - self.delay_now) * DELAY_GLIDE;
                let whole = self.delay_now.floor() as usize;
                let frac = self.delay_now - whole as f32;
                let near = self.line[(self.at + n - whole % n) % n];
                let far = self.line[(self.at + n - (whole + 1) % n) % n];
                let echo = near + (far - near) * frac;
                let y = (x + fb * echo).clamp(-16.0, 16.0);
                self.line[self.at] = flush(y);
                self.at = (self.at + 1) % n;
                y * gain
            }
            Setup::Parallel { bands, weights } => {
                let mut y = 0.0;
                for ((stage, c), w) in self.stages.iter_mut().zip(bands).zip(weights) {
                    if *w != 0.0 {
                        y += w * stage.run(c, x);
                    }
                }
                y
            }
        }
    }
}

/// The five vowels a formant filter morphs through (a, e, i, o, u): the first three formants in Hz.
const VOWELS: [[f32; 3]; 5] = [
    [800.0, 1150.0, 2900.0],
    [400.0, 1600.0, 2700.0],
    [350.0, 1700.0, 2700.0],
    [450.0, 800.0, 2830.0],
    [325.0, 700.0, 2530.0],
];
/// The weights of the three formants (the first carries the vowel).
const FORMANT_WEIGHTS: [f32; 3] = [1.6, 0.9, 0.5];

/// The setup of model `menu` (one of [`LADDER`] … [`RESONATOR`]) at `hz`, with the resonance knob `res` and the type's
/// extra knob `var` (both 0…1): the ladders' var is the slope (0 = four poles), the Sallen-Key's the morph from low to
/// high pass, the SVF's low → band → high pass, the comb's the feedback's sign, the formant's the vowel, the
/// resonator's how far its partials are stretched. `max_delay` is the comb's longest delay in samples.
pub fn build(menu: usize, hz: f32, res: f32, var: f32, sample_rate: f32, max_delay: f32) -> Setup {
    let hz = hz.clamp(20.0, sample_rate * 0.45);
    let res = res.clamp(0.0, 1.0);
    let var = var.clamp(0.0, 1.0);
    let g = (PI * hz / sample_rate).tan();
    match menu {
        LADDER | DIODE => {
            // The tap position: 0 = the fourth pole, 3 = the first, with the two nearest taps sharing it.
            let position = (1.0 - var) * 3.0;
            let taps = std::array::from_fn(|i| (1.0 - (i as f32 - position).abs()).max(0.0));
            Setup::Ladder {
                cutoff: hz,
                big_g: g / (1.0 + g),
                k: res * if menu == DIODE { 3.4 } else { 4.0 },
                taps,
                diode: menu == DIODE,
            }
        }
        SALLEN_KEY => Setup::TwoPole {
            cutoff: hz,
            g,
            r2: 1.0 / (0.55 + 9.0 * res * res),
            mix: [1.0 - var, 0.0, var],
            sat: 0.8,
        },
        SVF => {
            let (low, band, high) = if var < 0.5 {
                (1.0 - 2.0 * var, 2.0 * var, 0.0)
            } else {
                (0.0, 2.0 - 2.0 * var, 2.0 * var - 1.0)
            };
            Setup::TwoPole {
                cutoff: hz,
                g,
                r2: 1.0 / (0.5 * 24.0_f32.powf(res)),
                mix: [low, band, high],
                sat: 0.2,
            }
        }
        COMB => {
            let fb = res * COMB_FEEDBACK * if var >= 0.5 { -1.0 } else { 1.0 };
            Setup::Comb {
                delay: (sample_rate / hz).clamp(2.0, (max_delay - 2.0).max(2.0)),
                fb,
                gain: (1.0 - fb * fb).sqrt(),
            }
        }
        FORMANT => {
            // The cut-off shifts the whole vowel (a quarter of its octaves, so that the knob's travel stays musical).
            let shift = (hz / 1000.0).powf(0.25).clamp(0.5, 2.0);
            let at = var * (VOWELS.len() - 1) as f32;
            let (a, b) = (
                at.floor() as usize,
                (at.floor() as usize + 1).min(VOWELS.len() - 1),
            );
            let t = at - at.floor();
            let q_base = 4.0 + res * 20.0;
            let band = |i: usize| {
                let f = (VOWELS[a][i] + (VOWELS[b][i] - VOWELS[a][i]) * t) * shift;
                Coefs::new(
                    2,
                    f,
                    q_base * (f / 1000.0).sqrt().max(0.5),
                    0.0,
                    sample_rate,
                )
            };
            Setup::Parallel {
                bands: [band(0), band(1), band(2), Coefs::THROUGH],
                weights: [
                    FORMANT_WEIGHTS[0],
                    FORMANT_WEIGHTS[1],
                    FORMANT_WEIGHTS[2],
                    0.0,
                ],
            }
        }
        _ => {
            // Resonator: four band passes at the cut-off and its stretched partials.
            let q = 8.0 + res * 60.0;
            let stretch = 1.0 + 0.5 * var;
            let band = |k: usize| {
                let f = (hz * ((k + 1) as f32).powf(stretch)).min(sample_rate * 0.45);
                Coefs::new(2, f, q, 0.0, sample_rate)
            };
            Setup::Parallel {
                bands: [band(0), band(1), band(2), band(3)],
                weights: [1.0, 0.8, 0.6, 0.45],
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SR: f32 = 48_000.0;

    fn db(setup: &Setup, hz: f32) -> f32 {
        let (re, im) = setup.response(hz, SR);
        10.0 * (re * re + im * im).max(1e-20).log10()
    }

    /// The RMS gain of `setup` on a sine at `hz` once settled.
    fn measured(setup: &Setup, hz: f32) -> f32 {
        let mut run = Run::new(2500);
        let (mut sum_in, mut sum_out) = (0.0f64, 0.0f64);
        for n in 0..48_000 {
            let x = (std::f32::consts::TAU * hz * n as f32 / SR).sin() * 0.02;
            let y = run.process(setup, x);
            if n >= 24_000 {
                sum_in += f64::from(x * x);
                sum_out += f64::from(y * y);
            }
        }
        (sum_out / sum_in).sqrt() as f32
    }

    #[test]
    fn the_ladder_is_a_four_pole_low_pass_that_rings_with_resonance() {
        let plain = build(LADDER, 1000.0, 0.0, 0.0, SR, 2400.0);
        assert!(db(&plain, 100.0).abs() < 0.2);
        // 24 dB per octave: two octaves up, about -48 dB (and the corner at -6 dB, four poles at 1/sqrt(2) each... -12).
        assert!(db(&plain, 4000.0) < -40.0, "{}", db(&plain, 4000.0));
        let ringing = build(LADDER, 1000.0, 0.9, 0.0, SR, 2400.0);
        assert!(db(&ringing, 1000.0) > 6.0, "{}", db(&ringing, 1000.0));
        // Fewer poles: the slope is gentler.
        let slow = build(LADDER, 1000.0, 0.0, 1.0, SR, 2400.0);
        assert!(db(&slow, 4000.0) > db(&plain, 4000.0) + 20.0);
    }

    #[test]
    fn the_audio_follows_the_pictured_response() {
        for (menu, hz, res, var) in [
            (LADDER, 1000.0, 0.4, 0.0),
            (DIODE, 1000.0, 0.3, 0.0),
            (SALLEN_KEY, 1000.0, 0.3, 0.0),
            (SVF, 1000.0, 0.3, 0.5),
            (COMB, 500.0, 0.5, 0.0),
            (FORMANT, 1000.0, 0.3, 0.0),
            (RESONATOR, 500.0, 0.3, 0.0),
        ] {
            let setup = build(menu, hz, res, var, SR, 2400.0);
            for probe in [300.0, 1000.0, 2500.0] {
                let drawn = 10.0_f32.powf(db(&setup, probe) / 20.0);
                let heard = measured(&setup, probe);
                // Small signals only: the clips leave them alone. A ladder's bilinear warp and the comb's glide leave a
                // little off.
                assert!(
                    (heard - drawn).abs() < 0.12 * drawn.max(0.3) + 0.03,
                    "model {menu} at {probe} Hz: heard {heard}, drawn {drawn}"
                );
            }
        }
    }

    #[test]
    fn a_comb_has_teeth_at_the_multiples_of_its_cut_off() {
        let comb = build(COMB, 500.0, 0.8, 0.0, SR, 2400.0);
        assert!(db(&comb, 500.0) > 8.0 && db(&comb, 1000.0) > 8.0);
        assert!(db(&comb, 750.0) < -4.0);
        // The other sign turns the teeth into notches at the multiples.
        let notches = build(COMB, 500.0, 0.8, 1.0, SR, 2400.0);
        assert!(db(&notches, 500.0) < -8.0 && db(&notches, 750.0) > 4.0);
    }

    #[test]
    fn the_formant_filter_has_three_peaks_that_move_with_the_vowel() {
        let a = build(FORMANT, 1000.0, 0.5, 0.0, SR, 2400.0);
        assert!(db(&a, 800.0) > db(&a, 400.0) + 6.0);
        let u = build(FORMANT, 1000.0, 0.5, 1.0, SR, 2400.0);
        assert!(
            db(&u, 325.0) > db(&u, 800.0) + 6.0,
            "{} {}",
            db(&u, 325.0),
            db(&u, 800.0)
        );
    }

    #[test]
    fn the_sallen_key_and_the_svf_morph_from_low_to_high_pass() {
        let low = build(SVF, 1000.0, 0.2, 0.0, SR, 2400.0);
        let high = build(SVF, 1000.0, 0.2, 1.0, SR, 2400.0);
        assert!(db(&low, 100.0) > db(&low, 8000.0) + 30.0);
        assert!(db(&high, 8000.0) > db(&high, 100.0) + 30.0);
        let band = build(SVF, 1000.0, 0.5, 0.5, SR, 2400.0);
        assert!(db(&band, 1000.0) > db(&band, 100.0) + 10.0);
        let key = build(SALLEN_KEY, 1000.0, 0.5, 0.0, SR, 2400.0);
        assert!(db(&key, 100.0) > db(&key, 8000.0) + 30.0);
    }

    #[test]
    fn every_model_stays_finite_and_bounded_at_the_extremes() {
        for menu in LADDER..=RESONATOR {
            for (res, var) in [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.5, 0.5)] {
                for hz in [20.0, 1000.0, 20_000.0] {
                    let setup = build(menu, hz, res, var, SR, 2400.0);
                    let mut run = Run::new(2500);
                    for n in 0..6_000 {
                        let x = if n % 211 == 0 { 1.0 } else { -0.2 };
                        let y = run.process(&setup, x);
                        assert!(
                            y.is_finite() && y.abs() < 200.0,
                            "model {menu} {hz} {res} {var}: {y}"
                        );
                    }
                }
            }
        }
    }
}
