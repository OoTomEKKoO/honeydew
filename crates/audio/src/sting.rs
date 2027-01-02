//! Sting (type 1017): an acid synth that writes its own lines. A pattern of sixteen steps, four of them in the module, runs
//! while a key is held; the key transposes it, C3 plays it as it is written. It follows the song's beat, and from its
//! beginning at the first key while the transport stands.
//!
//! Three parts, each in a file of its own: what is played ([`crate::sting_line`]: the steps, DICE, FLIP and the grooves), how
//! it sounds ([`crate::sting_voice`]) and what is done to it ([`crate::sting_effects`]). Here is the clock between them,
//! and the params they share. The patterns are params too, so the song saves them, undo brings them back and automation
//! switches them. Nothing here is left to chance while it plays: what varies hangs on the number of the step, so a song
//! sounds the same every time.

use crate::ProcessContext;
use crate::instrument::Instrument;
use crate::sting_effects::{self as fx, Setting};
use crate::sting_line::{self as line, Feel, Flip, Pattern, STEPS, Step};
use crate::sting_voice::{self as voice, Sound, Voice};

/// The module type id.
pub const STING: u16 = 1017;

// SOUND
pub const WAVE: usize = 1;
pub const SHAPE: usize = 2;
pub const SUB: usize = 3;
pub const THICK: usize = 4;
pub const GLIDE: usize = 5;
pub const FILTER: usize = 6;
pub const CUTOFF: usize = 7;
pub const RESO: usize = 8;
pub const ENV: usize = 9;
pub const ATTACK: usize = 10;
pub const DECAY: usize = 11;
pub const ACCENT: usize = 12;
pub const BITE: usize = 13;
pub const DRIVE_KIND: usize = 14;
pub const DRIVE: usize = 15;
/// FX: three places, each its effect and four knobs.
pub const FX0: usize = 16;
pub const PLACES: usize = 3;
pub const PLACE_PARAMS: usize = 5;
// SEQ
pub const SCALE: usize = 31;
pub const ROOT: usize = 32;
pub const OCTAVE: usize = 33;
pub const RATE: usize = 34;
/// How long a note is held, as a share of its step.
pub const GATE: usize = 35;
pub const SLOT: usize = 36;
// DICE
pub const ENGINE: usize = 37;
pub const WILD: usize = 38;
pub const DENSITY: usize = 39;
pub const RANGE: usize = 40;
pub const ACCENTS: usize = 41;
pub const SLIDES: usize = 42;
/// How much every bar strays from what is written, while it plays.
pub const VARY: usize = 43;
/// Which rows DICE throws: a toggle for each of [`line::ROWS`].
pub const CHANGE0: usize = 44;
pub const CHAIN_ON: usize = 49;
pub const CHAIN0: usize = 50;
pub const CHAIN: usize = 8;
// FLIP
pub const GROOVE: usize = 58;
pub const MORPH: usize = 59;
pub const DEPTH: usize = 60;
pub const PLAY: usize = 61;
pub const LENGTH: usize = 62;
pub const REPEAT: usize = 63;
pub const TURN_RHYTHM: usize = 64;
pub const TURN_NOTE: usize = 65;
pub const TURN_ACCENT: usize = 66;
pub const MIRROR: usize = 67;
pub const SPREAD: usize = 68;
pub const THIN: usize = 69;
/// FLIP's own knobs: what ORIGINAL sets back.
pub const FLIPS: [usize; 8] = [
    PLAY,
    REPEAT,
    TURN_RHYTHM,
    TURN_NOTE,
    TURN_ACCENT,
    MIRROR,
    SPREAD,
    THIN,
];
/// On while FILL is held.
pub const FILL: usize = 70;
/// Tells a song of this Sting from one of the first, whose params meant something else.
const MARK: usize = 71;
const MARKED: f32 = 0.6251;
/// Just taken over by [`upgrade`]: what moves its knobs still goes by their old numbers.
const TAKEN: f32 = 0.2502;
pub const PATTERN0: usize = 72;
pub const SLOTS: usize = 4;
pub const PARAMS: usize = PATTERN0 + STEPS * SLOTS;

pub const CHAIN_FILL: u8 = 5;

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
/// The step lengths in beats: 1/16, 1/8, 1/16 triplet, 1/32.
pub const RATES: [f64; 4] = [0.25, 0.5, 1.0 / 6.0, 0.125];
pub const RATE_NAMES: [&str; 4] = ["1/16", "1/8", "1/16T", "1/32"];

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

/// How many notes an octave of `scale` has.
pub fn notes_in(scale: usize) -> usize {
    scale_notes(scale).len()
}

/// The key a step of the root has without a held key: D2 for a D, where the lines sit well over a kick.
const HOME: i32 = 48;

/// The key `degree` sounds at as it is written, without a held key.
pub fn sounding_key(params: &[f32], degree: usize) -> i32 {
    let root = HOME + item(params[ROOT], ROOTS.len()) as i32 + 12 * octave_of(params[OCTAVE]);
    key_of(root, scale_index(params[SCALE]), degree).clamp(0, 127)
}

/// Which of `count` things a param stands for.
pub fn item(v: f32, count: usize) -> usize {
    ((v.clamp(0.0, 1.0) * (count - 1) as f32).round() as usize).min(count - 1)
}

/// The param value of thing `k` of `count`.
pub const fn value(k: usize, count: usize) -> f32 {
    k as f32 / (count - 1) as f32
}

pub fn octave_of(v: f32) -> i32 {
    item(v, 5) as i32 - 2
}

pub fn length_of(v: f32) -> usize {
    item(v, STEPS) + 1
}

pub fn slot_of(v: f32) -> usize {
    item(v, SLOTS)
}

/// What entry `k` of the chain plays: 0 nothing, 1 … 4 a pattern, 5 a fill of the one before.
pub fn chain_entry(params: &[f32], k: usize) -> u8 {
    item(params[CHAIN0 + k], 6) as u8
}

pub fn chain_len(params: &[f32]) -> usize {
    (0..CHAIN)
        .position(|k| chain_entry(params, k) == 0)
        .unwrap_or(CHAIN)
}

pub fn read_pattern(params: &[f32], slot: usize) -> Pattern {
    let from = PATTERN0 + slot.min(SLOTS - 1) * STEPS;
    std::array::from_fn(|k| line::decode(params[from + k]))
}

/// What FLIP's knobs say.
pub fn flip_of(params: &[f32]) -> Flip {
    let length = length_of(params[LENGTH]);
    Flip {
        play: item(params[PLAY], line::PLAYS.len()),
        repeat: item(params[REPEAT], 5),
        rhythm: item(params[TURN_RHYTHM], STEPS),
        note: item(params[TURN_NOTE], STEPS),
        accent: item(params[TURN_ACCENT], STEPS),
        mirror: params[MIRROR],
        spread: params[SPREAD],
        thin: params[THIN],
        ..Flip::none(length, notes_in(scale_index(params[SCALE])) as u8)
    }
}

/// FLIP: another way through the same line, in the order of [`FLIPS`]. Two or three things at once and the others at rest:
/// all of them together are only noise.
pub fn toss(seed: u64) -> [f32; 8] {
    let h = |k: u64| line::unit(seed ^ k.wrapping_mul(0x9E37_79B1));
    let steps = |k: u64, of: &[usize]| value(of[(h(k) * 0.999 * of.len() as f32) as usize], STEPS);
    let mut out = [0.0; 8];
    let first = (h(1) * 7.99) as usize;
    let count = 2 + usize::from(h(2) < 0.5);
    for n in 0..count as u64 {
        let which = (first + n as usize * (1 + (h(3) * 2.99) as usize)) % 8;
        out[which] = match which {
            0 => value(1 + (h(4) * 5.99) as usize, line::PLAYS.len()),
            1 => value(1 + (h(5) * 3.99) as usize, 5),
            2 => steps(6, &[2, 3, 4, 6, 8, 10, 12, 13, 14]),
            3 => steps(7, &[1, 2, 3, 4, 5, 7]),
            4 => steps(8, &[1, 2, 3, 5, 6, 7, 11]),
            5 => [0.4, 0.7, 1.0][(h(9) * 2.99) as usize],
            6 => 0.3 + 0.5 * h(10),
            _ => 0.15 + 0.2 * h(11),
        };
    }
    out
}

/// What DICE's knobs say.
pub fn dice_of(params: &[f32]) -> line::Dice {
    line::Dice {
        engine: item(params[ENGINE], line::ENGINES.len()),
        wild: params[WILD],
        density: params[DENSITY],
        range: params[RANGE],
        accent: params[ACCENTS],
        slide: params[SLIDES],
        octave: notes_in(scale_index(params[SCALE])) as u8,
    }
}

pub fn changes_of(params: &[f32]) -> [bool; 5] {
    std::array::from_fn(|k| params[CHANGE0 + k] >= 0.5)
}

pub fn sound_of(p: &[f32]) -> Sound {
    Sound {
        wave: item(p[WAVE], voice::WAVES.len()),
        shape: p[SHAPE],
        sub: p[SUB],
        thick: p[THICK],
        glide: p[GLIDE],
        filter: item(p[FILTER], voice::FILTERS.len()),
        cutoff: p[CUTOFF],
        reso: p[RESO],
        env: p[ENV],
        attack: p[ATTACK],
        decay: p[DECAY],
        accent: p[ACCENT],
        bite: p[BITE],
        drive: item(p[DRIVE_KIND], voice::DRIVES.len()),
        amount: p[DRIVE],
    }
}

/// The effect and the knobs of place `k`.
pub fn place_of(p: &[f32], k: usize) -> Setting {
    let at = FX0 + k * PLACE_PARAMS;
    Setting {
        kind: item(p[at], fx::KINDS.len()),
        knobs: std::array::from_fn(|n| p[at + 1 + n]),
    }
}

/// How step `n` is played by the groove that is set.
pub fn feel_of(p: &[f32], n: i64) -> Feel {
    let groove = item(p[GROOVE], line::GROOVES.len());
    line::feel(groove, p[MORPH], p[DEPTH], n)
}

/// The pattern a new Sting plays, and every slot starts with.
const FIRST: Pattern = [
    Step::note(0, 3),
    Step::note(0, 0),
    Step::note(7, 0).slid(),
    Step::note(4, 0),
    Step::REST,
    Step::note(2, 2),
    Step::note(0, 3),
    Step::note(6, 0).slid(),
    Step::note(7, 0),
    Step::note(0, 0),
    Step::REST,
    Step::note(0, 3),
    Step::note(2, 0).slid(),
    Step::note(3, 0),
    Step::note(0, 2),
    Step::note(7, 3),
];

const fn defaults() -> [f32; PARAMS] {
    let mut p = [0.0; PARAMS];
    p[0] = 1.0;
    p[SHAPE] = 1.0;
    p[GLIDE] = 0.5;
    p[CUTOFF] = 0.58;
    p[RESO] = 0.8;
    p[ENV] = 0.65;
    p[DECAY] = 0.45;
    p[ACCENT] = 0.5;
    p[BITE] = 0.3;
    p[DRIVE] = 0.35;
    let mut k = 0;
    while k < PLACES * PLACE_PARAMS {
        p[FX0 + k] = if k % PLACE_PARAMS == 0 { 0.0 } else { 0.5 };
        k += 1;
    }
    p[SCALE] = value(DEFAULT_SCALE, SCALES.len());
    p[ROOT] = value(2, ROOTS.len());
    p[OCTAVE] = 0.5;
    p[GATE] = 0.5;
    p[WILD] = 0.25;
    p[DENSITY] = 0.68;
    p[RANGE] = 0.35;
    p[ACCENTS] = 0.4;
    p[SLIDES] = 0.25;
    k = 0;
    while k < 5 {
        p[CHANGE0 + k] = 1.0;
        k += 1;
    }
    p[DEPTH] = 1.0;
    p[LENGTH] = 1.0;
    p[MARK] = MARKED;
    k = 0;
    while k < STEPS * SLOTS {
        p[PATTERN0 + k] = line::encode(FIRST[k % STEPS]);
        k += 1;
    }
    p
}

pub const DEFAULTS: [f32; PARAMS] = defaults();

/// Where the params of the first Sting went that this one still has, for its automation too; the others had no successor.
pub fn successor(old: usize) -> Option<usize> {
    Some(match old {
        0 => 0,
        1 => SHAPE,
        2 => CUTOFF,
        3 => RESO,
        4 => ENV,
        5 => DECAY,
        6 => ACCENT,
        14 => SUB,
        17 => GLIDE,
        20 => SCALE,
        21 => ROOT,
        22 => LENGTH,
        24 => RATE,
        32 => SLOT,
        33 => FILL,
        109 => GATE,
        _ => return None,
    })
}

/// Whether `saved` are the params of the first Sting.
pub fn is_first(saved: &[f32]) -> bool {
    (saved.get(MARK)).is_none_or(|v| (v - MARKED).abs() > 1e-5 && (v - TAKEN).abs() > 1e-5)
}

/// Whether `params` were a first Sting's until now, which is then over: once, whoever knows of its automation moves that to
/// its [`successor`]s.
pub fn settle(params: &mut [f32]) -> bool {
    let taken = params.get(MARK).is_some_and(|v| (v - TAKEN).abs() < 1e-5);
    if taken {
        params[MARK] = MARKED;
    }
    taken
}

/// Takes the params of a song of the first Sting over into `params`: its patterns with their key, scale, length and pace,
/// and the knobs that mean the same. The sound is this one's (owner, 1.1.: the old Sting may go).
pub fn upgrade(params: &mut [f32], saved: &[f32]) {
    if !is_first(saved) || params.len() < PARAMS {
        return;
    }
    params[..PARAMS].copy_from_slice(&DEFAULTS);
    params[MARK] = TAKEN;
    let old = |i: usize| saved.get(i).copied();
    for (i, &v) in saved.iter().enumerate() {
        // The cutoff had another law: what was half open would be shut here.
        if let Some(at) = successor(i).filter(|&at| !matches!(at, CUTOFF | SHAPE | FILL)) {
            params[at] = v.clamp(0.0, 1.0);
        }
    }
    // An octave lower than this one begins.
    let octave = old(103).map_or(0, octave_of);
    params[OCTAVE] = value((octave + 1).clamp(0, 4) as usize, 5);
    if let Some(swing) = old(31).filter(|&v| v > 0.02) {
        (params[GROOVE], params[DEPTH]) = (value(1, line::GROOVES.len()), swing);
    }
    for slot in 0..SLOTS {
        // Sixteen bits in one value, a tie for each step.
        let ties = old(110 + slot).map_or(0, |v| (v * 65_535.0).round() as u32);
        let mut p = [Step::REST; STEPS];
        for (k, step) in p.iter_mut().enumerate() {
            let Some(v) = old(36 + slot * STEPS + k) else {
                continue;
            };
            let code = (v.clamp(0.0, 1.0) * 128.0).round() as u32;
            if let Some(c) = code.checked_sub(1) {
                *step = Step::note((c / 4).min(31) as u8, if c & 2 != 0 { 3 } else { 0 });
                step.slide = c & 1 != 0;
                step.tie = ties >> k & 1 == 1;
            }
        }
        line::clean(&mut p);
        for (k, s) in p.iter().enumerate() {
            params[PATTERN0 + slot * STEPS + k] = line::encode(*s);
        }
    }
}

/// What the panel reads from the audio: the step of the line that sounds (−1 none), the written step it came from, whether
/// a fill plays, the place in the chain (−1 none), the pattern, the envelope and the cutoff in Hz.
pub const VIEW: usize = 7;
pub const VIEW_STEP: usize = 0;
pub const VIEW_WRITTEN: usize = 1;
pub const VIEW_FILL: usize = 2;
pub const VIEW_CHAIN: usize = 3;
pub const VIEW_SLOT: usize = 4;
pub const VIEW_ENV: usize = 5;
pub const VIEW_HZ: usize = 6;

/// What is still to come of the step that sounds: when its gate closes, and the further hits of a roll.
#[derive(Clone, Copy, Default)]
struct Due {
    off: Option<f64>,
    /// The next hit, how many after it, how far apart, how long each, and how hard.
    hit: Option<f64>,
    left: u8,
    apart: f64,
    long: f64,
    hard: f32,
}

pub struct Sting {
    fs: f32,
    params: [f32; PARAMS],
    voice: Voice,
    /// The keys held, the newest last; it transposes.
    keys: [u8; 16],
    held: usize,
    /// The first key came since the last block.
    restart: bool,
    beat: f64,
    /// The next step to start.
    next: i64,
    last_rate: f64,
    due: Due,
    /// The note that sounds goes on into the next step.
    on: bool,
    goes_on: bool,
    view: [f32; VIEW],
}

impl Sting {
    /// App thread.
    pub fn new(sample_rate: f32) -> Self {
        let mut sting = Self {
            fs: sample_rate.max(1.0),
            params: DEFAULTS,
            voice: Voice::new(sample_rate.max(1.0)),
            keys: [0; 16],
            held: 0,
            restart: false,
            beat: 0.0,
            next: 0,
            last_rate: 0.0,
            due: Due::default(),
            on: false,
            goes_on: false,
            view: [0.0; VIEW],
        };
        sting.rest_view();
        sting
    }

    fn rest_view(&mut self) {
        (self.view[VIEW_STEP], self.view[VIEW_WRITTEN]) = (-1.0, -1.0);
        (self.view[VIEW_CHAIN], self.view[VIEW_FILL]) = (-1.0, 0.0);
        self.view[VIEW_SLOT] = slot_of(self.params[SLOT]) as f32;
    }

    fn rate(&self) -> f64 {
        RATES[item(self.params[RATE], RATES.len())]
    }

    /// The beat step `n` starts at, with its groove.
    fn start_of(&self, n: i64, rate: f64) -> f64 {
        (n as f64 + f64::from(feel_of(&self.params, n).late)) * rate
    }

    /// The first step that starts at `beat` or after it.
    fn first_from(&self, beat: f64, rate: f64) -> i64 {
        let mut n = (beat / rate).floor() as i64 - 1;
        // What is pushed before the beat the song starts on still plays on it.
        while self
            .start_of(n, rate)
            .max(n.max(0) as f64 * rate - 0.2 * rate)
            < beat - 1e-6
            && (n as f64 * rate) < beat - 1e-6
        {
            n += 1;
        }
        n
    }

    /// What plays at step `n`: the step, and its place in the view.
    fn step_at(&mut self, n: i64) -> Step {
        let p = &self.params;
        let flip = flip_of(p);
        let pass = n.div_euclid(flip.length as i64);
        let (mut slot, mut filling) = (slot_of(p[SLOT]), p[FILL] >= 0.5);
        let chain = chain_len(p);
        self.view[VIEW_CHAIN] = -1.0;
        if p[CHAIN_ON] >= 0.5 && chain > 0 {
            let at = pass.rem_euclid(chain as i64) as usize;
            self.view[VIEW_CHAIN] = at as f32;
            // A fill is one of the nearest pattern before it.
            for back in 0..chain {
                let entry = chain_entry(p, (at + chain - back) % chain);
                if entry == CHAIN_FILL {
                    filling |= back == 0;
                } else {
                    slot = usize::from(entry) - 1;
                    break;
                }
            }
        }
        let mut pattern = read_pattern(p, slot);
        if filling {
            pattern = line::fill(&pattern, pass as u64 & 0xFFFF);
        }
        let mut step = line::flipped(&pattern, &flip, n);
        // VARY: another neighbour here and there, in every bar other ones.
        let vary = p[VARY];
        if vary > 0.0 {
            let h = |k: u64| line::unit((n as u64).wrapping_mul(31) ^ (k << 50) ^ 0x7A21);
            if step.on && h(1) < 0.55 * vary {
                let by = 1 + (h(2) * 2.0) as u8;
                step.degree = if h(3) < 0.5 {
                    step.degree.saturating_sub(by)
                } else {
                    (step.degree + by).min(line::DEGREES - 1)
                };
            }
            if step.on && h(4) < 0.3 * vary {
                step.accent = (h(5) * 3.99) as u8;
            }
            if step.on && !step.slide && !step.tie && h(6) < 0.2 * vary {
                step.hits = 2 + (h(7) * 1.99) as u8;
            }
        }
        self.view[VIEW_SLOT] = slot as f32;
        self.view[VIEW_FILL] = f32::from(u8::from(filling));
        self.view[VIEW_STEP] = n.rem_euclid(flip.length as i64) as f32;
        self.view[VIEW_WRITTEN] = line::written(&flip, n) as f32;
        step
    }

    fn start_step(&mut self, n: i64, rate: f64) {
        let step = self.step_at(n);
        self.due = Due::default();
        if !step.on {
            self.close();
            return;
        }
        let feel = feel_of(&self.params, n);
        // The newest held key transposes: C3 plays what is written.
        let by = i32::from(self.keys[self.held.saturating_sub(1)]) - 48;
        let key = sounding_key(&self.params, usize::from(step.degree)) + by;
        let accent = (step.strength() + feel.accent).min(1.0);
        let slid = self.goes_on && self.on;
        (self.voice).note(key.clamp(0, 127) as f32, accent, feel.hard, slid);
        self.on = true;
        self.goes_on = step.slide || step.tie;
        if self.goes_on {
            return;
        }
        // Up to where the next one starts.
        let start = self.start_of(n, rate);
        let room = self.start_of(n + 1, rate) - start;
        let hits = f64::from(step.hits.clamp(1, 4));
        let gate = (0.02 + 0.96 * f64::from(self.params[GATE])) * f64::from(feel.long);
        let apart = room / hits;
        // A roll's hits stand apart, whatever the gate.
        let gate = if step.hits > 1 { gate.min(0.62) } else { gate };
        let long = apart * gate.clamp(0.02, 0.97);
        self.due = Due {
            off: Some(start + long),
            hit: (step.hits > 1).then_some(start + apart),
            left: step.hits.clamp(1, 4) - 1,
            apart,
            long,
            hard: 0.85 * feel.hard,
        };
    }

    fn close(&mut self) {
        self.voice.close();
        (self.on, self.goes_on) = (false, false);
    }

    fn stop(&mut self) {
        self.close();
        self.due = Due::default();
        self.rest_view();
    }

    /// Runs what is due at the beat now, and says when the next thing is.
    fn run_due(&mut self, rate: f64) -> f64 {
        let now = self.beat + 1e-9;
        if self.due.off.is_some_and(|at| at <= now) {
            self.due.off = None;
            self.voice.close();
            self.on = false;
        }
        if let Some(at) = self.due.hit.filter(|&at| at <= now) {
            self.voice.again(self.due.hard);
            self.on = true;
            self.due.left -= 1;
            self.due.off = Some(at + self.due.long);
            self.due.hit = (self.due.left > 0).then_some(at + self.due.apart);
        }
        while self.start_of(self.next, rate) <= now {
            let n = self.next;
            self.next += 1;
            self.start_step(n, rate);
        }
        let mut until = self.start_of(self.next, rate);
        for at in [self.due.off, self.due.hit].into_iter().flatten() {
            until = until.min(at);
        }
        until
    }
}

impl Instrument for Sting {
    fn set_parameter(&mut self, index: usize, value: f32) {
        if index < PARAMS {
            self.params[index] = value.clamp(0.0, 1.0);
        }
    }

    fn note_on(&mut self, key: u8, _velocity: f32, _pan: f32) {
        if self.keys[..self.held].contains(&key) {
            return;
        }
        if self.held == self.keys.len() {
            self.keys.copy_within(1.., 0);
            self.held -= 1;
        }
        self.restart |= self.held == 0;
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
        self.voice.reset();
        (self.held, self.restart) = (0, false);
        (self.beat, self.next, self.last_rate) = (0.0, 0, 0.0);
        self.stop();
    }

    fn process(&mut self, left: &mut [f32], right: &mut [f32], context: ProcessContext) {
        let frames = left.len().min(right.len());
        let beat_step = f64::from(context.tempo_bpm.max(1.0)) / (60.0 * f64::from(self.fs));
        let sixteenth = (0.25 / beat_step) as f32;
        let places = std::array::from_fn(|k| place_of(&self.params, k));
        self.voice.set(&sound_of(&self.params), &places);
        let running = context.playing && context.start_beat >= 0.0;
        if self.held == 0 {
            // The last note rings out, nothing starts.
            if self.on || self.view[VIEW_STEP] >= 0.0 {
                self.stop();
            }
            self.voice
                .process(&mut left[..frames], &mut right[..frames], sixteenth);
            let [env, hz] = self.voice.place();
            (self.view[VIEW_ENV], self.view[VIEW_HZ]) = (env, hz);
            return;
        }
        let rate = self.rate();
        if running {
            // The transport rules the clock; after a jump (a seek, a loop) the steps start over from there.
            let jumped = (context.start_beat - self.beat).abs() > beat_step * 4.0 + 1e-6;
            self.beat = context.start_beat;
            if jumped || self.restart {
                self.stop();
                self.next = self.first_from(self.beat, rate);
            }
        } else if self.restart {
            // It stands: the first key starts the pattern from its beginning.
            self.stop();
            (self.beat, self.next) = (0.0, 0);
        }
        // Another pace counts its steps another way.
        if self.last_rate > 0.0 && (rate - self.last_rate).abs() > 1e-9 {
            self.next = self.first_from(self.beat, rate);
        }
        self.last_rate = rate;
        self.restart = false;
        let mut done = 0;
        while done < frames {
            let until = self.run_due(rate);
            let n = ((until - self.beat) / beat_step).ceil().max(1.0) as usize;
            let n = n.min(frames - done);
            let to = done + n;
            self.voice
                .process(&mut left[done..to], &mut right[done..to], sixteenth);
            self.beat += n as f64 * beat_step;
            done = to;
        }
        let [env, hz] = self.voice.place();
        (self.view[VIEW_ENV], self.view[VIEW_HZ]) = (env, hz);
    }

    fn analysis(&self) -> &[f32] {
        &self.view
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const FS: f32 = 48_000.0;

    /// Renders `seconds` at 120 BPM from beat `from`, in blocks of `block` frames.
    fn render(sting: &mut Sting, seconds: f32, from: f64, block: usize, playing: bool) -> Vec<f32> {
        let n = (FS * seconds) as usize;
        let (mut left, mut right) = (vec![0.0; n], vec![0.0; n]);
        for (i, (l, r)) in left
            .chunks_mut(block)
            .zip(right.chunks_mut(block))
            .enumerate()
        {
            let context = ProcessContext {
                sample_rate: FS,
                tempo_bpm: 120.0,
                start_beat: from + (i * block) as f64 / f64::from(FS) * 2.0,
                playing,
            };
            sting.process(l, r, context);
        }
        left
    }

    fn energy(x: &[f32]) -> f32 {
        x.iter().map(|v| v * v).sum::<f32>() / x.len().max(1) as f32
    }

    fn playing(set: &[(usize, f32)]) -> Sting {
        let mut sting = Sting::new(FS);
        for &(i, v) in set {
            sting.set_parameter(i, v);
        }
        sting.note_on(48, 1.0, 0.5);
        sting
    }

    fn pattern(steps: &[(usize, Step)]) -> Vec<(usize, f32)> {
        let mut p = [Step::REST; STEPS];
        for &(k, s) in steps {
            p[k] = s;
        }
        (0..STEPS)
            .map(|k| (PATTERN0 + k, line::encode(p[k])))
            .collect()
    }

    /// Where a sound starts after silence, in sixteenths. Silence is ten quiet milliseconds: within one a low wave just
    /// passes its middle.
    fn onsets(x: &[f32]) -> Vec<f32> {
        let mut out = Vec::new();
        let mut quiet = 10;
        for (k, c) in x.chunks(48).enumerate() {
            if energy(c) > 1e-5 {
                if quiet >= 10 {
                    out.push(k as f32 * 48.0 / 6000.0);
                }
                quiet = 0;
            } else {
                quiet += 1;
            }
        }
        out
    }

    #[test]
    fn it_plays_while_a_key_is_held_and_falls_silent() {
        let mut sting = Sting::new(FS);
        assert_eq!(energy(&render(&mut sting, 0.5, 0.0, 480, true)), 0.0);
        sting.note_on(48, 1.0, 0.5);
        assert!(energy(&render(&mut sting, 1.0, 1.0, 480, true)) > 1e-4);
        assert!(sting.analysis()[VIEW_STEP] >= 0.0);
        sting.note_off(48);
        render(&mut sting, 1.0, 3.0, 480, true);
        assert!(energy(&render(&mut sting, 0.5, 5.0, 480, true)) < 1e-9);
        assert_eq!(sting.analysis()[VIEW_STEP], -1.0);
    }

    /// The steps start on their frame, whatever the blocks are.
    #[test]
    fn the_size_of_the_blocks_changes_nothing() {
        let a = render(
            &mut playing(&[(VARY, 0.5), (GROOVE, 1.0)]),
            2.0,
            0.0,
            480,
            true,
        );
        let b = render(
            &mut playing(&[(VARY, 0.5), (GROOVE, 1.0)]),
            2.0,
            0.0,
            96,
            true,
        );
        let apart = a
            .iter()
            .zip(&b)
            .fold(0.0f32, |t, (a, b)| t.max((a - b).abs()));
        assert!(apart < 2e-2, "{apart}");
    }

    #[test]
    fn a_step_stands_where_it_is_written_and_a_groove_moves_it() {
        let steps = pattern(&[
            (0, Step::note(0, 0)),
            (5, Step::note(0, 0)),
            (11, Step::note(0, 0)),
        ]);
        let x = render(&mut playing(&steps), 2.0, 0.0, 480, true);
        let at = onsets(&x);
        assert_eq!(at.len(), 3, "{at:?}");
        for (a, b) in at.iter().zip([0.0, 5.0, 11.0]) {
            assert!((a - b).abs() < 0.05, "{at:?}");
        }
        let mut swung = steps.clone();
        swung.push((GROOVE, value(1, line::GROOVES.len())));
        let at = onsets(&render(&mut playing(&swung), 2.0, 0.0, 480, true));
        assert!((at[1] - 5.34).abs() < 0.05, "{at:?}");
        // At DEPTH 0 it is straight again.
        swung.push((DEPTH, 0.0));
        let at = onsets(&render(&mut playing(&swung), 2.0, 0.0, 480, true));
        assert!((at[1] - 5.0).abs() < 0.05, "{at:?}");
    }

    #[test]
    fn a_roll_strikes_as_often_as_it_says() {
        for hits in 1..=4u8 {
            let roll = Step {
                hits,
                ..Step::note(0, 0)
            };
            let mut set = pattern(&[(4, roll)]);
            // Eighths, so that the hits stand clear of each other.
            set.extend([(RATE, value(1, 4)), (DECAY, 0.0)]);
            let x = render(&mut playing(&set), 2.5, 0.0, 480, true);
            let mut env = 0.0f32;
            let mut hits_heard = 0;
            let mut low = true;
            for c in x.chunks(240) {
                env = energy(c).sqrt();
                if low && env > 0.01 {
                    hits_heard += 1;
                    low = false;
                }
                low |= env < 0.003;
            }
            assert!(env < 0.01);
            assert_eq!(hits_heard, usize::from(hits));
        }
    }

    #[test]
    fn a_tie_and_a_slide_leave_no_gap_and_a_rest_does() {
        let one = Step::note(0, 0);
        let gap = |first: Step, second: Step| {
            let mut set = pattern(&[(0, first), (1, second)]);
            set.push((DECAY, 1.0));
            let x = render(&mut playing(&set), 0.25, 0.0, 480, true);
            energy(&x[5400..5990]).sqrt() / energy(&x[1000..2000]).sqrt()
        };
        assert!(gap(Step { tie: true, ..one }, one) > 0.5);
        assert!(gap(one.slid(), Step::note(7, 0)) > 0.5);
        assert!(gap(one, one) < 0.05);
    }

    /// GATE says how long a note sounds and DECAY how fast its filter closes, each for itself, with an accent too: a short
    /// gate cuts a long decay off and the next note begins anew.
    #[test]
    fn a_short_gate_and_a_long_decay_go_together() {
        // Six steps of a sixteenth, 6000 frames each.
        let notes = |accent: u8| -> Vec<(usize, Step)> {
            let note = Step {
                accent,
                ..Step::note(0, 0)
            };
            (0..6).map(|k| (k, note)).collect()
        };
        // How much of a sound is high: its steps against itself.
        let bright = |x: &[f32]| {
            let steps: Vec<f32> = x.windows(2).map(|w| w[1] - w[0]).collect();
            (energy(&steps) / energy(x).max(1e-12)).sqrt()
        };
        for accent in [0, 3] {
            for (gate, sounds) in [(0.0, 17.5), (0.2, 37.5), (0.5, 75.0), (1.0, 122.5)] {
                let mut closes = Vec::new();
                for decay in [0.0, 0.45, 1.0] {
                    let mut set = pattern(&notes(accent));
                    set.extend([(DECAY, decay), (GATE, gate)]);
                    let x = render(&mut playing(&set), 0.75, 0.0, 480, true);
                    for note in x.chunks(6000) {
                        let loud = energy(&note[..1200]);
                        let of = |c: &[f32]| energy(c) > 0.02 * loud;
                        let ms = 5.0 * (note.chunks(240).rposition(of).unwrap() + 1) as f32;
                        let all = (accent, decay, gate);
                        assert!((ms - sounds).abs() <= 5.0, "{all:?}: {ms} ms");
                    }
                    // Before a half gate shuts the long decay is still open and the short one is not.
                    closes.push(bright(&x[5 * 6000 + 2000..5 * 6000 + 3000]));
                }
                if gate == 0.5 {
                    assert!(closes[2] > 1.2 * closes[0], "{accent}: {closes:?}");
                }
            }
        }
    }

    #[test]
    fn a_seek_into_the_song_plays_what_the_song_has_there() {
        for groove in 0..line::GROOVES.len() {
            let set = [(GROOVE, value(groove, line::GROOVES.len()))];
            let whole = render(&mut playing(&set), 4.0, 0.0, 480, true);
            let late = render(&mut playing(&set), 2.0, 4.0, 480, true);
            // The notes stand at the same places (the first may still ring on from before in the whole one).
            let (a, b) = (onsets(&whole[96_000..]), onsets(&late));
            let near = b
                .iter()
                .filter(|y| a.iter().any(|x| (x - *y).abs() < 0.1))
                .count();
            assert!(near + 1 >= b.len() && b.len() > 4, "{groove}: {a:?} {b:?}");
        }
    }

    #[test]
    fn the_chain_plays_its_patterns_and_a_fill_is_of_the_one_before() {
        let mut sting = playing(&[
            (CHAIN_ON, 1.0),
            (CHAIN0, value(1, 6)),
            (CHAIN0 + 1, value(3, 6)),
            (CHAIN0 + 2, value(5, 6)),
        ]);
        assert_eq!(chain_len(&sting.params), 3);
        let mut seen = Vec::new();
        for bar in 0..4 {
            render(&mut sting, 1.0, 4.0 * f64::from(bar), 480, true);
            let v = sting.analysis();
            seen.push([v[VIEW_CHAIN], v[VIEW_SLOT], v[VIEW_FILL]]);
            render(&mut sting, 1.0, 4.0 * f64::from(bar) + 2.0, 480, true);
        }
        assert_eq!(
            seen,
            [
                [0.0, 0.0, 0.0],
                [1.0, 2.0, 0.0],
                [2.0, 2.0, 1.0],
                [0.0, 0.0, 0.0]
            ]
        );
    }

    #[test]
    fn a_toss_turns_the_line_over_and_leaves_most_of_it_alone() {
        let mut changed = 0;
        for seed in 0..200 {
            let mut p = DEFAULTS;
            let toss = toss(seed * 7919);
            assert!((1..=3).contains(&toss.iter().filter(|v| **v > 0.0).count()));
            for (at, v) in FLIPS.into_iter().zip(toss) {
                p[at] = v;
            }
            let pattern = read_pattern(&p, 0);
            let heard = line::line(&pattern, &flip_of(&p));
            assert!(heard.iter().filter(|s| s.on).count() >= 5, "{seed}");
            changed += usize::from(heard != pattern);
        }
        assert!(changed > 170, "{changed}");
    }

    #[test]
    fn another_pace_keeps_it_playing() {
        let mut sting = playing(&[]);
        for (k, rate) in [0, 3, 1, 2, 0].into_iter().enumerate() {
            sting.set_parameter(RATE, value(rate, 4));
            let x = render(&mut sting, 1.0, 2.0 * k as f64, 480, true);
            assert!(energy(&x[24_000..]) > 1e-5, "{rate}");
        }
        // And with the transport standing still.
        let mut sting = playing(&[]);
        assert!(energy(&render(&mut sting, 1.0, 0.0, 480, false)) > 1e-5);
    }

    #[test]
    fn a_song_of_the_first_sting_keeps_its_line() {
        // 224 params, the cutoff half open, the pattern A: a root with an accent, a slide to the fifth step of the scale,
        // a tie.
        let mut saved = vec![0.5; 224];
        let step = |degree: u32, accent: u32, slide: u32| {
            (1 + 4 * degree + 2 * accent + slide) as f32 / 128.0
        };
        saved[36..52].fill(0.0);
        (saved[36], saved[37], saved[38]) = (step(0, 1, 0), step(4, 0, 1), step(2, 0, 0));
        (saved[39], saved[110]) = (step(2, 0, 0), 4.0 / 65_535.0);
        (saved[21], saved[22], saved[31]) = (1.0, 7.0 / 15.0, 0.0);
        let mut params = vec![0.3; PARAMS];
        assert!(is_first(&saved));
        upgrade(&mut params, &saved);
        let p = read_pattern(&params, 0);
        assert_eq!(p[0], Step::note(0, 3));
        assert_eq!(p[1], Step::note(4, 0).slid());
        assert!(p[2].tie && p[3].on && !p[4].on);
        assert_eq!(length_of(params[LENGTH]), 8);
        assert_eq!(item(params[ROOT], 12), 11);
        assert_eq!(params[CUTOFF], DEFAULTS[CUTOFF]);
        // It sounds at the key it had: B1 then, and C3 held.
        assert_eq!(sounding_key(&params, 0), 36 + 11 + 12 * octave_of(0.5));
        // One of this Sting stays as it is.
        let mut mine = DEFAULTS.to_vec();
        assert!(!is_first(&mine));
        mine[CUTOFF] = 0.2;
        let mut params = mine.clone();
        upgrade(&mut params, &mine);
        assert_eq!(params, mine);
        let mut taken = vec![0.0; PARAMS];
        upgrade(&mut taken, &saved);
        assert!(!is_first(&taken) && settle(&mut taken) && !settle(&mut taken));
    }

    #[test]
    fn every_knob_changes_the_sound() {
        let rest = render(&mut playing(&[]), 2.0, 0.0, 480, true);
        let drive = [(DRIVE_KIND, value(1, 7))];
        for i in (WAVE..=DRIVE)
            .chain([SCALE, ROOT, OCTAVE, RATE, GATE, VARY])
            .chain(GROOVE..=THIN)
        {
            if matches!(i, MORPH | DEPTH) {
                continue;
            }
            let base: &[(usize, f32)] = if i == DRIVE { &drive } else { &[] };
            let before = render(&mut playing(base), 2.0, 0.0, 480, true);
            let mut set = base.to_vec();
            // Not by as many notes as there are: that is the same melody.
            set.push((i, if DEFAULTS[i] > 0.6 { 0.1 } else { 0.8 }));
            let after = render(&mut playing(&set), 2.0, 0.0, 480, true);
            let apart: Vec<f32> = before.iter().zip(&after).map(|(a, b)| a - b).collect();
            assert!(energy(&apart) > 1e-3 * energy(&rest), "param {i}");
        }
    }
}
