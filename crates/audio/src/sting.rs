//! Sting (type 1017): the Transistor Bass voice with a built-in acid pattern generator, after Iftah's Sting 2.
//!
//! The voice is the 303 engine of [`crate::transistor_bass`] with a few extra controls (sub, detune, filter slope, glide
//! time, key track, wobble). What plays it is a 16-step pattern kept in the module's params (four slots, A to D), so
//! the song saves it, undo restores it and automation can switch slots. A step is a scale degree, an accent, a slide
//! or a rest. The pattern runs while a key is held and follows the song's beat (from beat 0 at the first key when the
//! transport stands still), and a held key transposes it: C3 plays the pattern as it is.
//!
//! Everything that makes patterns is here and deterministic: [`generate`] and [`mutate`] are given a seed (the app
//! thread calls them for the GENERATE and MUTATE buttons and writes the result into the params), and the live
//! variation (Types, Fill) is a hash of the step number, so a song plays the same every time. The audio thread
//! allocates nothing: the pattern is read from a fixed array.

use crate::ProcessContext;
use crate::instrument::Instrument;
use crate::transistor_bass::{Extras, TransistorBass};

/// The module type id.
pub const STING: u16 = 1017;

pub const WAVEFORM: usize = 1;
pub const CUTOFF: usize = 2;
pub const SUB: usize = 14;
pub const DETUNE: usize = 15;
/// 1: the ladder's four poles (24 dB, the 303), 0: two poles (12 dB).
pub const SLOPE: usize = 16;
pub const SLIDE_TIME: usize = 17;
pub const WOBBLE: usize = 18;
pub const KEY_TRACK: usize = 19;
pub const SCALE: usize = 20;
pub const ROOT: usize = 21;
pub const LENGTH: usize = 22;
pub const DIRECTION: usize = 23;
pub const RATE: usize = 24;
pub const LOOP: usize = 25;
pub const DENSITY: usize = 26;
pub const TYPES: usize = 27;
pub const JUMPS: usize = 28;
pub const ACCENTS: usize = 29;
pub const SLIDES: usize = 30;
pub const SWING: usize = 31;
pub const SLOT: usize = 32;
/// 1 while FILL is held (or automated on): the steps play as a fill, number [`FILL_NUM`]; 0 plays the pattern.
pub const FILL: usize = 33;
/// 1: GENERATE and MUTATE leave the slot alone (the panel keeps to it).
pub const LOCK: usize = 34;
/// The first step param of slot A; slot `s` starts at `PATTERN0 + 16 * s`.
pub const PATTERN0: usize = 36;
pub const STEPS: usize = 16;
pub const SLOTS: usize = 4;
const PATTERN_END: usize = PATTERN0 + STEPS * SLOTS;
/// The params added after the first release of the pattern params (appended, so that a song keeps its values).
/// The seed GENERATE rolled (0…999 over 0…1): the panel writes the pattern from it.
pub const SEED: usize = PATTERN_END;
/// 1: a turn of Density, Jumps, Accent, Slide or Length writes the pattern again from the seed (the panel does it).
pub const LIVE: usize = PATTERN_END + 1;
/// −12…+12 semitones over 0…1 (½ is none).
pub const TRANSPOSE: usize = PATTERN_END + 2;
/// −2…+2 octaves over 0…1 (½ is none).
pub const OCTAVE: usize = PATTERN_END + 3;
/// 0…1: the chance that a step plays twice.
pub const RATCHET: usize = PATTERN_END + 4;
pub const NOISE: usize = PATTERN_END + 5;
pub const UNISON: usize = PATTERN_END + 6;
/// The filter envelope's rise (0 is the 303's instant one) and its shape (0 the 303's curve, 1 bent).
pub const ENV_ATTACK: usize = PATTERN_END + 7;
pub const ENV_CURVE: usize = PATTERN_END + 8;
/// The note length of a step that is not tied, 10 … 100 % of the step over 0…1.
pub const GATE: usize = PATTERN_END + 9;
/// The tie masks of the four slots (bit `i` is step `i`): a tied step's gate stays open into the next step.
pub const TIE0: usize = PATTERN_END + 10;
/// The LFO: its shape (Sine, Tri, Saw, Square, S&H) and its sync (Free, then 1/16 … 4 bars); the rate is `LFO_SPEED`.
pub const LFO_SHAPE: usize = PATTERN_END + 14;
pub const LFO_SYNC: usize = PATTERN_END + 15;
/// The target the LFO DEPTH knob shows (index into [`LFO_TARGETS`]; panel only).
pub const LFO_SEL: usize = PATTERN_END + 16;
/// The depth of each target, −100 … +100 % over 0…1 (½ is not mapped).
pub const LFO_AMT0: usize = PATTERN_END + 17;
/// The knobs the LFO can modulate, in the order of their depth params.
pub const LFO_TARGETS: [(usize, &str); 12] = [
    (CUTOFF, "CUTOFF"),
    (3, "RESO"),
    (4, "ENV MOD"),
    (5, "DECAY"),
    (11, "PW"),
    (SUB, "SUB"),
    (DETUNE, "DETUNE"),
    (UNISON, "UNISON"),
    (NOISE, "NOISE"),
    (9, "DRIVE"),
    (RES_FREQ, "RES FREQ"),
    (1, "WAVE"),
];
/// How many depths sit in the block from [`LFO_AMT0`]; the targets after them keep theirs in [`LFO_AMT_X0`].
pub const LFO_AMT_SLOTS: usize = 11;
/// The param holding the depth of SOUND-LFO target `k`.
pub const fn lfo_amt(k: usize) -> usize {
    if k < LFO_AMT_SLOTS {
        LFO_AMT0 + k
    } else {
        LFO_AMT_X0 + k - LFO_AMT_SLOTS
    }
}
/// The FX page: the master switch (1 on), then the three sections.
pub const FX_ON: usize = PATTERN_END + 28;
/// Distortion: OFF, Tube, 303 Diode, Hard Clip, Wavefold, Crush; its mix (the drive is `9`, the HP `8`, the volume `10`).
pub const DIST_MODE: usize = PATTERN_END + 29;
pub const DIST_MIX: usize = PATTERN_END + 30;
/// Resonator: OFF, Phaser 4, Phaser 8, Comb +, Comb −, Formant; frequency, resonance / feedback, mix.
pub const RES_MODE: usize = PATTERN_END + 31;
pub const RES_FREQ: usize = PATTERN_END + 32;
pub const RES_FB: usize = PATTERN_END + 33;
pub const RES_MIX: usize = PATTERN_END + 34;
/// Modulation: OFF, Chorus, Flanger, Widener; rate, depth, mix.
pub const MOD_MODE: usize = PATTERN_END + 35;
pub const MOD_RATE: usize = PATTERN_END + 36;
pub const MOD_DEPTH: usize = PATTERN_END + 37;
pub const MOD_MIX: usize = PATTERN_END + 38;
/// Which fill a press of FILL plays: 16 numbers, one variation of the pattern each (the same number always sounds the same).
pub const FILL_NUM: usize = PATTERN_END + 39;
/// Shift: OFF, Ring, Shift, Pitch; its amount (a frequency, or the interval of Pitch) and mix.
pub const SHIFT_MODE: usize = PATTERN_END + 40;
pub const SHIFT_AMT: usize = PATTERN_END + 41;
pub const SHIFT_MIX: usize = PATTERN_END + 42;
/// The oscillator bank ([`crate::transistor_bass::BANKS`]); the WAVE knob morphs inside it.
pub const BANK: usize = PATTERN_END + 43;
/// How much each FX stage (grit, resonator, shift, space) follows the accent: 0 always on, 1 only on accents.
pub const ACC_FX: usize = PATTERN_END + 44;
/// The pattern chain: 1 plays the chain (one chain per Sting) instead of the one slot. 16 entries, 3 bits an entry,
/// four entries to a param: [`chain_entry`].
pub const CHAIN_ON: usize = PATTERN_END + 48;
pub const CHAIN0: usize = PATTERN_END + 49;
pub const CHAIN_STEPS: usize = 16;
/// The order the FX page's four stages run in (a permutation, see [`crate::sting_fx::order_of`]).
pub const FX_ORDER: usize = PATTERN_END + 53;
/// Panel only: 1 shows the chain in the visualiser area instead of a pattern, and the pattern scrubber's own value
/// (A to D, CHAIN; derived from the slot and the chain view, never read by the engine).
pub const CHAIN_VIEW: usize = PATTERN_END + 54;
pub const PATTERN_VIEW: usize = PATTERN_END + 55;
/// The filter envelope's form (EXP the 303's own, LIN, REVERSE, PUMP, BOUNCE), the smack (a dip right after the strike that
/// opens again), and what the envelope adds to the waveform's position and to the pitch (both bipolar, ½ none).
pub const ENV_SHAPE: usize = PATTERN_END + 56;
pub const SMACK: usize = PATTERN_END + 57;
pub const ENV_WAVE: usize = PATTERN_END + 58;
pub const ENV_PITCH: usize = PATTERN_END + 59;
/// BODY lowers the two high-passes of the 303 (205 Hz at the output, 160 Hz in the filter's feedback) toward 30 Hz and
/// 25 Hz, so that the sub and the low notes keep their weight (0 is the 303's own). LFO_POLAR: 0 the LFO only moves a
/// knob up (a depth below the middle takes it down), 1 swings it both ways around the knob.
pub const BODY: usize = PATTERN_END + 60;
pub const LFO_POLAR: usize = PATTERN_END + 61;
/// Panel only: 1 shows the piano roll and makes the card taller (EXPAND). A param so that the song keeps it, and the
/// card opens the way it was left (owner, day 13); the engine never reads it.
pub const EXPAND_VIEW: usize = PATTERN_END + 62;
/// The drive's low-pass (1 open, lower takes the highs off); the four places of the FX page, each holding one of the
/// five categories (item `k` over 0…1 in five steps: Drive, Resonator, Shift, Space, Creative; the places start as
/// 0, 1, 2, 3); the creative stage's mode, its two knobs, mix, its window (EVERY, LEN, CHANCE) and accent amount.
pub const DRIVE_LP: usize = PATTERN_END + 63;
pub const FX_SLOT0: usize = PATTERN_END + 64;
pub const CR_MODE: usize = PATTERN_END + 68;
pub const CR_A: usize = PATTERN_END + 69;
pub const CR_B: usize = PATTERN_END + 70;
pub const CR_MIX: usize = PATTERN_END + 71;
pub const CR_EVERY: usize = PATTERN_END + 72;
pub const CR_LEN: usize = PATTERN_END + 73;
pub const CR_CHANCE: usize = PATTERN_END + 74;
pub const ACC_CR: usize = PATTERN_END + 75;
/// The FX page's own LFO (the SOUND page has the first one): shape, sync, rate, polarity, the target its depth knob
/// shows, and a depth for each of [`FX_TARGETS`].
pub const LFO2_SHAPE: usize = PATTERN_END + 76;
pub const LFO2_SYNC: usize = PATTERN_END + 77;
pub const LFO2_RATE: usize = PATTERN_END + 78;
pub const LFO2_POLAR: usize = PATTERN_END + 79;
pub const LFO2_SEL: usize = PATTERN_END + 80;
pub const LFO2_AMT0: usize = PATTERN_END + 81;
/// The knobs the FX page's LFO can modulate, in the order of their depth params.
pub const FX_TARGETS: [(usize, &str); 17] = [
    (9, "DRIVE"),
    (8, "DRIVE HP"),
    (DRIVE_LP, "DRIVE LP"),
    (DIST_MIX, "DRIVE MIX"),
    (RES_FREQ, "RES FREQ"),
    (RES_FB, "RES FB"),
    (RES_MIX, "RES MIX"),
    (SHIFT_AMT, "SHIFT AMT"),
    (SHIFT_MIX, "SHIFT MIX"),
    (MOD_RATE, "SPACE RATE"),
    (MOD_DEPTH, "SPACE DEPTH"),
    (MOD_MIX, "SPACE MIX"),
    (10, "DRIVE VOL"),
    (ACC_FX, "DRIVE ACCENT"),
    (ACC_FX + 1, "RES ACCENT"),
    (ACC_FX + 2, "SHIFT ACCENT"),
    (ACC_FX + 3, "SPACE ACCENT"),
];
/// How many depths sit in the block from [`LFO2_AMT0`]; the targets after them keep theirs in [`LFO2_AMT_X0`].
pub const LFO2_AMT_SLOTS: usize = 15;
/// The param holding the depth of FX-LFO target `k`.
pub const fn lfo2_amt(k: usize) -> usize {
    if k < LFO2_AMT_SLOTS {
        LFO2_AMT0 + k
    } else {
        LFO2_AMT_X0 + k - LFO2_AMT_SLOTS
    }
}
/// The second set of the FX knobs, for a category that two places hold (a Drive twice in a row): the same 29 params in
/// the order of [`FX_SET_A`], so that `FX_B0 + k` is the second copy of `FX_SET_A[k]`.
pub const FX_B0: usize = LFO2_AMT0 + LFO2_AMT_SLOTS;
pub const FX_SET_A: [usize; 29] = [
    DIST_MODE,
    9,
    8,
    DRIVE_LP,
    DIST_MIX,
    10,
    ACC_FX, // drive: mode, drive, HP, LP, mix, volume, accent
    RES_MODE,
    RES_FREQ,
    RES_FB,
    RES_MIX,
    ACC_FX + 1, // resonator
    SHIFT_MODE,
    SHIFT_AMT,
    SHIFT_MIX,
    ACC_FX + 2, // shift
    MOD_MODE,
    MOD_RATE,
    MOD_DEPTH,
    MOD_MIX,
    ACC_FX + 3, // space
    CR_MODE,
    CR_A,
    CR_B,
    CR_MIX,
    CR_EVERY,
    CR_LEN,
    CR_CHANCE,
    ACC_CR, // creative
];
/// Which steps trigger the creative stage (WHEN = Steps): 16 bits over two params of eight each (steps 1 … 8, 9 … 16).
pub const CR_STEPS0: usize = FX_B0 + FX_SET_A.len();
/// Panel only: what each of the four places shows, `category * 2 + set` (set 1 when an earlier place holds the same
/// category). The panel writes it every frame; the engine never reads it.
pub const FX_VIEW0: usize = CR_STEPS0 + 2;
/// The depths of the targets that did not fit in the two blocks: the SOUND LFO's WAVE, then the FX LFO's last two.
pub const LFO_AMT_X0: usize = FX_VIEW0 + 4;
pub const LFO2_AMT_X0: usize = LFO_AMT_X0 + 1;
pub const PARAMS: usize = LFO2_AMT_X0 + 2;
/// The bits of the creative steps: bit `i` is step `i`.
pub fn cr_steps(params: &[f32]) -> u16 {
    let byte = |v: f32| (v.clamp(0.0, 1.0) * 255.0).round() as u16;
    byte(params[CR_STEPS0]) | byte(params[CR_STEPS0 + 1]) << 8
}
/// The two params of a step mask.
pub fn cr_steps_params(mask: u16) -> [f32; 2] {
    [f32::from(mask & 255) / 255.0, f32::from(mask >> 8) / 255.0]
}
/// How many fills there are.
pub const FILLS: usize = 16;
/// How many seeds the Seed switch has.
pub const SEEDS: usize = 1000;

/// The seed the Seed param stands for, as the generator's 64-bit seed.
pub fn seed_of(v: f32) -> u64 {
    let n = (v.clamp(0.0, 1.0) * (SEEDS - 1) as f32).round() as u64;
    (n + 1).wrapping_mul(0x9E37_79B9_7F4A_7C15)
}

/// The Seed param value of seed number `n` (0…999).
pub fn seed_value(n: usize) -> f32 {
    n.min(SEEDS - 1) as f32 / (SEEDS - 1) as f32
}

/// The semitones a Transpose value stands for.
pub fn transpose_of(v: f32) -> i32 {
    (v.clamp(0.0, 1.0) * 24.0).round() as i32 - 12
}

/// The octaves an Octave value stands for.
pub fn octave_of(v: f32) -> i32 {
    (v.clamp(0.0, 1.0) * 4.0).round() as i32 - 2
}

/// The project's scales, in the picker order of the song (`src/song/scales.rs`, which a test keeps equal).
pub const SCALES: [&str; 33] = [
    "Major",
    "Major Bebop",
    "Major Bulgarian",
    "Major Pentatonic",
    "Major Persian",
    "Major Polymode",
    "Lydian",
    "Mixolydian",
    "Phrygian Dominant",
    "Minor Harmonic",
    "Minor Hungarian",
    "Minor Melodic",
    "Minor Natural",
    "Minor Neapolitan",
    "Minor Pentatonic",
    "Minor Polymode",
    "Minor Romanian",
    "Dorian",
    "Phrygian",
    "Locrian",
    "Chromatic",
    "Arabic",
    "Blues",
    "Diminished",
    "Dominant Bebop",
    "Egyptian",
    "Enigmatic",
    "Hirajoshi",
    "Iwato",
    "Japanese Insen",
    "Locrian Super",
    "Neapolitan",
    "Whole Tone",
];
/// Each scale's tones, C…B over the key, the most significant of the 12 bits is C.
pub const SCALE_MASKS: [u16; 33] = [
    0b101011010101,
    0b101011011101,
    0b101001101101,
    0b101010010100,
    0b110011101001,
    0b101101101011,
    0b101010110101,
    0b101011010110,
    0b110011011010,
    0b101101011001,
    0b111100111001,
    0b101101010101,
    0b101101011010,
    0b110101011001,
    0b100101010010,
    0b111011011010,
    0b101100110110,
    0b101101010110,
    0b110101011010,
    0b110101101010,
    0b111111111111,
    0b110011011001,
    0b100101110010,
    0b101101101101,
    0b101011010111,
    0b101001010010,
    0b110010101011,
    0b101100011000,
    0b110001100010,
    0b110001010010,
    0b110110101010,
    0b110101010101,
    0b101010101010,
];
/// Minor Natural, the scale a new Sting plays in.
pub const DEFAULT_SCALE: usize = 12;

/// The scale a Scale param value stands for.
pub fn scale_index(v: f32) -> usize {
    ((v.clamp(0.0, 1.0) * (SCALES.len() - 1) as f32).round() as usize).min(SCALES.len() - 1)
}

pub const ROOTS: [&str; 12] = [
    "C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B",
];
pub const DIRECTIONS: [&str; 4] = ["Forward", "Backward", "Ping-Pong", "Random"];
/// The step lengths in beats: 1/16, 1/8, 1/16 triplet, 1/32.
pub const RATES: [f64; 4] = [0.25, 0.5, 1.0 / 6.0, 0.125];
pub const RATE_NAMES: [&str; 4] = ["1/16", "1/8", "1/16T", "1/32"];
pub const LOOPS: [&str; 2] = ["Reset", "Free"];

/// A scale's semitones over its key (ascending) and how many there are.
const fn tones(mask: u16) -> ([u8; 12], usize) {
    let mut out = [0u8; 12];
    let (mut n, mut i) = (0, 0);
    while i < 12 {
        if mask >> (11 - i) & 1 == 1 {
            out[n] = i as u8;
            n += 1;
        }
        i += 1;
    }
    (out, n)
}

const fn all_tones() -> [([u8; 12], usize); 33] {
    let mut out = [([0u8; 12], 0usize); 33];
    let mut i = 0;
    while i < 33 {
        out[i] = tones(SCALE_MASKS[i]);
        i += 1;
    }
    out
}

static TONES: [([u8; 12], usize); 33] = all_tones();

/// The scale degrees in semitones.
fn scale_notes(scale: usize) -> &'static [u8] {
    let (notes, n) = &TONES[scale.min(TONES.len() - 1)];
    &notes[..*n]
}

/// How many degrees the pattern may use (three octaves of the scale, at most 32).
pub fn degrees(scale: usize) -> usize {
    (scale_notes(scale).len() * 3).min(32)
}

/// The key of `degree` in `scale` over the key `root`.
pub fn key_of(root: i32, scale: usize, degree: usize) -> i32 {
    let notes = scale_notes(scale);
    root + i32::from(notes[degree % notes.len()]) + 12 * (degree / notes.len()) as i32
}

/// One step of the pattern.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Step {
    pub rest: bool,
    /// The scale degree, 0 is the root.
    pub degree: u8,
    pub accent: bool,
    /// Glide into the next step (the notes overlap).
    pub slide: bool,
}

impl Step {
    pub const REST: Self = Self {
        rest: true,
        degree: 0,
        accent: false,
        slide: false,
    };

    const fn note(degree: u8, accent: bool, slide: bool) -> Self {
        Self {
            rest: false,
            degree,
            accent,
            slide,
        }
    }
}

const CODE_MAX: f32 = 128.0;

/// A step as its param value: 0 is a rest, else 1 + 4 · degree + 2 · accent + slide, over 128.
pub const fn encode(step: Step) -> f32 {
    if step.rest {
        return 0.0;
    }
    let code = 1 + step.degree as u32 * 4 + step.accent as u32 * 2 + step.slide as u32;
    code as f32 / CODE_MAX
}

/// The step a param value stands for.
pub fn decode(value: f32) -> Step {
    let code = (value.clamp(0.0, 1.0) * CODE_MAX).round() as u32;
    if code == 0 {
        return Step::REST;
    }
    let c = code - 1;
    Step {
        rest: false,
        degree: ((c / 4).min(31)) as u8,
        accent: c & 2 != 0,
        slide: c & 1 != 0,
    }
}

/// The pattern a new Sting plays (and every slot starts with).
const DEFAULT_PATTERN: [Step; STEPS] = [
    Step::note(0, true, false),
    Step::note(0, false, false),
    Step::REST,
    Step::note(2, false, true),
    Step::note(3, false, false),
    Step::note(0, false, false),
    Step::note(7, true, false),
    Step::REST,
    Step::note(0, false, false),
    Step::note(4, true, true),
    Step::note(3, false, false),
    Step::REST,
    Step::note(2, false, false),
    Step::note(7, true, false),
    Step::note(5, false, true),
    Step::note(0, false, false),
];

/// Entry `i` (0 … 15) of the chain: 0 empty (the chain ends there), 1 … 4 slot A … D, 5 a fill of the slot before.
pub fn chain_entry(params: &[f32], i: usize) -> u8 {
    let v = params
        .get(CHAIN0 + i.min(CHAIN_STEPS - 1) / 4)
        .copied()
        .unwrap_or(0.0);
    let bits = (v.clamp(0.0, 1.0) * 4095.0).round() as u16;
    ((bits >> (3 * (i % 4))) & 7).min(5) as u8
}

/// Sets entry `i` of the chain to `entry` in `params`; returns the param that changed.
pub fn set_chain_entry(params: &mut [f32], i: usize, entry: u8) -> usize {
    let at = CHAIN0 + i.min(CHAIN_STEPS - 1) / 4;
    let mut bits = (params[at].clamp(0.0, 1.0) * 4095.0).round() as u16;
    let shift = 3 * (i % 4);
    bits = (bits & !(7 << shift)) | (u16::from(entry.min(5)) << shift);
    params[at] = f32::from(bits) / 4095.0;
    at
}

/// How many entries the chain plays: up to the first empty one (0 plays nothing, the one slot plays instead).
pub fn chain_len(params: &[f32]) -> usize {
    (0..CHAIN_STEPS)
        .take_while(|&i| chain_entry(params, i) != 0)
        .count()
}

/// The tie mask of slot `slot`: bit `i` set means step `i`'s gate stays open into the next step.
pub fn tie_mask(params: &[f32], slot: usize) -> u16 {
    let v = params
        .get(TIE0 + slot.min(SLOTS - 1))
        .copied()
        .unwrap_or(0.0);
    (v.clamp(0.0, 1.0) * 65535.0).round() as u16
}

/// The param value of a tie mask.
pub fn tie_value(mask: u16) -> f32 {
    f32::from(mask) / 65535.0
}

/// The step length value for `n` steps (1…16).
pub fn length_value(n: usize) -> f32 {
    (n.clamp(1, STEPS) - 1) as f32 / (STEPS - 1) as f32
}

/// The number of steps a Length value stands for.
pub fn length_of(v: f32) -> usize {
    ((v.clamp(0.0, 1.0) * (STEPS - 1) as f32).round() as usize) + 1
}

const fn defaults() -> [f32; PARAMS] {
    let mut d = [0.0; PARAMS];
    // The Transistor Bass's own 14.
    let tb = [
        1.0, 0.0, 1.0, 1.0, 0.1, 1.0, 0.1, 0.0, 0.0, 0.3, 0.5, 0.0, 0.0, 0.0,
    ];
    let mut i = 0;
    while i < 14 {
        d[i] = tb[i];
        i += 1;
    }
    // The volume rests a hair above the middle: a reset of exactly 0.5 would draw its knob from the centre (bipolar),
    // and a level is not bipolar.
    d[10] = 0.52;
    d[SLOPE] = 0.0; // 24 dB, the first of the six filters
    d[TRANSPOSE] = 0.5;
    d[GATE] = 0.78; // 77 % of the step
    d[FX_ON] = 1.0;
    d[RES_FREQ] = 0.45;
    d[RES_FB] = 0.4;
    d[MOD_RATE] = 0.3;
    d[MOD_DEPTH] = 0.4;
    d[DIST_MIX] = 1.0;
    d[RES_MIX] = 0.4;
    d[MOD_MIX] = 0.4;
    d[SHIFT_AMT] = 0.3;
    d[SHIFT_MIX] = 0.4;
    let mut a = 0;
    while a < LFO_TARGETS.len() {
        d[lfo_amt(a)] = 0.5;
        a += 1;
    }
    d[DRIVE_LP] = 0.0;
    let mut k = 0;
    while k < 4 {
        d[FX_SLOT0 + k] = k as f32 / 3.0;
        k += 1;
    }
    d[CR_CHANCE] = 1.0;
    d[LFO2_RATE] = 0.5;
    d[CR_MIX] = 1.0;
    d[CR_A] = 0.67;
    d[CR_B] = 0.3;
    let mut a = 0;
    while a < FX_TARGETS.len() {
        d[lfo2_amt(a)] = 0.5;
        a += 1;
    }
    d[OCTAVE] = 0.5;
    d[SLIDE_TIME] = 0.5;
    d[KEY_TRACK] = 0.5;
    d[ENV_WAVE] = 0.5;
    d[ENV_PITCH] = 0.5;
    d[LFO_POLAR] = 0.0;
    d[SCALE] = DEFAULT_SCALE as f32 / 32.0;
    d[ROOT] = 2.0 / 11.0; // D
    d[LENGTH] = 1.0;
    d[DENSITY] = 0.7;
    d[JUMPS] = 0.3;
    d[ACCENTS] = 0.45;
    d[SLIDES] = 0.25;
    let mut slot = 0;
    while slot < SLOTS {
        let mut s = 0;
        while s < STEPS {
            d[PATTERN0 + slot * STEPS + s] = encode(DEFAULT_PATTERN[s]);
            s += 1;
        }
        slot += 1;
    }
    let mut v = 0;
    while v < 4 {
        d[FX_VIEW0 + v] = (v * 2) as f32 / 7.0;
        v += 1;
    }
    // The second copy of the FX knobs starts like the first.
    let mut k = 0;
    while k < FX_SET_A.len() {
        d[FX_B0 + k] = d[FX_SET_A[k]];
        k += 1;
    }
    d
}

pub const DEFAULTS: [f32; PARAMS] = defaults();

/// A hash of `x`, 0…1 (the same mixer as the Trance Gate's, so that cards and engine agree).
fn unit(x: u64) -> f32 {
    let mut z = x.wrapping_add(0x9E37_79B9_7F4A_7C15);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^= z >> 31;
    (z >> 40) as f32 / (1u64 << 24) as f32
}

/// What the generator takes: the scale and the macros (all 0…1) and the pattern length.
#[derive(Clone, Copy, Debug)]
pub struct Generator {
    pub scale: usize,
    pub density: f32,
    pub jumps: f32,
    pub accents: f32,
    pub slides: f32,
    pub length: usize,
}

impl Generator {
    /// The generator as the module's params set it. It always makes all 16 steps, whatever the Length: the length only
    /// says how many of them play, so that turning it up later plays the notes that were made all along (owner, day 13).
    pub fn from_params(params: &[f32]) -> Self {
        let v = |i: usize| params.get(i).copied().unwrap_or(DEFAULTS[i]);
        Self {
            scale: scale_index(v(SCALE)),
            density: v(DENSITY).clamp(0.0, 1.0),
            jumps: v(JUMPS).clamp(0.0, 1.0),
            accents: v(ACCENTS).clamp(0.0, 1.0),
            slides: v(SLIDES).clamp(0.0, 1.0),
            length: STEPS,
        }
    }
}

/// A new acid pattern from `seed`: the root heavy, the first octave mostly, now and then a jump up an octave; rests by
/// Density, accents and slides by their macros (a slide only into a note).
pub fn generate(seed: u64, g: Generator) -> [Step; STEPS] {
    let mut pattern = [Step::REST; STEPS];
    let per_octave = scale_notes(g.scale).len();
    let top = degrees(g.scale);
    for (i, step) in pattern.iter_mut().enumerate().take(g.length) {
        let r = |k: u64| {
            unit(
                seed.wrapping_mul(0x2545_F491)
                    .wrapping_add(i as u64 * 16 + k),
            )
        };
        // The first step is nearly always a note: a pattern starts on something.
        let play = if i == 0 { 0.1 } else { r(0) } < g.density.max(0.05);
        if !play {
            continue;
        }
        let degree = if r(1) < 0.4 {
            0
        } else {
            (r(2) * per_octave as f32) as usize % per_octave
        };
        let jump = r(3) < g.jumps * 0.6;
        let degree = if jump {
            (degree + per_octave).min(top - 1)
        } else {
            degree
        };
        *step = Step::note(degree as u8, r(4) < g.accents, r(5) < g.slides);
    }
    // A slide goes into a note, so one before a rest or at the end is none.
    for i in 0..g.length {
        let next_is_note = i + 1 < g.length && !pattern[i + 1].rest;
        if !next_is_note {
            pattern[i].slide = false;
        }
    }
    pattern
}

/// `pattern` with one to three steps changed (a degree, an accent, a slide, a rest), so that the idea stays.
pub fn mutate(pattern: &[Step; STEPS], seed: u64, g: Generator) -> [Step; STEPS] {
    let mut out = *pattern;
    let fresh = generate(seed ^ 0xA5A5, g);
    let changes = 1 + (unit(seed) * 3.0) as usize;
    for c in 0..changes {
        let i = (unit(seed.wrapping_add(c as u64 * 7 + 1)) * g.length as f32) as usize % g.length;
        match (unit(seed.wrapping_add(c as u64 * 13 + 2)) * 4.0) as usize {
            0 => out[i] = fresh[i],
            1 => out[i].accent = !out[i].accent,
            2 => out[i].slide = !out[i].slide && i + 1 < g.length,
            _ => out[i] = if out[i].rest { fresh[i] } else { Step::REST },
        }
        if out[i].rest {
            out[i].accent = false;
            out[i].slide = false;
        }
    }
    out
}

/// The pattern of slot `slot` out of `params`.
pub fn read_pattern(params: &[f32], slot: usize) -> [Step; STEPS] {
    let mut p = [Step::REST; STEPS];
    for (i, step) in p.iter_mut().enumerate() {
        let at = PATTERN0 + slot.min(SLOTS - 1) * STEPS + i;
        *step = decode(params.get(at).copied().unwrap_or(DEFAULTS[at]));
    }
    p
}

/// The slot a Slot value stands for.
pub fn slot_of(v: f32) -> usize {
    ((v.clamp(0.0, 1.0) * (SLOTS - 1) as f32).round() as usize).min(SLOTS - 1)
}

/// What the panel reads from the audio (the instrument's analysis): the step that sounds (−1 when none), how many
/// steps the pattern has, whether a fill plays, then the LFO's eleven live offsets (for the dots on the mapped knobs).
pub const VIEW: usize = VIEW_FX + FX_TARGETS.len();
/// Where the step that sounds sits in the view (after the SOUND LFO's live offsets), and where the FX LFO's start.
pub const VIEW_STEP: usize = 3 + LFO_TARGETS.len();
pub const VIEW_FX: usize = VIEW_STEP + 1;

pub struct Sting {
    voice: TransistorBass,
    params: [f32; PARAMS],
    fs: f32,
    keys: [u8; 16],
    held: usize,
    restart: bool,
    /// The song beat of the next frame, and the next step to start.
    beat: f64,
    next: i64,
    /// The note that sounds and the beat its gate ends (None: it runs into the next step, a slide).
    sounding: Option<(u8, Option<f64>)>,
    /// A ratchet's next hit: the beat it plays at, its key, the level its amplitude envelope is struck at and its length
    /// (in steps); a ratchet is a double (the step's own hit and this one).
    retrig: Option<(f64, u8, f32, f64)>,
    view: [f32; VIEW],
    /// One engine for each of the four places (each keeps its own tails), and what the step that sounds is for the
    /// creative triggers: in the picked steps, accented, in a fill.
    fxs: [crate::sting_fx::StingFx; 4],
    cr_hit: [bool; 3],
    /// The step rate (in beats) of the last block: when it changes, `next` (a step number of the old rate) is stale.
    last_rate: f64,
    /// The LFO: its free-running phase and what it adds to each of [`LFO_TARGETS`] (depth × signal).
    lfo_phase: [f64; 2],
    mods: [f32; LFO_TARGETS.len()],
    /// What the FX page's LFO adds to each of [`FX_TARGETS`].
    mods2: [f32; FX_TARGETS.len()],
    /// The voice param values last sent, to send a change only.
    sent: [f32; 14],
    /// How often the free LFO has wrapped (the sample-and-hold's step).
    cycles: [i64; 2],
    /// How often the steps started over: the Random direction draws another order each time.
    run: u64,
    /// The Note LFO: the value (−1 … 1) rolled for the last note that struck anew, and whether the last step held.
    note_value: f32,
    /// Whether the step that sounds last is accented (the FX page's accent amounts follow it).
    accent_on: bool,
    prev_hold: bool,
}

impl Sting {
    pub fn new(sample_rate: f32) -> Self {
        Self {
            voice: TransistorBass::new(sample_rate),
            params: DEFAULTS,
            fs: sample_rate.max(1.0),
            keys: [0; 16],
            held: 0,
            restart: false,
            beat: 0.0,
            next: 0,
            sounding: None,
            retrig: None,
            view: {
                let mut v = [0.0; VIEW];
                v[0] = -1.0;
                v[1] = STEPS as f32;
                v
            },
            fxs: std::array::from_fn(|_| crate::sting_fx::StingFx::new(sample_rate.max(1.0))),
            cr_hit: [false; 3],
            last_rate: 0.0,
            lfo_phase: [0.0; 2],
            mods: [0.0; LFO_TARGETS.len()],
            mods2: [0.0; FX_TARGETS.len()],
            sent: [f32::NAN; 14],
            cycles: [0; 2],
            run: 0,
            note_value: 0.0,
            accent_on: false,
            prev_hold: false,
        }
    }

    fn p(&self, i: usize) -> f32 {
        self.params[i]
    }

    /// The grit mode (0 Off … 5 Crush).
    fn grit_mode(&self) -> u8 {
        ((self.p(DIST_MODE) * 5.0).round() as u8).min(5)
    }

    /// What the two LFOs add to param `i` now.
    fn modulation(&self, i: usize) -> f32 {
        let one = LFO_TARGETS
            .iter()
            .position(|&(p, _)| p == i)
            .map_or(0.0, |k| self.mods[k]);
        let two = FX_TARGETS
            .iter()
            .position(|&(p, _)| p == i)
            .map_or(0.0, |k| self.mods2[k]);
        one + two
    }

    /// A voice param as it is now: the 303 chain on only in its mode, the LFOs added on their targets.
    fn voice_param(&self, i: usize) -> f32 {
        if i == 7 {
            return f32::from(self.p(FX_ON) >= 0.5 && self.grit_mode() == 2);
        }
        (self.params[i] + self.modulation(i)).clamp(0.0, 1.0)
    }

    /// Sends the voice the params that differ from what it has.
    fn push_voice(&mut self) {
        for i in 0..14 {
            let v = self.voice_param(i);
            if self.sent[i] != v {
                self.sent[i] = v;
                self.voice.set_parameter(i, v);
            }
        }
    }

    /// Whether any knob is mapped to the LFO.
    fn modulated(&self) -> bool {
        (0..LFO_TARGETS.len()).any(|k| (self.p(lfo_amt(k)) - 0.5).abs() > 1e-4)
    }

    /// The LFO's value (−1…1) at song beat `beat`, the free one running on by `dt` seconds.
    fn lfo_value(&mut self, beat: f64, dt: f64, bank: usize) -> f32 {
        let (shape_at, sync_at, rate_at) = if bank == 0 {
            (LFO_SHAPE, LFO_SYNC, 12)
        } else {
            (LFO2_SHAPE, LFO2_SYNC, LFO2_RATE)
        };
        let shape = ((self.p(shape_at) * 5.0).round() as usize).min(5);
        let sync = ((self.p(sync_at) * 7.0).round() as usize).min(7);
        // Sample and hold only makes sense on the grid: a free S&H plays 1/8 instead.
        let sync = if shape == 4 && sync == 0 { 2 } else { sync };
        let cycle = [0.0, 0.25, 0.5, 1.0, 2.0, 4.0, 8.0, 16.0][sync];
        let (phase, count) = if sync == 0 {
            let hz = 0.05 * 400f64.powf(f64::from(self.p(rate_at)));
            self.lfo_phase[bank] = (self.lfo_phase[bank] + hz * dt).fract();
            (self.lfo_phase[bank], 0.0)
        } else {
            ((beat / cycle).rem_euclid(1.0), (beat / cycle).floor())
        };
        let p = phase as f32;
        match shape {
            0 => (std::f32::consts::TAU * p).sin(),
            1 => {
                if p < 0.25 {
                    4.0 * p
                } else if p < 0.75 {
                    2.0 - 4.0 * p
                } else {
                    4.0 * p - 4.0
                }
            }
            2 => 2.0 * (p + 0.5).fract() - 1.0,
            3 => {
                if p < 0.5 {
                    1.0
                } else {
                    -1.0
                }
            }
            // Note: the value rolled for the last note that struck (slides and ties keep it).
            5 => self.note_value,
            // Sample and hold: a new value each cycle (the free one counts its own wraps by the phase's quarter).
            _ => {
                let n = if sync == 0 {
                    self.cycles[bank] as u64
                } else {
                    count as i64 as u64
                };
                unit(n ^ 0x5EED) * 2.0 - 1.0
            }
        }
    }

    /// Runs LFO `bank` (0 the SOUND page's, 1 the FX page's) over a stretch of `frames` frames starting at `beat`: its
    /// value, with the polarity applied (unipolar: 0 … 1 instead of −1 … 1, so that the LFO pushes a knob one way only).
    fn lfo_step(&mut self, bank: usize, beat: f64, frames: usize) -> f32 {
        let before = self.lfo_phase[bank];
        let value = self.lfo_value(beat, frames as f64 / f64::from(self.fs), bank);
        if self.lfo_phase[bank] < before {
            self.cycles[bank] += 1;
        }
        let polar = if bank == 0 { LFO_POLAR } else { LFO2_POLAR };
        if self.p(polar) < 0.5 {
            0.5 * (value + 1.0)
        } else {
            value
        }
    }

    /// Updates what the LFO adds to each target for a stretch of `frames` frames starting at `beat`.
    fn update_lfo(&mut self, beat: f64, frames: usize) {
        let lfo_value = self.lfo_step(0, beat, frames);
        for k in 0..LFO_TARGETS.len() {
            let depth = self.p(lfo_amt(k)) * 2.0 - 1.0;
            self.mods[k] = if depth.abs() > 1e-4 {
                depth * lfo_value
            } else {
                0.0
            };
        }
        self.view[3..VIEW_STEP].copy_from_slice(&self.mods);
    }

    /// The same for the FX page's LFO, once per block (the FX stages glide their knobs on from there).
    fn update_lfo2(&mut self, beat: f64, frames: usize) {
        let any = (0..FX_TARGETS.len()).any(|k| (self.p(lfo2_amt(k)) - 0.5).abs() > 1e-4);
        if !any {
            if self.mods2 != [0.0; FX_TARGETS.len()] {
                self.mods2 = [0.0; FX_TARGETS.len()];
                self.view[VIEW_FX..].fill(0.0);
            }
            return;
        }
        let lfo_value = self.lfo_step(1, beat, frames);
        for k in 0..FX_TARGETS.len() {
            let depth = self.p(lfo2_amt(k)) * 2.0 - 1.0;
            self.mods2[k] = if depth.abs() > 1e-4 {
                depth * lfo_value
            } else {
                0.0
            };
        }
        self.view[VIEW_FX..].copy_from_slice(&self.mods2);
    }

    fn extras(&self) -> Extras {
        let modded = |param: usize| (self.p(param) + self.modulation(param)).clamp(0.0, 1.0);
        Extras {
            bank: ((self.p(BANK) * (crate::transistor_bass::BANKS.len() - 1) as f32).round() as u8)
                .min(crate::transistor_bass::BANKS.len() as u8 - 1),
            sub: modded(SUB),
            detune: modded(DETUNE),
            filter_mode: ((self.p(SLOPE) * 9.0).round() as u8).min(9),
            noise: modded(NOISE),
            unison: modded(UNISON),
            env_attack: self.p(ENV_ATTACK),
            env_curve: self.p(ENV_CURVE),
            env_shape: (self.p(ENV_SHAPE) * 4.0).round() as u8,
            smack: self.p(SMACK),
            env_wave: 2.0 * self.p(ENV_WAVE) - 1.0,
            env_pitch: 2.0 * self.p(ENV_PITCH) - 1.0,
            slide_time: self.p(SLIDE_TIME),
            key_track: self.p(KEY_TRACK),
            wobble: self.p(WOBBLE),
            // One wobble cycle per 1/8 note.
            wobble_phase: ((self.beat * 2.0).fract()) as f32,
            accent_snap: self.p(6),
            body: self.p(BODY),
            wide_decay: true,
            dist_mix: if self.grit_mode() == 2 {
                self.p(DIST_MIX)
            } else {
                1.0
            },
        }
    }

    /// Param `k` of the FX knob set `inst` (0 the first, 1 the second copy), the LFOs' offsets on the first.
    fn fxp(&self, inst: usize, k: usize) -> f32 {
        if inst == 0 {
            let a = FX_SET_A[k];
            (self.p(a) + self.modulation(a)).clamp(0.0, 1.0)
        } else {
            self.p(FX_B0 + k)
        }
    }

    /// The settings of one place of the FX page: its category `cat` (0 drive … 4 creative) with the knob set `inst`.
    /// The engine of a place runs that one category.
    fn fx_settings(
        &self,
        inst: usize,
        cat: u8,
        beat: f64,
        beat_step: f64,
    ) -> crate::sting_fx::FxSettings {
        let f = |k: usize| self.fxp(inst, k);
        let item = |k: usize, top: f32| ((f(k) * top).round() as u8).min(top as u8);
        // The 303's diode chain is in the voice, so only the first set has it.
        let grit = if inst == 0 {
            self.grit_mode()
        } else {
            match item(0, 5.0) {
                2 => 0,
                m => m,
            }
        };
        let when = item(25, 3.0);
        let trigger = match when {
            1 => self.cr_hit[0],
            2 => self.cr_hit[1],
            3 => self.cr_hit[2],
            _ => false,
        };
        crate::sting_fx::FxSettings {
            on: self.p(FX_ON) >= 0.5,
            grit,
            drive: f(1),
            drive_hp: f(2),
            // The knob is how far the low-pass is closed (0 open); the engine's value is how open it is.
            drive_lp: 1.0 - f(3),
            grit_mix: f(4),
            vol: f(5),
            res: item(7, 9.0),
            res_freq: f(8),
            res_fb: f(9),
            res_mix: f(10),
            shift: item(12, 4.0),
            shift_amt: f(13),
            shift_mix: f(14),
            space: item(16, 3.0),
            rate: f(17),
            depth: f(18),
            space_mix: f(19),
            accent: f32::from(u8::from(self.accent_on)),
            acc: [f(6), f(11), f(15), f(20), 0.0],
            order: [cat, 9, 9, 9],
            creative: 0,
            cr_a: f(22),
            cr_b: f(23),
            cr_mix: f(24),
            cr_when: when,
            cr_trigger: trigger,
            cr_chance: f(27),
            beat,
            beat_step,
            cr_capture: false,
        }
    }

    /// The category in each of the four places. A song from before the places existed has them as they start and an
    /// order of its own in [`FX_ORDER`]: that order counts then (the panel moves it into the places on first sight).
    fn fx_order(&self) -> [u8; 4] {
        let slots: [u8; 4] =
            std::array::from_fn(|k| ((self.p(FX_SLOT0 + k) * 3.0).round() as u8).min(3));
        let legacy = crate::sting_fx::order_of(self.p(FX_ORDER));
        if slots == [0, 1, 2, 3] { legacy } else { slots }
    }

    /// The FX page on the block the voice rendered: the four places in turn, each with the knob set of its category (a
    /// category that an earlier place holds too uses the second set, so that it can be set differently).
    fn apply_fx(&mut self, left: &mut [f32], right: &mut [f32], beat: f64, beat_step: f64) {
        self.update_lfo2(beat, left.len());
        let order = self.fx_order();
        let mut seen = [0usize; 5];
        for (place, &cat) in order.iter().enumerate() {
            let inst = seen[usize::from(cat)].min(1);
            seen[usize::from(cat)] += 1;
            let settings = self.fx_settings(inst, cat, beat, beat_step);
            self.fxs[place].process(left, right, &settings);
        }
    }

    fn rate(&self) -> f64 {
        RATES[((self.p(RATE) * 3.0).round() as usize).min(3)]
    }

    /// When step `n` starts, in beats: every second step is held back by Swing, up to a third of a step.
    fn start_of(&self, n: i64, rate: f64) -> f64 {
        let late = if n.rem_euclid(2) == 1 {
            f64::from(self.p(SWING)) / 3.0 * rate
        } else {
            0.0
        };
        n as f64 * rate + late
    }

    /// The pattern position (0…length−1) step `n` plays, by Loop and Direction.
    fn position(&self, n: i64, rate: f64, length: i64) -> i64 {
        if length <= 1 {
            return 0;
        }
        let per_bar = (4.0 / rate).round() as i64;
        let at = if self.p(LOOP) < 0.5 {
            n.rem_euclid(per_bar.max(1))
        } else {
            n
        };
        let i = at.rem_euclid(length);
        match ((self.p(DIRECTION) * 3.0).round() as usize).min(3) {
            0 => i,
            1 => length - 1 - i,
            2 => {
                let period = 2 * length - 2;
                let p = at.rem_euclid(period);
                if p < length { p } else { period - p }
            }
            _ => {
                (unit(n as u64 ^ 0xD1CE ^ self.run.wrapping_mul(0x9E37_79B9_7F4A_7C15))
                    * length as f32) as i64
                    % length
            }
        }
    }

    /// The step a fill plays at pattern position `at`: built only from parts of the pattern that is written (its own
    /// notes, rests and accents moved around), never from new notes. The fill number picks the way: its low two bits
    /// the arrangement (rotate, reverse the second half, stutter the end, mirror), its high two bits the dressing
    /// (nothing, the accents taken from elsewhere in the pattern, ratchets and an octave on the pattern's top note, or
    /// both and rests from elsewhere). So one number gives another fill for every pattern, and the same one always
    /// the same for the same pattern. Returns the step, an octave jump (semitones) and whether it ratchets.
    fn fill_step(&self, at: usize, length: usize, pattern: &[Step; STEPS]) -> (Step, i32, bool) {
        let num = ((self.p(FILL_NUM) * (FILLS - 1) as f32).round() as usize).min(FILLS - 1);
        let (way, dress) = (num % 4, num / 4);
        let len = length.max(1);
        let h = |k: u64| unit(num as u64 * 7919 + k * 131 + len as u64 * 17);
        // The pattern's own notes, to pick a phrase to repeat from.
        let notes: Vec<usize> = (0..len).filter(|&i| !pattern[i].rest).collect();
        let tail = (len / 4).max(1);
        let in_tail = at + tail >= len;
        let source = match way {
            // Rotate: every step takes the one a few places on.
            0 => (at + 1 + (h(1) * (len.max(2) - 1) as f32) as usize) % len,
            // Reverse the second half of the pattern.
            1 if at >= len / 2 => len / 2 + (len - 1 - at),
            1 => at,
            // Stutter: the end repeats two steps of the pattern's own, back and forth.
            2 if in_tail && !notes.is_empty() => {
                let first = notes[(h(2) * notes.len() as f32) as usize % notes.len()];
                let second = notes[(h(3) * notes.len() as f32) as usize % notes.len()];
                if (at + tail - len).is_multiple_of(2) {
                    first
                } else {
                    second
                }
            }
            2 => at,
            // Mirror: the whole pattern backwards, or every second step twice.
            _ if num % 8 < 4 => len - 1 - at,
            _ => at / 2 * 2,
        };
        let mut step = pattern[source.min(STEPS - 1)];
        // The dressing.
        if dress == 1 || dress == 3 {
            // The accents of another place of the pattern.
            let accents = pattern[(at + len / 2 + 1 + (h(4) * 3.0) as usize) % len].accent;
            step.accent = accents && !step.rest;
        }
        if dress == 3 {
            // A rest of another place of the pattern.
            if pattern[(at + 3) % len].rest && h(5) < 0.5 {
                step.rest = true;
            }
        }
        let mut octave = 0;
        let mut ratchet = false;
        if dress >= 2 {
            // The pattern's top note jumps an octave; the last steps ratchet.
            let top = (0..len)
                .filter(|&i| !pattern[i].rest)
                .map(|i| pattern[i].degree)
                .max();
            if top == Some(step.degree) && !step.rest {
                octave = 12;
            }
            ratchet = in_tail && !step.rest;
        }
        // A slide would run into a note the fill moved: the fill's steps are struck.
        step.slide = false;
        (step, octave, ratchet)
    }

    /// Starts step `n`: its note, a slide into it or the end of what sounded.
    fn start_step(&mut self, n: i64, rate: f64) {
        let length = length_of(self.p(LENGTH)) as i64;
        let mut slot = slot_of(self.p(SLOT));
        // A chain plays its entries one after the other, one pass of the pattern each; a FILL entry plays the slot
        // before it as a fill.
        let chain_len = chain_len(&self.params);
        let mut chain_fill = false;
        self.view[VIEW_STEP] = -1.0;
        if self.p(CHAIN_ON) >= 0.5 && chain_len > 0 {
            let per_bar = (4.0 / rate).round().max(1.0) as i64;
            let pass_len = if self.p(LOOP) < 0.5 {
                per_bar
            } else {
                length.max(1)
            };
            let idx = n.div_euclid(pass_len).rem_euclid(chain_len as i64) as usize;
            let entry = chain_entry(&self.params, idx);
            if entry == 5 {
                chain_fill = true;
                // The slot of the closest earlier slot entry (wrapping round the chain), else the chosen slot.
                if let Some(k) = (1..=chain_len)
                    .map(|back| (idx + chain_len - back) % chain_len)
                    .find(|&k| (1..=4).contains(&chain_entry(&self.params, k)))
                {
                    slot = usize::from(chain_entry(&self.params, k) - 1);
                }
            } else {
                slot = usize::from(entry - 1);
            }
            self.view[VIEW_STEP] = idx as f32;
        }
        let pattern = read_pattern(&self.params, slot);
        let at = self.position(n, rate, length) as usize;
        let mut step = pattern[at];
        let per_bar = (4.0 / rate).round().max(1.0) as i64;
        let in_fill = self.p(FILL) >= 0.5 || chain_fill;
        // Types vary the pattern: the same variation on every playing of the bar.
        let bar = n.div_euclid(per_bar) as u64;
        let types = self.p(TYPES);
        if types > 0.0 && !step.rest {
            let h = |k: u64| unit(n as u64 * 31 + bar * 977 + k);
            if h(1) < types * 0.6 {
                let shift = if h(2) < 0.5 { -1 } else { 1 } * (1 + (h(3) * 2.0) as i32);
                let top = degrees(scale_index(self.p(SCALE))) as i32;
                step.degree = (i32::from(step.degree) + shift).clamp(0, top - 1) as u8;
            }
            if h(4) < types * 0.3 {
                step.accent = !step.accent;
            }
        }
        let mut fill_octave = 0;
        let mut fill_ratchet = false;
        if in_fill {
            (step, fill_octave, fill_ratchet) = self.fill_step(at, length as usize, &pattern);
        }
        self.view[2] = f32::from(u8::from(in_fill));
        self.retrig = None;
        let key_before = self.sounding.map(|(k, _)| k);
        self.accent_on = !step.rest && step.accent;
        // What the creative stage can trigger on: this step is one the page picked, accented, or in a fill.
        self.cr_hit = [
            cr_steps(&self.params) >> at & 1 == 1,
            !step.rest && step.accent,
            in_fill,
        ];
        if step.rest {
            self.prev_hold = false;
            if let Some(k) = key_before {
                self.voice.note_off(k);
                self.sounding = None;
            }
            self.view[0] = self.position(n, rate, length) as f32;
            return;
        }
        let scale = scale_index(self.p(SCALE));
        let root = 36 + ((self.p(ROOT) * 11.0).round() as i32);
        // The newest held key transposes: C3 (48) plays the pattern as written.
        let transpose = self.keys[self.held.saturating_sub(1)] as i32 - 48
            + transpose_of(self.p(TRANSPOSE))
            + 12 * octave_of(self.p(OCTAVE))
            + fill_octave;
        let key = (key_of(root, scale, usize::from(step.degree)) + transpose).clamp(0, 127) as u8;
        let velocity = if step.accent { 1.0 } else { 0.6 };
        let start = self.start_of(n, rate);
        let at = self.position(n, rate, length) as usize;
        // A tie holds the gate open into the next step, a slide too (and glides): neither starts the envelopes again.
        let tied = tie_mask(&self.params, slot) >> at & 1 == 1 && at + 1 < length as usize;
        let hold = step.slide || tied;
        // A note that strikes anew (not a slide into it, not a tie, not the same key held on) rolls the Note LFO.
        if !self.prev_hold && key_before != Some(key) {
            self.note_value =
                unit(n as u64 * 0x9E37 + bar * 7 + u64::from(self.run as u32) + 0x401E) * 2.0 - 1.0;
        }
        self.prev_hold = hold;
        if key_before == Some(key) {
            // The same key held on: it simply goes on (a 303 does not strike a slide into its own pitch again).
        } else {
            // A slide overlaps the notes: the new one starts before the old one ends.
            self.voice.note_on(key, velocity, 0.5);
            if let Some(k) = key_before {
                self.voice.note_off(k);
            }
        }
        // A ratchet is a double: the step's own hit and a second one. The knob sets how often a step doubles (the higher,
        // the more steps) and how loosely the second hit sits in the step: at the bottom it falls in the middle of the
        // step, at the top anywhere between a fifth and four fifths of it, drawn anew for every double (early, so it
        // follows the first hit closely, or late, so that it leans on the next step). The step's own hit keeps its
        // strength and its accent; the second only opens the gate again (see `TransistorBass::regate`).
        let amount = f64::from(self.p(RATCHET));
        let ratcheted = !hold
            && (fill_ratchet
                || amount > 0.0 && unit(n as u64 * 131 + bar * 7 + 9) < self.p(RATCHET) * 0.9);
        // Gate: 2 … 98 % of the step (the knob's middle is 50 %) (the knob's top is 98 %: a note that never lets go smears into the next).
        let gate = 0.02 + 0.96 * f64::from(self.p(GATE));
        let at = 0.5 + (f64::from(unit(n as u64 * 53 + bar * 17 + 3)) - 0.5) * 0.6 * amount;
        let share = 0.4 + 0.55 * gate;
        if ratcheted {
            self.retrig = Some((start + at * rate, key, 0.8, (1.0 - at) * share));
        }
        let off = (!hold).then_some(start + if ratcheted { at * share } else { gate } * rate);
        self.sounding = Some((key, off));
        self.view[0] = self.position(n, rate, length) as f32;
        self.view[1] = length as f32;
    }

    fn stop(&mut self) {
        self.retrig = None;
        self.prev_hold = false;
        if let Some((k, _)) = self.sounding.take() {
            self.voice.note_off(k);
        }
        self.view[0] = -1.0;
        self.view[2] = 0.0;
        self.view[VIEW_STEP] = -1.0;
    }
}

impl Instrument for Sting {
    fn set_parameter(&mut self, index: usize, value: f32) {
        if index >= PARAMS {
            return;
        }
        self.params[index] = value.clamp(0.0, 1.0);
        self.push_voice();
    }

    fn note_on(&mut self, key: u8, _velocity: f32, _pan: f32) {
        if self.keys[..self.held].contains(&key) {
            return;
        }
        if self.held == self.keys.len() {
            self.keys.copy_within(1.., 0);
            self.held -= 1;
        }
        if self.held == 0 {
            self.restart = true;
        }
        self.keys[self.held] = key;
        self.held += 1;
    }

    fn note_off(&mut self, key: u8) {
        if let Some(i) = self.keys[..self.held].iter().position(|&k| k == key) {
            self.keys.copy_within(i + 1..self.held, i);
            self.held -= 1;
        }
    }

    fn all_notes_off(&mut self) {
        self.held = 0;
    }

    fn reset(&mut self) {
        let params = self.params;
        *self = Self::new(self.fs);
        self.params = params;
        self.push_voice();
    }

    fn process(&mut self, left: &mut [f32], right: &mut [f32], context: ProcessContext) {
        let frames = left.len().min(right.len());
        if self.held == 0 {
            // No key: the last note's tail rings out, nothing starts.
            if self.sounding.is_some() {
                self.stop();
            }
            self.push_voice();
            self.voice.set_extras(self.extras());
            self.voice.process(left, right, context);
            let step = f64::from(context.tempo_bpm) / (60.0 * f64::from(self.fs));
            let at = if context.playing && context.start_beat >= 0.0 {
                context.start_beat
            } else {
                self.beat
            };
            self.apply_fx(left, right, at, step);
            return;
        }
        let rate = self.rate();
        let beat_step = f64::from(context.tempo_bpm) / (60.0 * f64::from(self.fs));
        let block_start = if context.playing && context.start_beat >= 0.0 {
            context.start_beat
        } else {
            self.beat
        };
        if context.playing && context.start_beat >= 0.0 {
            // The transport rules the clock; a jump (a seek, a loop) starts the steps over from there.
            if (context.start_beat - self.beat).abs() > beat_step * 4.0 + 1e-6 || self.restart {
                self.next = (context.start_beat / rate - 1e-6).ceil() as i64;
                self.run = self.run.wrapping_add(1);
                self.stop();
            }
            self.beat = context.start_beat;
        } else if self.restart {
            // The transport stands still: the first key starts the pattern from its beginning.
            self.beat = 0.0;
            self.next = 0;
            self.run = self.run.wrapping_add(1);
            self.stop();
        }
        // A new step rate: `next` counts steps of the old one and would lie far ahead (or behind) in the new one, and the
        // sequence would fall silent until the song caught up with it. The next step is the first one at or after now.
        if self.last_rate > 0.0 && (rate - self.last_rate).abs() > 1e-9 {
            self.next = (self.beat / rate - 1e-6).ceil() as i64;
        }
        self.last_rate = rate;
        self.restart = false;
        let mut done = 0;
        while done < frames {
            // What is due at this beat: the end of a gate, then the start of a step.
            if let Some((k, Some(off))) = self.sounding
                && off <= self.beat + 1e-9
            {
                self.voice.note_off(k);
                self.sounding = None;
            }
            if let Some((at, k, level, len)) = self.retrig
                && at <= self.beat + 1e-9
            {
                self.retrig = None;
                self.voice.regate(k, level);
                self.sounding = Some((k, Some(at + len * rate)));
            }
            while self.start_of(self.next, rate) <= self.beat + 1e-9 {
                let n = self.next;
                self.next += 1;
                self.start_step(n, rate);
            }
            let mut until = self.start_of(self.next, rate);
            if let Some((_, Some(off))) = self.sounding {
                until = until.min(off);
            }
            if let Some((at, ..)) = self.retrig {
                until = until.min(at);
            }
            let chunk =
                (((until - self.beat) / beat_step).ceil().max(1.0) as usize).min(frames - done);
            // With a knob mapped to the LFO the chunk renders in short pieces, so that the LFO moves smoothly.
            let piece = if self.modulated() { 64 } else { chunk };
            let mut at = 0;
            while at < chunk {
                let n = piece.min(chunk - at);
                if self.modulated() {
                    self.update_lfo(self.beat + at as f64 * beat_step, n);
                } else if self.mods != [0.0; LFO_TARGETS.len()] {
                    self.mods = [0.0; LFO_TARGETS.len()];
                    self.view[3..VIEW_STEP].fill(0.0);
                }
                self.push_voice();
                self.voice.set_extras(self.extras());
                self.voice.process(
                    &mut left[done + at..done + at + n],
                    &mut right[done + at..done + at + n],
                    context,
                );
                at += n;
            }
            self.beat += chunk as f64 * beat_step;
            done += chunk;
        }
        self.apply_fx(left, right, block_start, beat_step);
    }

    fn set_tempo_bpm(&mut self, _bpm: f32) {}

    fn analysis(&self) -> &[f32] {
        &self.view
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const FS: f32 = 48_000.0;

    fn context(playing: bool, beat: f64) -> ProcessContext {
        ProcessContext {
            sample_rate: FS,
            tempo_bpm: 120.0,
            start_beat: beat,
            playing,
        }
    }

    /// Renders `seconds` with the transport running from beat 0 and returns the left channel.
    fn render(sting: &mut Sting, seconds: f32) -> Vec<f32> {
        let frames = (FS * seconds) as usize;
        let (mut left, mut right) = (vec![0.0; frames], vec![0.0; frames]);
        for (i, (l, r)) in left.chunks_mut(480).zip(right.chunks_mut(480)).enumerate() {
            let beat = i as f64 * 480.0 / f64::from(FS) * 2.0;
            sting.process(l, r, context(true, beat));
        }
        left
    }

    fn energy(x: &[f32]) -> f32 {
        x.iter().map(|v| v * v).sum::<f32>() / x.len().max(1) as f32
    }

    #[test]
    fn a_step_is_stored_as_a_param_value_and_comes_back() {
        for degree in [0u8, 1, 6, 7, 20, 31] {
            for (accent, slide) in [(false, false), (true, false), (false, true), (true, true)] {
                let s = Step::note(degree, accent, slide);
                assert_eq!(decode(encode(s)), s);
            }
        }
        assert_eq!(decode(encode(Step::REST)), Step::REST);
        assert!(DEFAULTS.iter().all(|v| (0.0..=1.0).contains(v)));
    }

    #[test]
    fn the_generator_is_deterministic_and_follows_density_and_length() {
        let g = Generator {
            scale: 1,
            density: 0.7,
            jumps: 0.3,
            accents: 0.45,
            slides: 0.25,
            length: 16,
        };
        assert_eq!(generate(7, g), generate(7, g));
        assert_ne!(generate(7, g), generate(8, g));
        let count = |density: f32, seed: u64| {
            generate(seed, Generator { density, ..g })
                .iter()
                .filter(|s| !s.rest)
                .count()
        };
        let dense: usize = (0..20).map(|s| count(1.0, s)).sum();
        let sparse: usize = (0..20).map(|s| count(0.2, s)).sum();
        assert_eq!(dense, 20 * 16);
        assert!(sparse < dense / 3, "{sparse} {dense}");
        // Steps past the length stay rests, and a slide never goes into a rest.
        let short = generate(3, Generator { length: 6, ..g });
        assert!(short[6..].iter().all(|s| s.rest));
        for seed in 0..50 {
            let p = generate(seed, g);
            for i in 0..16 {
                if p[i].slide {
                    assert!(i + 1 < 16 && !p[i + 1].rest);
                }
                assert!(usize::from(p[i].degree) < degrees(1));
            }
        }
    }

    /// BODY lowers the 303's two high-passes: a low note carries more energy with it than without.
    #[test]
    fn body_gives_a_low_note_more_weight() {
        let weight = |body: f32| {
            let mut sting = Sting::new(FS);
            sting.set_parameter(SUB, 1.0);
            sting.set_parameter(BODY, body);
            sting.note_on(28, 1.0, 0.5);
            energy(&render(&mut sting, 0.5))
        };
        assert!(
            weight(1.0) > weight(0.0) * 1.5,
            "{} {}",
            weight(1.0),
            weight(0.0)
        );
    }

    /// A unipolar LFO only pushes a knob one way; a bipolar one swings both ways.
    #[test]
    fn the_lfo_polarity_picks_one_way_or_both() {
        let range = |polar: f32| {
            let mut sting = Sting::new(FS);
            sting.set_parameter(LFO_POLAR, polar);
            sting.set_parameter(LFO_AMT0, 1.0);
            sting.set_parameter(LFO_SHAPE, 0.0);
            // The free LFO, fast.
            sting.set_parameter(LFO_SYNC, 0.0);
            sting.set_parameter(12, 1.0);
            sting.note_on(48, 1.0, 0.5);
            let (mut low, mut high) = (f32::MAX, f32::MIN);
            for _ in 0..200 {
                render(&mut sting, 0.02);
                low = low.min(sting.mods[0]);
                high = high.max(sting.mods[0]);
            }
            (low, high)
        };
        let (low, high) = range(0.0);
        assert!(low >= -1e-4 && high > 0.5, "unipolar {low} {high}");
        let (low, high) = range(1.0);
        assert!(low < -0.5 && high > 0.5, "bipolar {low} {high}");
    }

    #[test]
    fn a_pattern_is_made_in_full_whatever_the_length() {
        let mut params = DEFAULTS;
        params[LENGTH] = length_value(8);
        let g = Generator::from_params(&params);
        assert_eq!(g.length, STEPS);
        // Steps past the shorter length hold notes, which play when the length is turned up.
        let past = (0..20)
            .map(|seed| generate(seed, g)[8..].iter().filter(|s| !s.rest).count())
            .sum::<usize>();
        assert!(past > 0);
    }

    #[test]
    fn a_mutation_changes_a_few_steps_and_keeps_the_rest() {
        let g = Generator::from_params(&DEFAULTS);
        let base = generate(11, g);
        for seed in 0..40 {
            let m = mutate(&base, seed, g);
            let changed = (0..16).filter(|&i| m[i] != base[i]).count();
            assert!(changed <= 3, "{changed} steps changed");
        }
    }

    #[test]
    fn it_plays_while_a_key_is_held_and_follows_the_song() {
        let mut sting = Sting::new(FS);
        // No key: silence.
        assert!(energy(&render(&mut sting, 1.0)) < 1e-9);
        sting.note_on(48, 0.8, 0.5);
        let held = render(&mut sting, 2.0);
        assert!(energy(&held) > 1e-6, "{}", energy(&held));
        // The key lifts: the pattern stops and the sound dies away.
        sting.note_off(48);
        let _ = render(&mut sting, 0.5);
        assert!(energy(&render(&mut sting, 0.5)) < 1e-9);
    }

    #[test]
    fn a_pattern_of_rests_is_silent_and_a_new_key_restarts_it_at_zero_while_stopped() {
        let mut sting = Sting::new(FS);
        for i in 0..STEPS {
            sting.set_parameter(PATTERN0 + i, 0.0);
        }
        sting.note_on(48, 0.8, 0.5);
        assert!(energy(&render(&mut sting, 1.0)) < 1e-9);
        // Stopped transport: the first key starts at step 0.
        let mut free = Sting::new(FS);
        free.note_on(48, 0.8, 0.5);
        let (mut l, mut r) = (vec![0.0; 480], vec![0.0; 480]);
        free.process(&mut l, &mut r, context(false, -1.0));
        assert_eq!(free.view[0], 0.0);
    }

    #[test]
    fn every_project_scale_has_its_tones_and_the_default_is_minor() {
        assert_eq!(scale_notes(DEFAULT_SCALE), &[0, 2, 3, 5, 7, 8, 10]);
        assert_eq!(scale_notes(3).len(), 5, "Major Pentatonic");
        assert_eq!(scale_notes(20).len(), 12, "Chromatic");
        for (scale, name) in SCALES.iter().enumerate() {
            let notes = scale_notes(scale);
            assert_eq!(notes[0], 0, "{name} starts on the root");
            assert!(notes.windows(2).all(|w| w[0] < w[1]) && *notes.last().unwrap() < 12);
            assert!(degrees(scale) <= 32);
        }
    }

    #[test]
    fn seeds_are_stable_and_distinct_and_the_shifts_read_back() {
        assert_eq!(seed_of(seed_value(41)), seed_of(seed_value(41)));
        assert_ne!(seed_of(seed_value(41)), seed_of(seed_value(42)));
        assert_eq!(transpose_of(0.5), 0);
        assert_eq!((transpose_of(0.0), transpose_of(1.0)), (-12, 12));
        assert_eq!((octave_of(0.0), octave_of(0.5), octave_of(1.0)), (-2, 0, 2));
        let g = Generator::from_params(&DEFAULTS);
        assert_eq!(generate(seed_of(0.3), g), generate(seed_of(0.3), g));
        assert_ne!(generate(seed_of(0.3), g), generate(seed_of(0.7), g));
    }

    #[test]
    fn every_filter_and_every_new_voice_control_renders_finite_sound() {
        for mode in 0..10 {
            let mut sting = Sting::new(FS);
            sting.note_on(48, 1.0, 0.5);
            sting.set_parameter(SLOPE, mode as f32 / 9.0);
            for i in [
                NOISE, UNISON, ENV_ATTACK, ENV_CURVE, RATCHET, TRANSPOSE, OCTAVE,
            ] {
                sting.set_parameter(i, 0.8);
            }
            let out = render(&mut sting, 1.0);
            assert!(
                out.iter().all(|v| v.is_finite() && v.abs() < 8.0),
                "filter {mode}"
            );
            assert!(energy(&out) > 1e-9, "filter {mode} is silent");
        }
    }

    /// Every envelope form, the smack and the envelope's carry on the waveform and the pitch sound different from the
    /// plain envelope, in both directions, and stay finite.
    #[test]
    fn the_envelope_forms_smack_and_carry_sound_different() {
        let render_with = |settings: &[(usize, f32)]| {
            let mut sting = Sting::new(FS);
            sting.note_on(48, 1.0, 0.5);
            sting.set_parameter(4, 0.8);
            sting.set_parameter(5, 0.8);
            sting.set_parameter(1, 0.5);
            sting.set_parameter(BANK, 3.0 / (crate::transistor_bass::BANKS.len() - 1) as f32);
            for &(i, v) in settings {
                sting.set_parameter(i, v);
            }
            render(&mut sting, 1.0)
        };
        let base = render_with(&[]);
        for settings in [
            [(ENV_SHAPE, 0.25)],
            [(ENV_SHAPE, 0.5)],
            [(ENV_SHAPE, 0.75)],
            [(ENV_SHAPE, 1.0)],
            [(SMACK, 1.0)],
            [(ENV_WAVE, 1.0)],
            [(ENV_WAVE, 0.0)],
            [(ENV_PITCH, 1.0)],
            [(ENV_PITCH, 0.0)],
        ] {
            let x = render_with(&settings);
            assert!(
                x.iter().all(|v| v.is_finite() && v.abs() < 8.0),
                "{settings:?}"
            );
            assert!(energy(&x) > 1e-6, "{settings:?} is silent");
            let diff: f32 = x.iter().zip(&base).map(|(a, b)| (a - b).abs()).sum();
            assert!(diff > 1.0, "{settings:?} sounds like the plain envelope");
        }
    }

    #[test]
    fn a_ratchet_plays_more_hits_than_the_plain_pattern() {
        let hits = |ratchet: f32| {
            let mut sting = Sting::new(FS);
            sting.note_on(48, 1.0, 0.5);
            sting.set_parameter(RATCHET, ratchet);
            let out = render(&mut sting, 4.0);
            // Count the strikes: a chunk that is loud and at least three times as loud as the one before (a roll's
            // hits run into each other, so there is no silent gap between them any more).
            let mut count = 0;
            let mut before = 0.0f32;
            for chunk in out.chunks(120) {
                let now = energy(chunk);
                if now > 1e-5 && now > 3.0 * before {
                    count += 1;
                }
                before = now;
            }
            count
        };
        // The higher the knob, the more steps double.
        assert!(hits(0.4) > hits(0.0), "{} vs {}", hits(0.4), hits(0.0));
        assert!(hits(1.0) > hits(0.4), "{} vs {}", hits(1.0), hits(0.4));
    }

    #[test]
    fn a_fill_varies_the_bar_and_one_number_always_gives_the_same_fill() {
        let play = |fill: Option<usize>| {
            let mut sting = Sting::new(FS);
            sting.note_on(48, 1.0, 0.5);
            sting.set_parameter(TYPES, 0.0);
            sting.set_parameter(RATCHET, 0.0);
            if let Some(n) = fill {
                sting.set_parameter(FILL_NUM, n as f32 / (FILLS - 1) as f32);
                sting.set_parameter(FILL, 1.0);
            }
            render(&mut sting, 4.0)
        };
        let plain = play(None);
        let (a, a2, b) = (play(Some(3)), play(Some(3)), play(Some(4)));
        assert_eq!(a, a2, "the same number must sound the same");
        assert_ne!(a, plain, "a fill must change the bar");
        assert_ne!(a, b, "another number must be another fill");
    }

    /// The fill plays only while FILL is on: let go, and the pattern is back at once.
    #[test]
    fn the_fill_plays_only_while_fill_is_held() {
        let mut sting = Sting::new(FS);
        sting.note_on(48, 1.0, 0.5);
        sting.set_parameter(TYPES, 0.0);
        sting.set_parameter(RATCHET, 0.0);
        let plain = render(&mut sting, 2.0);
        let mut again = Sting::new(FS);
        again.note_on(48, 1.0, 0.5);
        again.set_parameter(TYPES, 0.0);
        again.set_parameter(RATCHET, 0.0);
        again.set_parameter(FILL_NUM, 3.0 / (FILLS - 1) as f32);
        again.set_parameter(FILL, 1.0);
        again.set_parameter(FILL, 0.0);
        assert_eq!(
            render(&mut again, 2.0),
            plain,
            "released FILL must play the pattern"
        );
    }

    /// Changing the step rate while playing must not silence the sequence: the step counter of the old rate would lie
    /// far ahead in the new one (owner, day 14).
    #[test]
    fn a_new_step_rate_keeps_the_sequence_playing() {
        for (from, to) in [(3.0 / 3.0, 1.0 / 3.0), (0.0, 1.0), (1.0, 0.0)] {
            let mut sting = Sting::new(FS);
            sting.note_on(48, 1.0, 0.5);
            sting.set_parameter(TYPES, 0.0);
            sting.set_parameter(RATCHET, 0.0);
            sting.set_parameter(DENSITY, 1.0);
            sting.set_parameter(RATE, from);
            let block = 480;
            let mut left = vec![0.0; block];
            let mut right = vec![0.0; block];
            let mut beat = 0.0;
            let mut steps = std::collections::BTreeSet::new();
            let mut starts = 0;
            let mut last = -1.0;
            for i in 0..1600 {
                if i == 800 {
                    sting.set_parameter(RATE, to);
                }
                sting.process(&mut left, &mut right, context(true, beat));
                if i >= 800 {
                    let now = sting.analysis()[0];
                    steps.insert(now as i32);
                    if now != last {
                        starts += 1;
                        last = now;
                    }
                }
                beat += block as f64 / f64::from(FS) * 2.0;
            }
            // 16 beats after the switch the steps must keep coming (a stuck counter shows one place for a long time).
            assert!(
                starts >= 16,
                "rate {from} -> {to}: only {starts} steps started ({steps:?})"
            );
        }
    }

    /// The Note LFO rolls once per note that strikes anew: a note slid into keeps the value of the one before.
    #[test]
    fn the_note_lfo_rolls_for_every_new_note_but_not_for_slides() {
        let mut sting = Sting::new(FS);
        let steps = [
            Step::note(0, false, true),
            Step::note(2, false, false),
            Step::note(4, false, false),
            Step::note(5, false, false),
        ];
        for (i, s) in steps.iter().enumerate() {
            sting.set_parameter(PATTERN0 + i, encode(*s));
        }
        sting.set_parameter(LENGTH, length_value(4));
        sting.set_parameter(TYPES, 0.0);
        sting.set_parameter(RATCHET, 0.0);
        sting.note_on(48, 1.0, 0.5);
        sting.set_parameter(LFO_SHAPE, 1.0);
        sting.set_parameter(LFO_AMT0, 1.0);
        let mut seen = Vec::new();
        let (mut l, mut r) = (vec![0.0; 480], vec![0.0; 480]);
        for i in 0..200 {
            sting.process(
                &mut l,
                &mut r,
                context(true, i as f64 * 480.0 / f64::from(FS) * 2.0),
            );
            seen.push(sting.mods[0]);
        }
        let mut runs = 1;
        for w in seen.windows(2) {
            if (w[0] - w[1]).abs() > 1e-6 {
                runs += 1;
            }
        }
        // 2 s are 16 steps (4 bars): three values per bar, since the slid step shares its value.
        assert!((10..=13).contains(&runs), "{runs} runs");
        assert!(seen.iter().any(|v| v.abs() > 0.05));
    }

    /// Every oscillator bank plays through the whole Sting and sounds different from the acid one.
    #[test]
    fn every_oscillator_bank_plays_and_sounds_different() {
        let render_bank = |bank: usize| {
            let mut sting = two_steps(Step::note(0, false, false), false, 0.8);
            sting.set_parameter(
                BANK,
                bank as f32 / (crate::transistor_bass::BANKS.len() - 1) as f32,
            );
            sting.set_parameter(1, 0.6);
            render(&mut sting, 0.5)
        };
        let acid = render_bank(0);
        for bank in 1..crate::transistor_bass::BANKS.len() {
            let x = render_bank(bank);
            assert!(
                x.iter().all(|v| v.is_finite() && v.abs() < 8.0),
                "bank {bank}"
            );
            assert!(energy(&x) > 1e-6, "bank {bank} is silent");
            let diff: f32 = x.iter().zip(&acid).map(|(a, b)| (a - b).abs()).sum();
            assert!(diff > 1.0, "bank {bank} sounds like acid");
        }
    }

    #[test]
    fn the_chain_stores_sixteen_entries_and_ends_at_the_first_empty_one() {
        let mut params = DEFAULTS;
        assert_eq!(chain_len(&params), 0);
        let entries = [1u8, 2, 3, 4, 5, 1, 2, 3, 4, 1, 2, 3, 4, 5, 4, 3];
        for (i, &e) in entries.iter().enumerate() {
            set_chain_entry(&mut params, i, e);
        }
        for (i, &e) in entries.iter().enumerate() {
            assert_eq!(chain_entry(&params, i), e, "entry {i}");
        }
        assert_eq!(chain_len(&params), 16);
        set_chain_entry(&mut params, 5, 0);
        assert_eq!(chain_len(&params), 5);
        assert!(
            params[CHAIN0..CHAIN0 + 4]
                .iter()
                .all(|v| (0.0..=1.0).contains(v))
        );
    }

    /// A chain of one entry plays exactly that slot, and a chain alternates its slots pass by pass.
    #[test]
    fn a_chain_plays_its_slots_one_pass_after_the_other() {
        let setup = |sting: &mut Sting| {
            sting.set_parameter(LENGTH, length_value(2));
            sting.set_parameter(TYPES, 0.0);
            sting.set_parameter(RATCHET, 0.0);
            // Slot A: degree 0, 0. Slot B: degree 4, 6.
            sting.set_parameter(PATTERN0, encode(Step::note(0, false, false)));
            sting.set_parameter(PATTERN0 + 1, encode(Step::note(0, false, false)));
            sting.set_parameter(PATTERN0 + STEPS, encode(Step::note(4, false, false)));
            sting.set_parameter(PATTERN0 + STEPS + 1, encode(Step::note(6, false, false)));
            sting.set_parameter(LOOP, 1.0);
            sting.note_on(48, 1.0, 0.5);
        };
        let play = |slot: usize, chain: &[u8]| {
            let mut sting = Sting::new(FS);
            setup(&mut sting);
            sting.set_parameter(SLOT, slot as f32 / 3.0);
            if !chain.is_empty() {
                let mut params = [0.0; PARAMS];
                for (i, &e) in chain.iter().enumerate() {
                    set_chain_entry(&mut params, i, e);
                }
                for k in 0..4 {
                    sting.set_parameter(CHAIN0 + k, params[CHAIN0 + k]);
                }
                sting.set_parameter(CHAIN_ON, 1.0);
            }
            render(&mut sting, 2.0)
        };
        let a = play(0, &[]);
        let b = play(1, &[]);
        assert_ne!(a, b);
        assert_eq!(play(0, &[2]), b, "a chain of B plays B");
        let ab = play(0, &[1, 2]);
        // Each pass is two 1/16 steps, 0.25 s at 120 BPM: A, then B, then A again.
        let pass = (FS * 0.25) as usize;
        // Slot B is higher than A: a pass's pitch (zero crossings in its second half) says which slot played it.
        let pitch = |x: &[f32], k: usize| -> usize {
            let (from, to) = (k * pass + pass / 2, (k + 1) * pass);
            (from + 1..to)
                .filter(|&i| (x[i - 1] < 0.0) != (x[i] < 0.0))
                .count()
        };
        let (low, high) = (pitch(&a, 0), pitch(&b, 0));
        assert!(high > low + 2, "{low} {high}");
        let near = |count: usize, want: usize| count.abs_diff(want) * 4 <= high - low;
        for (k, want) in [(0usize, low), (1, high), (2, low), (3, high)] {
            assert!(
                near(pitch(&ab, k), want),
                "pass {k}: {} not {want}",
                pitch(&ab, k)
            );
        }
    }

    #[test]
    fn a_fill_only_rearranges_the_pattern_that_is_written() {
        let mut sting = Sting::new(FS);
        // A pattern of its own: degrees 2, 5 and 6 and some rests.
        let mine = [
            (false, 2, true),
            (true, 0, false),
            (false, 5, false),
            (false, 2, false),
            (true, 0, false),
            (false, 6, true),
            (false, 5, false),
            (true, 0, false),
        ];
        for (i, &(rest, degree, accent)) in mine.iter().enumerate() {
            let step = if rest {
                Step::REST
            } else {
                Step::note(degree, accent, false)
            };
            sting.set_parameter(PATTERN0 + i, encode(step));
        }
        sting.set_parameter(LENGTH, length_value(8));
        let pattern = read_pattern(&sting.params, 0);
        let mut seen = std::collections::BTreeSet::new();
        for num in 0..FILLS {
            sting.set_parameter(FILL_NUM, num as f32 / (FILLS - 1) as f32);
            let steps: Vec<(Step, i32, bool)> =
                (0..8).map(|at| sting.fill_step(at, 8, &pattern)).collect();
            for (step, _, _) in &steps {
                assert!(
                    step.rest || [2, 5, 6].contains(&step.degree),
                    "fill {num} made a note the pattern does not have"
                );
            }
            seen.insert(
                steps
                    .iter()
                    .map(|s| (s.0.rest, s.0.degree, s.0.accent))
                    .collect::<Vec<_>>(),
            );
        }
        assert!(
            seen.len() >= 12,
            "the 16 fills are too alike: {}",
            seen.len()
        );
    }

    /// A Sting playing `steps` (degree, accent, slide, tie) on slot A, 2 steps long.
    fn two_steps(first: Step, tie: bool, gate: f32) -> Sting {
        let mut sting = Sting::new(FS);
        sting.set_parameter(LENGTH, length_value(2));
        sting.set_parameter(PATTERN0, encode(first));
        sting.set_parameter(PATTERN0 + 1, encode(Step::note(0, false, false)));
        sting.set_parameter(TIE0, if tie { tie_value(1) } else { 0.0 });
        sting.set_parameter(GATE, gate);
        sting.set_parameter(TYPES, 0.0);
        sting.set_parameter(RATCHET, 0.0);
        sting.note_on(48, 1.0, 0.5);
        sting
    }

    #[test]
    fn a_tie_keeps_the_gate_open_into_the_next_step_and_gate_sets_the_length() {
        // Step 0 lasts 0.125 s (120 BPM, 1/16): look at the second half of it.
        let tail = |sting: &mut Sting| {
            let out = render(sting, 0.125);
            energy(&out[(FS * 0.09) as usize..])
        };
        let first = Step::note(0, false, false);
        let short = tail(&mut two_steps(first, false, 0.0));
        let tied = tail(&mut two_steps(first, true, 0.0));
        let long = tail(&mut two_steps(first, false, 1.0));
        assert!(tied > short * 4.0, "tied {tied} vs short {short}");
        assert!(
            long > short * 4.0,
            "a long gate {long} vs a short one {short}"
        );
    }

    #[test]
    fn the_lfo_moves_a_mapped_knob_and_stays_quiet_when_nothing_is_mapped() {
        let render_with = |amount: f32, shape: f32| {
            let mut sting = two_steps(Step::note(0, false, false), false, 1.0);
            sting.set_parameter(LFO_AMT0, amount);
            sting.set_parameter(LFO_SHAPE, shape);
            sting.set_parameter(LFO_POLAR, 1.0);
            sting.set_parameter(LFO_SYNC, 2.0 / 7.0);
            render(&mut sting, 1.0)
        };
        let plain = render_with(0.5, 0.0);
        for shape in [0.0, 0.25, 0.5, 0.75, 1.0] {
            let moved = render_with(1.0, shape);
            assert!(moved.iter().all(|v| v.is_finite() && v.abs() < 8.0));
            let diff: f32 = moved.iter().zip(&plain).map(|(a, b)| (a - b).abs()).sum();
            assert!(diff > 1.0, "shape {shape} does nothing");
        }
        assert_eq!(
            plain,
            render_with(0.5, 0.75),
            "an unmapped LFO changes nothing"
        );
    }

    #[test]
    fn the_fx_lfo_has_its_own_targets_and_every_one_changes_the_sound() {
        let render_with = |k: Option<usize>| {
            let mut sting = two_steps(Step::note(0, false, false), false, 1.0);
            // Something to hear for each target: a tube, a resonator, a shifter and a chorus.
            sting.set_parameter(DIST_MODE, 0.2);
            sting.set_parameter(DRIVE_LP, 0.9);
            sting.set_parameter(RES_MODE, 0.2);
            sting.set_parameter(RES_MIX, 0.6);
            sting.set_parameter(SHIFT_MODE, 0.5);
            sting.set_parameter(SHIFT_MIX, 0.5);
            sting.set_parameter(MOD_MODE, 1.0 / 3.0);
            sting.set_parameter(MOD_MIX, 0.5);
            for (n, cat) in [0.0, 1.0 / 3.0, 2.0 / 3.0, 1.0].iter().enumerate() {
                sting.set_parameter(FX_SLOT0 + n, *cat);
            }
            sting.set_parameter(LFO2_SHAPE, 0.0);
            sting.set_parameter(LFO2_POLAR, 1.0);
            sting.set_parameter(LFO2_SYNC, 2.0 / 7.0);
            if let Some(k) = k {
                sting.set_parameter(lfo2_amt(k), 1.0);
            }
            (render(&mut sting, 1.0), sting.analysis().to_vec())
        };
        let (plain, _) = render_with(None);
        for (k, (_, name)) in FX_TARGETS.iter().enumerate() {
            let (moved, view) = render_with(Some(k));
            assert!(
                moved.iter().all(|v| v.is_finite() && v.abs() < 8.0),
                "{name}"
            );
            let diff: f32 = moved.iter().zip(&plain).map(|(a, b)| (a - b).abs()).sum();
            assert!(diff > 0.5, "{name} does nothing");
            assert!(view[VIEW_FX + k] != 0.0, "{name} shows nothing");
        }
        // The SOUND page's LFO does not move the FX page's knobs.
        let mut sting = two_steps(Step::note(0, false, false), false, 1.0);
        sting.set_parameter(LFO_AMT0, 1.0);
        assert!(sting.mods2.iter().all(|&m| m == 0.0));
    }

    #[test]
    fn a_category_can_stand_in_two_places_and_the_second_has_its_own_knobs() {
        let render_with = |second: f32| {
            let mut sting = two_steps(Step::note(0, false, false), false, 1.0);
            sting.set_parameter(DIST_MODE, 0.2);
            sting.set_parameter(9, 0.5);
            // Drive in places 1 and 2; the second one is the second set (a clip, set by `second`).
            for (n, cat) in [0.0, 0.0, 1.0 / 3.0, 2.0 / 3.0].iter().enumerate() {
                sting.set_parameter(FX_SLOT0 + n, *cat);
            }
            sting.set_parameter(FX_B0, 0.6);
            sting.set_parameter(FX_B0 + 1, second);
            render(&mut sting, 1.0)
        };
        let (soft, hard) = (render_with(0.05), render_with(0.9));
        assert!(soft.iter().chain(&hard).all(|v| v.is_finite()));
        let diff: f32 = soft.iter().zip(&hard).map(|(a, b)| (a - b).abs()).sum();
        assert!(diff > 1.0, "the second Drive's knob does nothing");
    }

    #[test]
    fn the_creative_steps_are_kept_in_two_params_and_trigger_by_step() {
        let mut params = [0.0f32; PARAMS];
        let [a, b] = cr_steps_params(0b1010_0000_0000_0101);
        params[CR_STEPS0] = a;
        params[CR_STEPS0 + 1] = b;
        assert_eq!(cr_steps(&params), 0b1010_0000_0000_0101);
    }

    #[test]
    fn the_four_places_hold_the_categories_and_an_old_order_still_counts() {
        let mut sting = Sting::new(48_000.0);
        assert_eq!(sting.fx_order(), [0, 1, 2, 3]);
        // A song saved before the places existed: its order is read until a place is set.
        sting.set_parameter(FX_ORDER, crate::sting_fx::order_value([3, 2, 1, 0]));
        assert_eq!(sting.fx_order(), [3, 2, 1, 0]);
        for (n, cat) in [3u8, 3, 0, 1].iter().enumerate() {
            sting.set_parameter(FX_SLOT0 + n, f32::from(*cat) / 3.0);
        }
        assert_eq!(sting.fx_order(), [3, 3, 0, 1]);
    }

    #[test]
    fn every_target_of_the_lfo_changes_the_sound() {
        let render_with = |k: Option<usize>| {
            let mut sting = two_steps(Step::note(0, false, false), false, 1.0);
            sting.set_parameter(DIST_MODE, 0.2);
            sting.set_parameter(DIST_MIX, 1.0);
            // Something to hear for each target: the FX page's frequency needs a resonator, Unison and Noise start at 0.
            sting.set_parameter(RES_MODE, 0.2);
            sting.set_parameter(RES_MIX, 1.0);
            sting.set_parameter(UNISON, 0.5);
            sting.set_parameter(NOISE, 0.3);
            sting.set_parameter(LFO_SHAPE, 0.0);
            sting.set_parameter(LFO_POLAR, 1.0);
            sting.set_parameter(LFO_SYNC, 2.0 / 7.0);
            if let Some(k) = k {
                sting.set_parameter(lfo_amt(k), 1.0);
            }
            render(&mut sting, 1.0)
        };
        let plain = render_with(None);
        let mut dead = Vec::new();
        for (k, (_, name)) in LFO_TARGETS.iter().enumerate() {
            let moved = render_with(Some(k));
            let diff: f32 = moved.iter().zip(&plain).map(|(a, b)| (a - b).abs()).sum();
            if diff <= 0.5 {
                dead.push(format!("{name} ({diff})"));
            }
        }
        assert!(dead.is_empty(), "no effect under the LFO: {dead:?}");
    }

    #[test]
    fn the_fx_page_changes_the_sound_and_its_switch_bypasses_it() {
        let render_fx = |on: f32, grit: f32, res: f32, space: f32| {
            let mut sting = two_steps(Step::note(0, true, false), false, 1.0);
            sting.set_parameter(FX_ON, on);
            sting.set_parameter(DIST_MODE, grit);
            sting.set_parameter(RES_MODE, res);
            sting.set_parameter(MOD_MODE, space);
            render(&mut sting, 0.5)
        };
        let plain = render_fx(1.0, 0.0, 0.0, 0.0);
        assert_eq!(plain, render_fx(0.0, 0.6, 0.6, 1.0), "bypassed");
        for (grit, res, space) in [
            (0.4, 0.0, 0.0),
            (0.0, 0.6, 0.0),
            (0.0, 0.0, 1.0 / 3.0),
            (1.0, 0.0, 0.0),
        ] {
            let out = render_fx(1.0, grit, res, space);
            assert!(out.iter().all(|v| v.is_finite() && v.abs() < 8.0));
            let diff: f32 = out.iter().zip(&plain).map(|(a, b)| (a - b).abs()).sum();
            assert!(diff > 1.0, "{grit} {res} {space} does nothing");
        }
    }
}
