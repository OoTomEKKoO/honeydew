//! Transistor Bass (ID 19): a monophonic acid bass, built term by term. Every constant carries its term's name.

use std::f64::consts::PI;
use std::sync::OnceLock;

use crate::ProcessContext;
use crate::instrument::Instrument;

/// Params 0..=13.
pub const PARAMETERS: usize = 14;
const DEFAULTS: [f32; PARAMETERS] = [
    1.0, 0.0, 1.0, 1.0, 0.1, 1.0, 0.1, 0.0, 0.0, 0.3, 0.5, 0.0, 0.0, 0.0,
];
const WAVEFORM: usize = 1;
const CUTOFF: usize = 2;
const RESO: usize = 3;
const ENV_MOD: usize = 4;
const DECAY: usize = 5;
const ACCENT: usize = 6;
const DISTORTION: usize = 7;
const DRIVE_HP: usize = 8;
const DRIVE: usize = 9;
const DRIVE_VOL: usize = 10;
const PW: usize = 11;
const LFO_SPEED: usize = 12;
const LFO_TO_PW: usize = 13;

/// Voice: a stack of up to 16 held keys. A 17th key drops the oldest from the stack.
const MAX_KEYS: usize = 16;
/// Accent is set on each note-on when velocity ≥ 99/127.
const ACCENT_VELOCITY: f32 = 99.0 / 127.0;
/// Pitch T-smoother: T = 0.05 s while sliding, else 0.0001 s.
const SLIDE_T: f64 = 0.05;
const PITCH_T: f64 = 0.0001;
/// Oscillator: one falling-saw cycle over 1024 points, 48 mip levels a quarter octave apart, 64-tap windowed sinc,
/// level = clamp(floor(4·log2(1024·f/(0.9·fs))), 0, 47).
const SAW_POINTS: usize = 1024;
const MIP_LEVELS: usize = 48;
const SINC_TAPS: usize = 64;
const MIP_HEADROOM: f32 = 0.9;
/// Pulse width: pw = clamp(0.5 + 0.45·PW + 0.24·LFO→PW·sin 2πφ, 0.001, 0.999); LFO 0.1 + 9.9·LFO Speed Hz.
const PW_CENTRE: f32 = 0.5;
const PW_RANGE: f32 = 0.45;
const PW_LFO_DEPTH: f32 = 0.24;
const PW_MIN: f32 = 0.001;
const PW_MAX: f32 = 0.999;
const LFO_MIN_HZ: f32 = 0.1;
const LFO_RANGE_HZ: f32 = 9.9;
/// Envelopes decay ×0.1 every T: MEG T = 0.2775 + 1.8825·D² s (0.2775 s accented), VEG T = 1 s. That is the 303's own and
/// what the Transistor Bass instrument and its presets keep.
const MEG_T: f64 = 0.2775;
const MEG_T_DECAY: f64 = 1.8825;
/// Sting's wide Decay ([`Extras::wide_decay`]): the filter envelope's T runs from `MEG_T_MIN` to `MEG_T_MAX` over the
/// whole knob, evenly in feel (a power law: the lower half of the knob used to move it hardly at all, owner day 13). An
/// accented note falls `ACCENT_FALL` times as fast as a plain one, so that it follows the knob too instead of always
/// shutting at 0.28 s (which made accents sound short next to long plain notes).
const MEG_T_MIN: f64 = 0.03;
const MEG_T_MAX: f64 = 2.16;
const ACCENT_FALL: f64 = 0.35;
const VEG_T: f64 = 1.0;
/// Accent sweep smoother: 0.05 s rising, 0.2 s falling.
const SWEEP_RISE_T: f64 = 0.05;
const SWEEP_FALL_T: f64 = 0.2;
/// Cutoff: f_c = 8.17579892·2^(128v/12) Hz, clamped to [11 Hz, 0.4·fs].
const KEY_0_HZ: f32 = 8.175_799;
const CUTOFF_MIN_HZ: f32 = 11.0;
const CUTOFF_MAX_FS: f32 = 0.4;
/// Filter feedback highpass.
const HP_FEEDBACK_HZ: f32 = 160.0;
/// VCA: accent level 0.74 + MEG·(0.74 + 1.86A²), through a 0.005 s T-smoother.
const VCA_ACCENT: f32 = 0.74;
const VCA_T: f64 = 0.005;
/// Post chain: one-pole HP 205 Hz, then ×0.25.
const HP_POST_HZ: f32 = 205.0;
const POST_GAIN: f32 = 0.25;
/// Distortion stages 2, 3, 4 and 5.
const DRIVE_HP_HZ: [f32; 2] = [7.2, 60.0];
const DRIVE_LP_HZ: [f32; 6] = [16000.0, 5000.0, 2500.0, 1500.0, 900.0, 600.0];
const SLEW_PER_SECOND: f32 = 300_000.0;
const SLEW_LIMIT: f32 = 4.5;
const DRIVE_OUT_LP_HZ: f32 = 19475.0;
/// One-pole cutoffs stop at 0.49·fs, so the 19475 Hz LP stays a lowpass at rates below 39.75 kHz.
const ONE_POLE_MAX_FS: f32 = 0.49;
/// Output: gains move 1 % toward target per audio block. A block is 256 frames, counted across `process`
/// calls, so the output does not depend on how the host splits blocks.
const BALANCE_STEP: f32 = 0.01;
const BALANCE_BLOCK: usize = 256;
/// Rendering stops 0.25 s after the last key-up.
const TAIL_S: f32 = 0.25;

/// y += (x − y)·smoother(T): 10 % residual after T s.
fn smoother(fs: f32, t: f64) -> f32 {
    (1.0 - 0.1_f64.powf(1.0 / (f64::from(fs) * t))) as f32
}

/// ×0.1 every T s, per sample.
fn decay(fs: f32, t: f64) -> f32 {
    0.1_f64.powf(1.0 / (f64::from(fs) * t)) as f32
}

fn wrap(phase: f32) -> f32 {
    phase - phase.floor()
}

/// The envelope `meg` (1 at the strike, falling) in form `shape` with the smack (see [`TransistorBass::shape_env`]).
fn env_form(meg: f32, shape: u8, smack: f32) -> f32 {
    if shape == 0 && smack <= 0.0 {
        return meg;
    }
    let p = (-meg.max(1e-4).ln() / 3.0).clamp(0.0, 1.0);
    let mut s = match shape {
        // A straight fall in time.
        1 => 1.0 - p,
        // Shut at the strike and opening as the note goes on.
        2 => 1.0 - meg,
        // Open, shut, open again: the filter pumps once more before it dies away.
        3 => meg.sqrt() * (0.5 + 0.5 * (std::f32::consts::TAU * 1.5 * p).cos()),
        // A second, smaller fall shortly after the first.
        4 => meg + 0.7 * (1.0 - p) * (-((p - 0.4) / 0.12).powi(2)).exp(),
        _ => meg,
    };
    if smack > 0.0 {
        // The smack: the filter starts partly shut and snaps open within the first twentieth of the fall.
        s *= 1.0 - smack * (-p / 0.05).exp();
    }
    s
}

/// One cycle's sample of oscillator bank `bank` at `phase` (0 … 1) for a picture: the wave the voice plays for a low note,
/// with the WAVE and PW knobs at `w` and `pw`. For the app thread: the first call builds the wave tables.
pub fn wave_picture(bank: u8, w: f32, pw: f32, phase: f32) -> f32 {
    const LEVEL: usize = 14;
    let width = (PW_CENTRE + PW_RANGE * pw).clamp(PW_MIN, PW_MAX);
    oscillator(SawMips::get(), LEVEL, wrap(phase), width, w, bank)
}

/// How many seconds a picture of the envelope must show to have all of it, down to a hundredth: a short one keeps to the
/// left part of the picture, a long one fills it.
pub fn env_span(knob: f32, attack: f32) -> f32 {
    let time = MEG_T_MIN * (MEG_T_MAX / MEG_T_MIN).powf(f64::from(knob));
    2.0 * time as f32 / (0.4 + 0.6 * knob) + 0.4 * attack * attack
}

/// The filter envelope over `seconds` for a picture, one value per item of `out`: the law of the voice for a note at
/// Decay `knob`, in the form `shape`, with Curve, Smack and Attack (each 0 … 1).
pub fn env_picture(
    knob: f32,
    shape: u8,
    [curve, smack, attack]: [f32; 3],
    seconds: f32,
    out: &mut [f32],
) {
    let time = MEG_T_MIN * (MEG_T_MAX / MEG_T_MIN).powf(f64::from(knob));
    let step = seconds / out.len().max(1) as f32;
    // The attack is a one-pole follower, run in short steps so that a coarse picture has the same rise.
    const PARTS: usize = 8;
    let rise = 1.0 - (-step / PARTS as f32 / (0.2 * attack * attack).max(1e-6)).exp();
    let mut slow = 0.0;
    for (i, v) in out.iter_mut().enumerate() {
        for part in 0..PARTS {
            let t = (i as f32 + part as f32 / PARTS as f32) * step;
            let form = env_form(0.1f64.powf(f64::from(t) / time) as f32, shape, smack);
            let bent = form + curve * (form * form - form);
            slow = if attack > 0.0 {
                slow + (bent - slow) * rise
            } else {
                bent
            };
        }
        *v = slow;
    }
}

/// The cutoff law: f_c in Hz for the (smoothed) key `n`, MEG and the accent `sweep`.
fn cutoff_hz(params: &[f32; PARAMETERS], n: f32, meg: f32, sweep: f32, fs: f32) -> f32 {
    let (c, e) = (params[CUTOFF], params[ENV_MOD]);
    let v = 0.23 * sweep
        + meg * (0.16 + 0.54 * e * e)
        + (0.1 + 0.58 * c.powf(1.5)) * (1.0 - 0.31 * e * e)
        - 0.02
        - (n - 12.0) / 288.0;
    (KEY_0_HZ * (128.0 * v / 12.0).exp2()).clamp(CUTOFF_MIN_HZ, CUTOFF_MAX_FS * fs)
}

fn pulse_width(params: &[f32; PARAMETERS], lfo_phase: f32) -> f32 {
    let lfo = (std::f32::consts::TAU * lfo_phase).sin();
    (PW_CENTRE + PW_RANGE * params[PW] + PW_LFO_DEPTH * params[LFO_TO_PW] * lfo)
        .clamp(PW_MIN, PW_MAX)
}

/// The quarter-octave saw mip set, built once per process on the app thread.
struct SawMips {
    table: Vec<f32>,
    start: [usize; MIP_LEVELS],
    len: [usize; MIP_LEVELS],
    /// The mean of each bank's wave at [`MEAN_STEPS`] + 1 positions of the WAVE knob (bank-major), taken off so that no
    /// bank carries a DC offset: it would thump through the filter at every note and crackle.
    means: Vec<f32>,
}

const MEAN_STEPS: usize = 16;
/// The means are kept for every fourth mip level (a bank's shape depends on the note through the harmonics it may use).
const MEAN_LEVELS: usize = MIP_LEVELS / 4;

static SAW_MIPS: OnceLock<SawMips> = OnceLock::new();

impl SawMips {
    fn get() -> &'static Self {
        SAW_MIPS.get_or_init(Self::build)
    }

    /// Level k = the cycle resampled to 1024·2^(−k/4) points (rounded, at least 1) through a 64-tap windowed sinc at
    /// that level's Nyquist. Details: the cycle is 1 − 2i/1023 (+1 → −1, zero mean); the window is Blackman; each
    /// point's taps are normalized to unit DC gain.
    fn build() -> Self {
        let cycle =
            |i: i64| 1.0 - 2.0 * i.rem_euclid(SAW_POINTS as i64) as f64 / (SAW_POINTS - 1) as f64;
        let half = (SINC_TAPS / 2) as i64;
        let mut mips = Self {
            table: Vec::new(),
            start: [0; MIP_LEVELS],
            len: [0; MIP_LEVELS],
            means: Vec::new(),
        };
        for k in 0..MIP_LEVELS {
            let len = ((SAW_POINTS as f64 * (-(k as f64) / 4.0).exp2()).round() as usize).max(1);
            let c = len as f64 / SAW_POINTS as f64;
            mips.start[k] = mips.table.len();
            mips.len[k] = len;
            for j in 0..len {
                let t = j as f64 / c;
                let first = t.floor() as i64 - half + 1;
                let (mut sum, mut weight) = (0.0, 0.0);
                for i in first..first + SINC_TAPS as i64 {
                    let x = t - i as f64;
                    let sinc = if x == 0.0 {
                        1.0
                    } else {
                        (PI * c * x).sin() / (PI * c * x)
                    };
                    let u = x / half as f64;
                    let blackman = 0.42 + 0.5 * (PI * u).cos() + 0.08 * (2.0 * PI * u).cos();
                    let h = c * sinc * blackman;
                    sum += cycle(i) * h;
                    weight += h;
                }
                mips.table.push((sum / weight) as f32);
            }
        }
        let mut means = Vec::with_capacity(BANKS.len() * MEAN_LEVELS * (MEAN_STEPS + 1));
        for bank in 0..BANKS.len() as u8 {
            for slot in 0..MEAN_LEVELS {
                for step in 0..=MEAN_STEPS {
                    let w = step as f32 / MEAN_STEPS as f32;
                    let n = 256;
                    let sum: f32 = (0..n)
                        .map(|k| bank_raw(&mips, slot * 4 + 2, k as f32 / n as f32, 0.5, w, bank))
                        .sum();
                    means.push(if bank == 0 { 0.0 } else { sum / n as f32 });
                }
            }
        }
        mips.means = means;
        mips
    }

    /// The mean of `bank`'s wave for a note of mip `level` at knob position `w`.
    fn mean(&self, bank: u8, level: usize, w: f32) -> f32 {
        let x = w.clamp(0.0, 1.0) * MEAN_STEPS as f32;
        let i = (x as usize).min(MEAN_STEPS - 1);
        let slot = (level / 4).min(MEAN_LEVELS - 1);
        let base =
            (usize::from(bank).min(BANKS.len() - 1) * MEAN_LEVELS + slot) * (MEAN_STEPS + 1) + i;
        self.means[base] + (self.means[base + 1] - self.means[base]) * (x - i as f32)
    }

    fn level(f: f32, fs: f32) -> usize {
        (4.0 * (SAW_POINTS as f32 * f / (MIP_HEADROOM * fs)).log2())
            .floor()
            .clamp(0.0, (MIP_LEVELS - 1) as f32) as usize
    }

    /// Level `level` at `phase` in 0..1, linearly interpolated.
    fn read(&self, level: usize, phase: f32) -> f32 {
        let (start, len) = (self.start[level], self.len[level]);
        let table = &self.table[start..start + len];
        let position = phase * len as f32;
        let i = (position as usize).min(len - 1);
        let next = table[(i + 1) % len];
        table[i] + (next - table[i]) * (position - i as f32)
    }
}

/// The oscillator banks Sting can pick (the WAVE knob morphs inside the bank; bank 0 is the 303's pulse to saw).
pub const BANKS: [&str; 41] = [
    "ACID",
    "SINE>SAW",
    "FOLD",
    "FM 1:1",
    "FM 1:2",
    "FM 1:3",
    "FM 1:5",
    "SYNC",
    "RESO",
    "TRI>PULSE",
    "ORGAN",
    "RING",
    "DIGITAL",
    "SAW STACK",
    "5TH STACK",
    "TANH",
    "RECT",
    "HALF",
    "SQUASH",
    "FB SAW",
    "FM 2:3",
    "FM 3:2",
    "FM 1:7",
    "FM CHAIN",
    "VOWEL",
    "PLUCK",
    "RANDOM",
    "STAIRS",
    "SPIKE",
    "SPECTRA",
    "BELL",
    "METAL",
    "COMB SAW",
    "GROWL",
    "BYTEBEAT",
    "STRING",
    "DIVE",
    "CLUSTER",
    "TRITONE",
    "GATED",
    "REED",
];

/// Each bank's level against the acid saw (the quiet banks are lifted a little, so that switching banks does not jump).
const BANK_GAIN: [f32; 41] = [
    1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.3, 1.3, 1.0, 1.4, 1.8, 1.0, 1.0, 1.0, 0.8, 1.0, 1.0, 1.0,
    1.0, 1.0, 1.0, 1.0, 1.0, 1.6, 1.3, 1.3, 1.0, 1.0, 2.6,
    // BELL, METAL, COMB SAW, GROWL, BYTEBEAT, STRING, DIVE, CLUSTER, TRITONE, GATED, REED: set by `bank_report`.
    0.75, 0.9, 1.15, 1.3, 1.9, 2.1, 0.85, 1.0, 1.2, 1.1, 0.86,
];

/// A fixed pseudo-random number in 0 … 1 for `n` (the random banks).
fn hash01(n: u32) -> f32 {
    let mut x = n.wrapping_mul(0x9E37_79B1) ^ 0x85EB_CA6B;
    x ^= x >> 15;
    x = x.wrapping_mul(0x2C1B_3C6D);
    x ^= x >> 12;
    x = x.wrapping_mul(0x297A_2D39);
    x ^= x >> 15;
    (x >> 8) as f32 / 16_777_216.0
}

/// Output = pulse + (saw − pulse)·W, pulse = saw(φ) − saw(φ + pw); other banks see [`bank_oscillator`].
fn oscillator(mips: &SawMips, level: usize, phase: f32, pw: f32, waveform: f32, bank: u8) -> f32 {
    if bank == 0 {
        let saw = mips.read(level, phase);
        let pulse = saw - mips.read(level, wrap(phase + pw));
        return pulse + (saw - pulse) * waveform;
    }
    bank_oscillator(mips, level, phase, pw, waveform, bank)
}

/// The sine of `phase` (cycles).
fn sine(phase: f32) -> f32 {
    (std::f32::consts::TAU * phase).sin()
}

/// Phase modulation: a carrier of `c` cycles, a modulator of `m` cycles per cycle of `phase`, index `index` capped so
/// that the highest sideband (≈ m·(index + 1)) stays under the harmonics `max_h` the note can carry.
fn fm(phase: f32, c: f32, m: f32, index: f32, max_h: f32) -> f32 {
    // The sidebands reach about c + m·(index + 1) harmonics: keep that under a third of what the note can carry, so the
    // index falls as the note rises (as an FM synth's key scaling does) and nothing folds back.
    let index = index.min(((0.35 * max_h - c) / m - 1.0).max(0.0));
    sine(phase * c + index * sine(phase * m) / std::f32::consts::TAU)
}

/// `x` quantized to whole numbers with rounded edges: each step's rise takes `1 / edge` of a step.
fn stair(x: f32, edge: f32) -> f32 {
    let t = x.fract();
    let s = ((t - 0.5) * edge + 0.5).clamp(0.0, 1.0);
    x.floor() + s * s * (3.0 - 2.0 * s)
}

/// The banks other than the 303's. `w` (0…1) morphs inside the bank; every bank is band-limited for the note by the
/// number of harmonics `level`'s table can carry (the sine banks cap their index or their partials by it).
fn bank_oscillator(mips: &SawMips, level: usize, phase: f32, pw: f32, w: f32, bank: u8) -> f32 {
    bank_raw(mips, level, phase, pw, w, bank) - mips.mean(bank, level, w)
}

/// A bank's wave with its offset still on.
fn bank_raw(mips: &SawMips, level: usize, phase: f32, pw: f32, w: f32, bank: u8) -> f32 {
    let max_h = (mips.len[level] as f32 * 0.5).clamp(1.0, 40.0);
    let shifted = |octaves: f32| {
        (level as f32 + 4.0 * octaves)
            .round()
            .clamp(0.0, (MIP_LEVELS - 1) as f32) as usize
    };
    let v = match bank {
        // A sine that grows into the saw.
        1 => sine(phase) * (1.0 - w) + mips.read(level, phase) * w,
        // A sine folded back on itself: more gain, more folds.
        2 => {
            let gain = 1.0 + w * 6.0f32.min(max_h * 0.15);
            let y = sine(phase) * gain;
            ((y + 1.0).rem_euclid(4.0) - 2.0).abs() - 1.0
        }
        // Two-operator FM; the WAVE knob is the index (0 a sine, 1 about six radians of modulation).
        3 => fm(phase, 1.0, 1.0, w * 6.0, max_h),
        4 => fm(phase, 1.0, 2.0, w * 6.0, max_h),
        5 => fm(phase, 1.0, 3.0, w * 6.0, max_h),
        6 => fm(phase, 1.0, 5.0, w * 4.0, max_h),
        // Hard sync: the saw restarts `ratio` times per cycle of the note.
        7 => {
            let ratio = 1.0 + 4.0 * w * (max_h / 25.0).min(1.0);
            let inner = wrap(phase * ratio);
            // The reset is faded through zero (shorter than a harmonic's period), not cut.
            let fade = (2.0 / max_h).clamp(0.02, 0.3);
            let gate = (inner / fade).min((1.0 - inner) / fade).clamp(0.0, 1.0);
            0.9 * mips.read(shifted(ratio.log2()), inner) * gate * gate * (3.0 - 2.0 * gate)
        }
        // A resonant saw: a sine of k cycles under a falling window, so the knob sweeps a resonance up the spectrum.
        8 => {
            let k = (1.0 + w * 9.0).min(max_h * 0.4).max(1.0);
            let (whole, frac) = (k.floor(), k.fract());
            let v = sine(phase * whole) * (1.0 - frac) + sine(phase * (whole + 1.0)) * frac;
            let edge = (phase / 0.12).clamp(0.0, 1.0);
            1.4 * v * (1.0 - phase) * edge * edge * (3.0 - 2.0 * edge)
        }
        // A triangle that turns into the pulse.
        9 => {
            let tri = 4.0 * (phase - 0.5).abs() - 1.0;
            let saw = mips.read(level, phase);
            let pulse = saw - mips.read(level, wrap(phase + pw));
            tri * (1.0 - w) + pulse * w
        }
        // Drawbars: the fundamental and the octave, then more and more partials (3, 4, 6, 8) as the knob opens.
        10 => {
            let mut sum = sine(phase) + 0.6 * sine(phase * 2.0);
            let mut weight = 1.6;
            for (i, h) in [3.0f32, 4.0, 6.0, 8.0].into_iter().enumerate() {
                let g = (w * 4.0 - i as f32).clamp(0.0, 1.0);
                if h <= max_h && g > 0.0 {
                    sum += g * 0.5 * sine(phase * h);
                    weight += g * 0.5;
                }
            }
            sum / weight.max(1.0) * 1.1
        }
        // A sine times a saw running 2 … 8 times faster: bell-like partials around the multiples.
        11 => {
            let r = (2.0 + 6.0 * w).min(max_h * 0.25).max(2.0);
            let (whole, frac) = (r.floor(), r.fract());
            let a = mips.read(shifted(whole.log2()), wrap(phase * whole));
            let b = mips.read(shifted((whole + 1.0).log2()), wrap(phase * (whole + 1.0)));
            1.2 * sine(phase) * (a * (1.0 - frac) + b * frac)
        }
        // A sine cut into steps: 64 steps (smooth) down to 2 (a hard square-ish stair).
        12 => {
            let steps = (64.0 * (-6.0 * w).exp2()).min(max_h * 0.5).max(2.0);
            stair(sine(phase) * 0.5 * steps + 0.5 * steps, 2.0) / (0.5 * steps) - 1.0
        }
        // Saws stacked an octave and two octaves up: a thick, bright organ of saws.
        13 => {
            let s = mips.read(level, phase)
                + w * 0.7 * mips.read(shifted(1.0), wrap(phase * 2.0))
                + w * 0.5 * mips.read(shifted(2.0), wrap(phase * 4.0));
            s / (1.0 + 0.6 * w)
        }
        // Saws on the 3rd and 5th harmonic: an open power chord from one note.
        14 => {
            let s = mips.read(level, phase)
                + w * 0.8 * mips.read(shifted(3f32.log2()), wrap(phase * 3.0))
                + w * 0.55 * mips.read(shifted(5f32.log2()), wrap(phase * 5.0));
            s / (1.0 + 0.7 * w)
        }
        // A sine driven into tanh: from a sine through a soft square to a hard one.
        15 => {
            let gain = 1.0 + w * (14.0f32).min(max_h * 0.6);
            (sine(phase) * gain).tanh() / gain.tanh()
        }
        // The sine rectified: octave-up hum, from the plain sine (0) to the full-wave rectified one (1).
        16 => {
            let s = sine(phase);
            s * (1.0 - w) + (s.abs() * 2.0 - 1.27) * w
        }
        // The positive half of the sine, sharpened into thin humps by the knob.
        17 => {
            let s = sine(phase).max(0.0).powf(1.0 + w * 5.0);
            s * 2.0 - 0.8
        }
        // Casio-style phase distortion: the sine's first half runs fast, the second slow, ending as a sharp saw-like bite.
        18 => {
            let d = 0.5 - 0.46 * w * (max_h / 30.0).min(1.0);
            let warped = if phase < d {
                0.5 * phase / d
            } else {
                0.5 + 0.5 * (phase - d) / (1.0 - d)
            };
            sine(warped)
        }
        // A sine that feeds itself: feedback FM from a sine to a rasping saw (the knob is the feedback, in radians).
        19 => {
            let fb = w * 3.0f32.min(max_h * 0.07) / std::f32::consts::TAU;
            let mut y = sine(phase);
            for _ in 0..3 {
                y = sine(phase + fb * y);
            }
            y
        }
        // Ratios whose common period is the note: 2:3, 3:2 and 1:7.
        20 => fm(phase, 2.0, 3.0, w * 5.0, max_h),
        21 => fm(phase, 3.0, 2.0, w * 5.0, max_h),
        22 => fm(phase, 1.0, 7.0, w * 3.0, max_h),
        // Three operators in a chain (1 ← 2 ← 3): dense, glassy and complex.
        23 => {
            let index = (w * 6.0).min((0.35 * max_h / 3.0).sqrt()) / std::f32::consts::TAU;
            let inner = sine(phase * 3.0);
            let mid = sine(phase * 2.0 + index * inner);
            sine(phase + index * mid)
        }
        // Two formant bursts under a smooth window: a vowel whose pitch of vowel the knob moves.
        24 => {
            let window = 0.5 - 0.5 * (std::f32::consts::TAU * phase).cos();
            let k1 = (2.0 + w * 6.0f32).min(max_h / 3.0).max(1.0);
            let k2 = (k1 * 2.5).min(max_h * 0.5).max(2.0);
            let mix = |k: f32| {
                let (whole, frac) = (k.floor(), k.fract());
                sine(phase * whole) * (1.0 - frac) + sine(phase * (whole + 1.0)) * frac
            };
            1.8 * window * (mix(k1) + 0.6 * mix(k2)) * 0.6
        }
        // A struck tone: a sine of the 3rd harmonic dying away within the cycle, longer or shorter by the knob.
        25 => {
            // Faded in and out at the cycle's ends, so that the wave is smooth where it wraps.
            let edge = |x: f32| {
                let x = x.clamp(0.0, 1.0);
                x * x * (3.0 - 2.0 * x)
            };
            let window = edge(phase / 0.08) * (1.0 - edge((phase - 0.85) / 0.15));
            (1.0 + 2.0 * w) * sine(phase * 3.0) * (-(1.0 + 9.0 * w) * phase).exp() * window
        }
        // A random wavetable (cosine-joined points): 4 … 16 points per cycle, the same table every time.
        26 => {
            let n = ((4.0 + w * 12.0).round() as usize).min((max_h as usize).max(3));
            let x = phase * n as f32;
            let i = (x as usize).min(n - 1);
            let f = x - i as f32;
            let value = |k: usize| hash01((k % n) as u32 + 17) * 2.0 - 1.0;
            let c = 0.5 - 0.5 * (std::f32::consts::PI * f).cos();
            value(i) + (value(i + 1) - value(i)) * c
        }
        // A stepped triangle: 24 stairs down to 3, the edges rounded so that nothing rattles above the note.
        27 => {
            let tri = 4.0 * (phase - 0.5).abs() - 1.0;
            let levels = (24.0 * (-3.0 * w).exp2()).min(max_h * 0.5).max(3.0);
            (stair((tri * 0.5 + 0.5) * levels, 2.0) / levels - 0.5) * 2.0
        }
        // Thin Gaussian spikes: from a fat bump to needles (never thinner than the note's band allows).
        28 => {
            let d = (phase + 0.5).fract() - 0.5;
            let sigma = (0.3 * (1.0 - w) * (1.0 - w) + 0.012).max(0.9 / max_h);
            2.2 * (-(d / sigma) * (d / sigma)).exp() - 0.4
        }
        // Random spectra: twelve harmonics with amplitudes drawn from a seed; the knob walks through 16 seeds.
        29 => {
            let pos = w * 15.0;
            let (a, f) = (pos.floor() as u32, pos.fract());
            let mut sum = 0.0;
            let mut norm = 0.0;
            for h in 1..=12u32 {
                if h as f32 > max_h {
                    break;
                }
                let amp = |seed: u32| hash01(seed * 31 + h) * hash01(seed * 31 + h + 700);
                let g = amp(a) * (1.0 - f) + amp(a + 1) * f;
                let g = g / (h as f32).sqrt();
                sum += g * sine(phase * h as f32 + hash01(h + 99));
                norm += g;
            }
            sum / norm.max(0.3) * 0.9
        }
        // A bell: the 5th and 7th harmonic as FM partners (sidebands at 5 ± 7k, no fundamental of its own, so the ear
        // finds a metal ring), a quiet hum of the note under it.
        30 => 0.9 * fm(phase, 5.0, 7.0, w * 4.0, max_h) + 0.35 * sine(phase),
        // Metal: a square times a square of another rate (3 against 4 … 9), a ring modulation of two band-limited
        // squares; both are kept an octave under the note's band, because their product doubles the bandwidth.
        31 => {
            let square = |rate: f32, offset: f32| {
                let level = shifted(rate.log2() + 1.0);
                mips.read(level, wrap(phase * rate + offset))
                    - mips.read(level, wrap(phase * rate + offset + 0.5))
            };
            let b = (4.0 + 5.0 * w).min(max_h * 0.15).max(4.0);
            let (whole, frac) = (b.floor(), b.fract());
            0.7 * square(3.0, 0.0)
                * (square(whole, 0.0) * (1.0 - frac) + square(whole + 1.0, 0.0) * frac)
        }
        // A comb: the saw plus the saw `d` of a cycle later. Harmonic h comes through as cos(π·h·d), so the knob sweeps
        // the notches of a flanger up the spectrum inside the wave (the pulse is the same sum with the other sign).
        32 => {
            let d = 0.02 + 0.48 * w;
            0.5 * (mips.read(level, phase) + mips.read(level, wrap(phase + d)))
        }
        // A growl: the saw times a sine of 2 … 7 cycles, a fast tremolo whose sidebands make the throat of a bass.
        33 => {
            let r = (2.0 + 5.0 * w).min(max_h * 0.2).max(2.0);
            let (whole, frac) = (r.floor(), r.fract());
            let am = sine(phase * whole) * (1.0 - frac) + sine(phase * (whole + 1.0)) * frac;
            1.3 * mips.read(shifted(1.0), phase) * (0.35 + 0.65 * am)
        }
        // A bytebeat: the rolled bits of t·(t >> a | t >> b) over 256 steps of the cycle, then smoothed to what the note
        // can carry. The knob walks through five formulas.
        34 => {
            let formula = |t: u32, k: u32| -> u32 {
                match k {
                    0 => t.wrapping_mul((t >> 5) | (t >> 8)),
                    1 => t.wrapping_mul((t >> 3) | (t >> 9)),
                    2 => (t ^ (t >> 4)).wrapping_mul(t >> 6 | 3),
                    3 => (t >> 1).wrapping_mul((t >> 4) | (t >> 8)),
                    _ => t.wrapping_mul((t >> 4) | (t >> 10)) ^ (t >> 2),
                }
            };
            let pos = w * 4.0;
            let k = (pos as u32).min(3);
            let f = pos - k as f32;
            let step_value = |t: u32| {
                let t = t % 256;
                let a = (formula(t, k) & 255) as f32 / 127.5 - 1.0;
                let b = (formula(t, k + 1) & 255) as f32 / 127.5 - 1.0;
                a + (b - a) * f
            };
            // A Hann window over every step it covers (a step is 1/256 of the cycle), so that the bits' own rattle is
            // averaged away and the wave moves smoothly with the phase: wide for a high note, narrow for a low one.
            let width = (6.0 / max_h).min(0.5);
            let half = (width * 128.0).ceil().clamp(3.0, 64.0) as i32;
            let centre = phase * 256.0;
            let first = centre.floor() as i32 - half;
            let (mut sum, mut norm) = (0.0, 0.0);
            for i in 0..=2 * half + 1 {
                let step = first + i;
                // The distance of the step's middle from the phase, in half-windows.
                let u = (step as f32 + 0.5 - centre) / (half as f32 + 0.5);
                let g = 0.5 + 0.5 * (std::f32::consts::PI * u.clamp(-1.0, 1.0)).cos();
                sum += g * step_value(step.rem_euclid(256) as u32);
                norm += g;
            }
            0.8 * sum / norm
        }
        // A string: the sum of r^h·sin(hθ) in closed form, with r falling along the cycle, so that the upper partials
        // die faster than the lower ones (as on a plucked string); the knob keeps it bright for longer.
        35 => {
            let theta = std::f32::consts::TAU * phase;
            let d = (2.5 / max_h).max(0.5 * (1.0 - w) + 0.02);
            let r = (-d * (1.0 + 6.0 * phase)).exp();
            // Fade the wrap's start in, because the sum jumps there.
            let edge = (phase / 0.03).clamp(0.0, 1.0);
            let v = r * theta.sin() / (1.0 - 2.0 * r * theta.cos() + r * r);
            1.6 * v * (1.0 - r) * edge * edge * (3.0 - 2.0 * edge) * (1.0 - phase)
        }
        // A dive: a sine that starts K·2 times the note's pitch and falls to nothing within the cycle (a kick or a zap);
        // the knob raises K from 1 to 6 (kept to what the note can carry).
        36 => {
            let k = (1.0 + 5.0 * w).min(max_h / 3.0).max(1.0);
            let (whole, frac) = (k.floor(), k.fract());
            let at = |k: f32| sine(k * (1.0 - (1.0 - phase) * (1.0 - phase)));
            at(whole) * (1.0 - frac) + at(whole + 1.0) * frac
        }
        // A cluster: sines on the neighbouring harmonics k, k + 1, k + 2 and k + 3, beating inside the cycle.
        37 => {
            let k = (3.0 + 12.0 * w).min(max_h - 4.0).max(1.0);
            let (whole, frac) = (k.floor(), k.fract());
            let band = |k: f32| (0..4).map(|i| sine(phase * (k + i as f32))).sum::<f32>();
            0.4 * (band(whole) * (1.0 - frac) + band(whole + 1.0) * frac)
        }
        // A tritone: two saws a near tritone apart, 7:5, then 10:7 and 17:12 as the knob goes up.
        38 => {
            // A saw of `rate` times the note is dropped when the note's band cannot hold it (it fades out under half the band).
            let saw = |rate: f32| {
                let g = ((0.5 * max_h - rate) / 3.0).clamp(0.0, 1.0);
                g * mips.read(shifted(rate.log2()), wrap(phase * rate))
            };
            let pair = |a: f32, b: f32| 0.6 * (saw(a) + saw(b)) + 0.25 * sine(phase);
            let pos = w * 2.0;
            let (lo, f) = (
                pos.floor().min(1.0),
                pos.fract().max(if pos >= 2.0 { 1.0 } else { 0.0 }),
            );
            let pairs = [(7.0, 5.0), (10.0, 7.0), (17.0, 12.0)];
            let (a, b) = (pairs[lo as usize], pairs[lo as usize + 1]);
            pair(a.0, a.1) * (1.0 - f) + pair(b.0, b.1) * f
        }
        // Gated: the saw cut into sixteen slots of the cycle, a slot open when its number drawn from a seed is under the
        // knob's density; the edges are rounded, so that nothing clicks.
        39 => {
            let slots = 16.0;
            let x = phase * slots;
            let i = (x as u32).min(15);
            let f = x - i as f32;
            let open = |k: u32| hash01(k % 16 + 41) < 0.2 + 0.8 * w;
            let edge = (2.0 / max_h * slots).clamp(0.08, 0.5);
            let smooth = |x: f32| x * x * (3.0 - 2.0 * x);
            // A slot fades in only where the one before it is shut, and out only where the one after it is.
            let mut gate = 0.0;
            if open(i) {
                gate = 1.0;
                if !open(i + 15) {
                    gate *= smooth((f / edge).clamp(0.0, 1.0));
                }
                if !open(i + 1) {
                    gate *= smooth(((1.0 - f) / edge).clamp(0.0, 1.0));
                }
            }
            mips.read(level, phase) * gate
        }
        // A reed: the odd harmonics only (a clarinet's hollow tone, 1 / h), with a resonance hump of the knob's harmonic
        // (3 … 25) that sweeps up the spectrum, so that it speaks like a reed that is blown harder.
        40 => {
            let centre = (3.0 + 22.0 * w).min(max_h * 0.7).max(3.0);
            let mut sum = 0.0;
            let mut norm = 0.0;
            let mut h = 1.0f32;
            while h <= max_h.min(41.0) {
                let hump = 1.0 + 7.0 * (-((h - centre) / 2.0).powi(2)).exp();
                let g = hump / h;
                sum += g * sine(phase * h);
                norm += g;
                h += 2.0;
            }
            1.1 * sum / norm.max(0.5) * 1.6
        }
        _ => 0.0,
    };
    // The new banks are pushed through a tanh of their own: a sine-built bank is plain next to a saw, and the filter
    // and the effects work on the harmonics a wave brings (they only spoke with Drive on).
    let shape = |g: f32| (g * v).tanh() / g.tanh();
    let v = match bank {
        30 => shape(2.4),
        35 => shape(2.0),
        36 => shape(2.2),
        37 => shape(1.5),
        40 => shape(1.8),
        31..=34 | 38 | 39 => shape(1.5),
        _ => v,
    };
    v * BANK_GAIN[usize::from(bank).min(BANKS.len() - 1)]
}

/// A one-pole bilinear (TPT) filter, g = tan(π·fc/fs).
#[derive(Clone, Copy, Default)]
struct OnePole {
    k: f32,
    s: f32,
}

impl OnePole {
    fn new(hz: f32, fs: f32) -> Self {
        let mut filter = Self::default();
        filter.set(hz, fs);
        filter
    }

    fn set(&mut self, hz: f32, fs: f32) {
        let g = (std::f32::consts::PI * hz.min(ONE_POLE_MAX_FS * fs) / fs).tan();
        self.k = g / (1.0 + g);
    }

    fn lp(&mut self, x: f32) -> f32 {
        let v = (x - self.s) * self.k;
        let y = v + self.s;
        self.s = y + v;
        y
    }

    fn hp(&mut self, x: f32) -> f32 {
        x - self.lp(x)
    }
}

const PEAK_A: f32 = 0.3;
const BAND_A: f32 = 2.0;
const BAND12_A: f32 = 1.0;
const NOTCH_A: f32 = 2.0;

/// The 4-pole diode-ladder approximation with HP160 in the feedback.
#[derive(Clone, Copy)]
struct DiodeLadder {
    y: [f32; 4],
    hp: OnePole,
}

impl DiodeLadder {
    fn new(fs: f32) -> Self {
        Self {
            y: [0.0; 4],
            hp: OnePole::new(HP_FEEDBACK_HZ, fs),
        }
    }

    /// The coefficients b, K and g are evaluated in f64 from f_c.
    /// `mode`: see [`Extras::filter_mode`].
    fn process(&mut self, input: f32, fc: f32, r: f32, fs: f32, mode: u8) -> f32 {
        let x = f64::from(fc) * std::f64::consts::FRAC_1_SQRT_2 / f64::from(fs);
        let b = (0.000_455_223_46 + 6.192_218_9 * x) / (1.0 + 12.358_354 * x + 4.415_634_5 * x * x);
        let k = (((((x + 7198.6997) * x - 5837.7917) * x - 476.47308) * x + 614.95611) * x
            + 213.87126)
            * x
            + 16.998792;
        let r64 = f64::from(r);
        let g = (((k / 17.0 - 1.0) * r64 + 1.0) * (1.0 + r64)) as f32;
        let (b, k) = (b as f32, k as f32);
        let [y1, y2, y3, y4] = &mut self.y;
        let y0 = input - self.hp.hp(k * r * *y4);
        *y1 += 2.0 * b * (y0 - *y1 + *y2);
        *y2 += b * (*y1 - 2.0 * *y2 + *y3);
        *y3 += b * (*y2 - 2.0 * *y3 + *y4);
        *y4 += b * (*y3 - 2.0 * *y4);
        // The ten filters of the Sting's menu (the old six keep their places 0, 2, 4, 5, 7, 9 of ten items).
        match mode {
            // At DC the four poles carry 1, 2, 3 and 4 times the first pole's input, so every low-pass is scaled to
            // the same passband gain (2, as the 24 dB one) and every other shape is built to be zero where it must be.
            1 => g * *y3,
            2 => (2.0 / 3.0) * g * *y2,
            // A 12 dB low-pass with a peak at the corner: a zero-DC difference of the poles added back.
            3 => (2.0 / 3.0) * g * (*y2 + PEAK_A * (*y1 - 2.0 * *y3)),
            4 => 0.5 * g * *y1,
            // Band-passes: zero at DC (the poles' DC weights cancel) and falling again above the corner.
            5 => BAND_A * g * (*y2 - 3.0 * *y4),
            6 => BAND12_A * g * (*y1 - 2.0 * *y3),
            // High-passes and the notch: the input minus a low-pass with unit DC gain, so DC is gone.
            7 => input - g * *y4,
            8 => input - (1.0 / 3.0) * g * *y2,
            9 => input - NOTCH_A * g * (*y2 - 3.0 * *y4),
            _ => 2.0 * g * *y4,
        }
    }
}

/// The DISTORTION page chain (Dr = Drive, H = Drive HP, Vo = Drive Vol.).
#[derive(Clone, Copy)]
struct Distortion {
    pre: f32,
    hp: [OnePole; 3],
    lp: OnePole,
    max_step: f32,
    slew: f32,
    out_lp: OnePole,
    post: f32,
}

impl Distortion {
    fn new(fs: f32) -> Self {
        Self {
            pre: 1.0,
            hp: [
                OnePole::new(DRIVE_HP_HZ[0], fs),
                OnePole::new(DRIVE_HP_HZ[1], fs),
                OnePole::default(),
            ],
            lp: OnePole::default(),
            max_step: SLEW_PER_SECOND / fs,
            slew: 0.0,
            out_lp: OnePole::new(DRIVE_OUT_LP_HZ, fs),
            post: 1.0,
        }
    }

    fn configure(&mut self, params: &[f32; PARAMETERS], fs: f32) {
        let (dr, h, vo) = (params[DRIVE], params[DRIVE_HP], params[DRIVE_VOL]);
        self.pre = 1.0 + 2305.0 * dr * dr * dr;
        self.hp[2].set(10.0 + 3000.0 * h * h, fs);
        let at = dr * 4.999;
        let i = (at as usize).min(DRIVE_LP_HZ.len() - 2);
        let lp_hz = DRIVE_LP_HZ[i] + (DRIVE_LP_HZ[i + 1] - DRIVE_LP_HZ[i]) * (at - i as f32);
        self.lp.set(lp_hz, fs);
        self.post =
            (1.0 + h) * (4.0 * vo - 2.0).exp2() * (0.9819 * (-11.834 * dr).exp() + 0.022199);
    }

    fn process(&mut self, x: f32) -> f32 {
        let mut x = x * self.pre;
        for hp in &mut self.hp {
            x = hp.hp(x);
        }
        x = self.lp.lp(x);
        self.slew = (self.slew + (x - self.slew).clamp(-self.max_step, self.max_step))
            .clamp(-SLEW_LIMIT, SLEW_LIMIT);
        self.out_lp.lp(self.slew.tanh()) * self.post
    }
}

/// The extra voice controls Sting adds on top of the 303 engine. All at their neutral values (the `Default`), nothing
/// of them is computed: the Transistor Bass itself never sets them and sounds as it always did.
#[derive(Clone, Copy)]
pub struct Extras {
    /// The oscillator bank (see [`BANKS`]); 0 is the 303's own.
    pub bank: u8,
    /// 0…1: a square an octave under the note, mixed in before the filter.
    pub sub: f32,
    /// 0…1: a second saw a few cents up, mixed in before the filter.
    pub detune: f32,
    /// The filter: 0 the four poles (24 dB), 1 two poles (12 dB), 2 one pole (6 dB), 3 band-pass, 4 high-pass,
    /// 5 notch.
    pub filter_mode: u8,
    /// 0…1: the glide speed; ½ is the 303's 0.05 s.
    pub slide_time: f32,
    /// 0…1: how far the filter follows the pitch; ½ is the 303's.
    pub key_track: f32,
    /// 0…1: a filter LFO's depth, and its phase (cycles) set by the caller from the song beat.
    pub wobble: f32,
    pub wobble_phase: f32,
    /// 0…1: white noise mixed in before the filter.
    pub noise: f32,
    /// 0…1: two more saws, one up and one down, spread by up to 30 cents.
    pub unison: f32,
    /// 0…1: how slowly the filter envelope opens (0 at once, as the 303).
    pub env_attack: f32,
    /// 0…1: bends the filter envelope's fall (0 is the 303's exponential).
    pub env_curve: f32,
    /// The envelope's form (0 EXP, 1 LIN, 2 REVERSE, 3 PUMP, 4 BOUNCE) and its smack (0 … 1).
    pub env_shape: u8,
    pub smack: f32,
    /// What the envelope adds to the waveform's position (−1 … 1) and to the pitch (−1 … 1, up to two octaves).
    pub env_wave: f32,
    pub env_pitch: f32,
    /// 0…1: an accented note opens the filter further, adds a little resonance and lets the envelope fall faster (the
    /// 303's biting "wow"), by this much.
    pub accent_snap: f32,
    /// Sting's wide Decay law (see `MEG_T_MIN`) instead of the 303's own.
    pub wide_decay: bool,
    /// 0…1: how far the 303's two high-passes (205 Hz at the output, 160 Hz in the filter's feedback) are lowered.
    pub body: f32,
    /// 0…1: the drive chain's wet share (1 is the 303's: all of it).
    pub dist_mix: f32,
}

impl Default for Extras {
    fn default() -> Self {
        Self {
            bank: 0,
            sub: 0.0,
            detune: 0.0,
            filter_mode: 0,
            slide_time: 0.5,
            key_track: 0.5,
            wobble: 0.0,
            wobble_phase: 0.0,
            noise: 0.0,
            unison: 0.0,
            env_attack: 0.0,
            env_curve: 0.0,
            env_shape: 0,
            smack: 0.0,
            env_wave: 0.0,
            env_pitch: 0.0,
            accent_snap: 0.0,
            wide_decay: false,
            body: 0.0,
            dist_mix: 1.0,
        }
    }
}

/// The Transistor Bass. Everything it needs is allocated in [`Self::new`] (the mip set once per process).
pub struct TransistorBass {
    fs: f32,
    params: [f32; PARAMETERS],
    mips: &'static SawMips,
    // Voice.
    keys: [u8; MAX_KEYS],
    held: usize,
    accent: bool,
    sliding: bool,
    target: f32,
    pitch: f32,
    fresh: bool,
    pan: f32,
    rendering: bool,
    tail: usize,
    // Oscillator and modulation.
    phase: f32,
    lfo_phase: f32,
    meg: f32,
    veg: f32,
    sweep: f32,
    vca: f32,
    // Audio chain.
    ladder: DiodeLadder,
    hp_post: OnePole,
    distortion: Distortion,
    gains: [f32; 2],
    block_frame: usize,
    // Per-sample coefficients.
    slide_k: f32,
    pitch_k: f32,
    sweep_rise_k: f32,
    sweep_fall_k: f32,
    vca_k: f32,
    veg_decay: f32,
    meg_accent_decay: f32,
    meg_decay: f32,
    lfo_step: f32,
    tail_frames: usize,
    extras: Extras,
    phase_sub: f32,
    phase_detune: f32,
    phase_unison: [f32; 2],
    noise_state: u32,
    meg_slow: f32,
    snap_decay: f32,
}

impl TransistorBass {
    /// A Transistor Bass at `sample_rate` Hz with the default params.
    pub fn new(sample_rate: f32) -> Self {
        let fs = sample_rate.max(1.0);
        let mut synth = Self {
            fs,
            params: DEFAULTS,
            mips: SawMips::get(),
            keys: [0; MAX_KEYS],
            held: 0,
            accent: false,
            sliding: false,
            target: 0.0,
            pitch: 0.0,
            fresh: true,
            pan: 0.5,
            rendering: false,
            tail: 0,
            phase: 0.0,
            lfo_phase: 0.0,
            meg: 0.0,
            veg: 0.0,
            sweep: 0.0,
            vca: 0.0,
            ladder: DiodeLadder::new(fs),
            hp_post: OnePole::new(HP_POST_HZ, fs),
            distortion: Distortion::new(fs),
            // The balance starts centred.
            gains: [1.0; 2],
            block_frame: 0,
            slide_k: smoother(fs, SLIDE_T),
            pitch_k: smoother(fs, PITCH_T),
            sweep_rise_k: smoother(fs, SWEEP_RISE_T),
            sweep_fall_k: smoother(fs, SWEEP_FALL_T),
            vca_k: smoother(fs, VCA_T),
            veg_decay: decay(fs, VEG_T),
            meg_accent_decay: decay(fs, MEG_T),
            meg_decay: 1.0,
            lfo_step: 0.0,
            tail_frames: ((TAIL_S * fs).round() as usize).max(1),
            extras: Extras::default(),
            phase_sub: 0.0,
            phase_detune: 0.0,
            phase_unison: [0.0; 2],
            noise_state: 0x1234_5678,
            meg_slow: 0.0,
            snap_decay: decay(fs, 0.12),
        };
        synth.configure();
        synth
    }

    /// Sets Sting's extra controls (the slide time takes effect at once).
    pub fn set_extras(&mut self, extras: Extras) {
        if (extras.slide_time - self.extras.slide_time).abs() > 1e-6 {
            // 0.005 s … 0.5 s, 0.05 s in the middle.
            self.slide_k = smoother(self.fs, 0.005 * 100f64.powf(f64::from(extras.slide_time)));
        }
        if (extras.body - self.extras.body).abs() > 1e-6 {
            // The 303's own high-passes at 0, down to 30 Hz and 25 Hz at 1 (evenly in octaves).
            self.hp_post
                .set(HP_POST_HZ * (30.0 / HP_POST_HZ).powf(extras.body), self.fs);
            self.ladder.hp.set(
                HP_FEEDBACK_HZ * (25.0 / HP_FEEDBACK_HZ).powf(extras.body),
                self.fs,
            );
        }
        let law_changed = extras.wide_decay != self.extras.wide_decay;
        self.extras = extras;
        if law_changed {
            self.configure();
        }
    }

    /// A ratchet's later hit: the gate opens again on `key` with the amplitude envelope struck at `level` (0 … 1), but
    /// the filter envelope, the accent and the pitch are left alone, so that the hits of a roll swell and fall like one
    /// phrase instead of being a fresh note each (which is what made the first ratchets sound cut up).
    pub fn regate(&mut self, key: u8, level: f32) {
        if self.held == 0 {
            self.keys[0] = key;
            self.held = 1;
            self.target = f32::from(key);
        }
        self.veg = level.clamp(0.0, 1.0);
        self.rendering = true;
    }

    /// Whether a note is sounding or still ringing.
    pub fn is_active(&self) -> bool {
        self.rendering
    }

    /// Recomputes what depends on params.
    fn configure(&mut self) {
        let d = f64::from(self.params[DECAY]);
        if self.extras.wide_decay {
            let t = MEG_T_MIN * (MEG_T_MAX / MEG_T_MIN).powf(d);
            self.meg_decay = decay(self.fs, t);
            self.meg_accent_decay = decay(self.fs, (t * ACCENT_FALL).max(MEG_T_MIN));
        } else {
            self.meg_decay = decay(self.fs, MEG_T + MEG_T_DECAY * d * d);
            self.meg_accent_decay = decay(self.fs, MEG_T);
        }
        self.lfo_step = (LFO_MIN_HZ + LFO_RANGE_HZ * self.params[LFO_SPEED]) / self.fs;
        self.distortion.configure(&self.params, self.fs);
    }

    /// The filter envelope `meg` (1 at the strike, falling) in the form the ENV SHAPE switch picks, and with the smack.
    /// The fall's progress `p` (0 at the strike, 1 once it has dropped 95 %) is read off the envelope itself.
    fn shape_env(&self, meg: f32) -> f32 {
        env_form(meg, self.extras.env_shape, self.extras.smack)
    }

    /// Moves the balance gains 1 % toward the note pan's targets.
    fn step_balance(&mut self) {
        let p = (2.0 * self.pan - 1.0).clamp(-1.0, 1.0);
        let targets = [1.0 - p.max(0.0), 1.0 + p.min(0.0)];
        for (gain, target) in self.gains.iter_mut().zip(targets) {
            *gain += (target - *gain) * BALANCE_STEP;
        }
    }

    /// One mono output sample.
    fn tick(&mut self) -> f32 {
        let (fs, p) = (self.fs, &self.params);
        let (r, a) = (p[RESO], p[ACCENT]);

        self.pitch += (self.target - self.pitch)
            * if self.sliding {
                self.slide_k
            } else {
                self.pitch_k
            };
        // The filter envelope in its chosen form (it also moves the waveform and the pitch, if they are set to follow it).
        let shaped = self.shape_env(self.meg);
        let mut f = 440.0 * ((self.pitch - 81.0) / 12.0).exp2();
        if self.extras.env_pitch != 0.0 {
            f *= (2.0 * self.extras.env_pitch * shaped).exp2();
        }
        let level = SawMips::level(f, fs);
        let waveform = (p[WAVEFORM] + self.extras.env_wave * shaped).clamp(0.0, 1.0);
        let osc = oscillator(
            self.mips,
            level,
            self.phase,
            pulse_width(p, self.lfo_phase),
            waveform,
            self.extras.bank,
        );
        self.phase = wrap(self.phase + f / fs);
        self.lfo_phase = wrap(self.lfo_phase + self.lfo_step);
        let osc = if self.extras.sub > 0.0
            || self.extras.detune > 0.0
            || self.extras.unison > 0.0
            || self.extras.noise > 0.0
        {
            let x = self.extras;
            let mut mixed = osc;
            if x.detune > 0.0 {
                // A second saw up to 24 cents sharp.
                let f2 = f * (x.detune * 0.0138).exp2();
                let second = oscillator(
                    self.mips,
                    SawMips::level(f2, fs),
                    self.phase_detune,
                    pulse_width(p, self.lfo_phase),
                    waveform,
                    x.bank,
                );
                self.phase_detune = wrap(self.phase_detune + f2 / fs);
                mixed = (osc + x.detune * second) / (1.0 + 0.5 * x.detune);
            }
            if x.unison > 0.0 {
                // Two more saws, one up and one down, up to 30 cents.
                let spread = x.unison * 0.025;
                let mut sum = 0.0;
                for (k, sign) in [1.0f32, -1.0].into_iter().enumerate() {
                    let fu = f * (sign * spread).exp2();
                    sum += oscillator(
                        self.mips,
                        SawMips::level(fu, fs),
                        self.phase_unison[k],
                        pulse_width(p, self.lfo_phase),
                        waveform,
                        x.bank,
                    );
                    self.phase_unison[k] = wrap(self.phase_unison[k] + fu / fs);
                }
                mixed = (mixed + x.unison * sum) / (1.0 + x.unison);
            }
            if x.noise > 0.0 {
                // xorshift white noise, ±1.
                let mut n = self.noise_state;
                n ^= n << 13;
                n ^= n >> 17;
                n ^= n << 5;
                self.noise_state = n;
                mixed += x.noise * 0.5 * ((n >> 8) as f32 / 8_388_608.0 - 1.0);
            }
            if x.sub > 0.0 {
                let square = if self.phase_sub < 0.5 { 1.0 } else { -1.0 };
                self.phase_sub = wrap(self.phase_sub + 0.5 * f / fs);
                mixed += x.sub * 0.6 * square;
            }
            mixed
        } else {
            osc
        };

        let (meg, veg) = (self.meg, self.veg);
        self.meg *= if self.accent {
            self.meg_accent_decay
        } else {
            self.meg_decay
        };
        self.veg *= self.veg_decay;
        let snap = if self.accent {
            self.extras.accent_snap
        } else {
            0.0
        };
        if snap > 0.0 {
            // The accent's snap: the filter envelope falls faster on top of the 303's own decay.
            self.meg *= self.snap_decay.powf(snap);
        }

        // The accent's filter sweep is the 303's zap: a resonant peak rushing up through the saw's many harmonics. The
        // other banks have few harmonics, so the same sweep stands out as a short whistle; it is softened there
        // (the acid bank is unchanged).
        let soft = if self.extras.bank == 0 { 1.0 } else { 0.5 };
        let accent = if self.accent {
            meg * (0.5 + 0.5 * r) * a * a * soft
        } else {
            0.0
        };
        let k = if accent > self.sweep {
            self.sweep_rise_k
        } else {
            self.sweep_fall_k
        };
        self.sweep += (accent - self.sweep) * k;
        let sweep = self.sweep + (3.0 - 3.0 * r) * accent;

        let x = self.extras;
        // Key track: the 303 follows the pitch by (n − 12)/288 of the knob range; ½ keeps that, 0 none, 1 twice.
        let tracked = if x.key_track == 0.5 {
            self.pitch
        } else {
            12.0 + (self.pitch - 12.0) * 2.0 * x.key_track
        };
        // The envelope's shape: bent toward a steeper fall, and opened slowly (up to 0.2 s) by Attack.
        let mut meg_used = (shaped + x.env_curve * (shaped * shaped - shaped)) * (1.0 + 0.6 * snap);
        if x.env_attack > 0.0 {
            let rise = 1.0 / (1.0 + 0.2 * x.env_attack * x.env_attack * fs);
            self.meg_slow += (meg_used - self.meg_slow) * rise;
            meg_used = self.meg_slow;
        } else {
            self.meg_slow = meg_used;
        }
        let mut fc = cutoff_hz(p, tracked, meg_used, sweep, fs);
        if x.wobble > 0.0 {
            // The wobble moves the cutoff up to ±1.2 octaves.
            let lfo = (std::f32::consts::TAU * x.wobble_phase).sin();
            fc = (fc * (x.wobble * 1.2 * lfo).exp2()).clamp(CUTOFF_MIN_HZ, CUTOFF_MAX_FS * fs);
        }
        let filtered = self.ladder.process(
            osc,
            fc,
            (r + 0.12 * snap * soft).min(1.0),
            fs,
            x.filter_mode,
        );

        let vca = match (self.held > 0, self.accent) {
            (false, _) => 0.0,
            (true, false) => veg,
            (true, true) => veg.max(VCA_ACCENT + meg * (VCA_ACCENT + 1.86 * a * a)),
        };
        self.vca += (vca - self.vca) * self.vca_k;
        let out = self.hp_post.hp(self.vca * filtered) * POST_GAIN;
        if p[DISTORTION] >= 0.5 {
            let wet = self.distortion.process(out);
            out + (wet - out) * x.dist_mix
        } else {
            out
        }
    }
}

impl Instrument for TransistorBass {
    fn set_parameter(&mut self, index: usize, value: f32) {
        if index < PARAMETERS {
            self.params[index] = value.clamp(0.0, 1.0);
            self.configure();
        }
    }

    /// No key held: a new note, envelopes reset. Keys held: a slide. Accent and pan are set on every note-on.
    /// The note pan is the newest note-on's, kept on slide-back.
    fn note_on(&mut self, key: u8, velocity: f32, pan: f32) {
        if self.keys[..self.held].contains(&key) {
            return;
        }
        if self.held == MAX_KEYS {
            self.keys.copy_within(1.., 0);
            self.held -= 1;
        }
        self.sliding = self.held > 0;
        self.keys[self.held] = key;
        self.held += 1;
        self.accent = velocity >= ACCENT_VELOCITY;
        self.target = f32::from(key);
        self.pan = pan;
        if !self.sliding {
            self.meg = 1.0;
            self.veg = 1.0;
        }
        // The first note after construction or reset starts at its pitch.
        if self.fresh {
            self.pitch = self.target;
            self.fresh = false;
        }
        self.rendering = true;
    }

    /// Releasing the newest key slides back to the previous held one, keeping the accent; releasing the last
    /// closes the gate.
    fn note_off(&mut self, key: u8) {
        let Some(i) = self.keys[..self.held].iter().position(|&k| k == key) else {
            return;
        };
        let newest = i + 1 == self.held;
        self.keys.copy_within(i + 1..self.held, i);
        self.held -= 1;
        if self.held == 0 {
            self.tail = self.tail_frames;
        } else if newest {
            self.target = f32::from(self.keys[self.held - 1]);
            self.sliding = true;
        }
    }

    fn all_notes_off(&mut self) {
        if self.held > 0 {
            self.held = 0;
            self.tail = self.tail_frames;
        }
    }

    fn reset(&mut self) {
        let params = self.params;
        *self = Self::new(self.fs);
        self.params = params;
        self.configure();
    }

    /// Tempo and song position are unused: the Transistor Bass has no tempo-synced params.
    fn process(&mut self, left: &mut [f32], right: &mut [f32], _context: ProcessContext) {
        for (l, r) in left.iter_mut().zip(right.iter_mut()) {
            if !self.rendering {
                return;
            }
            if self.block_frame == 0 {
                self.step_balance();
            }
            self.block_frame = (self.block_frame + 1) % BALANCE_BLOCK;
            let out = self.tick();
            *l += out * self.gains[0];
            *r += out * self.gains[1];
            if self.held == 0 {
                self.tail -= 1;
                self.rendering = self.tail > 0;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const FS: f32 = 48_000.0;

    /// Renders `frames` frames and drops them.
    fn run(synth: &mut TransistorBass, frames: usize) {
        let (mut left, mut right) = (vec![0.0; frames], vec![0.0; frames]);
        let context = ProcessContext {
            sample_rate: FS,
            tempo_bpm: 120.0,
            start_beat: 0.0,
            playing: false,
        };
        synth.process(&mut left, &mut right, context);
    }

    #[test]
    fn cutoff_law_gives_the_spec_examples_at_n_60() {
        // ≈ 309 Hz at rest (v = 0.491225) and ≈ 1049 Hz at the envelope peak (v = 0.656625).
        let rest = cutoff_hz(&DEFAULTS, 60.0, 0.0, 0.0, FS);
        let peak = cutoff_hz(&DEFAULTS, 60.0, 1.0, 0.0, FS);
        assert!((rest - 308.92).abs() < 0.05, "{rest}");
        assert!((peak - 1049.41).abs() < 0.2, "{peak}");
        assert_eq!(cutoff_hz(&DEFAULTS, 400.0, 0.0, 0.0, FS), CUTOFF_MIN_HZ);
        assert_eq!(cutoff_hz(&DEFAULTS, 0.0, 1.0, 9.0, FS), 0.4 * FS);
    }

    #[test]
    fn smoothers_leave_ten_percent_after_t() {
        let k = smoother(FS, 0.05);
        let mut y = 0.0;
        for _ in 0..(0.05 * FS) as usize {
            y += (1.0 - y) * k;
        }
        assert!((1.0 - y - 0.1).abs() < 1e-4, "{y}");
        assert!((decay(FS, 1.0).powi(FS as i32) - 0.1).abs() < 1e-4);
    }

    #[test]
    fn mip_set_has_48_quarter_octave_levels() {
        let mips = SawMips::get();
        assert_eq!(mips.len[0], 1024);
        assert_eq!(mips.len[1], 861);
        assert_eq!(mips.len[4], 512);
        assert_eq!(mips.len[40], 1);
        assert_eq!(mips.len[47], 1);
        // Level 0 is the raw cycle: +1 → −1 over 1024 points.
        assert_eq!(mips.read(0, 0.0), 1.0);
        assert!((mips.read(0, 1023.0 / 1024.0) + 1.0).abs() < 1e-6);
        assert!((mips.read(0, 0.25) - (1.0 - 2.0 * 256.0 / 1023.0)).abs() < 1e-6);
        for k in 0..=20 {
            let (start, len) = (mips.start[k], mips.len[k]);
            let level = &mips.table[start..start + len];
            let mean = level.iter().sum::<f32>() / len as f32;
            let peak = level.iter().fold(0.0_f32, |m, v| m.max(v.abs()));
            assert!(
                mean.abs() < 5e-3 && (0.8..1.2).contains(&peak),
                "level {k}: {mean} {peak}"
            );
        }
        // floor(4·log2(1024·f/(0.9·fs))): 1024·f = 0.9·fs·2^(k/4) selects level k.
        assert_eq!(SawMips::level(20.0, FS), 0);
        assert_eq!(SawMips::level(0.9 * FS * 2.0 / 1024.0 * 1.001, FS), 4);
        assert_eq!(SawMips::level(0.9 * FS * 2.0 / 1024.0 * 0.999, FS), 3);
        assert_eq!(SawMips::level(1e9, FS), 47);
    }

    #[test]
    fn level_16_droops_as_its_kernel_response_says() {
        // Level 16 (64 points) takes every 16th point of the cycle through one fixed 64-tap kernel h(x), x = −32..32,
        // c = 1/16. So its DFT bin m is (1/16)·Σr H(m + 64r)·S(m + 64r): S is the cycle's DFT and H the kernel's,
        // aliases included. At m = len/4 and 3·len/8 the kernel droops to |H| ≈ 0.877 and 0.717.
        let mips = SawMips::get();
        let (len, step, c) = (64, 16, 1.0 / 16.0);
        let table = &mips.table[mips.start[16]..mips.start[16] + len];
        let dft = |values: &mut dyn Iterator<Item = (f64, f64)>, k: usize, n: usize| {
            values.fold((0.0, 0.0), |(re, im), (j, v)| {
                let w = -2.0 * PI * (k as f64) * j / n as f64;
                (re + v * w.cos(), im + v * w.sin())
            })
        };
        let kernel = |x: f64| {
            let sinc = if x == 0.0 {
                1.0
            } else {
                (PI * c * x).sin() / (PI * c * x)
            };
            let u = x / 32.0;
            c * sinc * (0.42 + 0.5 * (PI * u).cos() + 0.08 * (2.0 * PI * u).cos())
        };
        let gain: f64 = (-32..32).map(|x| kernel(f64::from(x))).sum();
        let h = |k| {
            dft(
                &mut (-32..32).map(|x| (f64::from(x), kernel(f64::from(x)) / gain)),
                k,
                1024,
            )
        };
        let s = |k| {
            dft(
                &mut (0..1024).map(|i| (i as f64, 1.0 - 2.0 * i as f64 / 1023.0)),
                k,
                1024,
            )
        };
        let magnitude = |(re, im): (f64, f64)| (re * re + im * im).sqrt();
        for (m, droop) in [(len / 4, 0.877), (len * 3 / 8, 0.717)] {
            assert!(
                (magnitude(h(m)) - droop).abs() < 1e-3,
                "|H({m})| = {}",
                magnitude(h(m))
            );
            let expected = (0..step).fold((0.0, 0.0), |(re, im), r| {
                let ((hr, hi), (sr, si)) = (h(m + len * r), s(m + len * r));
                (
                    re + (hr * sr - hi * si) / step as f64,
                    im + (hr * si + hi * sr) / step as f64,
                )
            });
            let actual = dft(
                &mut table
                    .iter()
                    .enumerate()
                    .map(|(j, v)| (j as f64, f64::from(*v))),
                m,
                len,
            );
            let error = magnitude((actual.0 - expected.0, actual.1 - expected.1));
            assert!(
                error < 1e-4 * magnitude(expected),
                "bin {m}: {actual:?} vs {expected:?}"
            );
        }
    }

    /// Every bank, at every morph, stays finite and inside a sane range over the whole keyboard, and each bank sounds
    /// different from the 303's own.
    #[test]
    fn every_bank_is_finite_bounded_and_its_own() {
        let mips = SawMips::get();
        for bank in 1..BANKS.len() as u8 {
            let mut differs = false;
            for note in [24.0f32, 48.0, 72.0, 96.0, 108.0] {
                let f = 440.0 * ((note - 69.0) / 12.0).exp2();
                let level = SawMips::level(f, 48_000.0);
                for w in [0.0f32, 0.25, 0.5, 0.75, 1.0] {
                    for k in 0..64 {
                        let phase = k as f32 / 64.0;
                        let v = oscillator(mips, level, phase, 0.5, w, bank);
                        assert!(
                            v.is_finite() && v.abs() < 2.5,
                            "bank {bank} note {note} w {w}: {v}"
                        );
                        differs |= (v - oscillator(mips, level, phase, 0.5, w, 0)).abs() > 0.05;
                    }
                }
            }
            assert!(differs, "bank {bank} equals the acid bank");
        }
    }

    /// The ten filter types have the shape of their names (gain in dB at 20 … 1600 Hz, the corner near 200 Hz).
    #[test]
    fn the_filter_types_have_the_shape_of_their_names() {
        let fs = 48_000.0f32;
        let response = |mode: u8| -> Vec<f32> {
            [20.0f32, 100.0, 300.0, 1600.0]
                .into_iter()
                .map(|hz| {
                    let mut l = DiodeLadder::new(fs);
                    let mut peak = 0.0f32;
                    for i in 0..48_000 {
                        let x = 0.1 * (std::f32::consts::TAU * hz * i as f32 / fs).sin();
                        let y = l.process(x, 1000.0, 0.0, fs, mode);
                        if i > 24_000 {
                            peak = peak.max(y.abs());
                        }
                    }
                    20.0 * (peak / 0.1).max(1e-6).log10()
                })
                .collect()
        };
        for mode in [0u8, 1, 2, 3, 4] {
            let r = response(mode);
            assert!(
                r[0] > r[3] + 8.0 && (r[0] - 5.0).abs() < 3.0,
                "low-pass {mode}: {r:?}"
            );
        }
        for mode in [7u8, 8] {
            let r = response(mode);
            assert!(
                r[3] > r[0] + 8.0 && r[3].abs() < 3.0,
                "high-pass {mode}: {r:?}"
            );
        }
        for mode in [5u8, 6] {
            let r = response(mode);
            assert!(
                r[2] > r[0] + 6.0 && r[2] > r[3] + 3.0,
                "band-pass {mode}: {r:?}"
            );
        }
        let r = response(9);
        assert!(
            r[1] < r[0] - 3.0 && r[1] < r[3] - 3.0 && r[0].abs() < 3.0,
            "notch: {r:?}"
        );
    }

    /// How far the bank's samples are from an ideal band-limited version of the same wave (dB under the signal; the
    /// ideal one keeps only the harmonics under Nyquist).
    fn alias_db(mips: &SawMips, bank: u8, w: f32, f: f32) -> f32 {
        let fs = 48_000.0f32;
        let level = SawMips::level(f, fs);
        let n_cycle = 2048usize;
        let cycle: Vec<f32> = (0..n_cycle)
            .map(|k| oscillator(mips, level, k as f32 / n_cycle as f32, 0.5, w, bank))
            .collect();
        let harmonics = ((0.5 * fs / f) as usize).min(n_cycle / 2 - 1);
        let mut re = vec![0.0f64; harmonics + 1];
        let mut im = vec![0.0f64; harmonics + 1];
        for h in 0..=harmonics {
            for (k, v) in cycle.iter().enumerate() {
                let a = std::f64::consts::TAU * (h * k) as f64 / n_cycle as f64;
                re[h] += f64::from(*v) * a.cos();
                im[h] -= f64::from(*v) * a.sin();
            }
        }
        let (mut err, mut sig) = (0.0f64, 0.0f64);
        for n in 0..4000 {
            let phase = (n as f64 * f64::from(f) / f64::from(fs)).fract();
            let naive = f64::from(oscillator(mips, level, phase as f32, 0.5, w, bank));
            let mut ideal = re[0] / n_cycle as f64;
            for h in 1..=harmonics {
                let a = std::f64::consts::TAU * h as f64 * phase;
                ideal += 2.0 * (re[h] * a.cos() - im[h] * a.sin()) / n_cycle as f64;
            }
            err += (naive - ideal).powi(2);
            sig += (ideal - re[0] / n_cycle as f64).powi(2);
        }
        (10.0 * (err / sig.max(1e-12)).max(1e-12).log10()) as f32
    }

    /// No bank carries a DC offset (it thumps through the filter at every note and crackles), and none folds much
    /// back above Nyquist anywhere on the keyboard (the 303's own saw is about -30 dB here).
    #[test]
    fn no_bank_has_a_dc_offset_and_none_aliases_badly() {
        let mips = SawMips::get();
        for bank in 1..BANKS.len() as u8 {
            for w in [0.0f32, 0.17, 0.5, 0.83, 1.0] {
                for f in [110.0f32, 440.0, 2093.0] {
                    let level = SawMips::level(f, 48_000.0);
                    let n = 512;
                    let mean: f32 = (0..n)
                        .map(|k| oscillator(mips, level, k as f32 / n as f32, 0.5, w, bank))
                        .sum::<f32>()
                        / n as f32;
                    assert!(
                        mean.abs() < 0.03,
                        "{} w {w} f {f}: DC {mean}",
                        BANKS[bank as usize]
                    );
                    let db = alias_db(mips, bank, w, f);
                    assert!(
                        db < -12.0,
                        "{} w {w} f {f}: aliasing {db} dB",
                        BANKS[bank as usize]
                    );
                }
            }
        }
    }

    /// A development aid, not a check: `cargo test --release bank_report -- --ignored --nocapture` prints the new banks'
    /// worst aliasing, peak and level (against the acid saw's 0.54), to set `BANK_GAIN` by.
    #[test]
    #[ignore]
    fn bank_report() {
        let mips = SawMips::get();
        for bank in 30..BANKS.len() as u8 {
            let (mut worst, mut peak, mut rms_sum, mut n_rms) = (-99.0f32, 0.0f32, 0.0f32, 0);
            for w in [0.0f32, 0.17, 0.5, 0.83, 1.0] {
                for f in [55.0f32, 110.0, 440.0, 2093.0] {
                    let level = SawMips::level(f, 48_000.0);
                    worst = worst.max(alias_db(mips, bank, w, f));
                    for k in 0..512 {
                        let v = oscillator(mips, level, k as f32 / 512.0, 0.5, w, bank);
                        peak = peak.max(v.abs());
                        rms_sum += v * v;
                        n_rms += 1;
                    }
                }
            }
            eprintln!(
                "REPORT {:10} alias {:6.1} dB peak {:5.2} rms {:5.2}",
                BANKS[bank as usize],
                worst,
                peak,
                (rms_sum / n_rms as f32).sqrt()
            );
        }
        let saw: f32 = (0..512)
            .map(|k| oscillator(mips, 20, k as f32 / 512.0, 0.5, 1.0, 0).powi(2))
            .sum();
        eprintln!("REPORT acid saw rms {:5.2}", (saw / 512.0).sqrt());
    }

    #[test]
    fn waveform_endpoints_are_pulse_and_saw() {
        let mips = SawMips::get();
        for phase in [0.1, 0.3, 0.6, 0.9] {
            // Saw: +1 → −1.
            let saw = oscillator(mips, 0, phase, 0.5, 1.0, 0);
            assert!((saw - (1.0 - 2.0 * phase)).abs() < 2e-3, "{saw}");
            // Pulse levels +2pw and 2pw − 2.
            for pw in [0.5, 0.25] {
                let pulse = oscillator(mips, 0, phase, pw, 0.0, 0);
                let expected = if phase < 1.0 - pw {
                    2.0 * pw
                } else {
                    2.0 * pw - 2.0
                };
                assert!(
                    (pulse - expected).abs() < 2e-3,
                    "pw {pw} φ {phase}: {pulse}"
                );
            }
        }
    }

    #[test]
    fn pulse_width_law() {
        let mut p = DEFAULTS;
        assert_eq!(pulse_width(&p, 0.0), 0.5);
        p[PW] = 1.0;
        assert!((pulse_width(&p, 0.0) - 0.95).abs() < 1e-6);
        p[LFO_TO_PW] = 1.0;
        assert_eq!(pulse_width(&p, 0.25), PW_MAX);
        p[PW] = 0.0;
        assert!((pulse_width(&p, 0.75) - 0.26).abs() < 1e-6);
    }

    #[test]
    fn accent_threshold_and_slide_back_keeps_the_accent() {
        let mut synth = TransistorBass::new(FS);
        synth.note_on(40, 98.0 / 127.0, 0.5);
        assert!(!synth.accent && !synth.sliding);
        synth.note_on(43, 99.0 / 127.0, 0.5);
        assert!(synth.accent && synth.sliding && synth.target == 43.0);
        synth.note_on(43, 0.1, 0.5);
        assert!(synth.accent, "a held key's note-on is ignored");
        synth.note_off(43);
        assert!(
            synth.accent && synth.sliding && synth.target == 40.0,
            "slide-back keeps the accent"
        );
        synth.note_on(45, 0.5, 0.5);
        synth.note_off(45);
        assert!(!synth.accent && synth.target == 40.0);
    }

    #[test]
    fn the_stack_holds_16_keys_and_drops_the_oldest() {
        let mut synth = TransistorBass::new(FS);
        for key in 0..17 {
            synth.note_on(key, 0.5, 0.5);
        }
        assert_eq!(synth.held, 16);
        assert_eq!(synth.keys[0], 1);
        synth.note_off(0);
        assert_eq!(synth.held, 16);
    }

    #[test]
    fn envelopes_decay_tenfold_per_t() {
        let mut synth = TransistorBass::new(FS);
        synth.set_parameter(DECAY, 0.5);
        synth.note_on(48, 0.5, 0.5);
        let meg_t = 0.2775 + 1.8825 * 0.25;
        run(&mut synth, (meg_t * FS) as usize);
        assert!((synth.meg - 0.1).abs() < 1e-3, "MEG {}", synth.meg);

        let mut synth = TransistorBass::new(FS);
        synth.note_on(48, 1.0, 0.5);
        run(&mut synth, (0.2775 * FS) as usize);
        assert!((synth.meg - 0.1).abs() < 1e-3, "accented MEG {}", synth.meg);
        run(&mut synth, FS as usize - (0.2775 * FS) as usize);
        assert!((synth.veg - 0.1).abs() < 1e-3, "VEG {}", synth.veg);
    }

    /// Sting's wide Decay: 0.03 s to 2.2 s over the knob, and an accented note follows the knob too.
    #[test]
    fn the_wide_decay_covers_the_knob_and_accents_follow_it() {
        let extras = Extras {
            wide_decay: true,
            ..Extras::default()
        };
        let mut synth = TransistorBass::new(FS);
        synth.set_extras(extras);
        synth.set_parameter(DECAY, 0.5);
        synth.note_on(48, 0.5, 0.5);
        let meg_t = MEG_T_MIN * (MEG_T_MAX / MEG_T_MIN).powf(0.5);
        run(&mut synth, (meg_t * f64::from(FS)) as usize);
        assert!((synth.meg - 0.1).abs() < 1e-3, "MEG {}", synth.meg);

        let mut synth = TransistorBass::new(FS);
        synth.set_extras(extras);
        synth.set_parameter(DECAY, 0.5);
        synth.note_on(48, 1.0, 0.5);
        run(&mut synth, (meg_t * ACCENT_FALL * f64::from(FS)) as usize);
        assert!((synth.meg - 0.1).abs() < 1e-3, "accented MEG {}", synth.meg);
    }

    #[test]
    fn a_slide_glides_with_t_50_ms() {
        let mut synth = TransistorBass::new(FS);
        synth.note_on(48, 0.5, 0.5);
        synth.note_on(60, 0.5, 0.5);
        run(&mut synth, (0.05 * FS) as usize);
        assert!((synth.pitch - (60.0 - 1.2)).abs() < 0.01, "{}", synth.pitch);
    }
}
