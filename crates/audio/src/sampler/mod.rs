//! The Sampler: one sound, played in one of several ways, with its slices and a full voice behind it.
//!
//! - **Ways to play** ([`MODES`]). REPITCH reads the sound faster or slower as a tape does; TEXTURE keeps its time and its
//!   pitch apart, in overlapping grains that are set where the wave goes on; GRAINS makes a cloud of it. CYCLES and SPECTRAL
//!   play its single turns as an oscillator does, and its partials.
//! - **Clean at every pitch.** The sound is kept in octaves ([`source::Source`]) and read with a windowed sinc, so nothing
//!   folds back when it is played high. The clipping shapes are integrated between two frames (first-order antiderivative),
//!   which keeps most of what they would fold away as well.
//! - **Voice.** Pitch, shaper, filter and envelope, for each note its own. Everything is allocated at construction.
//! - **Slices.** With SLICE on, the keys from ROOT upwards play the slices, each with the settings of a slice of the Slicer
//!   ([`SliceSettings`]) and its own effects ([`SliceFx`]).

mod after;
mod cycles;
pub mod picture;
mod source;
mod spectral;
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
/// CYCLES' own.
pub const C_POSITION: usize = 62;
pub const C_SPEED: usize = 63;
pub const C_WIDTH: usize = 64;
pub const C_WARP: usize = 65;
pub const C_EVEN: usize = 66;
/// SPECTRAL's own.
pub const X_SPEED: usize = 67;
pub const X_FORMANT: usize = 68;
pub const X_BEND: usize = 69;
pub const X_BLUR: usize = 70;
pub const X_NOTE: usize = 71;
/// REPITCH's page FORM.
pub const R_FOLD: usize = 72;
pub const R_CRUSH: usize = 73;
pub const R_RING: usize = 74;
pub const R_GATE: usize = 75;
pub const R_SMEAR: usize = 76;
pub const R_MIX: usize = 77;
pub const R_RING_TO: usize = 78;
/// CYCLES'.
pub const C_WARP2: usize = 79;
pub const C_FM: usize = 80;
pub const C_FOLD: usize = 81;
pub const C_UNISON: usize = 82;
pub const C_DETUNE: usize = 83;
pub const C_STEREO: usize = 84;
pub const C_WARP2_KIND: usize = 85;
/// SPECTRAL's.
pub const X_SHIFT: usize = 86;
pub const X_GATE: usize = 87;
pub const X_SCATTER: usize = 88;
pub const X_ROBOT: usize = 89;
pub const X_STRETCH: usize = 90;
pub const X_MIRROR: usize = 91;
pub const X_KEEP: usize = 92;
/// GRAINS', and where in the sound they are taken, how fast that goes on, and their shape.
pub const G_SIZE_RND: usize = 93;
pub const G_BURST: usize = 94;
pub const G_ECHO: usize = 95;
pub const G_STEREO: usize = 96;
pub const G_NOTES: usize = 97;
pub const G_POSITION: usize = 98;
pub const G_SPEED: usize = 99;
pub const G_SHAPE: usize = 100;
/// How fast the head of CYCLES and of GRAINS goes and which way ([`scan_speed`]). Before, each had a SPEED that only went
/// forwards; what an old song has there is still added.
pub const C_SCAN: usize = 101;
pub const G_SCAN: usize = 102;
/// How hard a grain begins and ends, how evenly they come, and how differently bright they are.
pub const G_EDGE: usize = 103;
pub const G_TIMING: usize = 104;
pub const G_COLOR: usize = 105;
/// REPITCH's: what is struck stands out of what rings.
pub const R_PUNCH: usize = 106;
/// Where SPECTRAL is in the sound, and how fast its head goes, as those of CYCLES and GRAINS.
pub const X_POSITION: usize = 107;
pub const X_SCAN: usize = 108;
/// What says how many grains there are ([`PACKS`]), and how many of them lie over each other in NO GAPS.
pub const G_PACK: usize = 109;
pub const G_OVERLAP: usize = 110;
/// How a grain's pitch moves while it sounds, how alike loud they are made, how far the one cloud becomes four, how much of
/// them comes back, and their colour moved without the tone.
pub const G_GLIDE: usize = 111;
pub const G_EVEN: usize = 112;
pub const G_SWARM: usize = 113;
pub const G_FEEDBACK: usize = 114;
pub const G_FORMANT: usize = 115;
/// Grains begin where the sound is struck.
pub const G_HITS: usize = 116;
/// SPECTRAL's page SPACE ([`after::Space`]), and how alive the sound is where the head stands.
pub const X_LIFE: usize = 117;
pub const X_RELEASE: usize = 118;
pub const X_DELAY: usize = 119;
pub const X_TILT: usize = 120;
pub const X_FEEDBACK: usize = 121;
/// How rise, fall and release of the level bend, as the Wavetable Osc's.
pub const BENDS: [usize; 3] = [122, 123, 124];
/// The filter's envelope: held at its top, and where it stays; how its rise and its fall bend.
pub const F_HOLD: usize = 125;
pub const F_SUSTAIN: usize = 126;
pub const F_BENDS: [usize; 2] = [127, 128];
pub const PARAMS: usize = 129;

/// What says how many grains there are: DENSITY alone, SIZE (so many always lie over each other), or the key: as many a
/// second as the note has turns, so that the grains themselves are the tone.
pub const PACKS: [&str; 3] = ["FREE", "NO GAPS", "KEY"];
pub const FREE: usize = 0;
pub const NO_GAPS: usize = 1;
pub const BY_KEY: usize = 2;

/// How many grains lie over each other at OVERLAP: 1 to 16.
pub fn grains_over(v: f32) -> f32 {
    16.0_f32.powf(v)
}

/// The semitones GLIDE takes a grain through, from its beginning to its end: two and a half octaves to either side.
pub fn glide_span(v: f32) -> f32 {
    30.0 * (2.0 * v - 1.0)
}

/// How long RELEASE of SPACE lets a tone ring, in seconds; 0 at none.
pub fn space_seconds(v: f32) -> f32 {
    if v < 1e-3 {
        0.0
    } else {
        0.1 * 120.0_f32.powf(v)
    }
}

/// Over how many sixteenths DELAY of SPACE spreads the bands: each comes back on one of them.
pub fn space_delay(v: f32) -> usize {
    (8.0 * v.clamp(0.0, 1.0)).round() as usize
}

/// What RING goes with: the note, notes above it, a slow one, and one that no key moves.
pub const RINGS: [&str; 5] = ["NOTE", "FIFTH", "OCTAVE", "SLOW", "METAL"];
/// The second WARP of CYCLES, and what each is of [`crate::wavetable_osc::warp`].
pub const WARPS2: [&str; 7] = ["BEND", "SYNC", "PULSE", "STEPS", "VOWEL", "MIRROR", "TWIST"];
pub const WARP2_MODES: [usize; 7] = [8, 4, 16, 14, 6, 2, 32];
/// What of the sound SPECTRAL keeps.
pub const KEEPS: [&str; 3] = ["ALL", "TONES", "NOISE"];
/// The notes the grains may jump to, and the shapes a grain has.
pub const GRAIN_NOTES: [&str; 7] = [
    "ANY", "OCTAVES", "FIFTHS", "MINOR", "MAJOR", "PENTA", "SONG",
];
/// The live key of the notes SONG means: the twelve of an octave from C as bits, C the lowest.
pub const LIVE_SCALE: u32 = 1_300_000;
pub const SHAPES: [&str; 4] = ["BELL", "PLUCK", "SWELL", "BLOCK"];

/// How a grain of the shape `kind` ([`SHAPES`]) rises and falls, as parts of it.
pub fn grain_edges(kind: usize) -> [f32; 2] {
    match kind {
        1 => [0.03, 0.9],
        2 => [0.9, 0.05],
        3 => [0.05, 0.05],
        _ => [0.5, 0.5],
    }
}

/// How many voices UNISON of CYCLES plays: 1 to 7.
pub fn unison(v: f32) -> usize {
    1 + (6.0 * v.clamp(0.0, 1.0)).round() as usize
}

/// How far SHIFT of SPECTRAL moves everything, in Hz: 3000 to either side, fine around its middle.
pub fn shift_hz(v: f32) -> f32 {
    let v = 2.0 * v - 1.0;
    3_000.0 * v * v.abs() * v.abs().sqrt()
}

/// How many times slower STRETCH makes the way through the sound: 1 to 100.
pub fn stretch_times(v: f32) -> f32 {
    100.0_f32.powf(v)
}

/// Where a partial at `hz` over a note of `note` Hz goes with MIRROR: towards its place in the spectrum turned upside down
/// around the note two octaves up; half way all of them meet there.
pub fn mirrored(hz: f32, note: f32, amount: f32) -> f32 {
    let mid = 4.0 * note;
    mid * (hz.max(1.0) / mid).powf(1.0 - 2.0 * amount)
}

/// The ways to play. A song keeps one as its place here.
pub const MODES: [&str; 5] = ["REPITCH", "CYCLES", "TEXTURE", "SPECTRAL", "GRAINS"];
pub const REPITCH: usize = 0;
pub const CYCLES: usize = 1;
pub const TEXTURE: usize = 2;
pub const SPECTRAL: usize = 3;
pub const GRAINS: usize = 4;

/// The characters of the way to play `mode`.
pub const fn characters(mode: usize) -> [&'static str; 3] {
    match mode {
        CYCLES => ["PURE", "SYNC", "FOLD"],
        TEXTURE => ["SMOOTH", "ROUGH", "BEATS"],
        SPECTRAL => ["ECO", "FINE", "BEST"],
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
    p[C_SPEED] = 0.25;
    p[C_WIDTH] = 0.3;
    p[C_EVEN] = 0.5;
    p[X_SPEED] = 0.5;
    p[X_FORMANT] = 0.5;
    p[X_BEND] = 0.5;
    p[R_MIX] = 1.0;
    p[C_DETUNE] = 0.25;
    p[C_STEREO] = 0.6;
    p[X_SHIFT] = 0.5;
    p[G_STEREO] = 0.25;
    p[G_SPEED] = 0.5;
    // They stand until they are told to go (owner, 29.12.).
    p[C_SCAN] = 0.5;
    p[G_SCAN] = 0.5;
    p[X_SCAN] = 0.5;
    p[G_TIMING] = 0.3;
    p[G_PACK] = 0.5;
    p[G_OVERLAP] = 0.5;
    p[G_GLIDE] = 0.5;
    p[G_FORMANT] = 0.5;
    p[X_LIFE] = 0.4;
    p[X_TILT] = 0.5;
    p[BENDS[0]] = 0.5;
    p[BENDS[1]] = 0.5;
    p[BENDS[2]] = 0.5;
    p[F_BENDS[0]] = 0.5;
    p[F_BENDS[1]] = 0.5;
    p
};

/// The speed of the knob SPEED of REPITCH: a quarter to four times, its middle as it is.
pub fn tape_speed(v: f32) -> f32 {
    (4.0 * v - 2.0).exp2()
}

/// The speed of SCAN: twice as fast backwards to twice as fast forwards, standing in its middle.
pub fn scan_speed(v: f32) -> f32 {
    let v = 4.0 * v - 2.0;
    if v.abs() < 0.02 { 0.0 } else { v }
}

/// Gives a module saved with `saved` params what it had where it now has a SCAN, as the default was then, grains as
/// many as DENSITY says, and a SPECTRAL that stands still.
pub fn upgrade(p: &mut [f32], saved: usize) {
    // The list of notes was one shorter: each is where it was.
    if saved <= G_PACK
        && let Some(v) = p.get_mut(G_NOTES)
    {
        *v = place(item(*v, GRAIN_NOTES.len() - 1), GRAIN_NOTES.len());
    }
    for (which, was) in [
        (C_SCAN, 0.625),
        (G_SCAN, 0.75),
        (X_SCAN, 0.75),
        (G_PACK, 0.0),
        (X_LIFE, 0.0),
    ] {
        if saved <= which
            && let Some(v) = p.get_mut(which)
        {
            *v = was;
        }
    }
}

/// How fast the head of SPECTRAL goes, with the SPEED an old song has.
pub fn spectral_speed(p: &[f32]) -> f32 {
    let speed = scan_speed(p[X_SCAN]) + 2.0 * (p[X_SPEED] - DEFAULTS[X_SPEED]);
    speed.clamp(-2.0, 2.0) / stretch_times(p[X_STRETCH])
}

/// How fast the head of CYCLES goes, with the SPEED an old song has.
pub fn cycles_speed(p: &[f32]) -> f32 {
    (scan_speed(p[C_SCAN]) + 2.0 * (p[C_SPEED] - DEFAULTS[C_SPEED])).clamp(-2.0, 2.0)
}

/// How fast the head of GRAINS goes, with the SPEED an old song has.
pub fn grains_speed(p: &[f32]) -> f32 {
    (scan_speed(p[G_SCAN]) + 2.0 * (p[G_SPEED] - DEFAULTS[G_SPEED])).clamp(-2.0, 2.0)
}

/// The speed of TEXTURE: nothing to double, its middle as it is.
pub fn texture_speed(v: f32) -> f32 {
    2.0 * v
}

/// The colour of SPECTRAL in semitones: an octave to either side.
pub fn formant_semitones(v: f32) -> f32 {
    24.0 * v - 12.0
}

/// How far to either side of the head SPRAY strews the grains, as a share of the part that plays: fine at first.
pub fn spray(v: f32) -> f32 {
    0.5 * v * v
}

/// How many turns SYNC makes of one: 1 to 8.
pub fn sync_turns(v: f32) -> f32 {
    (3.0 * v).exp2()
}

/// Where SPECTRAL puts a partial at `hz` over a note of `note` Hz: farther apart or closer by `bend` (−1 … 1), then pulled
/// to the nearest one of the note's own by `to_note`.
pub fn moved_partial(hz: f32, note: f32, bend: f32, to_note: f32) -> f32 {
    let bent = match hz > note {
        true => note * (hz / note).powf(1.0 + 0.4 * bend),
        false => hz,
    };
    let own = (bent / note).round().max(1.0) * note;
    bent + (own - bent) * to_note
}

/// The phase PURE reads at for `phase` (0 … 1): bent by a sine of its own.
pub fn bent_phase(phase: f32, amount: f32) -> f32 {
    phase + 0.3 * amount * (std::f32::consts::TAU * phase).sin()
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

/// The keys and the velocities one of several sounds answers to, and what is set for it alone. The first zone is the
/// module's own sound.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Zone {
    /// The lowest and highest key, both among them, and how many keys beyond them it fades over.
    pub keys: [u8; 2],
    pub fade: u8,
    /// The softest and hardest velocity, 0 … 127, both among them.
    pub hits: [u8; 2],
    /// The key it plays at its own pitch.
    pub root: u8,
    /// Its turn among the zones that take turns, from 1; 0 always plays.
    pub turn: u8,
    pub tune: f32,
    pub gain: f32,
    /// −1 … 1.
    pub pan: f32,
    /// As [`SliceFx::filter`].
    pub filter: f32,
    /// Where it begins, as a share of it.
    pub start: f32,
}

impl Default for Zone {
    fn default() -> Self {
        Self {
            keys: [0, 127],
            fade: 0,
            hits: [0, 127],
            root: 60,
            turn: 0,
            tune: 0.0,
            gain: 1.0,
            pan: 0.0,
            filter: 0.0,
            start: 0.0,
        }
    }
}

impl Zone {
    /// How loud it is on `key` struck with `hit`; 0 where it is none of its.
    pub fn weight(&self, key: u8, hit: u8) -> f32 {
        if hit < self.hits[0] || hit > self.hits[1] {
            return 0.0;
        }
        let off = i32::from(self.keys[0]) - i32::from(key);
        let off = off.max(i32::from(key) - i32::from(self.keys[1]));
        if off <= 0 {
            return 1.0;
        }
        let left = 1.0 - off as f32 / (f32::from(self.fade) + 1.0);
        // Two that fade into each other are together as loud as one.
        left.max(0.0).sqrt()
    }
}

/// How many zones a sampler has at most.
pub const MAX_ZONES: usize = 64;
/// The live keys of what is set for a zone: `LIVE_ZONE + zone * ZONE_FIELDS + field`.
pub const LIVE_ZONE: u32 = 1_200_000;
pub const ZONE_FIELDS: u32 = 16;

/// The fields of a zone that go out live, by their place in its keys.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ZoneField {
    Low,
    High,
    Fade,
    Soft,
    Hard,
    Root,
    Turn,
    Tune,
    Gain,
    Pan,
    Filter,
    Start,
}

impl ZoneField {
    pub fn key(self, zone: usize) -> u32 {
        LIVE_ZONE + zone as u32 * ZONE_FIELDS + self as u32
    }
}

/// The most voices SPECTRAL plays at once.
const SPECTRAL_VOICES: usize = 8;

/// How many voices there are, and grains in all.
pub const VOICES: usize = 16;
/// How many voices and grains [`Instrument::analysis`] tells of.
pub const LIVE_GRAINS: usize = 48;
/// The bars of what SPECTRAL puts out ([`Playing::bars`]), from [`BARS_HZ`] up, each as high over the last.
pub const LIVE_BARS: usize = 72;
/// All that [`Instrument::analysis`] tells: the voices, the grains, the bars, and where the newest note is in its envelopes.
pub const LIVE: usize = 2 + 2 * VOICES + 4 * LIVE_GRAINS + LIVE_BARS + 2;
pub const BARS_HZ: [f32; 2] = [40.0, 18_000.0];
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
    /// The loudest of what SPECTRAL puts out in each of its bands, 0 … about 1; empty while nothing does.
    pub bars: Vec<f32>,
    /// Where the newest note is in the envelope of its level and in the filter's: whole numbers are the stages (rise, hold,
    /// fall, held, release), the rest the way in them.
    pub places: [Option<f32>; 2],
}

impl Playing {
    /// What sounds of zone `zone`.
    pub fn read(live: &[f32], zone: usize) -> Self {
        let mut out = Self::default();
        let Some((heads, grains)) = live.split_at_checked(1 + 2 * VOICES) else {
            return out;
        };
        let many = |n: f32, most: usize| (n.max(0.0) as usize).min(most);
        out.heads.extend(
            (heads[1..].chunks_exact(2).take(many(heads[0], VOICES)))
                .filter(|h| h[0] as usize == zone)
                .map(|h| (h[0].fract(), h[1])),
        );
        let (grains, bars) = grains.split_at(grains.len().min(1 + 4 * LIVE_GRAINS));
        let (bars, places) = bars.split_at(bars.len().min(LIVE_BARS));
        if let [level, filter] = *places {
            out.places = [level, filter].map(|v| (v >= 0.0 && heads[0] > 0.0).then_some(v));
        }
        if bars.iter().any(|&b| b > 1e-4) {
            out.bars.extend(bars);
        }
        if let Some((&n, all)) = grains.split_first() {
            let all = all.chunks_exact(4).take(many(n, LIVE_GRAINS));
            let all = all.filter(|g| g[0] as usize == zone);
            out.grains
                .extend(all.map(|g| [g[0].fract(), g[1], g[2], g[3]]));
        }
        out
    }

    /// How loud zone `zone` sounds.
    pub fn loud(live: &[f32], zone: usize) -> f32 {
        let heads = Self::read(live, zone).heads;
        heads.iter().fold(0.0, |a, (_, level)| a.max(*level))
    }
}

pub struct Sampler {
    rate: f32,
    params: [f32; PARAMS],
    /// The params as they are heard: the ones that glide are on their way to `params`.
    now: [f32; PARAMS],
    source: Option<Arc<Source>>,
    /// The module's own sound first ([`Self::source`]), then the others.
    zones: Vec<(Zone, Option<Arc<Source>>)>,
    /// How many notes there were, for the zones that take turns.
    turns: usize,
    scratch: spectral::Scratch,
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
    smear: Smear,
    /// GRAINS' FEEDBACK, and SPECTRAL's SPACE where it is played.
    circle: after::Circle,
    space: Option<Box<after::Space>>,
    /// The notes of the song's scale ([`LIVE_SCALE`]).
    scale: u16,
    /// Frames until the next voice may work out its partials.
    rest: isize,
}

/// SMEAR: four rings one after another that let everything through, each a little later: a hit becomes a cloud.
struct Smear {
    rings: [Vec<[f32; 2]>; 4],
    at: usize,
    /// It still sounds.
    left: usize,
}

impl Smear {
    fn new(rate: f32) -> Self {
        let ring = |ms: f32| vec![[0.0; 2]; (0.001 * ms * rate) as usize + 1];
        Self {
            rings: [ring(11.3), ring(23.9), ring(41.7), ring(71.1)],
            at: 0,
            left: 0,
        }
    }

    fn run(&mut self, amount: f32, left: &mut [f32], right: &mut [f32]) {
        if amount > 1e-3 {
            self.left = 40 * self.rings[3].len();
        } else if self.left == 0 {
            return;
        }
        self.left = self.left.saturating_sub(left.len());
        let g = 0.82 * amount.sqrt();
        for (l, r) in left.iter_mut().zip(right.iter_mut()) {
            let dry = [*l, *r];
            let mut x = dry;
            for ring in &mut self.rings {
                let at = self.at % ring.len();
                let cell = &mut ring[at];
                for (x, d) in x.iter_mut().zip(cell) {
                    let into = *x + g * *d;
                    *x = *d - g * into;
                    *d = if into.abs() < 1e-9 { 0.0 } else { into };
                }
            }
            self.at = self.at.wrapping_add(1);
            let wet = (3.0 * amount).min(1.0);
            (*l, *r) = (
                dry[0] + (x[0] - dry[0]) * wet,
                dry[1] + (x[1] - dry[1]) * wet,
            );
        }
        if self.left == 0 {
            self.rings.iter_mut().for_each(|r| r.fill([0.0; 2]));
        }
    }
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
            | R_RING_TO
            | C_WARP2_KIND
            | X_KEEP
            | G_NOTES
            | G_SHAPE
            | G_PACK
            | G_HITS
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
            zones: vec![(Zone::default(), None)],
            turns: 0,
            scratch: spectral::Scratch::new(),
            starts: own,
            slices: vec![SliceSettings::default(); MAX_SLICES],
            fx: vec![SliceFx::default(); MAX_SLICES],
            voices: (0..VOICES)
                .map(|k| Voice::new(rate, k < SPECTRAL_VOICES))
                .collect(),
            age: 0,
            held: [0; HELD],
            held_count: 0,
            last_key: None,
            bend: 0.0,
            rng: 0x2545_f491,
            tail: [0.0; 2],
            tempo: 120.0,
            live: vec![0.0; LIVE],
            smear: Smear::new(rate),
            circle: after::Circle::new(rate),
            space: None,
            scale: 0xfff,
            rest: 0,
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

    /// App thread: with where its own sound plays, and more sounds beside it.
    pub fn with_zones(mut self, own: Zone, more: &[(Zone, Arc<SampleData>)]) -> Self {
        self.zones[0].0 = own;
        for (zone, sample) in more.iter().take(MAX_ZONES - 1) {
            let source = (sample.frames() > 0).then(|| Source::of(sample));
            self.zones.push((*zone, source));
        }
        self
    }

    /// App thread: cuts the turns CYCLES plays, if they are not there yet.
    pub fn with_cycles(self) -> Self {
        let own = self.source.iter();
        let more = self.zones.iter().filter_map(|(_, s)| s.as_ref());
        own.chain(more).for_each(|s| s.make_cycles());
        self
    }

    /// App thread: makes what SPACE of SPECTRAL needs. Without it SPACE does nothing.
    pub fn with_space(mut self) -> Self {
        self.space = Some(Box::new(after::Space::new(self.rate)));
        self
    }

    fn source_of(&self, zone: usize) -> Option<&Arc<Source>> {
        match zone {
            0 => self.source.as_ref(),
            k => self.zones.get(k)?.1.as_ref(),
        }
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

    /// The part of a zone's sound a note on `key` plays, and the slice it is; `None` for a key without one.
    fn part(&self, key: u8, frames: usize, zone: &Zone) -> Option<(f64, f64, Option<usize>)> {
        if self.on(SLICE) {
            let k = usize::from(key).checked_sub(self.root() as usize)?;
            let (_, _, lo, hi) = crate::slicer::bounds(&self.starts, &self.slices, frames, k)?;
            return Some((lo as f64, hi as f64, Some(k)));
        }
        let (a, b) = (
            self.now[START].min(self.now[END]),
            self.now[START].max(self.now[END]),
        );
        let a = a + zone.start * (b - a);
        let (lo, hi) = (f64::from(a) * frames as f64, f64::from(b) * frames as f64);
        // Never shorter than what one can hear a pitch in.
        let hi = hi.max(lo + 32.0).min(frames as f64);
        Some((lo.min(hi - 1.0).max(0.0), hi, None))
    }
}

impl Sampler {
    /// Gives a note the voice that is missed least.
    fn begin(&mut self, start: voice::Start) {
        let most = match self.choice(MODE, MODES.len()) {
            SPECTRAL => SPECTRAL_VOICES,
            _ => VOICES,
        };
        let slot = (0..most)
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
        self.voices[slot].start(self.age, start);
    }
}

impl Instrument for Sampler {
    fn keys_meet(&self) -> bool {
        self.choice(PLAY, PLAYS.len()) != 0 || self.on(SLICE)
    }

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
        if key == LIVE_SCALE {
            let all = value.clamp(0.0, 4_095.0) as u16;
            self.scale = if all == 0 { 0xfff } else { all };
            return;
        }
        if let Some(rel) = key.checked_sub(LIVE_ZONE) {
            let Some((zone, _)) = self.zones.get_mut((rel / ZONE_FIELDS) as usize) else {
                return;
            };
            let key = value.clamp(0.0, 127.0) as u8;
            match rel % ZONE_FIELDS {
                0 => zone.keys[0] = key,
                1 => zone.keys[1] = key,
                2 => zone.fade = key,
                3 => zone.hits[0] = key,
                4 => zone.hits[1] = key,
                5 => zone.root = key,
                6 => zone.turn = key,
                7 => zone.tune = value.clamp(-48.0, 48.0),
                8 => zone.gain = value.clamp(0.0, 4.0),
                9 => zone.pan = value.clamp(-1.0, 1.0),
                10 => zone.filter = value.clamp(-1.0, 1.0),
                11 => zone.start = value.clamp(0.0, 1.0),
                _ => {}
            }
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
        let play = self.choice(PLAY, PLAYS.len());
        let sliced = self.on(SLICE);
        if play == 2 && !sliced && self.voices.iter().any(Voice::is_held) {
            let glide = glide_seconds(self.now[GLIDE]) * self.rate;
            for v in self.voices.iter_mut().filter(|v| v.is_held()) {
                v.go_to(key, glide);
                v.age = self.age;
            }
            return;
        }
        self.turns = self.turns.wrapping_add(1);
        let last = (self.zones.iter())
            .map(|(z, _)| usize::from(z.turn))
            .max()
            .unwrap_or(0);
        let turn = (self.turns - 1) % last.max(1) + 1;
        let hit = (velocity.clamp(0.0, 1.0) * 127.0).round() as u8;
        // Only the first sound is cut into slices.
        let zones = if sliced { 1 } else { self.zones.len() };
        let mut cut = play == 0;
        for k in 0..zones {
            let zone = match sliced {
                true => Zone::default(),
                false => self.zones[k].0,
            };
            let weight = zone.weight(key, hit);
            if weight <= 0.0 || (zone.turn > 0 && usize::from(zone.turn) != turn) {
                continue;
            }
            let Some(frames) = self.source_of(k).map(|s| s.frames) else {
                continue;
            };
            let Some((lo, hi, slice)) = self.part(key, frames, &zone) else {
                continue;
            };
            let set = slice.map_or_else(
                || SliceSettings {
                    gain: zone.gain * weight,
                    pan: zone.pan,
                    pitch: zone.tune,
                    ..Default::default()
                },
                |k| self.slices[k],
            );
            let fx = slice.map_or_else(
                || SliceFx {
                    filter: zone.filter,
                    ..Default::default()
                },
                |k| self.fx[k],
            );
            if fx.chance < 1.0 && self.random() >= fx.chance {
                continue;
            }
            if !std::mem::replace(&mut cut, true) {
                self.voices.iter_mut().for_each(Voice::cut);
            }
            let from = before.filter(|_| play > 0 && self.params[GLIDE] > 0.0 && slice.is_none());
            let start = voice::Start {
                key,
                from: from.unwrap_or(key),
                glide: glide_seconds(self.now[GLIDE]) * self.rate,
                velocity: velocity.clamp(0.0, 1.0),
                pan: pan.clamp(0.0, 1.0),
                lo,
                hi,
                reverse: self.on(REVERSE) != set.reverse,
                // A slice says itself how it ends, or leaves it to the module.
                rings: match slice {
                    Some(_) => voice::rings_on(&set, &fx, self.choice(ON_RELEASE, 2) == 1),
                    None => self.choice(ON_RELEASE, 2) == 1,
                },
                again: set.mode == SliceMode::Loop,
                slice,
                zone: k,
                set,
                fx,
                seed: self.random(),
            };
            self.begin(start);
        }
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
        self.smear.rings.iter_mut().for_each(|r| r.fill([0.0; 2]));
        self.smear.left = 0;
        self.circle.reset();
        if let Some(space) = &mut self.space {
            space.reset();
        }
        self.now = self.params;
    }

    fn process(&mut self, left: &mut [f32], right: &mut [f32], context: ProcessContext) {
        if context.tempo_bpm > 0.0 {
            self.tempo = context.tempo_bpm;
        }
        if !(0..self.zones.len()).any(|k| self.source_of(k).is_some()) {
            return;
        }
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
                let long = |i: usize| envelope_seconds(self.now[i]) * self.rate;
                let env = voice::Times {
                    stages: [ATTACK, HOLD, DECAY, RELEASE].map(long),
                    filter: [F_ATTACK, F_HOLD, F_DECAY].map(long),
                    pitch: long(PITCH_DECAY),
                };
                let sliced = self.on(SLICE);
                let mut sounding: usize = self.voices.iter().map(Voice::grains).sum();
                let (l, r) = (&mut left[at..at + n], &mut right[at..at + n]);
                // The voices are taken out while they play: they read what the rest of it says.
                let mut voices = std::mem::take(&mut self.voices);
                // The one whose frame is needed first, as evenly over the time as there are voices: only what would
                // come late does not wait.
                self.rest -= n as isize;
                let turn = (voices.iter().enumerate())
                    .filter_map(|(k, v)| Some((k, v.wants()?)))
                    .min_by_key(|(_, wants)| *wants)
                    .filter(|&(_, wants)| wants <= 0 || self.rest <= 0)
                    .map(|(k, _)| k);
                if turn.is_some() {
                    let many = voices.iter().filter(|v| v.sounds()).count().max(1);
                    let hop = spectral::hop(self.choice(CHARACTER, 3));
                    let gap = (hop / (2 * many)) as isize;
                    self.rest = (self.rest.max(-64) + gap).min(gap);
                }
                for (k, v) in voices.iter_mut().enumerate().filter(|(_, v)| v.sounds()) {
                    self.scratch.turn = turn == Some(k);
                    let Some(source) = self.source_of(v.zone).cloned() else {
                        v.stop();
                        continue;
                    };
                    let zone = self.zones[v.zone].0;
                    // What is set for its slice is heard at once, under the key that holds it.
                    if let Some(k) = v.slice()
                        && let Some((set, fx)) = self.slices.get(k).zip(self.fx.get(k))
                    {
                        let part =
                            crate::slicer::bounds(&self.starts, &self.slices, source.frames, k);
                        let ends = (part.map(|(_, _, lo, hi)| (lo as f64, hi as f64)))
                            .filter(|(lo, hi)| hi - lo >= 1.0);
                        v.follow(
                            set,
                            fx,
                            ends,
                            self.on(REVERSE),
                            self.choice(ON_RELEASE, 2) == 1,
                        );
                    }
                    let shared = Shared {
                        p: &self.now,
                        source: &source,
                        rate: self.rate,
                        tempo: self.tempo,
                        beat_speed: self.beat_speed(&source),
                        root: if v.zone == 0 {
                            self.root()
                        } else {
                            f32::from(zone.root)
                        },
                        bend: self.bend,
                        sounding,
                        scale: self.scale,
                        whole: (!sliced)
                            .then(|| self.part(0, source.frames, &zone))
                            .flatten()
                            .map(|(lo, hi, _)| (lo, hi)),
                        env,
                    };
                    let before = v.grains();
                    v.render(&shared, &mut self.scratch, &mut self.rng, l, r);
                    sounding = sounding + v.grains() - before;
                }
                self.voices = voices;
            }
            for (l, r) in left[at..at + n].iter_mut().zip(&mut right[at..at + n]) {
                *l += self.tail[0];
                *r += self.tail[1];
                self.tail = self
                    .tail
                    .map(|t| if t.abs() < 1e-6 { 0.0 } else { t * 0.98 });
            }
            let smear = match self.choice(MODE, MODES.len()) {
                REPITCH => self.now[R_SMEAR] * self.now[R_MIX],
                _ => 0.0,
            };
            (self.smear).run(smear, &mut left[at..at + n], &mut right[at..at + n]);
            let (l, r) = (&mut left[at..at + n], &mut right[at..at + n]);
            let back = match self.choice(MODE, MODES.len()) {
                GRAINS => self.now[G_FEEDBACK],
                _ => 0.0,
            };
            self.circle.run(back, l, r);
            if let Some(space) = &mut self.space {
                let on = item(self.params[MODE], MODES.len()) == SPECTRAL;
                let set = after::Set {
                    release: space_seconds(self.now[X_RELEASE]),
                    delay: space_delay(self.params[X_DELAY]),
                    sixteenth: 15.0 / self.tempo.clamp(20.0, 999.0),
                    tilt: 2.0 * self.now[X_TILT] - 1.0,
                    feedback: self.now[X_FEEDBACK],
                };
                space.run(on.then_some(&set), &mut self.scratch, l, r);
            }
            // The bars fall in about a fifth of a second.
            let falls = (-(n as f32) / (0.09 * self.rate)).exp();
            self.scratch.bars.iter_mut().for_each(|b| *b *= falls);
            at += n;
        }
        self.tell();
    }
}

/// The turns CYCLES cuts out of `sample`, each as `points` values, for the pictures; none for one too short.
pub fn turns(sample: &Arc<SampleData>, points: usize) -> Vec<Vec<f32>> {
    let source = Source::of(sample);
    source.make_cycles();
    let table = source.cycles().map(|t| &t.left);
    table.map_or_else(Vec::new, |t| {
        // The mean of what lies between two points: a fine edge is no lone spike.
        let mean = |x: &[f32]| x.iter().sum::<f32>() / x.len() as f32;
        (0..t.frames())
            .map(|k| t.outline(k, 8 * points).chunks(8).map(mean).collect())
            .collect()
    })
}

/// Whether [`turns`] would be quick, and what CYCLES plays there.
pub fn has_turns(sample: &Arc<SampleData>) -> bool {
    Source::of(sample).cycles().is_some()
}

/// How many beats `sample` lasts at its own tempo, as TO BEAT takes it with the length on AUTO.
pub fn own_beats(sample: &Arc<SampleData>) -> Option<f64> {
    Source::of(sample).beats
}

impl Sampler {
    /// Writes down what sounds, for the card ([`Playing::read`]).
    fn tell(&mut self) {
        let zones = &self.zones;
        let own = self.source.as_ref().map_or(1, |s| s.frames);
        let (heads, grains) = self.live.split_at_mut(1 + 2 * VOICES);
        let (grains, bars) = grains.split_at_mut(1 + 4 * LIVE_GRAINS);
        let (bars, places) = bars.split_at_mut(LIVE_BARS);
        bars.copy_from_slice(&self.scratch.bars);
        let long = |i: usize| envelope_seconds(self.now[i]) * self.rate;
        let env = voice::Times {
            stages: [ATTACK, HOLD, DECAY, RELEASE].map(long),
            filter: [F_ATTACK, F_HOLD, F_DECAY].map(long),
            pitch: 0.0,
        };
        let filtered = item(self.now[FILTER], FILTERS.len()) > 0;
        let newest = self
            .voices
            .iter()
            .filter(|v| v.sounds())
            .max_by_key(|v| v.age);
        places.copy_from_slice(&newest.map_or([-1.0; 2], |v| v.places(&env, filtered)));
        let (mut h, mut g) = (0, 0);
        for v in self.voices.iter().filter(|v| v.sounds()) {
            let more = zones.get(v.zone).and_then(|(_, s)| s.as_ref());
            let frames = more.map_or(own, |s| s.frames) as f64;
            // The whole part says which of the sounds it is.
            let of = |at: f32| v.zone as f32 + at.clamp(0.0, 0.999);
            heads[1 + 2 * h] = of((v.place() / frames) as f32);
            heads[2 + 2 * h] = v.level();
            h += 1;
            v.each_grain(|[at, long, pitch, level]| {
                if g < LIVE_GRAINS {
                    let to = 1 + 4 * g;
                    grains[to..to + 4].copy_from_slice(&[
                        of(at / frames as f32),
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
