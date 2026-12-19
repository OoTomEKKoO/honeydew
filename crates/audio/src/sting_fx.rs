//! The FX page of the Sting (module type [`crate::sting::STING`]): a grit stage, a resonator and a modulation stage in
//! series after the voice, each with its mode switch. Everything is allocated in [`StingFx::new`] (the delay lines); the
//! audio callback only reads and writes them.
//!
//! - **Grit** (modes Off, Tube, 303, Clip, Fold, Crush): the 303 mode is the voice's own diode chain (it is inside the
//!   voice, so it is not done here). The others run on the voice's output: a one-pole high-pass first (Drive HP, 10 …
//!   400 Hz, so that the sub stays tight), the shaper by Drive, the wet signal by Vol, then the Mix against the dry.
//! - **Resonator** (ten modes, [`RES_MODES`]): Freq tunes it, Res / FB is its resonance.
//! - **Shift** (Off, Ring, Shift, Pitch): a ring modulator, a frequency shifter (a Hilbert pair of all-passes) and a
//!   pitch shifter (two crossfading read heads on a delay line); Amount sets the frequency or the interval.
//! - **Space** (Off, Chorus, Flanger, Widener): Rate and Depth move a short delay (the widener is a Haas delay on the
//!   right channel), Mix against the dry.
//!
//! The page has four places and four categories: the order of the places is the order the stages run in
//! ([`FxSettings::order`], entries 0 … 3), and a category that has no place does not run.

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
    /// The low-pass after the shaper: 1 is open (off), lower takes the highs off (about 20 kHz … 800 Hz).
    pub drive_lp: f32,
    pub grit_mix: f32,
    pub vol: f32,
    /// The resonator's mode, 0 … 9 ([`RES_MODES`]).
    pub res: u8,
    pub res_freq: f32,
    pub res_fb: f32,
    pub res_mix: f32,
    /// 0 Off, 1 Ring, 2 Shift, 3 FM, 4 Square ring.
    pub shift: u8,
    pub shift_amt: f32,
    pub shift_mix: f32,
    /// 0 Off, 1 Chorus, 2 Flanger, 3 Widener.
    pub space: u8,
    pub rate: f32,
    pub depth: f32,
    pub space_mix: f32,
    /// 1 while an accented step sounds, else 0, and how much each stage (grit, resonator, shift, space) follows it:
    /// 0 the stage runs as set, 1 it is only there on accents (and pushed: more drive, feedback, shift or depth).
    pub accent: f32,
    pub acc: [f32; 4],
    /// The four places: the category in each (0 grit, 1 resonator, 2 shift, 3 space), first place first.
    /// A category in no place does not run; one in two places runs in the first only.
    pub order: [u8; 4],
}

impl Default for FxSettings {
    fn default() -> Self {
        Self {
            on: true,
            grit: 0,
            drive: 0.3,
            drive_hp: 0.0,
            drive_lp: 1.0,
            grit_mix: 1.0,
            vol: 0.5,
            res: 0,
            res_freq: 0.5,
            res_fb: 0.4,
            res_mix: 0.4,
            shift: 0,
            shift_amt: 0.3,
            shift_mix: 0.4,
            space: 0,
            rate: 0.3,
            depth: 0.4,
            space_mix: 0.5,
            accent: 0.0,
            acc: [0.0; 4],
            order: [0, 1, 2, 3],
        }
    }
}

/// The resonator's modes, by menu index. The six old ones keep the places an old song's `i / 5` rounds to on ten items
/// (0, 2, 4, 5, 7, 9), so that songs saved with the six-item menu still open on the same mode.
pub const RES_MODES: [&str; 10] = [
    "OFF", "PHASER 2", "PHASER 4", "PHASER 6", "PHASER 8", "COMB +", "COMB 2X", "COMB -", "BELL",
    "FORMANT",
];

/// The 24 orders of the four stages, by index (the number of a permutation in lexicographic order).
pub fn order_from_index(index: usize) -> [u8; 4] {
    let mut pool = vec![0u8, 1, 2, 3];
    let mut left = index.min(23);
    let mut order = [0u8; 4];
    for (slot, factor) in [6usize, 2, 1, 1].into_iter().enumerate() {
        let pick = (left / factor).min(pool.len() - 1);
        left -= pick * factor;
        order[slot] = pool.remove(pick);
    }
    order
}

/// The index of an order (the inverse of [`order_from_index`]); anything that is not a permutation counts as the first.
pub fn index_of_order(order: [u8; 4]) -> usize {
    (0..24).find(|&i| order_from_index(i) == order).unwrap_or(0)
}

/// The order a param value (0 … 1 over the 24 orders) stands for, and the value of an order.
pub fn order_of(value: f32) -> [u8; 4] {
    order_from_index((value.clamp(0.0, 1.0) * 23.0).round() as usize)
}

pub fn order_value(order: [u8; 4]) -> f32 {
    index_of_order(order) as f32 / 23.0
}

/// The names of the four categories, by stage number.
pub const CATEGORIES: [&str; 4] = ["DRIVE", "RESONATOR", "SHIFT", "SPACE"];

/// The categories in the places of `order` as the stages see them: a category that comes twice only counts the first
/// time (the repeat becomes 9, a stage that does not exist).
pub fn distinct(order: [u8; 4]) -> [u8; 4] {
    let mut out = order;
    for i in 0..4 {
        if order[..i].contains(&order[i]) {
            out[i] = 9;
        }
    }
    out
}

/// A number 0 … 1 that is the same for the same `n` and looks random (a splitmix step).
pub fn unit(n: u64) -> f32 {
    let mut z = n.wrapping_add(0x9E37_79B9_7F4A_7C15);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^= z >> 31;
    (z >> 40) as f32 / (1u64 << 24) as f32
}

/// The shifter's modes.
pub const SHIFT_MODES: [&str; 5] = ["OFF", "RING", "SHIFT", "FM", "SQUARE"];

/// The two all-pass chains of a Hilbert pair, as coefficients a² (Olli Niemitalo's 12-pole design): their outputs are
/// 90° apart over the whole audio band.
const HILBERT_A: [f32; 4] = [0.6923878, 0.936_065_4, 0.988_229_5, 0.998_748_8];
const HILBERT_B: [f32; 4] = [0.402_192_1, 0.856_171_1, 0.972_291, 0.995_288_5];

/// One chain of four second-order all-passes `(a + z⁻²) / (1 + a z⁻²)`.
#[derive(Clone, Copy, Default)]
struct Chain {
    x: [[f32; 2]; 4],
    y: [[f32; 2]; 4],
}

impl Chain {
    fn run(&mut self, input: f32, coefficients: &[f32; 4]) -> f32 {
        let mut v = input;
        for (s, &a2) in coefficients.iter().enumerate() {
            let a = a2 * a2;
            let out = a * v + self.x[s][1] - a * self.y[s][1];
            self.x[s] = [v, self.x[s][0]];
            self.y[s] = [out, self.y[s][0]];
            v = out;
        }
        v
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
    bell: [Svf; 3],
    hilbert: [Chain; 2],
    hilbert_prev: f32,
    pitch: Vec<f32>,
    pitch_pos: usize,
    /// The drive's low-pass and the second pole of each filter.
    lp: OnePole,
    lp2: OnePole,
    hp2: OnePole,
}

pub struct StingFx {
    fs: f32,
    channels: [Channel; 2],
    sweep: f32,
    lfo: f32,
    /// The ring modulator's and the shifter's oscillator (0 … 1) and the pitch shifter's read phase.
    shift_phase: f32,
    /// The modes now running (grit, resonator, shift, space), how far each stage is faded in (0 … 1), and the knobs
    /// smoothed toward the settings, so that a switch or a turn never clicks (`None` until the first block).
    cur: [u8; 4],
    gate: [f32; 4],
    smooth: Option<FxSettings>,
    /// The accent as an envelope: up at once on an accented step, down over about 150 ms.
    acc_env: f32,
    /// The order running now and how far it is faded in: a new order fades the stages out, swaps and fades back in.
    order_cur: [u8; 4],
    order_gate: f32,
}

/// The pitch shifter's window, seconds.
/// The frames per chunk the knobs are smoothed over.
const CHUNK: usize = 16;
const PITCH_WINDOW_S: f32 = 0.04;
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
            pitch: vec![0.0; (fs * PITCH_WINDOW_S) as usize + 8],
            comb_delay: fs / 440.0,
            ..Channel::default()
        };
        Self {
            fs,
            channels: [channel(), channel()],
            sweep: 0.0,
            lfo: 0.0,
            shift_phase: 0.0,
            cur: [0; 4],
            gate: [1.0; 4],
            smooth: None,
            acc_env: 0.0,
            order_cur: [0, 1, 2, 3],
            order_gate: 1.0,
        }
    }

    /// Clears every tail.
    pub fn reset(&mut self) {
        for c in &mut self.channels {
            c.comb.fill(0.0);
            c.delay.fill(0.0);
            c.pitch.fill(0.0);
            c.bell = [Svf::default(); 3];
            c.hilbert = [Chain::default(); 2];
            c.hilbert_prev = 0.0;
            c.allpass = [0.0; 8];
            c.phaser_last = 0.0;
            c.formant = [Svf::default(); 2];
            c.flanger_last = 0.0;
            c.lp = OnePole::default();
            c.lp2 = OnePole::default();
            c.hp2 = OnePole::default();
        }
    }

    /// Whether the settings change the signal at all.
    pub fn is_active(s: &FxSettings) -> bool {
        s.on && (matches!(s.grit, 1 | 3 | 4 | 5)
            || (s.grit == 2 && s.drive_lp < 0.999)
            || s.res > 0
            || s.shift > 0
            || s.space > 0)
    }

    /// Runs the page over a block: in chunks of [`CHUNK`] frames the knobs glide toward their settings, and a stage that
    /// changes its mode fades out, switches while silent and fades in again (about 3 ms each way).
    pub fn process(&mut self, left: &mut [f32], right: &mut [f32], s: &FxSettings) {
        let frames = left.len().min(right.len());
        // A category runs only when it has a place (the first place it is in).
        let places = distinct(s.order);
        let has = |c: u8| s.on && places.contains(&c);
        let want = [
            if has(0) && (matches!(s.grit, 1 | 3 | 4 | 5) || (s.grit == 2 && s.drive_lp < 0.999)) {
                s.grit
            } else {
                0
            },
            if has(1) { s.res } else { 0 },
            if has(2) { s.shift } else { 0 },
            if has(3) { s.space } else { 0 },
        ];
        if want == [0; 4] && self.cur == [0; 4] {
            self.smooth = Some(*s);
            return;
        }
        let k = 1.0 - (-(CHUNK as f32) / (self.fs * 0.012)).exp();
        let step = CHUNK as f32 / (self.fs * 0.003);
        let mut at = 0;
        while at < frames {
            let end = (at + CHUNK).min(frames);
            let sm = self.smooth.get_or_insert(*s);
            let glide = |a: &mut f32, b: f32| *a += (b - *a) * k;
            glide(&mut sm.drive, s.drive);
            glide(&mut sm.drive_hp, s.drive_hp);
            glide(&mut sm.drive_lp, s.drive_lp);
            glide(&mut sm.grit_mix, s.grit_mix);
            glide(&mut sm.vol, s.vol);
            glide(&mut sm.res_freq, s.res_freq);
            glide(&mut sm.res_fb, s.res_fb);
            glide(&mut sm.res_mix, s.res_mix);
            glide(&mut sm.shift_amt, s.shift_amt);
            glide(&mut sm.shift_mix, s.shift_mix);
            glide(&mut sm.rate, s.rate);
            glide(&mut sm.depth, s.depth);
            glide(&mut sm.space_mix, s.space_mix);
            let mut local = *sm;
            for (j, &wanted) in want.iter().enumerate() {
                if wanted != self.cur[j] {
                    self.gate[j] -= step;
                    if self.gate[j] <= 0.0 {
                        self.gate[j] = 0.0;
                        self.cur[j] = wanted;
                    }
                } else {
                    self.gate[j] = (self.gate[j] + step).min(1.0);
                }
            }
            // The accent envelope gates each stage by its amount and pushes the stage's main knob on accents.
            if s.accent > 0.5 {
                self.acc_env += (1.0 - self.acc_env) * 0.6;
            } else {
                self.acc_env *= (-(CHUNK as f32) / (self.fs * 0.15)).exp();
            }
            let env = self.acc_env;
            let [a_grit, a_res, a_shift, a_space] = s.acc.map(|a| a.clamp(0.0, 1.0));
            // Without an accent a stage is as loud as it is set, less its accent amount; on an accent it rises to as
            // wet as its amount lets it (all the way at 100 %) and its main knob is pushed (up to all the way).
            let level = |mix: f32, a: f32| {
                let quiet = mix * (1.0 - a);
                let loud = mix + (1.0 - mix) * a;
                quiet + (loud - quiet) * env
            };
            local.grit_mix = level(local.grit_mix, a_grit);
            local.res_mix = level(local.res_mix, a_res);
            local.shift_mix = level(local.shift_mix, a_shift);
            local.space_mix = level(local.space_mix, a_space);
            local.drive += (1.0 - local.drive) * a_grit * env;
            local.res_fb = (local.res_fb + 0.5 * a_res * env).min(1.0);
            local.res_freq = (local.res_freq + 0.35 * a_res * env).min(1.0);
            local.shift_amt = (local.shift_amt + 0.4 * a_shift * env).min(1.0);
            local.depth += (1.0 - local.depth) * a_space * env;
            local.rate = (local.rate + 0.25 * a_space * env).min(1.0);
            if s.order != self.order_cur {
                self.order_gate -= step;
                if self.order_gate <= 0.0 {
                    self.order_gate = 0.0;
                    self.order_cur = s.order;
                }
            } else {
                self.order_gate = (self.order_gate + step).min(1.0);
            }
            local.order = distinct(self.order_cur);
            local.grit_mix *= self.order_gate;
            local.res_mix *= self.order_gate;
            local.shift_mix *= self.order_gate;
            local.space_mix *= self.order_gate;
            local.on = true;
            local.grit = self.cur[0];
            local.res = self.cur[1];
            local.shift = self.cur[2];
            local.space = self.cur[3];
            local.grit_mix *= self.gate[0];
            local.res_mix *= self.gate[1];
            local.shift_mix *= self.gate[2];
            local.space_mix *= self.gate[3];
            self.run(&mut left[at..end], &mut right[at..end], &local);
            at = end;
        }
    }

    /// The stages over one chunk with settled settings.
    #[allow(clippy::collapsible_match)]
    fn run(&mut self, left: &mut [f32], right: &mut [f32], s: &FxSettings) {
        let frames = left.len().min(right.len());
        let fs = self.fs;
        let drive = s.drive.clamp(0.0, 1.0);
        let hp_a = 1.0
            - (-TAU * (20.0 * 1000f32.powf(s.drive_hp.clamp(0.0, 1.0))).min(0.45 * fs) / fs).exp();
        let gain = 1.0 + 24.0 * drive * drive;
        let vol = 2.0 * s.vol.clamp(0.0, 1.0);
        let freq = s.res_freq.clamp(0.0, 1.0);
        let fb = s.res_fb.clamp(0.0, 1.0);
        let rate_hz = 0.1 * 50f32.powf(s.rate.clamp(0.0, 1.0));
        let depth = s.depth.clamp(0.0, 1.0);
        let comb_len = self.channels[0].comb.len();
        let delay_len = self.channels[0].delay.len();
        // The drive's low-pass: open at 1 (20 kHz), down to 20 Hz at 0; the high-pass runs 20 Hz … 20 kHz over its knob.
        let lp_open = s.drive_lp >= 0.999;
        let lp_a = 1.0
            - (-TAU * (20.0 * 1000f32.powf(s.drive_lp.clamp(0.0, 1.0))).min(0.45 * fs) / fs).exp();
        for i in 0..frames {
            self.sweep = (self.sweep + 0.3 / fs).fract();
            self.lfo = (self.lfo + rate_hz / fs).fract();
            // The shifter's oscillator moves once per frame, for both channels.
            if s.shift > 0 {
                let amt = s.shift_amt.clamp(0.0, 1.0);
                let hz = match s.shift {
                    1 | 4 => 20.0 * 200f32.powf(amt),
                    _ => (amt - 0.5) * 2000.0,
                };
                self.shift_phase = (self.shift_phase + hz / fs).rem_euclid(1.0);
            }
            let input = [left[i], right[i]];
            let mut out = input;
            for (k, ch) in self.channels.iter_mut().enumerate() {
                let dry = out[k];
                let mut x = dry;
                // The four stages, in the order the page sets (Grit 0, Resonator 1, Shift 2, Space 3).
                for &stage in &s.order {
                    match stage {
                        0 => {
                            // Grit.
                            let dry_in = x;
                            if matches!(s.grit, 1 | 3 | 4 | 5) {
                                let high = x - ch.hp.lp(x, hp_a);
                                let high = high - ch.hp2.lp(high, hp_a);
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
                                let shaped = if lp_open {
                                    shaped
                                } else {
                                    let once = ch.lp.lp(shaped, lp_a);
                                    ch.lp2.lp(once, lp_a)
                                };
                                x = dry_in + (shaped * vol - dry_in) * s.grit_mix.clamp(0.0, 1.0);
                            } else if s.grit == 2 && !lp_open {
                                // The 303's diode chain is in the voice; only the low-pass is done here.
                                let once = ch.lp.lp(x, lp_a);
                                x = ch.lp2.lp(once, lp_a);
                            }
                        }
                        1 => {
                            // Resonator.
                            if s.res > 0 {
                                let wet_in = x;
                                let wet = match s.res {
                                    1..=4 => {
                                        let stages = [2, 4, 6, 8][usize::from(s.res) - 1];
                                        let centre = 100.0
                                            * 60f32.powf(freq)
                                            * (0.7 * (TAU * self.sweep).sin()).exp2();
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
                                    5..=7 => {
                                        let target = (fs / (COMB_MIN_HZ * 50f32.powf(freq)))
                                            .clamp(2.0, comb_len as f32 - 2.0);
                                        ch.comb_delay += (target - ch.comb_delay) * 0.002;
                                        let read = (ch.comb_pos as f32 + comb_len as f32
                                            - ch.comb_delay)
                                            .rem_euclid(comb_len as f32);
                                        let (i0, frac) = (read as usize % comb_len, read.fract());
                                        let a = ch.comb[i0];
                                        let b = ch.comb[(i0 + 1) % comb_len];
                                        let delayed = a + (b - a) * frac;
                                        let g = 0.95 * fb * if s.res == 7 { -1.0 } else { 1.0 };
                                        let y = wet_in + g * delayed;
                                        ch.comb[ch.comb_pos] = y.clamp(-4.0, 4.0);
                                        // COMB 2X: a second tap at one and a half times the delay thickens it.
                                        let second = if s.res == 6 {
                                            let read2 = (ch.comb_pos as f32 + comb_len as f32
                                                - (ch.comb_delay * 1.5).min(comb_len as f32 - 2.0))
                                            .rem_euclid(comb_len as f32);
                                            let (j, f2) =
                                                (read2 as usize % comb_len, read2.fract());
                                            let (a2, b2) =
                                                (ch.comb[j], ch.comb[(j + 1) % comb_len]);
                                            0.5 * g * (a2 + (b2 - a2) * f2)
                                        } else {
                                            0.0
                                        };
                                        ch.comb_pos = (ch.comb_pos + 1) % comb_len;
                                        (y + second) * (1.0 - 0.5 * g.abs())
                                    }
                                    8 => {
                                        // Bell: three resonant band-passes at inharmonic ratios, a struck-metal ring tuned by Freq.
                                        let base = 80.0 * 40f32.powf(freq);
                                        let q = 1.0 / (4.0 + 60.0 * fb);
                                        let mut sum = 0.0;
                                        for (n, ratio) in [1.0f32, 2.76, 5.4].iter().enumerate() {
                                            let f = 2.0
                                                * (PI * (base * ratio).min(0.4 * fs) / fs).sin();
                                            sum += ch.bell[n].band(wet_in, f, q) / (1.0 + n as f32);
                                        }
                                        sum * (1.0 + 3.0 * fb)
                                    }
                                    _ => {
                                        // Formant: two band-passes on the vowels A E I O U, Freq picking the vowel.
                                        const F1: [f32; 5] = [800.0, 400.0, 300.0, 450.0, 325.0];
                                        const F2: [f32; 5] = [1150.0, 2000.0, 2500.0, 800.0, 700.0];
                                        let pos = freq * 4.0;
                                        let (a, frac) =
                                            ((pos as usize).min(3), pos.fract().min(1.0));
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
                        }
                        2 => {
                            // Shift: ring modulator, frequency shifter, pitch shifter.
                            if s.shift > 0 {
                                let dry_in = x;
                                let wet = match s.shift {
                                    1 => {
                                        // Ring: the signal times a sine of 20 Hz … 4 kHz.
                                        dry_in * (TAU * self.shift_phase).sin() * 1.4
                                    }
                                    2 => {
                                        // Shift: every partial moves by the same number of Hz (−1 … +1 kHz, the middle is none).
                                        let i = ch.hilbert[0].run(dry_in, &HILBERT_A);
                                        let q = ch.hilbert[1].run(ch.hilbert_prev, &HILBERT_B);
                                        ch.hilbert_prev = dry_in;
                                        let (sin, cos) = (TAU * self.shift_phase).sin_cos();
                                        i * cos - q * sin
                                    }
                                    3 => {
                                        // FM: the tone bends its own delay time (0.2 … 5 ms), so it frequency-modulates itself.
                                        let len = ch.pitch.len();
                                        ch.pitch[ch.pitch_pos] = dry_in;
                                        let swing_ms = 0.2 + 5.0 * s.shift_amt.clamp(0.0, 1.0);
                                        let delay = (0.5 + 0.5 * dry_in.clamp(-1.0, 1.0))
                                            * swing_ms
                                            * 0.001
                                            * fs
                                            + 2.0;
                                        let read = (ch.pitch_pos as f32 + len as f32 - delay)
                                            .rem_euclid(len as f32);
                                        let (j, f) = (read as usize % len, read.fract());
                                        let v = ch.pitch[j]
                                            + (ch.pitch[(j + 1) % len] - ch.pitch[j]) * f;
                                        ch.pitch_pos = (ch.pitch_pos + 1) % len;
                                        v
                                    }
                                    _ => {
                                        // Square: the ring modulator with a (softened) square wave as the carrier: harder and
                                        // more intense than the sine ring, the odd harmonics of the carrier show up as extra bands.
                                        dry_in * (4.0 * (TAU * self.shift_phase).sin()).tanh() * 1.2
                                    }
                                };
                                x += (wet - x) * s.shift_mix.clamp(0.0, 1.0);
                            }
                        }
                        3 => {
                            // Space.
                            if s.space > 0 {
                                ch.delay[ch.delay_pos] = x;
                                let side = if k == 0 { 0.0 } else { 0.5 };
                                let (delay_ms, feedback) = match s.space {
                                    1 => {
                                        (14.0 + 6.0 * depth * (TAU * (self.lfo + side)).sin(), 0.0)
                                    }
                                    2 => {
                                        (1.6 + 1.3 * depth * (TAU * (self.lfo + side)).sin(), 0.55)
                                    }
                                    _ => (0.5 + 22.0 * depth, 0.0),
                                };
                                let samples =
                                    (delay_ms * 0.001 * fs).clamp(1.0, delay_len as f32 - 2.0);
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
                        }
                        _ => {}
                    }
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
        for (grit, res, space, shift) in [
            (1, 0, 0, 0),
            (3, 0, 0, 0),
            (4, 0, 0, 0),
            (5, 0, 0, 0),
            (0, 1, 0, 0),
            (0, 2, 0, 0),
            (0, 3, 0, 0),
            (0, 4, 0, 0),
            (0, 5, 0, 0),
            (0, 6, 0, 0),
            (0, 7, 0, 0),
            (0, 8, 0, 0),
            (0, 9, 0, 0),
            (0, 0, 1, 0),
            (0, 0, 2, 0),
            (0, 0, 3, 0),
            (0, 0, 0, 1),
            (0, 0, 0, 2),
            (0, 0, 0, 3),
            (0, 0, 0, 4),
        ] {
            let settings = FxSettings {
                grit,
                res,
                space,
                shift,
                shift_amt: 0.8,
                shift_mix: 1.0,
                drive: 1.0,
                res_fb: 1.0,
                depth: 1.0,
                ..FxSettings::default()
            };
            let (l, r) = run(settings);
            assert!(
                l.iter().chain(&r).all(|v| v.is_finite() && v.abs() < 8.0),
                "{grit} {res} {space} {shift}"
            );
            let diff: f32 = l
                .iter()
                .chain(&r)
                .zip(plain.iter().chain(&plain))
                .map(|(a, b)| (a - b).abs())
                .sum();
            assert!(diff > 1.0, "{grit} {res} {space} {shift} does nothing");
        }
    }

    /// Switching a stage on while a tone plays must not click: no sample jumps by much more than the tone itself moves.
    #[test]
    fn switching_a_mode_on_does_not_click() {
        for (grit, res, space, shift) in [
            (1, 0, 0, 0),
            (0, 5, 0, 0),
            (0, 0, 2, 0),
            (0, 0, 0, 1),
            (0, 0, 0, 3),
        ] {
            let mut fx = StingFx::new(FS);
            let tone = |i: usize| 0.4 * (TAU * 110.0 * i as f32 / FS).sin();
            let mut out = Vec::new();
            for block in 0..60 {
                let mut l: Vec<f32> = (0..256).map(|i| tone(block * 256 + i)).collect();
                let mut r = l.clone();
                // Off for the first 20 blocks, then the stage comes on.
                let s = FxSettings {
                    on: block >= 20,
                    grit,
                    res,
                    space,
                    shift,
                    grit_mix: 1.0,
                    res_mix: 1.0,
                    shift_mix: 1.0,
                    space_mix: 1.0,
                    ..FxSettings::default()
                };
                fx.process(&mut l, &mut r, &s);
                out.extend(l);
            }
            let worst = out
                .windows(2)
                .skip(20 * 256)
                .map(|w| (w[1] - w[0]).abs())
                .fold(0.0, f32::max);
            assert!(
                worst < 0.9,
                "{grit} {res} {space} {shift}: a step of {worst}"
            );
        }
    }

    /// The accent amount makes a stage sound only on accents: at 1 a plain step leaves the signal alone, an accent
    /// changes it.
    #[test]
    fn the_accent_amount_keeps_a_stage_for_accents_only() {
        let plain = run(FxSettings::default()).0;
        for (stage, set) in [
            (
                0usize,
                FxSettings {
                    grit: 1,
                    ..FxSettings::default()
                },
            ),
            (
                1,
                FxSettings {
                    res: 3,
                    res_mix: 1.0,
                    ..FxSettings::default()
                },
            ),
            (
                2,
                FxSettings {
                    shift: 1,
                    shift_mix: 1.0,
                    ..FxSettings::default()
                },
            ),
            (
                3,
                FxSettings {
                    space: 2,
                    space_mix: 1.0,
                    ..FxSettings::default()
                },
            ),
        ] {
            let mut acc = [0.0; 4];
            acc[stage] = 1.0;
            let quiet = run(FxSettings {
                acc,
                accent: 0.0,
                ..set
            })
            .0;
            let loud = run(FxSettings {
                acc,
                accent: 1.0,
                ..set
            })
            .0;
            let diff =
                |a: &[f32], b: &[f32]| a.iter().zip(b).map(|(x, y)| (x - y).abs()).sum::<f32>();
            assert!(
                diff(&quiet, &plain) < 1.0,
                "stage {stage} sounds without an accent"
            );
            assert!(
                diff(&loud, &plain) > 5.0,
                "stage {stage} is silent on an accent"
            );
        }
    }

    #[test]
    fn the_orders_are_the_24_permutations_and_the_order_changes_the_sound() {
        let mut seen = std::collections::BTreeSet::new();
        for i in 0..24 {
            let o = order_from_index(i);
            let mut sorted = o;
            sorted.sort_unstable();
            assert_eq!(sorted, [0, 1, 2, 3]);
            assert_eq!(index_of_order(o), i);
            assert_eq!(order_of(order_value(o)), o);
            seen.insert(o);
        }
        assert_eq!(seen.len(), 24);
        assert_eq!(order_from_index(0), [0, 1, 2, 3]);
        // A hard grit then a ring modulator is not a ring modulator then a hard grit.
        let base = FxSettings {
            grit: 3,
            drive: 0.9,
            grit_mix: 1.0,
            shift: 1,
            shift_amt: 0.4,
            shift_mix: 1.0,
            ..FxSettings::default()
        };
        let first = run(base).0;
        let swapped = run(FxSettings {
            order: [2, 1, 0, 3],
            ..base
        })
        .0;
        let diff: f32 = first.iter().zip(&swapped).map(|(a, b)| (a - b).abs()).sum();
        assert!(diff > 5.0, "{diff}");
        assert!(swapped.iter().all(|v| v.is_finite()));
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

    fn energy(v: &[f32]) -> f32 {
        v.iter().map(|x| x * x).sum::<f32>()
    }

    #[test]
    fn the_drive_low_pass_takes_the_highs_off() {
        let high = |lp: f32| {
            let mut fx = StingFx::new(FS);
            let mut left: Vec<f32> = (0..24_000)
                .map(|i| 0.4 * (TAU * 8000.0 * i as f32 / FS).sin())
                .collect();
            let mut right = left.clone();
            let s = FxSettings {
                grit: 3,
                drive: 0.3,
                drive_lp: lp,
                ..FxSettings::default()
            };
            for (l, r) in left.chunks_mut(480).zip(right.chunks_mut(480)) {
                fx.process(l, r, &s);
            }
            energy(&left[12_000..])
        };
        assert!(high(0.1) < 0.2 * high(1.0), "{} {}", high(0.1), high(1.0));
        // The 303's own mode (done in the voice) still gets the low-pass here.
        let mut fx = StingFx::new(FS);
        let mut left: Vec<f32> = (0..24_000)
            .map(|i| 0.4 * (TAU * 8000.0 * i as f32 / FS).sin())
            .collect();
        let mut right = left.clone();
        let s = FxSettings {
            grit: 2,
            drive_lp: 0.1,
            ..FxSettings::default()
        };
        assert!(StingFx::is_active(&s));
        for (l, r) in left.chunks_mut(480).zip(right.chunks_mut(480)) {
            fx.process(l, r, &s);
        }
        // A 0.4 sine over 12 000 frames carries 960 of energy.
        assert!(energy(&left[12_000..]) < 0.2 * 960.0);
    }

    #[test]
    fn a_category_without_a_place_does_not_run_and_a_repeat_runs_once() {
        let plain = run(FxSettings::default()).0;
        let no_place = run(FxSettings {
            space: 2,
            space_mix: 1.0,
            order: [0, 1, 2, 9],
            ..FxSettings::default()
        })
        .0;
        assert_eq!(no_place, plain);
        assert_eq!(distinct([3, 3, 1, 3]), [3, 9, 1, 9]);
        let once = run(FxSettings {
            space: 3,
            order: [3, 1, 2, 0],
            ..FxSettings::default()
        })
        .0;
        let twice = run(FxSettings {
            space: 3,
            order: [3, 3, 3, 3],
            ..FxSettings::default()
        })
        .0;
        assert_eq!(once, twice);
    }
}
