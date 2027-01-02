//! The Analyzer (module type [`ANALYZER`]): its params, and the little it does to the sound when it is asked to, so that
//! what PHASE and STEREO show can be mended where it is seen: SHIFT and FLIP move and turn the track against another one,
//! MONO TO puts its lows in the middle. At rest the sound goes through bit by bit. What it shows is
//! [`crate::analysis::analyzer`].

use crate::biquad::flush;

pub const ANALYZER: u16 = 26;

pub const PAGE: usize = 1;
/// How much later the sound goes out, 0 … [`MOST_MS`].
pub const SHIFT: usize = 2;
pub const FLIP: usize = 3;
pub const MONO_TO: usize = 4;
/// Up to which pitch PHASE listens.
pub const UP_TO: usize = 5;
pub const BEATS: usize = 6;
pub const SPAN: usize = 7;
pub const ZOOM: usize = 8;
/// Which part of the span a zoomed SCOPE shows.
pub const PLACE: usize = 9;
pub const HEIGHT: usize = 10;
/// The spectrum as it is, its mean or its peaks.
pub const HOLD: usize = 11;
pub const TARGET: usize = 12;
pub const TIME: usize = 13;
/// STEREO over the pitches, or as a cloud.
pub const CLOUD: usize = 14;
pub const SPEED: usize = 15;
pub const TILT: usize = 16;
/// What is listened to: left, right or both.
pub const CHANNEL: usize = 17;
pub const DC_BLOCK: usize = 18;
pub const GAIN: usize = 19;
/// The pitch of A4.
pub const TUNING: usize = 20;
/// The spectrum over hertz instead of octaves.
pub const LINEAR: usize = 21;
pub const METER: usize = 22;
pub const PARAMS: usize = 23;

/// The settings that are on the screen and in the engine, not in the song: both sides as one, and the meters anew (each
/// other value).
pub const HEAR_MONO: u32 = 9003;
pub const RESET: u32 = 9004;
/// The page that is looked at, which is no edit of the song.
pub const PAGE_NOW: u32 = 9005;

pub fn screen_only(key: u32) -> bool {
    [HEAR_MONO, RESET, PAGE_NOW].contains(&key)
}

pub const PAGES: [&str; 5] = ["SPECTRUM", "PHASE", "SCOPE", "LEVEL", "STEREO"];
pub const SPECTRUM: usize = 0;
pub const PHASE: usize = 1;
pub const SCOPE: usize = 2;
pub const LEVEL: usize = 3;
pub const STEREO: usize = 4;
pub const BEAT_ITEMS: [&str; 2] = ["1 BEAT", "1 BAR"];
pub const SPAN_ITEMS: [&str; 4] = ["1/4", "1/2", "1 BEAT", "1 BAR"];
pub const HOLD_ITEMS: [&str; 3] = ["LIVE", "AVERAGE", "PEAKS"];
pub const CLOUD_ITEMS: [&str; 2] = ["BY PITCH", "CLOUD"];
pub const CHANNEL_ITEMS: [&str; 3] = ["LEFT", "RIGHT", "L + R"];
pub const SCALE_ITEMS: [&str; 2] = ["OCTAVES", "HERTZ"];
/// SHORT is the loudness of 0.4 s, LONG of 3 s.
pub const METER_ITEMS: [&str; 5] = ["SHORT", "LONG", "HIGHEST", "AVERAGE", "PEAK"];
pub const METERS: usize = METER_ITEMS.len();

pub const MOST_MS: f32 = 20.0;

pub const DEFAULTS: [f32; PARAMS] = {
    let mut d = [0.0; PARAMS];
    d[0] = 1.0;
    // 150 Hz.
    d[UP_TO] = 0.157_7;
    d[SPAN] = 1.0 / 3.0;
    d[HEIGHT] = 0.5;
    // -8 LUFS, half a minute.
    d[TARGET] = 0.8;
    d[TIME] = 0.4;
    d[SPEED] = 0.5;
    // 4.5 dB an octave.
    d[TILT] = 0.6875;
    d[CHANNEL] = 1.0;
    d[GAIN] = 0.5;
    d[TUNING] = 0.5;
    d
};

/// Which of `n` items the value is.
pub fn item(v: f32, n: usize) -> usize {
    (v.clamp(0.0, 1.0) * (n - 1) as f32).round() as usize
}

pub fn item_value(k: usize, n: usize) -> f32 {
    k as f32 / (n - 1) as f32
}

pub fn shift_ms(v: f32) -> f32 {
    MOST_MS * v
}

/// Where MONO TO ends, Hz; `None` while it is off.
pub fn mono_hz(v: f32) -> Option<f32> {
    (v > 0.01).then(|| 40.0 * 12.5f32.powf(v))
}

pub fn up_to_hz(v: f32) -> f32 {
    60.0 * (20_000.0f32 / 60.0).powf(v)
}

pub fn zoom(v: f32) -> f32 {
    16f32.powf(v)
}

pub fn height_db(v: f32) -> f32 {
    48.0 * v - 24.0
}

pub fn target_lufs(v: f32) -> f32 {
    20.0 * v - 24.0
}

pub fn target_value(lufs: f32) -> f32 {
    ((lufs + 24.0) / 20.0).clamp(0.0, 1.0)
}

pub fn time_s(v: f32) -> f32 {
    50.0 * v + 10.0
}

/// How fast the spectrum falls, dB a second.
pub fn fall(v: f32) -> f32 {
    60.0 * 16f32.powf(v - 0.5)
}

pub fn tilt_db(v: f32) -> f32 {
    24.0 * v - 12.0
}

pub fn gain(v: f32) -> f32 {
    10f32.powf(2.0 * v - 1.0)
}

pub fn tuning_hz(v: f32) -> f32 {
    400.0 + 80.0 * v
}

/// The beats the window of `page` spans.
pub fn beats(params: &[f32], page: usize) -> f32 {
    let v = |k: usize| params.get(k).copied().unwrap_or(DEFAULTS[k]);
    match page {
        PHASE => [1.0, 4.0][item(v(BEATS), BEAT_ITEMS.len())],
        _ => [0.25, 0.5, 1.0, 4.0][item(v(SPAN), SPAN_ITEMS.len())],
    }
}

/// An Analyzer saved when it had no params but its switch: `old` are the settings it kept, by their numbers.
pub fn upgrade(params: &mut [f32], old: impl Fn(u32) -> Option<f32>) {
    if params.len() < PARAMS {
        return;
    }
    // Its pages were SPECTRUM, SCOPE, LOUDNESS, STEREO, PITCH and SETTINGS; its items counted from 0.
    let count = |n: u32| old(n).map(|v| v.round().max(0.0) as usize);
    if let Some(page) = count(19) {
        let page = [SPECTRUM, SCOPE, LEVEL, STEREO, SPECTRUM, SPECTRUM][page.min(5)];
        params[PAGE] = item_value(page, PAGES.len());
    }
    if let Some(k) = count(14) {
        params[CHANNEL] = item_value(k.min(2), 3);
    }
    if let Some(k) = count(15) {
        params[SPEED] = item_value(k.min(2), 3);
    }
    if let Some(k) = count(16) {
        params[DC_BLOCK] = if k == 0 { 1.0 } else { 0.0 };
    }
    if let Some(k) = count(4) {
        params[LINEAR] = k.min(1) as f32;
    }
    if let Some(k) = count(8) {
        params[METER] = item_value(k.min(METERS - 1), METERS);
    }
    for (n, p) in [(17, GAIN), (12, TUNING)] {
        if let Some(v) = old(n).filter(|v| (0.0..=1.0).contains(v)) {
            params[p] = v;
        }
    }
}

/// A Linkwitz-Riley high pass, for what MONO TO leaves of the sides.
#[derive(Clone, Copy, Default)]
struct Above {
    z: [[f32; 2]; 2],
}

impl Above {
    fn run(&mut self, mut x: f32, g: f32) -> f32 {
        let k = std::f32::consts::SQRT_2;
        let a = 1.0 / (1.0 + g * (g + k));
        for z in &mut self.z {
            let v3 = x - z[1];
            let v1 = a * (z[0] + g * v3);
            let v2 = z[1] + g * v1;
            *z = [flush(2.0 * v1 - z[0]), flush(2.0 * v2 - z[1])];
            x = x - k * v1 - v2;
        }
        x
    }
}

/// What the Analyzer does to the sound.
pub struct AnalyzerState {
    fs: f32,
    ring: Vec<[f32; 2]>,
    at: usize,
    /// In frames, now and where it is to go; the same of the sign, the sides' high pass and the two sides as one.
    shift: [f32; 2],
    sign: [f32; 2],
    mono: [f32; 2],
    low: [f32; 2],
    g: f32,
    sides: Above,
    glide: f32,
}

impl AnalyzerState {
    pub fn new(params: &[f32], fs: f32) -> Self {
        let mut state = Self {
            fs,
            ring: vec![[0.0; 2]; (0.001 * MOST_MS * fs) as usize + 4],
            at: 0,
            shift: [0.0; 2],
            sign: [1.0; 2],
            mono: [0.0; 2],
            low: [0.0; 2],
            g: 0.0,
            sides: Above::default(),
            glide: 1.0 - (-1000.0 / (12.0 * fs)).exp(),
        };
        state.refresh(params, fs);
        state.rest();
        state
    }

    pub fn refresh(&mut self, params: &[f32], _: f32) {
        let v = |k: usize| params.get(k).copied().unwrap_or(DEFAULTS[k]);
        self.shift[1] = 0.001 * shift_ms(v(SHIFT)) * self.fs;
        self.sign[1] = if v(FLIP) >= 0.5 { -1.0 } else { 1.0 };
        match mono_hz(v(MONO_TO)) {
            Some(hz) => {
                self.g = (std::f32::consts::PI * hz / self.fs).tan();
                self.low[1] = 1.0;
            }
            None => self.low[1] = 0.0,
        }
    }

    pub fn set_mono(&mut self, on: bool) {
        self.mono[1] = f32::from(on);
    }

    fn rest(&mut self) {
        for pair in [
            &mut self.shift,
            &mut self.sign,
            &mut self.mono,
            &mut self.low,
        ] {
            pair[0] = pair[1];
        }
    }

    pub fn reset(&mut self) {
        self.ring.fill([0.0; 2]);
        self.sides = Above::default();
        self.rest();
    }

    pub fn process_frame(&mut self, l: f32, r: f32) -> (f32, f32) {
        let n = self.ring.len();
        self.ring[self.at] = [l, r];
        let now = self.at;
        self.at = (self.at + 1) % n;
        for pair in [
            &mut self.shift,
            &mut self.sign,
            &mut self.mono,
            &mut self.low,
        ] {
            pair[0] += (pair[1] - pair[0]) * self.glide;
            if (pair[1] - pair[0]).abs() < 1e-4 {
                pair[0] = pair[1];
            }
        }
        let mut out = [l, r];
        if self.shift[0] > 0.0 {
            let (whole, part) = (self.shift[0] as usize, self.shift[0].fract());
            let (a, b) = (
                self.ring[(now + n - whole) % n],
                self.ring[(now + n - whole - 1) % n],
            );
            out = std::array::from_fn(|c| a[c] + (b[c] - a[c]) * part);
        }
        if self.sign[0] != 1.0 {
            out = out.map(|v| v * self.sign[0]);
        }
        let (low, mono) = (self.low[0], self.mono[0]);
        if low > 0.0 || mono > 0.0 {
            let (mid, side) = (0.5 * (out[0] + out[1]), 0.5 * (out[0] - out[1]));
            let above = self.sides.run(side, self.g);
            let side = (side + (above - side) * low) * (1.0 - mono);
            out = [mid + side, mid - side];
        }
        (out[0], out[1])
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::f32::consts::TAU;

    const FS: f32 = 48_000.0;

    fn with(set: &[(usize, f32)]) -> AnalyzerState {
        let mut p = DEFAULTS;
        set.iter().for_each(|&(k, v)| p[k] = v);
        AnalyzerState::new(&p, FS)
    }

    #[test]
    fn at_rest_the_sound_goes_through_bit_by_bit() {
        let mut state = with(&[]);
        for i in 0..2000 {
            let x = ((i as f32 * 0.37).sin(), (i as f32 * 0.11).cos());
            assert_eq!(state.process_frame(x.0, x.1), x);
        }
    }

    #[test]
    fn shift_delays_and_flip_turns() {
        // 480 frames are 10 ms.
        let mut state = with(&[(SHIFT, 0.5), (FLIP, 1.0)]);
        let x: Vec<f32> = (0..4000).map(|i| (i as f32 * 0.05).sin()).collect();
        let y: Vec<f32> = x.iter().map(|&x| state.process_frame(x, 0.0).0).collect();
        for i in 1000..4000 {
            assert!((y[i] + x[i - 480]).abs() < 1e-3, "{i}");
        }
    }

    #[test]
    fn mono_to_takes_the_low_sides_and_leaves_the_rest() {
        let level = |hz: f32| {
            let mut state = with(&[(MONO_TO, 0.6)]);
            let mut sum = 0.0;
            for i in 0..48_000 {
                let x = (TAU * hz * i as f32 / FS).sin();
                let (l, r) = state.process_frame(x, -x);
                assert!((l + r).abs() < 1e-5);
                sum += if i > 24_000 { l * l } else { 0.0 };
            }
            10.0 * (sum / 12_000.0f32).log10()
        };
        assert!(level(50.0) < -30.0, "{}", level(50.0));
        assert!(level(2000.0) > -0.2, "{}", level(2000.0));
    }

    #[test]
    fn an_old_analyzer_keeps_its_settings() {
        let mut p = DEFAULTS;
        upgrade(&mut p, |n| match n {
            19 => Some(2.0),
            14 => Some(0.0),
            16 => Some(0.0),
            17 => Some(0.75),
            _ => None,
        });
        assert_eq!(item(p[PAGE], 5), LEVEL);
        assert_eq!((p[CHANNEL], p[DC_BLOCK], p[GAIN]), (0.0, 1.0, 0.75));
        assert_eq!(p[SPEED], DEFAULTS[SPEED]);
    }
}
