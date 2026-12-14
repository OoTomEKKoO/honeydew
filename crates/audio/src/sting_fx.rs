//! The FX page of the Sting (module type [`crate::sting::STING`]): a grit stage, a resonator and a modulation stage in
//! series after the voice, each with its mode switch. Everything is allocated in [`StingFx::new`] (the delay lines); the
//! audio callback only reads and writes them.
//!
//! - **Grit** (modes Off, Tube, 303, Clip, Fold, Crush): the 303 mode is the voice's own diode chain (it is inside the
//!   voice, so it is not done here). The others run on the voice's output: a one-pole high-pass first (Drive HP, 10 …
//!   400 Hz, so that the sub stays tight), the shaper by Drive, the wet signal by Vol, then the Mix against the dry.
//! - **Resonator** (Off, Phaser 4, Phaser 8, Comb +, Comb −, Formant): Freq tunes it, Res / FB is its resonance.
//! - **Space** (Off, Chorus, Flanger, Widener): Rate and Depth move a short delay (the widener is a Haas delay on the
//!   right channel), Mix against the dry.

use std::f32::consts::{PI, TAU};

/// The settings of the three stages for one block.
#[derive(Clone, Copy, Debug)]
pub struct FxSettings {
    /// The master switch: off, the signal passes untouched.
    pub on: bool,
    /// 0 Off, 1 Tube, 2 303 (in the voice), 3 Clip, 4 Fold, 5 Crush.
    pub grit: u8,
    pub drive: f32,
    pub drive_hp: f32,
    pub grit_mix: f32,
    pub vol: f32,
    /// 0 Off, 1 Phaser 4, 2 Phaser 8, 3 Comb +, 4 Comb −, 5 Formant.
    pub res: u8,
    pub res_freq: f32,
    pub res_fb: f32,
    pub res_mix: f32,
    /// 0 Off, 1 Chorus, 2 Flanger, 3 Widener.
    pub space: u8,
    pub rate: f32,
    pub depth: f32,
    pub space_mix: f32,
}

impl Default for FxSettings {
    fn default() -> Self {
        Self {
            on: true,
            grit: 0,
            drive: 0.3,
            drive_hp: 0.0,
            grit_mix: 1.0,
            vol: 0.5,
            res: 0,
            res_freq: 0.5,
            res_fb: 0.4,
            res_mix: 0.5,
            space: 0,
            rate: 0.3,
            depth: 0.4,
            space_mix: 0.5,
        }
    }
}

/// A one-pole low-pass state, the high-pass is the input minus it.
#[derive(Clone, Copy, Default)]
struct OnePole {
    z: f32,
}

impl OnePole {
    fn lp(&mut self, x: f32, a: f32) -> f32 {
        self.z += a * (x - self.z);
        self.z
    }
}

/// A Chamberlin state-variable band-pass.
#[derive(Clone, Copy, Default)]
struct Svf {
    low: f32,
    band: f32,
}

impl Svf {
    fn band(&mut self, x: f32, f: f32, q: f32) -> f32 {
        self.low += f * self.band;
        let high = x - self.low - q * self.band;
        self.band += f * high;
        self.band
    }
}

/// One channel's state.
#[derive(Clone, Default)]
struct Channel {
    hp: OnePole,
    crush_hold: f32,
    crush_count: f32,
    allpass: [f32; 8],
    phaser_last: f32,
    formant: [Svf; 2],
    comb: Vec<f32>,
    comb_pos: usize,
    comb_delay: f32,
    delay: Vec<f32>,
    delay_pos: usize,
    flanger_last: f32,
}

pub struct StingFx {
    fs: f32,
    channels: [Channel; 2],
    sweep: f32,
    lfo: f32,
}

/// The longest comb delay: 40 Hz.
const COMB_MIN_HZ: f32 = 40.0;
/// The delay lines of the space stage, in seconds.
const DELAY_S: f32 = 0.06;

impl StingFx {
    pub fn new(sample_rate: f32) -> Self {
        let fs = sample_rate.max(8000.0);
        let comb = (fs / COMB_MIN_HZ) as usize + 4;
        let delay = (fs * DELAY_S) as usize + 4;
        let channel = || Channel {
            comb: vec![0.0; comb],
            delay: vec![0.0; delay],
            comb_delay: fs / 440.0,
            ..Channel::default()
        };
        Self {
            fs,
            channels: [channel(), channel()],
            sweep: 0.0,
            lfo: 0.0,
        }
    }

    /// Clears every tail.
    pub fn reset(&mut self) {
        for c in &mut self.channels {
            c.comb.fill(0.0);
            c.delay.fill(0.0);
            c.allpass = [0.0; 8];
            c.phaser_last = 0.0;
            c.formant = [Svf::default(); 2];
            c.flanger_last = 0.0;
        }
    }

    /// Whether the settings change the signal at all.
    pub fn is_active(s: &FxSettings) -> bool {
        s.on && (matches!(s.grit, 1 | 3 | 4 | 5) || s.res > 0 || s.space > 0)
    }

    pub fn process(&mut self, left: &mut [f32], right: &mut [f32], s: &FxSettings) {
        if !Self::is_active(s) {
            return;
        }
        let frames = left.len().min(right.len());
        let fs = self.fs;
        let drive = s.drive.clamp(0.0, 1.0);
        let hp_a = 1.0 - (-TAU * 10.0 * 40f32.powf(s.drive_hp.clamp(0.0, 1.0)) / fs).exp();
        let gain = 1.0 + 24.0 * drive * drive;
        let vol = 2.0 * s.vol.clamp(0.0, 1.0);
        let freq = s.res_freq.clamp(0.0, 1.0);
        let fb = s.res_fb.clamp(0.0, 1.0);
        let rate_hz = 0.1 * 50f32.powf(s.rate.clamp(0.0, 1.0));
        let depth = s.depth.clamp(0.0, 1.0);
        let comb_len = self.channels[0].comb.len();
        let delay_len = self.channels[0].delay.len();
        for i in 0..frames {
            self.sweep = (self.sweep + 0.3 / fs).fract();
            self.lfo = (self.lfo + rate_hz / fs).fract();
            let input = [left[i], right[i]];
            let mut out = input;
            for (k, ch) in self.channels.iter_mut().enumerate() {
                let dry = out[k];
                let mut x = dry;
                // Grit.
                if matches!(s.grit, 1 | 3 | 4 | 5) {
                    let high = x - ch.hp.lp(x, hp_a);
                    let shaped = match s.grit {
                        1 => (high * gain).tanh() / gain.tanh().max(0.2),
                        3 => (high * gain).clamp(-1.0, 1.0),
                        4 => (high * gain * PI * 0.5).sin(),
                        _ => {
                            // Crush: fewer bits and a held sample.
                            let levels = (2.0f32).powf(12.0 - 9.0 * drive);
                            let hold = 1.0 + 15.0 * drive * drive;
                            ch.crush_count += 1.0;
                            if ch.crush_count >= hold {
                                ch.crush_count -= hold;
                                ch.crush_hold = (high * levels).round() / levels;
                            }
                            ch.crush_hold
                        }
                    };
                    x = dry + (shaped * vol - dry) * s.grit_mix.clamp(0.0, 1.0);
                }
                // Resonator.
                if s.res > 0 {
                    let wet_in = x;
                    let wet = match s.res {
                        1 | 2 => {
                            let stages = if s.res == 1 { 4 } else { 8 };
                            let centre =
                                100.0 * 60f32.powf(freq) * (0.7 * (TAU * self.sweep).sin()).exp2();
                            let t = (PI * (centre / fs).min(0.45)).tan();
                            let a = (t - 1.0) / (t + 1.0);
                            let mut y = wet_in + ch.phaser_last * 0.9 * fb;
                            for z in ch.allpass.iter_mut().take(stages) {
                                let v = a * y + *z;
                                *z = y - a * v;
                                y = v;
                            }
                            ch.phaser_last = y;
                            0.5 * (wet_in + y)
                        }
                        3 | 4 => {
                            let target = (fs / (COMB_MIN_HZ * 50f32.powf(freq)))
                                .clamp(2.0, comb_len as f32 - 2.0);
                            ch.comb_delay += (target - ch.comb_delay) * 0.002;
                            let read = (ch.comb_pos as f32 + comb_len as f32 - ch.comb_delay)
                                .rem_euclid(comb_len as f32);
                            let (i0, frac) = (read as usize % comb_len, read.fract());
                            let a = ch.comb[i0];
                            let b = ch.comb[(i0 + 1) % comb_len];
                            let delayed = a + (b - a) * frac;
                            let g = 0.95 * fb * if s.res == 3 { 1.0 } else { -1.0 };
                            let y = wet_in + g * delayed;
                            ch.comb[ch.comb_pos] = y.clamp(-4.0, 4.0);
                            ch.comb_pos = (ch.comb_pos + 1) % comb_len;
                            y * (1.0 - 0.5 * g.abs())
                        }
                        _ => {
                            // Formant: two band-passes on the vowels A E I O U, Freq picking the vowel.
                            const F1: [f32; 5] = [800.0, 400.0, 300.0, 450.0, 325.0];
                            const F2: [f32; 5] = [1150.0, 2000.0, 2500.0, 800.0, 700.0];
                            let pos = freq * 4.0;
                            let (a, frac) = ((pos as usize).min(3), pos.fract().min(1.0));
                            let lerp = |t: &[f32; 5]| t[a] + (t[a + 1] - t[a]) * frac;
                            let q = 1.0 / (2.0 + 18.0 * fb);
                            let f1 = 2.0 * (PI * lerp(&F1) / fs).sin();
                            let f2 = 2.0 * (PI * lerp(&F2) / fs).sin();
                            let b1 = ch.formant[0].band(wet_in, f1, q);
                            let b2 = ch.formant[1].band(wet_in, f2, q);
                            (b1 + 0.7 * b2) * (1.0 + 2.0 * fb)
                        }
                    };
                    x = wet_in + (wet - wet_in) * s.res_mix.clamp(0.0, 1.0);
                }
                // Space.
                if s.space > 0 {
                    ch.delay[ch.delay_pos] = x;
                    let side = if k == 0 { 0.0 } else { 0.5 };
                    let (delay_ms, feedback) = match s.space {
                        1 => (14.0 + 6.0 * depth * (TAU * (self.lfo + side)).sin(), 0.0),
                        2 => (1.6 + 1.3 * depth * (TAU * (self.lfo + side)).sin(), 0.55),
                        _ => (0.5 + 22.0 * depth, 0.0),
                    };
                    let samples = (delay_ms * 0.001 * fs).clamp(1.0, delay_len as f32 - 2.0);
                    let read = (ch.delay_pos as f32 + delay_len as f32 - samples)
                        .rem_euclid(delay_len as f32);
                    let (i0, frac) = (read as usize % delay_len, read.fract());
                    let a = ch.delay[i0];
                    let b = ch.delay[(i0 + 1) % delay_len];
                    let mut delayed = a + (b - a) * frac;
                    if s.space == 2 {
                        delayed += feedback * ch.flanger_last;
                        ch.flanger_last = delayed.clamp(-4.0, 4.0);
                    }
                    ch.delay_pos = (ch.delay_pos + 1) % delay_len;
                    // The widener keeps the left channel and delays the right one.
                    let wet = if s.space == 3 && k == 0 { x } else { delayed };
                    x += (wet - x) * s.space_mix.clamp(0.0, 1.0);
                }
                out[k] = if x.is_finite() { x } else { 0.0 };
            }
            left[i] = out[0];
            right[i] = out[1];
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const FS: f32 = 48_000.0;

    fn run(settings: FxSettings) -> (Vec<f32>, Vec<f32>) {
        let mut fx = StingFx::new(FS);
        let n = 24_000;
        let mut left: Vec<f32> = (0..n)
            .map(|i| 0.5 * (TAU * 110.0 * i as f32 / FS).sin())
            .collect();
        let mut right = left.clone();
        for (l, r) in left.chunks_mut(480).zip(right.chunks_mut(480)) {
            fx.process(l, r, &settings);
        }
        (left, right)
    }

    #[test]
    fn off_and_bypassed_pass_the_signal_untouched() {
        let reference = run(FxSettings {
            on: false,
            grit: 1,
            res: 3,
            space: 2,
            ..FxSettings::default()
        });
        let plain: Vec<f32> = (0..24_000)
            .map(|i| 0.5 * (TAU * 110.0 * i as f32 / FS).sin())
            .collect();
        assert_eq!(reference.0, plain);
        assert_eq!(run(FxSettings::default()).0, plain);
        // The voice's own diode chain is not done here.
        let d = FxSettings {
            grit: 2,
            ..FxSettings::default()
        };
        assert_eq!(run(d).0, plain);
    }

    #[test]
    fn every_mode_stays_finite_bounded_and_changes_the_sound() {
        let plain = run(FxSettings::default()).0;
        for (grit, res, space) in [
            (1, 0, 0),
            (3, 0, 0),
            (4, 0, 0),
            (5, 0, 0),
            (0, 1, 0),
            (0, 2, 0),
            (0, 3, 0),
            (0, 4, 0),
            (0, 5, 0),
            (0, 0, 1),
            (0, 0, 2),
            (0, 0, 3),
        ] {
            let settings = FxSettings {
                grit,
                res,
                space,
                drive: 1.0,
                res_fb: 1.0,
                depth: 1.0,
                ..FxSettings::default()
            };
            let (l, r) = run(settings);
            assert!(
                l.iter().chain(&r).all(|v| v.is_finite() && v.abs() < 8.0),
                "{grit} {res} {space}"
            );
            let diff: f32 = l
                .iter()
                .chain(&r)
                .zip(plain.iter().chain(&plain))
                .map(|(a, b)| (a - b).abs())
                .sum();
            assert!(diff > 1.0, "{grit} {res} {space} does nothing");
        }
    }

    #[test]
    fn the_widener_makes_a_mono_signal_stereo() {
        let (l, r) = run(FxSettings {
            space: 3,
            space_mix: 1.0,
            depth: 0.6,
            ..FxSettings::default()
        });
        let diff: f32 = l.iter().zip(&r).map(|(a, b)| (a - b).abs()).sum();
        assert!(diff > 10.0);
    }
}
