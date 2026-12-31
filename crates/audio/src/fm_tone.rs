//! The tone of the MOD bar's FM source (owner, 28.12.): a modulator without a module of its own. It plays one plain wave a
//! key at a ratio of the key's pitch and stands in an [`FmLink`] in place of the osc above an FM Mod, so that the carrier is
//! bent voice by voice. It is never heard itself.
//!
//! Real time: its voices are part of it, nothing is allocated.

use std::f32::consts::TAU;
use std::sync::{Arc, OnceLock};

use crate::ProcessContext;
use crate::fm_mod::{self, FmLink, Modulator, soft};
use crate::instrument::Instrument;
use crate::wavetable::{FRAME_LEN, FRAME_RMS, FrameTable, LEVELS, near_log2};
use crate::wavetable_osc::MAX_VOICES;

pub const WAVES: [&str; 8] = [
    "SINE", "TRIANGLE", "SAW", "SQUARE", "PULSE", "ORGAN", "FORMANT", "NOISE",
];
/// The wave past [`WAVES`]: a wavetable ([`FmTone::set_table`]), read at [`POSITION`].
pub const TABLE: usize = WAVES.len();

/// What the tone does to what it is given to.
pub const TYPES: [&str; 2] = ["FM", "RING"];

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
/// How much edge there is: see [`fm_mod::BITE`].
pub const BITE: usize = 12;
/// Where in its wavetable it is.
pub const POSITION: usize = 13;
pub const HOLD: usize = 14;
pub const SUSTAIN: usize = 15;
/// How the amount's rise and fall bend.
pub const BEND_UP: usize = 16;
pub const BEND_DOWN: usize = 17;
/// Of [`TYPES`].
pub const TYPE: usize = 18;
pub const PARAMS: usize = 19;

/// How long a tone that starts anew while its last one is still heard takes to let go of that (s).
const SLIP_S: f32 = 0.003;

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
        // It rises: a falling one holds the phase it pushes nearly still and is next to silent (owner, 30.12.).
        2 => 2.0 * x - 1.0,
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

/// BITE at `v` on a tone: the gain into the clip and the one behind it.
fn edge(v: f32) -> (f32, f32) {
    let drive = 1.0 + 11.0 * v * v;
    (drive, 1.0 / soft(drive))
}

/// A tone's value `y` with BITE at `v`, as the engine plays it.
pub fn edged(y: f32, v: f32) -> f32 {
    if v <= 0.0 {
        return y;
    }
    let (drive, back) = edge(v);
    back * soft(drive * y)
}

/// Sine and cosine of `x` cycles, to within a hundred thousandth and several times as quick: it is asked for at up to
/// sixteen times the rate.
#[inline]
fn quick_sin_cos(x: f32) -> (f32, f32) {
    let quarter = |x: f32| {
        // −½ … ½ of a cycle, folded to −¼ … ¼, where the series holds.
        let x = x - ((x + 64.5) as i32 - 64) as f32;
        let x = if x.abs() > 0.25 {
            0.5_f32.copysign(x) - x
        } else {
            x
        };
        let y = x * x;
        x * (std::f32::consts::TAU
            + y * (-41.341_66 + y * (81.601_74 + y * (-76.549_8 + y * 39.536_72))))
    };
    (quarter(x), quarter(x + 0.25))
}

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
        let (sin, cos) = quick_sin_cos(at + ahead);
        slope = 1.0 - TAU * by * cos;
        let off = at - by * sin - x;
        // Near enough: from one sample to the next it mostly is after a round or two.
        if off.abs() < 1e-6 {
            break;
        }
        at -= (off / slope).clamp(-0.08, 0.08);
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
        let level = near_log2(((FRAME_LEN as f32) * per / room).max(1.0));
        let level = level.min((LEVELS - 1) as f32);
        let (first, part) = (level as usize, level.fract());
        // Half a point on: that is where the cycle was measured.
        let phase = ((x - 0.5 / FRAME_LEN as f32) * 4_294_967_296.0) as i64 as u32;
        // The finer of the two only where all of it fits.
        let of = |k: usize| self.table.pair_at(k.min(LEVELS - 1), (0, 0.0)).read(phase);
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
    phase: u32,
    noise: Hiss,
    /// What it gave out last, and what of that it still lets go of after a start.
    was: f32,
    slip: f32,
    age: u32,
}

const IDLE: Voice = Voice {
    key: -1,
    down: false,
    after: 0,
    phase: 0,
    noise: Hiss::START,
    was: 0.0,
    slip: 0.0,
    age: 0,
};

/// A voice's own noise: it begins alike with every note, so that every hit is the same.
#[derive(Clone, Copy)]
pub(crate) struct Hiss {
    last: f32,
    goal: f32,
    seed: u32,
}

impl Hiss {
    pub(crate) const START: Self = Self {
        last: 0.0,
        goal: 0.0,
        seed: 0x1234_5678,
    };
}

/// What a tone's voices read, worked out once a block ([`FmTone::patch`]).
pub(crate) struct Patch<'a> {
    wave: usize,
    leans: &'a Leans,
    table: Option<(&'a FrameTable, (usize, f32))>,
    room: f32,
    bite: f32,
    drive: f32,
    back: f32,
}

impl Patch<'_> {
    /// The tone at `phase`, `step` cycles a sample.
    #[inline]
    pub(crate) fn read(&self, phase: u32, step: f32, hiss: &mut Hiss) -> f32 {
        let (at, fast) = self.leans.read(phase);
        let v = if let Some((table, spot)) = self.table {
            let per = step * fast.max(0.05);
            let level = near_log2(((FRAME_LEN as f32) * per / self.room).max(1.0));
            let level = level.min((LEVELS - 1) as f32);
            let (first, part) = (level as usize, level.fract());
            let phase = (at * 4_294_967_296.0) as i64 as u32;
            // The finer of the two only where all of it fits.
            let of = |k: usize| table.pair_at(k.min(LEVELS - 1), spot).read(phase);
            let (a, b) = (of(first + 1), of(first + 2));
            TABLE_GAIN * (a + (b - a) * part)
        } else if let Some(wave) = pure().get(self.wave) {
            wave.read(at, step * fast, self.room)
        } else {
            // White, held for a sixteenth of a cycle, each step rounded to what the rate can carry.
            if (at.rem_euclid(1.0) * 16.0).fract() < (16.0 * step * fast).min(1.0) {
                hiss.seed ^= hiss.seed << 13;
                hiss.seed ^= hiss.seed >> 17;
                hiss.seed ^= hiss.seed << 5;
                hiss.goal = (hiss.seed >> 16) as f32 / 32_767.5 - 1.0;
            }
            hiss.last += (hiss.goal - hiss.last) * (4.0 * self.room).min(1.0);
            hiss.last
        };
        match self.bite > 0.0 {
            true => self.back * soft(self.drive * v),
            false => v,
        }
    }
}

/// As much of a wavetable's loudness ([`FRAME_RMS`]) as makes it push like a sine.
const TABLE_GAIN: f32 = std::f32::consts::FRAC_1_SQRT_2 / FRAME_RMS;

/// [`fed`] over a cycle, made anew when FEEDBACK moves: how far the wave has leaned at each place. Solved for every sample
/// it would cost more than all the rest of FM. What the straight lines between the places leave out comes back in every
/// cycle the same, so that it is a trace of colour and no noise.
pub(crate) struct Leans {
    by: f32,
    ahead: bool,
    at: Box<[f32; LEANS + 1]>,
}

const LEANS: usize = 1024;

impl Leans {
    fn set(&mut self, wave: usize, v: f32) {
        let ahead = wave == 3;
        if (self.by, self.ahead) == (v, ahead) {
            return;
        }
        (self.by, self.ahead) = (v, ahead);
        let mut lean = 0.0;
        // The first round finds where the cycle starts.
        for k in (LEANS - 8..LEANS).chain(0..LEANS) {
            let x = k as f32 / LEANS as f32;
            lean = fed(wave, x, v, x + lean).0 - x;
            self.at[k] = lean;
        }
        self.at[LEANS] = self.at[0];
    }

    /// The place and the speed at `phase`.
    #[inline]
    fn read(&self, phase: u32) -> (f32, f32) {
        const SHIFT: u32 = 32 - LEANS.trailing_zeros();
        let k = (phase >> SHIFT) as usize;
        let part = (phase & ((1 << SHIFT) - 1)) as f32 / (1_u32 << SHIFT) as f32;
        let step = self.at[k + 1] - self.at[k];
        let x = phase as f32 / 4_294_967_296.0;
        (x + self.at[k] + step * part, 1.0 + step * LEANS as f32)
    }
}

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
    leans: Leans,
    bite: f32,
    /// Pitch Bend, in semitones.
    bend: f32,
    /// Where a slide has the notes, in semitones.
    slide: f32,
    count: u32,
    table: Option<Arc<FrameTable>>,
    /// Where POSITION is set, and where it is on its way there; NaN: nowhere yet.
    position: f32,
    now: f32,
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
            leans: Leans {
                by: 0.0,
                ahead: false,
                at: Box::new([0.0; LEANS + 1]),
            },
            bite: 0.0,
            bend: 0.0,
            slide: 0.0,
            count: 0,
            table: None,
            position: 0.0,
            now: f32::NAN,
        }
    }

    /// App thread: the wavetable of [`TABLE`]; without one that wave is a sine.
    pub fn set_table(&mut self, table: Option<Arc<FrameTable>>) {
        self.table = table;
    }

    /// Its pitch against what it bends: RATIO and FINE.
    pub(crate) fn against(&self) -> f64 {
        f64::from(self.ratio) * f64::from(cents(self.fine) / 1200.0).exp2()
    }

    /// The next `frames` frames' worth of the tone for voices that keep its phases themselves, read at `high` Hz.
    pub(crate) fn patch(&mut self, frames: usize, high: f32) -> Patch<'_> {
        self.now = match self.now.is_nan() {
            true => self.position,
            // A turned POSITION goes there within some 10 ms.
            false => {
                let way = 1.0 - (-(frames as f32) / (0.004 * self.sample_rate)).exp();
                self.now + (self.position - self.now) * way
            }
        };
        self.leans.set(self.wave, self.feedback);
        let (drive, back) = edge(self.bite);
        let table = (self.table.as_deref()).filter(|_| self.wave == TABLE);
        Patch {
            wave: if self.wave == TABLE { 0 } else { self.wave },
            leans: &self.leans,
            table: table.map(|t| (t, t.spot(self.now))),
            room: 2.0 * TOP_HZ.min(0.45 * self.sample_rate) / high,
            bite: self.bite,
            drive,
            back,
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
        let (ratio, heard) = (self.ratio, self.heard);
        let slip = (-1.0 / (SLIP_S * high)).exp();
        let mut voices = std::mem::replace(&mut self.voices, [IDLE; MAX_VOICES]);
        let patch = self.patch(frames, high);
        for (slot, voice) in voices.iter_mut().enumerate() {
            let Some(out) = buf.get_mut(slot * part..(slot + 1) * part) else {
                break;
            };
            if voice.key < 0 {
                continue;
            }
            let heard = heard.checked_shr(voice.key as u32).unwrap_or(0) & 1 == 1;
            if !voice.down && !heard {
                voice.after = voice.after.saturating_add(frames as u32);
                if voice.after > last {
                    *voice = IDLE;
                    continue;
                }
            }
            keys[slot] = voice.key;
            let hz = 440.0 * ((f32::from(voice.key) - 69.0 + tune) / 12.0).exp2() * ratio;
            let step = (hz / high).min(0.45);
            // Whole numbers: at sixteen times the rate, a fraction's roundings would put it out of tune.
            let turn = (f64::from(step) * 4_294_967_296.0) as u32;
            for v in out {
                let new = patch.read(voice.phase, step, &mut voice.noise);
                if voice.slip.is_nan() {
                    voice.slip = voice.was - new;
                }
                voice.slip *= slip;
                *v = new + voice.slip;
                voice.phase = voice.phase.wrapping_add(turn);
                voice.was = *v;
            }
        }
        self.voices = voices;
        keys
    }
}

impl Instrument for FmTone {
    fn set_parameter(&mut self, index: usize, value: f32) {
        match index {
            WAVE => self.wave = entry(value, WAVES.len() + 1),
            POSITION => self.position = value,
            RATIO => self.ratio = RATIOS[entry(value, RATIOS.len())].1,
            FINE => self.fine = value,
            FEEDBACK => self.feedback = value,
            BITE => self.bite = value,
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
        // It starts from the same place with every hit, or no two would sound alike (owner, 30.12.). What it gave out last
        // is let go of within a few milliseconds, or the start would be heard as a click.
        let on = old.key >= 0
            && (old.down || self.heard.checked_shr(old.key as u32).unwrap_or(0) & 1 == 1);
        self.voices[slot] = Voice {
            key,
            down: true,
            age: count,
            was: old.was,
            slip: if on { f32::NAN } else { 0.0 },
            ..IDLE
        };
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
pub struct FmToneModule {
    link: Arc<FmLink>,
    place: [f32; 1],
}

impl FmToneModule {
    pub fn new(link: Arc<FmLink>) -> Self {
        Self { link, place: [0.0] }
    }

    /// App thread: the link of a new tone, for the carrier too.
    pub fn link(sample_rate: f32, max_block: usize, table: Option<Arc<FrameTable>>) -> Arc<FmLink> {
        let mut tone = FmTone::new(sample_rate);
        tone.set_table(table);
        FmLink::new(Modulator::Tone(Box::new(tone)), max_block)
    }

    fn with(&self, f: impl FnOnce(&mut dyn Instrument)) {
        if let Ok(mut modulator) = self.link.modulator.lock() {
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
            HOLD => fm_mod::HOLD,
            SUSTAIN => fm_mod::FLOOR,
            BEND_UP => fm_mod::BEND_UP,
            BEND_DOWN => fm_mod::BEND_DOWN,
            TYPE => fm_mod::RING,
            BITE => {
                self.with(|tone| tone.set_parameter(index, value));
                fm_mod::BITE
            }
            _ => return self.with(|tone| tone.set_parameter(index, value)),
        };
        self.link.set(own, value);
    }

    // Its keys come from what it bends ([`Toned`]): only that one hears a clip's notes, and behind the same note effects.
    fn note_on(&mut self, _: u8, _: f32, _: f32) {}

    fn note_off(&mut self, _: u8) {}

    fn all_notes_off(&mut self) {}

    fn reset(&mut self) {}

    fn process(&mut self, _: &mut [f32], _: &mut [f32], _: ProcessContext) {
        self.place = [self.link.place()];
    }

    /// Where the newest note is in the amount's envelope.
    fn analysis(&self) -> &[f32] {
        &self.place
    }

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
            tone.set_parameter(WAVE, wave as f32 / WAVES.len() as f32);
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
            tone.set_parameter(WAVE, w as f32 / WAVES.len() as f32);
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
    fn the_quick_sine_is_a_sine() {
        for k in -3000..3000 {
            let x = k as f32 / 1000.0;
            let ((s, c), (a, b)) = (quick_sin_cos(x), (TAU * x).sin_cos());
            assert!(
                (s - a).abs() < 2e-5 && (c - b).abs() < 2e-5,
                "{x}: {s} {a}, {c} {b}"
            );
        }
    }

    /// BITE gives what is bent edges, not loudness, and at nothing does nothing.
    #[test]
    fn bite_is_bright_and_not_loud() {
        use crate::wavetable_osc::WavetableOsc;
        let heard = |bite: f32| {
            let link = FmToneModule::link(48_000.0, 512, None);
            let mut tone = FmToneModule::new(link.clone());
            for (k, v) in [
                (AMOUNT, 0.2),
                (BITE, bite),
                (DECAY, 1.0),
                (ALIAS, 0.5),
                (RATIO, 0.5),
            ] {
                tone.set_parameter(k, v);
            }
            let mut osc = Toned::new(
                Box::new(WavetableOsc::new(48_000.0).with_fm(link.clone())),
                link,
            );
            osc.note_on(40, 1.0, 0.5);
            let (mut l, mut r) = ([0.0; 24_000], [0.0; 24_000]);
            let context = ProcessContext {
                sample_rate: 48_000.0,
                tempo_bpm: 120.0,
                start_beat: 0.0,
                playing: false,
            };
            osc.process(&mut l, &mut r, context);
            let (mut low, mut high, mut all) = (0.0, 0.0, 0.0);
            for x in &l[4_000..] {
                low += 0.35 * (x - low);
                high += (x - low).powi(2);
                all += x * x;
            }
            ((high / all).sqrt(), (all / 20_000.0_f32).sqrt())
        };
        let [none, half, full] = [0.0, 0.5, 1.0].map(heard);
        assert!(
            half.0 > 1.2 * none.0 && full.0 > 1.8 * none.0,
            "{none:?} {half:?} {full:?}"
        );
        for some in [half, full] {
            assert!((some.1 / none.1 - 1.0).abs() < 0.3, "{none:?} {some:?}");
        }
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

/// Every hit is the same one, however it is played, and the tone is tied to the voice it bends (owner, 30.12.: "startet der FM
/// Mod wirklich immer neu mit der richtigen Phase").
#[cfg(test)]
mod hits {
    use super::*;
    use crate::wavetable_osc::{self as w, WavetableOsc};

    const SR: f32 = 48_000.0;
    const CONTEXT: ProcessContext = ProcessContext {
        sample_rate: SR,
        tempo_bpm: 120.0,
        start_beat: 0.0,
        playing: false,
    };

    fn bent(tone: &[(usize, f32)], osc: &[(usize, f32)], table: Option<Arc<FrameTable>>) -> Toned {
        let link = FmToneModule::link(SR, 512, table);
        let mut module = FmToneModule::new(link.clone());
        let common = [
            (0, 1.0),
            (AMOUNT, 0.4),
            (RATIO, 15.0 / 26.0),
            (SUSTAIN, 1.0),
            (ALIAS, 0.25),
        ];
        for &(k, v) in common.iter().chain(tone) {
            module.set_parameter(k, v);
        }
        let mut inner = WavetableOsc::new(SR).with_fm(link.clone());
        osc.iter().for_each(|&(k, v)| inner.set_parameter(k, v));
        Toned::new(Box::new(inner), link)
    }

    fn play(osc: &mut Toned, frames: usize) -> Vec<f32> {
        let (mut l, mut r) = (vec![0.0; frames], vec![0.0; frames]);
        for (l, r) in l.chunks_mut(200).zip(r.chunks_mut(200)) {
            osc.process(l, r, CONTEXT);
        }
        assert!(l.iter().all(|v| v.is_finite() && v.abs() < 4.0));
        l
    }

    /// The loudest difference of two hits after the last one's end is gone, against the hit, in dB.
    fn apart(a: &[f32], b: &[f32]) -> f32 {
        let from = 400;
        let sum = |f: &dyn Fn(usize) -> f32| (from..a.len()).map(|i| f(i).powi(2)).sum::<f32>();
        10.0 * (sum(&|i| a[i] - b[i]) / sum(&|i| a[i])).log10()
    }

    #[test]
    fn every_hit_sounds_the_same_in_every_way_of_playing() {
        for (name, play_mode, unison) in [
            ("POLY", 0.0, 0.0),
            ("MONO", 0.5, 0.0),
            ("MONO of 7", 0.5, 6.0 / 7.0),
        ] {
            for kind in [0.0, 1.0] {
                let mut osc = bent(
                    &[(TYPE, kind), (WAVE, 0.25)],
                    &[(w::PLAY, play_mode), (w::UNISON, unison), (w::RELEASE, 0.2)],
                    None,
                );
                let hits: Vec<Vec<f32>> = (0..4)
                    .map(|_| {
                        osc.note_on(45, 1.0, 0.5);
                        let hit = play(&mut osc, 4_800);
                        // Struck again while it is held: what overlaps in a clip.
                        if play_mode == 0.0 {
                            osc.note_off(45);
                        }
                        play(&mut osc, 733);
                        hit
                    })
                    .collect();
                for hit in &hits[1..] {
                    let off = apart(&hits[0], hit);
                    assert!(off < -50.0, "{name}, kind {kind}: {off} dB");
                }
            }
        }
    }

    /// FINE of the osc moves the note, not the colour: the tone goes with it.
    #[test]
    fn a_held_note_keeps_its_colour_when_the_osc_is_out_of_tune() {
        for detune in [w::FINE, w::SEMI] {
            let mut osc = bent(&[], &[(detune, 0.55)], None);
            osc.note_on(45, 1.0, 0.5);
            play(&mut osc, 9_600);
            // Cycles far apart, laid over each other at the best place.
            let (a, b) = (play(&mut osc, 2_400), {
                play(&mut osc, 48_000);
                play(&mut osc, 4_800)
            });
            let best = (0..1_000)
                .map(|k| {
                    let d: f32 = a.iter().zip(&b[k..]).map(|(a, b)| (a - b).powi(2)).sum();
                    d / a.iter().map(|v| v * v).sum::<f32>()
                })
                .fold(f32::MAX, f32::min);
            assert!(best < 0.01, "{best}");
        }
    }

    /// A wavetable bends as far as a sine does, and its POSITION is heard.
    #[test]
    fn a_wavetable_is_a_tone_and_position_moves_it() {
        let table = w::table(w::BASIC_TABLE);
        let heard = |set: &[(usize, f32)]| {
            let mut osc = bent(set, &[], Some(table.clone()));
            osc.note_on(45, 1.0, 0.5);
            play(&mut osc, 9_600)
        };
        let sine = heard(&[(WAVE, 0.0)]);
        let table = |at: f32| heard(&[(WAVE, 1.0), (POSITION, at)]);
        assert!(apart(&sine, &table(0.0)) < -30.0);
        assert!(apart(&sine, &table(0.5)) > -15.0);
        assert!(apart(&table(0.5), &table(1.0)) > -15.0);
    }

    /// HOLD keeps the amount up, SUSTAIN is where it stays, and at nothing the osc is plain.
    #[test]
    fn the_amount_holds_and_falls_to_its_sustain() {
        let plain = {
            let mut osc = bent(&[(AMOUNT, 0.0)], &[], None);
            osc.note_on(45, 1.0, 0.5);
            play(&mut osc, 30_000)
        };
        let far = |set: &[(usize, f32)], part: std::ops::Range<usize>| {
            let mut osc = bent(set, &[], None);
            osc.note_on(45, 1.0, 0.5);
            let out = play(&mut osc, 30_000);
            apart(&plain[part.clone()], &out[part])
        };
        let short = [(DECAY, 0.4), (SUSTAIN, 0.0)];
        assert!(far(&short, 20_000..28_000) < -35.0);
        let held = [short[0], short[1], (HOLD, 0.75)];
        assert!(far(&held, 20_000..28_000) > -10.0);
        assert!(far(&[short[0], (SUSTAIN, 0.5)], 20_000..28_000) > -10.0);
    }
}

#[cfg(test)]
mod speed {
    use super::*;
    use crate::wavetable_osc::{self as w, WavetableOsc};

    /// What FM costs: `cargo test --release -p honeydew-audio --lib fm_speed -- --ignored --nocapture`.
    #[test]
    #[ignore = "a measurement"]
    fn fm_speed() {
        for (unison, feedback, bite) in [(0.0, 0.0, 0.0), (0.0, 0.5, 0.4), (3.0 / 7.0, 0.5, 0.4)] {
            for alias in 0..5 {
                let link = FmToneModule::link(48_000.0, 512, None);
                let module = FmToneModule::new(link.clone());
                let mut set = FmToneModule::new(link.clone());
                for (k, v) in [
                    (0, 1.0),
                    (AMOUNT, 0.6),
                    (FEEDBACK, feedback),
                    (RATIO, 0.6),
                    (DECAY, 1.0),
                    (BITE, bite),
                ] {
                    set.set_parameter(k, v);
                }
                set.set_parameter(ALIAS, alias as f32 / 4.0);
                drop(module);
                let mut osc = WavetableOsc::new(48_000.0).with_fm(link.clone());
                osc.set_parameter(w::UNISON, unison);
                let mut osc = Toned::new(Box::new(osc), link);
                for key in [45, 52, 57, 64] {
                    osc.note_on(key, 1.0, 0.5);
                }
                let (mut l, mut r) = ([0.0; 256], [0.0; 256]);
                let start = std::time::Instant::now();
                for _ in 0..(48_000 / 256) {
                    osc.process(
                        &mut l,
                        &mut r,
                        ProcessContext {
                            sample_rate: 48_000.0,
                            tempo_bpm: 120.0,
                            start_beat: 0.0,
                            playing: false,
                        },
                    );
                }
                let share = 100.0 * start.elapsed().as_secs_f64();
                println!(
                    "unison {unison:.1} feedback {feedback} alias {alias}: {share:.2} % of real time"
                );
            }
        }
    }
}
