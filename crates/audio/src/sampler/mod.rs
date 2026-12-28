//! The Sampler: one sound, played in one of several ways, with its slices and a full voice behind it.
//!
//! - **Ways to play** ([`MODES`]). REPITCH reads the sound faster or slower as a tape does; TEXTURE keeps its time and its
//!   pitch apart, in overlapping grains that are set where the wave goes on; GRAINS makes a cloud of it. CYCLES and SPECTRAL
//!   have their places in the list and play as REPITCH until they are there.
//! - **Clean at every pitch.** The sound is kept in octaves ([`source::Source`]) and read with a windowed sinc, so nothing
//!   folds back when it is played high. The clipping shapes are integrated between two frames (first-order antiderivative),
//!   which keeps most of what they would fold away as well.
//! - **Voice.** Pitch, shaper, filter and envelope, for each note its own. Everything is allocated at construction.
//! - **Slices.** With SLICE on, the keys from ROOT upwards play the slices, each with the settings of a slice of the Slicer
//!   ([`SliceSettings`]) and its own effects ([`SliceFx`]).

pub mod picture;
mod source;
mod voice;

use std::sync::Arc;

pub use source::Source;

use crate::ProcessContext;
use crate::instrument::Instrument;
use crate::sample::SampleData;
use crate::slicer::{LIVE_FIELDS, LIVE_SLICE, LIVE_START, MAX_SLICES, SliceMode, SliceSettings};
use crate::wavetable_osc::{envelope_seconds, glide_seconds};
use voice::{Shared, Voice};

/// The module's type id.
pub const SAMPLER: u16 = 1018;

/// The params, in the order the engine sets them. New ones go to the end: songs keep them by their place.
pub const ENABLE: usize = 0;
pub const LEVEL: usize = 1;
pub const PAN: usize = 2;
pub const MODE: usize = 3;
pub const CHARACTER: usize = 4;
/// REPITCH's own.
pub const SPEED: usize = 5;
pub const DRIVE: usize = 6;
pub const WOBBLE: usize = 7;
pub const AGE: usize = 8;
pub const TONE: usize = 9;
/// TEXTURE's own.
pub const T_SPEED: usize = 10;
pub const T_SIZE: usize = 11;
pub const T_SCATTER: usize = 12;
pub const T_SHIMMER: usize = 13;
pub const T_WIDTH: usize = 14;
/// GRAINS' own.
pub const DENSITY: usize = 15;
pub const G_SIZE: usize = 16;
pub const G_SPREAD: usize = 17;
pub const G_PITCH: usize = 18;
pub const G_REVERSE: usize = 19;
/// The part of the sound that plays, as fractions of it.
pub const START: usize = 20;
pub const END: usize = 21;
pub const LOOP_START: usize = 22;
pub const LOOP: usize = 23;
pub const LOOP_FADE: usize = 24;
pub const REVERSE: usize = 25;
pub const FREEZE: usize = 26;
pub const SLICE: usize = 27;
pub const TO_BEAT: usize = 28;
pub const KEY: usize = 29;
pub const ROOT: usize = 30;
pub const BEATS: usize = 31;
pub const ON_RELEASE: usize = 32;
pub const PLAY: usize = 33;
pub const GLIDE: usize = 34;
pub const SEMI: usize = 35;
pub const FINE: usize = 36;
pub const PITCH_ENV: usize = 37;
pub const PITCH_DECAY: usize = 38;
pub const DRIFT: usize = 39;
pub const SHAPER: usize = 40;
pub const S_DRIVE: usize = 41;
pub const S_BIAS: usize = 42;
pub const S_CRUSH: usize = 43;
pub const S_TONE: usize = 44;
pub const S_MIX: usize = 45;
pub const FILTER: usize = 46;
pub const CUTOFF: usize = 47;
pub const RESO: usize = 48;
pub const F_ENV: usize = 49;
pub const F_KEY: usize = 50;
pub const F_DRIVE: usize = 51;
pub const F_VELOCITY: usize = 52;
pub const F_ATTACK: usize = 53;
pub const F_DECAY: usize = 54;
pub const ATTACK: usize = 55;
pub const HOLD: usize = 56;
pub const DECAY: usize = 57;
pub const SUSTAIN: usize = 58;
pub const RELEASE: usize = 59;
pub const VELOCITY: usize = 60;
pub const PUNCH: usize = 61;
pub const PARAMS: usize = 62;

/// The ways to play. A song keeps one as its place here.
pub const MODES: [&str; 5] = ["REPITCH", "CYCLES", "TEXTURE", "SPECTRAL", "GRAINS"];
pub const REPITCH: usize = 0;
pub const TEXTURE: usize = 2;
pub const GRAINS: usize = 4;
/// The ones there are.
pub const READY: [usize; 3] = [REPITCH, TEXTURE, GRAINS];

/// The characters of the way to play `mode`.
pub const fn characters(mode: usize) -> [&'static str; 3] {
    match mode {
        TEXTURE => ["SMOOTH", "ROUGH", "BEATS"],
        GRAINS => ["CLOUD", "BEATS", "NOTES"],
        _ => ["CLEAN", "TAPE", "12 BIT"],
    }
}

pub const LOOPS: [&str; 3] = ["OFF", "FORWARD", "PING"];
/// The length of the sound in beats; the first one asks the sound.
pub const BEAT_LENGTHS: [&str; 9] = ["AUTO", "1", "2", "4", "8", "16", "32", "64", "128"];
pub const RELEASES: [&str; 2] = ["STOP", "PLAY ON"];
pub const PLAYS: [&str; 3] = ["POLY", "MONO", "LEGATO"];
pub const SHAPERS: [&str; 4] = ["OFF", "SOFT", "HARD", "FOLD"];
pub const FILTERS: [&str; 11] = [
    "OFF", "LADDER", "DIODE", "LP 12", "BP 12", "HP 12", "SK", "COMB +", "COMB -", "VOWEL", "BELLS",
];

/// The place from 0 to 1 a song keeps item `k` of a list of `n` as.
pub const fn place(k: usize, n: usize) -> f32 {
    k as f32 / (n - 1) as f32
}

/// The item of a list of `n` at `value`.
pub fn item(value: f32, n: usize) -> usize {
    ((value.clamp(0.0, 1.0) * (n - 1) as f32).round() as usize).min(n - 1)
}

/// What a new Sampler has.
pub const DEFAULTS: [f32; PARAMS] = {
    let mut p = [0.0; PARAMS];
    p[ENABLE] = 1.0;
    p[LEVEL] = 0.8;
    p[PAN] = 0.5;
    p[SPEED] = 0.5;
    p[TONE] = 0.5;
    p[T_SPEED] = 0.5;
    p[T_SIZE] = 0.5;
    p[T_WIDTH] = 0.3;
    p[DENSITY] = 0.5;
    p[G_SIZE] = 0.5;
    p[G_SPREAD] = 0.2;
    p[END] = 1.0;
    p[LOOP_FADE] = 0.1;
    p[KEY] = 1.0;
    p[ROOT] = 60.0 / 127.0;
    p[SEMI] = 0.5;
    p[FINE] = 0.5;
    p[PITCH_ENV] = 0.5;
    p[PITCH_DECAY] = 0.5;
    p[S_BIAS] = 0.5;
    p[S_TONE] = 1.0;
    p[S_MIX] = 1.0;
    p[CUTOFF] = 1.0;
    p[F_ENV] = 0.5;
    p[F_DECAY] = 0.6;
    p[DECAY] = 0.6;
    p[SUSTAIN] = 1.0;
    p[RELEASE] = 0.3;
    p[VELOCITY] = 1.0;
    p
};

/// The speed of the knob SPEED of REPITCH: a quarter to four times, its middle as it is.
pub fn tape_speed(v: f32) -> f32 {
    (4.0 * v - 2.0).exp2()
}

/// The speed of TEXTURE: nothing to double, its middle as it is.
pub fn texture_speed(v: f32) -> f32 {
    2.0 * v
}

/// A grain's length in seconds: 10 ms to half a second.
pub fn grain_seconds(v: f32) -> f32 {
    0.01 * 50.0_f32.powf(v)
}

/// Grains a second: 2 to 200.
pub fn grains_a_second(v: f32) -> f32 {
    2.0 * 100.0_f32.powf(v)
}

/// The steps of GRAINS in BEATS, as parts of a beat, from sparse to dense.
pub const GRAIN_BEATS: [f32; 8] = [
    1.0,
    0.5,
    1.0 / 3.0,
    0.25,
    1.0 / 6.0,
    0.125,
    1.0 / 12.0,
    0.0625,
];

/// The cutoff in Hz: 20 to 20,000.
pub fn cutoff_hz(v: f32) -> f32 {
    20.0 * 1000.0_f32.powf(v)
}

/// What the filter `kind` ([`FILTERS`]) is of [`crate::filter_models`]: its place there and its variant.
pub fn filter_model(kind: usize) -> Option<(usize, f32)> {
    use crate::filter_models as f;
    Some(match kind {
        1 => (f::LADDER, 0.0),
        2 => (f::DIODE, 0.0),
        3 => (f::SVF, 0.0),
        4 => (f::SVF, 0.5),
        5 => (f::SVF, 1.0),
        6 => (f::SALLEN_KEY, 0.0),
        7 => (f::COMB, 0.0),
        8 => (f::COMB, 1.0),
        9 => (f::FORMANT, 0.5),
        10 => (f::RESONATOR, 0.0),
        _ => return None,
    })
}

/// The effects of one slice, beside its [`SliceSettings`]. The default does nothing.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SliceFx {
    /// A filter over the slice: under 0 it takes from the top, over 0 from the bottom, up to all of it at -1 and 1.
    pub filter: f32,
    /// How often the beginning of the slice is played over its length: 1 plays it as it is.
    pub roll: u8,
    /// Semitones its pitch slides over its length.
    pub bend: f32,
    /// How likely it plays at all.
    pub chance: f32,
}

pub const MAX_ROLL: u8 = 16;
pub const MAX_BEND: f32 = 24.0;

impl Default for SliceFx {
    fn default() -> Self {
        Self {
            filter: 0.0,
            roll: 1,
            bend: 0.0,
            chance: 1.0,
        }
    }
}

/// The live keys of a slice's effects, behind the fields of [`crate::slicer::SliceField`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FxField {
    Filter = 9,
    Roll = 10,
    Bend = 11,
    Chance = 12,
}

impl FxField {
    pub fn key(self, k: usize) -> u32 {
        LIVE_SLICE + k as u32 * LIVE_FIELDS + self as u32
    }
}

/// How many voices there are, and grains in all.
pub const VOICES: usize = 16;
/// How many voices and grains [`Instrument::analysis`] tells of.
pub const LIVE_GRAINS: usize = 48;
/// A block is worked in pieces this long; what moves the filter and the pitch is looked at once in each.
const PIECE: usize = 32;
const HELD: usize = 16;

/// What sounds now, read from [`Instrument::analysis`].
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Playing {
    /// Each voice's place in the sound (0 … 1) and its level.
    pub heads: Vec<(f32, f32)>,
    /// Each grain's place, its length (both of the whole sound), its pitch against the voice's in semitones and its level.
    pub grains: Vec<[f32; 4]>,
}

impl Playing {
    pub fn read(live: &[f32]) -> Self {
        let mut out = Self::default();
        let Some((heads, grains)) = live.split_at_checked(1 + 2 * VOICES) else {
            return out;
        };
        let many = |n: f32, most: usize| (n.max(0.0) as usize).min(most);
        out.heads.extend(
            (heads[1..].chunks_exact(2).take(many(heads[0], VOICES))).map(|h| (h[0], h[1])),
        );
        if let Some((&n, all)) = grains.split_first() {
            let all = all.chunks_exact(4).take(many(n, LIVE_GRAINS));
            out.grains.extend(all.map(|g| [g[0], g[1], g[2], g[3]]));
        }
        out
    }
}

pub struct Sampler {
    rate: f32,
    params: [f32; PARAMS],
    /// The params as they are heard: the ones that glide are on their way to `params`.
    now: [f32; PARAMS],
    source: Option<Arc<Source>>,
    starts: Vec<usize>,
    slices: Vec<SliceSettings>,
    fx: Vec<SliceFx>,
    voices: Vec<Voice>,
    age: u64,
    held: [u8; HELD],
    held_count: usize,
    last_key: Option<u8>,
    bend: f32,
    rng: u32,
    /// What a stolen voice left, falling to nothing: no click.
    tail: [f32; 2],
    tempo: f32,
    live: Vec<f32>,
}

/// Whether the param at `index` is a choice, which never glides.
const fn is_choice(index: usize) -> bool {
    matches!(
        index,
        ENABLE
            | MODE
            | CHARACTER
            | LOOP
            | REVERSE
            | FREEZE
            | SLICE
            | TO_BEAT
            | KEY
            | ROOT
            | BEATS
            | ON_RELEASE
            | PLAY
            | SHAPER
            | FILTER
    )
}

impl Sampler {
    /// App thread: the sampler of `sample`, cut at `starts`.
    pub fn new(rate: f32, sample: Option<&Arc<SampleData>>, starts: &[usize]) -> Self {
        let rate = rate.max(8_000.0);
        let mut own = Vec::with_capacity(MAX_SLICES);
        own.extend(starts.iter().copied().take(MAX_SLICES));
        Self {
            rate,
            params: DEFAULTS,
            now: DEFAULTS,
            source: sample.filter(|s| s.frames() > 0).map(Source::of),
            starts: own,
            slices: vec![SliceSettings::default(); MAX_SLICES],
            fx: vec![SliceFx::default(); MAX_SLICES],
            voices: (0..VOICES).map(|_| Voice::new(rate)).collect(),
            age: 0,
            held: [0; HELD],
            held_count: 0,
            last_key: None,
            bend: 0.0,
            rng: 0x2545_f491,
            tail: [0.0; 2],
            tempo: 120.0,
            live: vec![0.0; 2 + 2 * VOICES + 4 * LIVE_GRAINS],
        }
    }

    /// App thread: with the settings and the effects of its slices.
    pub fn with_slices(mut self, settings: &[SliceSettings], fx: &[SliceFx]) -> Self {
        for (own, given) in self.slices.iter_mut().zip(settings) {
            *own = *given;
        }
        for (own, given) in self.fx.iter_mut().zip(fx) {
            *own = *given;
        }
        self
    }

    fn choice(&self, index: usize, n: usize) -> usize {
        item(self.params[index], n)
    }

    fn on(&self, index: usize) -> bool {
        self.params[index] >= 0.5
    }

    fn root(&self) -> f32 {
        (self.params[ROOT] * 127.0).round()
    }

    fn random(&mut self) -> f32 {
        voice::random(&mut self.rng)
    }

    fn forget(&mut self, key: u8) {
        if let Some(at) = self.held[..self.held_count].iter().position(|&k| k == key) {
            self.held.copy_within(at + 1..self.held_count, at);
            self.held_count -= 1;
        }
    }

    /// How much faster the sound runs to last as many beats of the song as it has itself; 1 without TO BEAT.
    fn beat_speed(&self, source: &Source) -> f32 {
        if !self.on(TO_BEAT) {
            return 1.0;
        }
        let beats = match self.choice(BEATS, BEAT_LENGTHS.len()) {
            0 => source.beats,
            k => Some((k as f64 - 1.0).exp2()),
        };
        let seconds = source.frames as f64 / source.rate;
        beats.map_or(1.0, |b| {
            let wanted = b * 60.0 / f64::from(self.tempo.max(10.0));
            (seconds / wanted).clamp(0.0625, 16.0) as f32
        })
    }

    /// The part of the sound a note on `key` plays, and the slice it is; `None` for a key without one.
    fn part(&self, key: u8, frames: usize) -> Option<(f64, f64, Option<usize>)> {
        if self.on(SLICE) {
            let k = usize::from(key).checked_sub(self.root() as usize)?;
            let (_, _, lo, hi) = crate::slicer::bounds(&self.starts, &self.slices, frames, k)?;
            return Some((lo as f64, hi as f64, Some(k)));
        }
        let (a, b) = (
            self.now[START].min(self.now[END]),
            self.now[START].max(self.now[END]),
        );
        let (lo, hi) = (f64::from(a) * frames as f64, f64::from(b) * frames as f64);
        // Never shorter than what one can hear a pitch in.
        let hi = hi.max(lo + 32.0).min(frames as f64);
        Some((lo.min(hi - 1.0).max(0.0), hi, None))
    }
}

impl Instrument for Sampler {
    fn analysis(&self) -> &[f32] {
        &self.live
    }

    fn set_parameter(&mut self, index: usize, value: f32) {
        if index >= PARAMS || !value.is_finite() {
            return;
        }
        self.params[index] = value.clamp(0.0, 1.0);
        if is_choice(index) || !self.voices.iter().any(Voice::sounds) {
            self.now[index] = self.params[index];
        }
    }

    fn set_setting(&mut self, key: u32, value: f32) {
        if !value.is_finite() {
            return;
        }
        if let Some(rel) = key.checked_sub(LIVE_SLICE) {
            let (k, field) = ((rel / LIVE_FIELDS) as usize, rel % LIVE_FIELDS);
            let (Some(set), Some(fx)) = (self.slices.get_mut(k), self.fx.get_mut(k)) else {
                return;
            };
            match field {
                0 => set.gain = value.clamp(0.0, crate::slicer::MAX_SLICE_GAIN),
                1 => set.fade_in = value.clamp(0.0, 1.0),
                2 => set.fade_out = value.clamp(0.0, 1.0),
                3 => set.trim_start = value.clamp(0.0, 1.0),
                4 => set.trim_end = value.clamp(0.0, 1.0),
                5 => {
                    set.mode = match value.round() as i32 {
                        1 => SliceMode::OneShot,
                        2 => SliceMode::Gate,
                        3 => SliceMode::Loop,
                        _ => SliceMode::Global,
                    }
                }
                6 => set.reverse = value >= 0.5,
                7 => set.pan = value.clamp(-1.0, 1.0),
                8 => set.pitch = value.clamp(-24.0, 24.0),
                9 => fx.filter = value.clamp(-1.0, 1.0),
                10 => fx.roll = value.clamp(1.0, f32::from(MAX_ROLL)) as u8,
                11 => fx.bend = value.clamp(-MAX_BEND, MAX_BEND),
                12 => fx.chance = value.clamp(0.0, 1.0),
                _ => {}
            }
            return;
        }
        let frames = self.source.as_ref().map_or(0, |s| s.frames);
        if let Some(k) = key.checked_sub(LIVE_START)
            && let Some(start) = self.starts.get_mut(k as usize)
            && frames > 0
        {
            *start = (value.max(0.0) as usize).min(frames - 1);
        }
    }

    fn set_tempo_bpm(&mut self, bpm: f32) {
        if bpm.is_finite() {
            self.tempo = bpm;
        }
    }

    fn set_controller(&mut self, index: usize, value: f32) {
        // Channel param 4 is Pitch Bend: 4v - 2 semitones.
        if index == 4 {
            self.bend = 4.0 * value - 2.0;
        }
    }

    fn note_on(&mut self, key: u8, velocity: f32, pan: f32) {
        self.age += 1;
        self.forget(key);
        if self.held_count == HELD {
            self.held.copy_within(1.., 0);
            self.held_count -= 1;
        }
        self.held[self.held_count] = key;
        self.held_count += 1;
        let before = self.last_key.replace(key);
        let Some(source) = self.source.clone() else {
            return;
        };
        let Some((lo, hi, slice)) = self.part(key, source.frames) else {
            return;
        };
        let play = self.choice(PLAY, PLAYS.len());
        if play == 2 && slice.is_none() {
            let sounding = (self.voices.iter_mut())
                .filter(|v| v.is_held())
                .max_by_key(|v| v.age);
            if let Some(v) = sounding {
                let glide = glide_seconds(self.now[GLIDE]);
                v.go_to(key, glide * self.rate);
                v.age = self.age;
                return;
            }
        }
        let set = slice.map_or_else(SliceSettings::default, |k| self.slices[k]);
        let fx = slice.map_or_else(SliceFx::default, |k| self.fx[k]);
        if fx.chance < 1.0 && self.random() >= fx.chance {
            return;
        }
        if play > 0 {
            self.voices.iter_mut().for_each(Voice::cut);
        }
        let slot = (0..VOICES)
            .min_by_key(|&i| {
                let v = &self.voices[i];
                (v.sounds(), v.is_held(), v.age)
            })
            .unwrap_or(0);
        let stolen = self.voices[slot].last;
        if self.voices[slot].sounds() {
            self.tail[0] += stolen[0];
            self.tail[1] += stolen[1];
        }
        let seed = self.random();
        let one_shot = self.choice(ON_RELEASE, 2) == 1;
        let from = before.filter(|_| play > 0 && self.params[GLIDE] > 0.0 && slice.is_none());
        let start = voice::Start {
            key,
            from: from.unwrap_or(key),
            glide: glide_seconds(self.now[GLIDE]) * self.rate,
            velocity: velocity.clamp(0.0, 1.0),
            pan: (pan + 0.5 * set.pan).clamp(0.0, 1.0),
            lo,
            hi,
            reverse: self.on(REVERSE) != set.reverse,
            // A slice says itself how it ends, or leaves it to the module.
            rings: match set.mode {
                SliceMode::Global => one_shot,
                mode => mode == SliceMode::OneShot,
            },
            again: set.mode == SliceMode::Loop,
            slice,
            set,
            fx,
            seed,
        };
        self.voices[slot].start(self.age, start);
    }

    fn note_off(&mut self, key: u8) {
        self.forget(key);
        if self.choice(PLAY, PLAYS.len()) == 2 && self.held_count > 0 && !self.on(SLICE) {
            let back = self.held[self.held_count - 1];
            let glide = glide_seconds(self.now[GLIDE]) * self.rate;
            if let Some(v) = (self.voices.iter_mut()).find(|v| v.is_held() && v.key == key) {
                v.go_to(back, glide);
                self.last_key = Some(back);
                return;
            }
        }
        for v in &mut self.voices {
            if v.key == key {
                v.let_go();
            }
        }
    }

    fn all_notes_off(&mut self) {
        self.held_count = 0;
        self.voices.iter_mut().for_each(Voice::let_go);
    }

    fn reset(&mut self) {
        self.voices.iter_mut().for_each(Voice::stop);
        self.held_count = 0;
        self.last_key = None;
        self.tail = [0.0; 2];
        self.now = self.params;
    }

    fn process(&mut self, left: &mut [f32], right: &mut [f32], context: ProcessContext) {
        if context.tempo_bpm > 0.0 {
            self.tempo = context.tempo_bpm;
        }
        let Some(source) = self.source.clone() else {
            return;
        };
        let frames = left.len().min(right.len());
        let mut at = 0;
        while at < frames {
            let n = PIECE.min(frames - at);
            // About 5 ms to a knob's new place.
            let glide = 1.0 - (-(n as f32) / (0.005 * self.rate)).exp();
            for (i, (now, to)) in self.now.iter_mut().zip(&self.params).enumerate() {
                if !is_choice(i) {
                    *now += (*to - *now) * glide;
                    if (*to - *now).abs() < 1e-5 {
                        *now = *to;
                    }
                }
            }
            if self.voices.iter().any(Voice::sounds) {
                let shared = Shared {
                    p: &self.now,
                    source: &source,
                    rate: self.rate,
                    tempo: self.tempo,
                    beat_speed: self.beat_speed(&source),
                    root: self.root(),
                    bend: self.bend,
                    sounding: self.voices.iter().map(Voice::grains).sum(),
                    whole: (!self.on(SLICE))
                        .then(|| self.part(0, source.frames))
                        .flatten()
                        .map(|(lo, hi, _)| (lo, hi)),
                    env: [ATTACK, HOLD, DECAY, RELEASE, F_ATTACK, F_DECAY, PITCH_DECAY]
                        .map(|i| envelope_seconds(self.now[i]) * self.rate),
                };
                let (l, r) = (&mut left[at..at + n], &mut right[at..at + n]);
                for v in self.voices.iter_mut().filter(|v| v.sounds()) {
                    v.render(&shared, &mut self.rng, l, r);
                }
            }
            for (l, r) in left[at..at + n].iter_mut().zip(&mut right[at..at + n]) {
                *l += self.tail[0];
                *r += self.tail[1];
                self.tail = self
                    .tail
                    .map(|t| if t.abs() < 1e-6 { 0.0 } else { t * 0.98 });
            }
            at += n;
        }
        self.tell(source.frames as f64);
    }
}

/// How many beats `sample` lasts at its own tempo, as TO BEAT takes it with the length on AUTO.
pub fn own_beats(sample: &Arc<SampleData>) -> Option<f64> {
    Source::of(sample).beats
}

impl Sampler {
    /// Writes down what sounds, for the card ([`Playing::read`]).
    fn tell(&mut self, frames: f64) {
        let (heads, grains) = self.live.split_at_mut(1 + 2 * VOICES);
        let (mut h, mut g) = (0, 0);
        for v in self.voices.iter().filter(|v| v.sounds()) {
            heads[1 + 2 * h] = (v.place() / frames) as f32;
            heads[2 + 2 * h] = v.level();
            h += 1;
            v.each_grain(|[at, long, pitch, level]| {
                if g < LIVE_GRAINS {
                    let to = 1 + 4 * g;
                    grains[to..to + 4].copy_from_slice(&[
                        at / frames as f32,
                        long / frames as f32,
                        pitch,
                        level,
                    ]);
                    g += 1;
                }
            });
        }
        heads[0] = h as f32;
        grains[0] = g as f32;
    }
}

#[cfg(test)]
mod tests;
