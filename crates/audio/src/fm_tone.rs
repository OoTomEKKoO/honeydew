//! The tone of the MOD bar's FM source (owner, 28.12.): a modulator without a module of its own. It plays one plain wave a
//! key at a ratio of the key's pitch and stands in an [`FmLink`] in place of the osc above an FM Mod, so that the carrier is
//! bent voice by voice. It is never heard itself.
//!
//! Real time: its voices are part of it, nothing is allocated.

use std::f32::consts::TAU;
use std::sync::{Arc, OnceLock};

use crate::ProcessContext;
use crate::fm_mod::{self, FmLink, Modulator};
use crate::instrument::Instrument;
use crate::wavetable::{FRAME_LEN, FRAME_RMS, FrameTable, LEVELS};
use crate::wavetable_osc::MAX_VOICES;

pub const WAVES: [&str; 8] = [
    "SINE", "TRIANGLE", "SAW", "SQUARE", "PULSE", "ORGAN", "FORMANT", "NOISE",
];

/// Its pitch against the key's: as far down as up (owner, 29.12.).
pub const RATIOS: [(&str, f32); 27] = [
    ("1 : 16", 1.0 / 16.0),
    ("1 : 13", 1.0 / 13.0),
    ("1 : 11", 1.0 / 11.0),
    ("1 : 9", 1.0 / 9.0),
    ("1 : 8", 1.0 / 8.0),
    ("1 : 7", 1.0 / 7.0),
    ("1 : 6", 1.0 / 6.0),
    ("1 : 5", 1.0 / 5.0),
    ("1 : 4", 1.0 / 4.0),
    ("2 : 7", 2.0 / 7.0),
    ("1 : 3", 1.0 / 3.0),
    ("1 : 2", 1.0 / 2.0),
    ("2 : 3", 2.0 / 3.0),
    ("1 : 1", 1.0),
    ("3 : 2", 1.5),
    ("2 : 1", 2.0),
    ("3 : 1", 3.0),
    ("7 : 2", 3.5),
    ("4 : 1", 4.0),
    ("5 : 1", 5.0),
    ("6 : 1", 6.0),
    ("7 : 1", 7.0),
    ("8 : 1", 8.0),
    ("9 : 1", 9.0),
    ("11 : 1", 11.0),
    ("13 : 1", 13.0),
    ("16 : 1", 16.0),
];

/// The place in [`RATIOS`] of each of the 16 there were at first, which went down to 1 : 4 only.
pub const FIRST_RATIOS: [usize; 16] = [
    8, 11, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26,
];

/// The params of [`FmToneModule`]; 0 is Enable, as every module's.
pub const AMOUNT: usize = 1;
pub const WAVE: usize = 2;
pub const RATIO: usize = 3;
pub const FINE: usize = 4;
pub const FEEDBACK: usize = 5;
pub const VELOCITY: usize = 6;
pub const KEY_TRACK: usize = 7;
pub const ATTACK: usize = 8;
pub const DECAY: usize = 9;
pub const MULTIPLIER: usize = 10;
pub const ALIAS: usize = 11;
pub const PARAMS: usize = 12;

/// How long a voice goes on after its key while nothing says that what it bends still sounds ([`FmTone::heard`]), s.
const LAST_S: f32 = 0.2;

/// The entry of a list `n` long that a param at `v` names.
fn entry(v: f32, n: usize) -> usize {
    ((v.clamp(0.0, 1.0) * (n - 1) as f32).round() as usize).min(n - 1)
}

/// FINE in cents: half a tone to both sides.
pub fn cents(v: f32) -> f32 {
    100.0 * (v - 0.5)
}

/// `wave` at `x` cycles, −1 … 1. The noise is steps, so many a cycle.
pub fn wave(wave: usize, x: f32) -> f32 {
    let x = x.rem_euclid(1.0);
    match wave {
        0 => (TAU * x).sin(),
        1 => 1.0 - 4.0 * ((x + 0.25).fract() - 0.5).abs(),
        2 => 1.0 - 2.0 * x,
        3 => (1.0 - 2.0 * x).signum(),
        4 => (0.25 - x).signum(),
        5 => ((TAU * x).sin() + 0.6 * (2.0 * TAU * x).sin() + 0.4 * (4.0 * TAU * x).sin()) / 1.6,
        // A quick sine that dies away within the cycle.
        6 => (6.0 * TAU * x).sin() * (1.0 - x) * (1.0 - x),
        _ => {
            let k = (x * 16.0) as u32;
            let h = (k.wrapping_mul(0x9E37_79B9) ^ 0x5bd1_e995).wrapping_mul(0x85eb_ca6b);
            (h >> 16) as f32 / 32_767.5 - 1.0
        }
    }
}

/// The most of its own height FEEDBACK lets a tone push its phase by, in cycles: just short of 1/2π, where a sine has leaned
/// over into a saw. Past it the phase would run backwards, and the tone break into noise from one step of the knob to the
/// next (owner, 29.12.).
const MOST_BACK: f32 = 0.95 / TAU;

/// Where in its wave a tone with FEEDBACK at `v` is at `x` cycles, and how fast it goes there against its pitch. The sine
/// in the tone leans on itself, whatever wave it plays, so that the knob does the same to each and has no jump. `near`: about
/// where it was last, or `x`. A square's edges stand where a sine is zero: its sine is a quarter ahead, which moves them.
pub fn fed(wave: usize, x: f32, v: f32, near: f32) -> (f32, f32) {
    let by = MOST_BACK * v.clamp(0.0, 1.0);
    if by <= 0.0 {
        return (x, 1.0);
    }
    let ahead = if wave == 3 { 0.25 } else { 0.0 };
    let (mut at, mut slope) = (near, 1.0);
    // Newton: `at − by · sin(at) = x` has one answer.
    for _ in 0..4 {
        let (sin, cos) = (TAU * (at + ahead)).sin_cos();
        slope = 1.0 - TAU * by * cos;
        at -= ((at - by * sin - x) / slope).clamp(-0.08, 0.08);
        // The answer is never further from `x` than the push.
        at = at.clamp(x - by, x + by);
    }
    (at, 1.0 / slope)
}

/// A wave as the engine plays it: [`wave`] with no more overtones than there is room for, read from tables made once.
struct Pure {
    table: FrameTable,
    /// The table is brought to one loudness and stands around its middle: these bring back what the wave was.
    scale: f32,
    middle: f32,
}

impl Pure {
    fn new(which: usize) -> Self {
        let n = FRAME_LEN;
        let cycle: Vec<f32> = (0..n)
            .map(|i| wave(which, (i as f32 + 0.5) / n as f32))
            .collect();
        let middle = cycle.iter().sum::<f32>() / n as f32;
        let power = cycle.iter().map(|v| (v - middle).powi(2)).sum::<f32>() / n as f32;
        Self {
            table: FrameTable::from_cycles(&[cycle]).expect("a whole cycle of numbers"),
            scale: power.sqrt() / FRAME_RMS,
            middle,
        }
    }

    /// The wave at `x` cycles, one cycle taking `per` samples' share: nothing above `room` of half the rate it is read at.
    fn read(&self, x: f32, per: f32, room: f32) -> f32 {
        // Between two tables by how far the pitch is between them, so that a glide has no steps.
        let level = ((FRAME_LEN as f32) * per / room).max(1.0).log2();
        let level = level.min((LEVELS - 1) as f32);
        let (first, part) = (level as usize, level.fract());
        // Half a point on: that is where the cycle was measured.
        let phase = ((x - 0.5 / FRAME_LEN as f32).rem_euclid(1.0) as f64 * 4_294_967_296.0) as u32;
        // The finer of the two only where all of it fits.
        let of = |k: usize| self.table.pair(k.min(LEVELS - 1), 0.0).read(phase);
        let (a, b) = (of(first + 1), of(first + 2));
        self.middle + self.scale * (a + (b - a) * part)
    }
}

/// The waves but the noise, made on the app thread by the first tone.
fn pure() -> &'static [Pure; 7] {
    static ALL: OnceLock<[Pure; 7]> = OnceLock::new();
    ALL.get_or_init(|| std::array::from_fn(Pure::new))
}

/// The highest overtone of a tone, in Hz: what bends is heard as the brightness of what is bent, and one of these is as
/// bright as a voice gets.
const TOP_HZ: f32 = 15_000.0;

#[derive(Clone, Copy)]
struct Voice {
    key: i16,
    down: bool,
    /// Samples since the key went up.
    after: u32,
    phase: f32,
    /// The noise as it is, and where it goes.
    last: f32,
    goal: f32,
    /// How far its feedback pushes it now, in cycles.
    lean: f32,
    age: u32,
}

const IDLE: Voice = Voice {
    key: -1,
    down: false,
    after: 0,
    phase: 0.0,
    last: 0.0,
    goal: 0.0,
    lean: 0.0,
    age: 0,
};

/// The keys whose notes still sound after they went up, as what is bent has them: their tones go on (owner, 29.12.: with a
/// long RELEASE the plain synth came through).
pub(crate) type Heard = u128;

/// See the module.
pub struct FmTone {
    heard: Heard,
    sample_rate: f32,
    voices: [Voice; MAX_VOICES],
    wave: usize,
    ratio: f32,
    fine: f32,
    feedback: f32,
    /// Pitch Bend, in semitones.
    bend: f32,
    /// Where a slide has the notes, in semitones.
    slide: f32,
    count: u32,
    noise: u32,
}

impl FmTone {
    pub fn new(sample_rate: f32) -> Self {
        // The tables are there before the first note.
        let _ = pure();
        Self {
            heard: 0,
            sample_rate,
            voices: [IDLE; MAX_VOICES],
            wave: 0,
            ratio: 1.0,
            fine: 0.5,
            feedback: 0.0,
            bend: 0.0,
            slide: 0.0,
            count: 0,
            noise: 0x1234_5678,
        }
    }

    /// `keys` still sound in what the tone bends.
    pub(crate) fn heard(&mut self, keys: Heard) {
        self.heard = keys;
    }

    /// Every voice's next `frames` samples into its part of `buf`, `rate` values to each sample, and the keys the voices
    /// play, −1 for one at rest. The tone is made at the higher rate, not brought up to it: what it bends takes it as it is.
    pub(crate) fn render(
        &mut self,
        frames: usize,
        rate: usize,
        buf: &mut [f32],
    ) -> [i16; MAX_VOICES] {
        let mut keys = [-1; MAX_VOICES];
        let last = (LAST_S * self.sample_rate) as u32;
        let tune = self.bend + self.slide + cents(self.fine) / 100.0;
        let part = frames * rate;
        let high = self.sample_rate * rate as f32;
        let room = 2.0 * TOP_HZ.min(0.45 * self.sample_rate) / high;
        let waves = pure();
        for (slot, voice) in self.voices.iter_mut().enumerate() {
            let Some(out) = buf.get_mut(slot * part..(slot + 1) * part) else {
                break;
            };
            if voice.key < 0 {
                continue;
            }
            let heard = self.heard.checked_shr(voice.key as u32).unwrap_or(0) & 1 == 1;
            if !voice.down && !heard {
                voice.after = voice.after.saturating_add(frames as u32);
                if voice.after > last {
                    *voice = IDLE;
                    continue;
                }
            }
            keys[slot] = voice.key;
            let hz = 440.0 * ((f32::from(voice.key) - 69.0 + tune) / 12.0).exp2() * self.ratio;
            let step = (hz / high).min(0.45);
            for v in out {
                let near = voice.phase + voice.lean;
                let (at, fast) = fed(self.wave, voice.phase, self.feedback, near);
                voice.lean = at - voice.phase;
                *v = match waves.get(self.wave) {
                    Some(wave) => wave.read(at, step * fast, room),
                    None => {
                        // White, held for a sixteenth of a cycle, each step rounded to what the rate can carry.
                        if (at.rem_euclid(1.0) * 16.0).fract() < (16.0 * step * fast).min(1.0) {
                            self.noise ^= self.noise << 13;
                            self.noise ^= self.noise >> 17;
                            self.noise ^= self.noise << 5;
                            voice.goal = (self.noise >> 16) as f32 / 32_767.5 - 1.0;
                        }
                        voice.last += (voice.goal - voice.last) * (4.0 * room).min(1.0);
                        voice.last
                    }
                };
                voice.phase = (voice.phase + step).fract();
            }
        }
        keys
    }
}

impl Instrument for FmTone {
    fn set_parameter(&mut self, index: usize, value: f32) {
        match index {
            WAVE => self.wave = entry(value, WAVES.len()),
            RATIO => self.ratio = RATIOS[entry(value, RATIOS.len())].1,
            FINE => self.fine = value,
            FEEDBACK => self.feedback = value,
            _ => {}
        }
    }

    fn note_on(&mut self, key: u8, _velocity: f32, _pan: f32) {
        self.count = self.count.wrapping_add(1);
        let key = i16::from(key);
        let count = self.count;
        // Its own voice again, a free one, or the oldest, one whose key is up first.
        let slot = (self.voices.iter().position(|v| v.key == key))
            .or_else(|| self.voices.iter().position(|v| v.key < 0))
            .or_else(|| {
                (0..MAX_VOICES).min_by_key(|&k| {
                    let v = &self.voices[k];
                    (v.down, u32::MAX - count.wrapping_sub(v.age))
                })
            })
            .unwrap_or(0);
        let old = self.voices[slot];
        // A key struck again while its last note is still bent: it runs on, a start would be heard as a click.
        let on = old.key == key && old.after < (0.06 * self.sample_rate) as u32;
        self.voices[slot] = Voice {
            key,
            down: true,
            age: count,
            ..if on { old } else { IDLE }
        };
        self.voices[slot].after = 0;
    }

    fn note_off(&mut self, key: u8) {
        for v in self.voices.iter_mut().filter(|v| v.key == i16::from(key)) {
            v.down = false;
        }
    }

    fn all_notes_off(&mut self) {
        for v in &mut self.voices {
            v.down = false;
        }
    }

    fn reset(&mut self) {
        self.voices = [IDLE; MAX_VOICES];
    }

    fn set_slide(&mut self, pitch: f32, _: f32, _: f32) {
        self.slide = pitch;
    }

    /// It is never heard.
    fn process(&mut self, _: &mut [f32], _: &mut [f32], _: ProcessContext) {}

    fn set_controller(&mut self, index: usize, value: f32) {
        if index == 4 {
            self.bend = 4.0 * value - 2.0;
        }
    }
}

/// The source in its channel's rack: it hands the channel's notes and its knobs on into the link, and sounds nothing.
pub struct FmToneModule(pub Arc<FmLink>);

impl FmToneModule {
    /// App thread: the link of a new tone, for the carrier too.
    pub fn link(sample_rate: f32, max_block: usize) -> Arc<FmLink> {
        let tone = Modulator::Tone(Box::new(FmTone::new(sample_rate)));
        FmLink::new(tone, max_block)
    }

    fn with(&self, f: impl FnOnce(&mut dyn Instrument)) {
        if let Ok(mut modulator) = self.0.modulator.lock() {
            f(modulator.instrument());
        }
    }
}

impl Instrument for FmToneModule {
    fn set_parameter(&mut self, index: usize, value: f32) {
        let own = match index {
            0 => fm_mod::ENABLE,
            AMOUNT => fm_mod::AMOUNT,
            VELOCITY => fm_mod::VELOCITY,
            KEY_TRACK => fm_mod::KEY_TRACK,
            ATTACK => fm_mod::ATTACK,
            DECAY => fm_mod::DECAY,
            MULTIPLIER => fm_mod::MULTIPLIER,
            ALIAS => fm_mod::ALIAS,
            _ => return self.with(|tone| tone.set_parameter(index, value)),
        };
        self.0.set(own, value);
    }

    // Its keys come from what it bends ([`Toned`]): only that one hears a clip's notes, and behind the same note effects.
    fn note_on(&mut self, _: u8, _: f32, _: f32) {}

    fn note_off(&mut self, _: u8) {}

    fn all_notes_off(&mut self) {}

    fn reset(&mut self) {}

    fn process(&mut self, _: &mut [f32], _: &mut [f32], _: ProcessContext) {}

    fn set_controller(&mut self, index: usize, value: f32) {
        self.with(|tone| tone.set_controller(index, value));
    }
}

/// An instrument that an FM source bends: it hands every key it plays on to the tone first, so that the two always sound
/// the same notes, played live, from a clip or out of a note effect.
pub struct Toned {
    inner: Box<dyn Instrument>,
    link: Arc<FmLink>,
}

impl Toned {
    /// App thread: `inner` with the tone of `link`.
    pub fn new(inner: Box<dyn Instrument>, link: Arc<FmLink>) -> Self {
        Self { inner, link }
    }

    fn tone(&self, f: impl FnOnce(&mut dyn Instrument)) {
        if let Ok(mut modulator) = self.link.modulator.lock() {
            f(modulator.instrument());
        }
    }
}

impl Instrument for Toned {
    fn set_parameter(&mut self, index: usize, value: f32) {
        self.inner.set_parameter(index, value);
    }

    fn note_on(&mut self, key: u8, velocity: f32, pan: f32) {
        self.tone(|tone| tone.note_on(key, velocity, pan));
        self.inner.note_on(key, velocity, pan);
    }

    fn note_off(&mut self, key: u8) {
        self.tone(|tone| tone.note_off(key));
        self.inner.note_off(key);
    }

    fn all_notes_off(&mut self) {
        self.tone(|tone| tone.all_notes_off());
        self.inner.all_notes_off();
    }

    fn reset(&mut self) {
        self.tone(|tone| tone.reset());
        self.inner.reset();
    }

    fn process(&mut self, left: &mut [f32], right: &mut [f32], context: ProcessContext) {
        self.inner.process(left, right, context);
    }

    fn set_tempo_bpm(&mut self, bpm: f32) {
        self.inner.set_tempo_bpm(bpm);
    }

    fn set_controller(&mut self, index: usize, value: f32) {
        self.inner.set_controller(index, value);
    }

    fn takes_pedal(&self) -> bool {
        self.inner.takes_pedal()
    }

    fn set_setting(&mut self, key: u32, value: f32) {
        self.inner.set_setting(key, value);
    }

    fn set_slide(&mut self, pitch: f32, pan: f32, velocity: f32) {
        self.tone(|tone| tone.set_slide(pitch, pan, velocity));
        self.inner.set_slide(pitch, pan, velocity);
    }

    fn freezes_when_disabled(&self) -> bool {
        self.inner.freezes_when_disabled()
    }

    fn analysis(&self) -> &[f32] {
        self.inner.analysis()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// FEEDBACK leans the wave further with each step of its knob and never breaks it up.
    #[test]
    fn feedback_changes_the_tone_step_by_step() {
        let mut tone = FmTone::new(48_000.0);
        let mut buf = vec![0.0; MAX_VOICES * 960];
        let mut heard = |wave: usize, v: f32| {
            tone.reset();
            tone.set_parameter(WAVE, wave as f32 / 7.0);
            tone.set_parameter(FEEDBACK, v);
            tone.note_on(57, 1.0, 0.5);
            tone.render(960, 1, &mut buf);
            buf[..960].to_vec()
        };
        for (wave, name) in WAVES.iter().enumerate().take(7) {
            let mut last = heard(wave, 0.0);
            let straight = last.clone();
            let far = |a: &[f32], b: &[f32]| {
                (a.iter().zip(b).map(|(a, b)| (a - b).powi(2)).sum::<f32>() / 960.0).sqrt()
            };
            for k in 1..=40 {
                let now = heard(wave, k as f32 / 40.0);
                let step = far(&now, &last);
                assert!(step < 0.2, "{name}: {step} at step {k}");
                last = now;
            }
            assert!(far(&last, &straight) > 0.12, "{name}");
        }
    }

    #[test]
    fn every_wave_stays_in_its_room_and_a_voice_ends_after_its_key() {
        let mut tone = FmTone::new(48_000.0);
        let mut buf = vec![0.0; MAX_VOICES * 64];
        for (w, name) in WAVES.iter().enumerate() {
            tone.reset();
            tone.set_parameter(WAVE, w as f32 / 7.0);
            tone.set_parameter(FEEDBACK, 0.5);
            tone.note_on(60, 1.0, 0.5);
            let mut top = 0.0_f32;
            for _ in 0..40 {
                let keys = tone.render(64, 1, &mut buf);
                assert_eq!((keys[0], keys[1]), (60, -1));
                top = buf[..64].iter().fold(top, |t, v| t.max(v.abs()));
            }
            assert!((0.5..1.6).contains(&top), "{name}: {top}");
        }
        tone.note_off(60);
        (0..200).for_each(|_| {
            tone.render(64, 1, &mut buf);
        });
        assert_eq!(tone.render(64, 1, &mut buf), [-1; MAX_VOICES]);
    }

    #[test]
    fn the_ratios_go_as_far_down_as_up() {
        for (k, (name, r)) in RATIOS.iter().enumerate() {
            let (other, back) = RATIOS[RATIOS.len() - 1 - k];
            assert!((r * back - 1.0).abs() < 1e-6, "{name} and {other}");
        }
        let first = [
            0.25, 0.5, 1.0, 1.5, 2.0, 3.0, 3.5, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 11.0, 13.0, 16.0,
        ];
        assert_eq!(FIRST_RATIOS.map(|k| RATIOS[k].1), first);
    }

    #[test]
    fn the_ratio_is_its_pitch() {
        let mut tone = FmTone::new(48_000.0);
        // 2 : 1 of A3 is A4.
        tone.set_parameter(RATIO, 15.0 / 26.0);
        tone.note_on(57, 1.0, 0.5);
        let mut buf = vec![0.0; MAX_VOICES * 480];
        let mut ups = 0;
        let mut last = 0.0;
        for _ in 0..100 {
            tone.render(480, 1, &mut buf);
            for &v in &buf[..480] {
                ups += usize::from(last <= 0.0 && v > 0.0);
                last = v;
            }
        }
        assert!((439..=441).contains(&ups), "{ups}");
    }
}
