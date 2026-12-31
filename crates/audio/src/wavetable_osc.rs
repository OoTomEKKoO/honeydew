//! The Wavetable Osc: one wavetable with a position (Serum style), unison, two warp slots, phase and phase random.
//!
//! It is the first module of the modular rack (ROADMAP section A). It is a plain [`Instrument`], so it sits in a rack
//! like every other one and sums into the running buffer; the lane bus ([`crate::voice_bus`]) comes with the Mod
//! module. Everything the audio thread touches is allocated at construction: 16 voices of 8 unison phases each.
//!
//! - **Tables.** The 12 built-in tables are built once per process on the app thread ([`table`]), the first time an
//!   oscillator is constructed (about 35 MB in all; a lazy per-table build needs a hook on the app side and is a
//!   later step). [`Instrument::set_parameter`] only takes an `Arc` clone of a built table: no allocation, no lock.
//! - **Phase.** A new note starts every unison phase at `Phase` (0…360°) plus its own fixed place ([`STARTS`]) plus
//!   `Rand` × a random turn. With `Rand` at 0 every note starts alike, always (the owner's rule). Under the MOD bar's FM all
//!   unison voices start at one place, so that the hit stays a hit.
//! - **Warp.** Two slots, each `Off`, `Sync`, `Bend +`, `Bend -` or `PWM`, applied in order to the read phase. They run
//!   on the phase after the band-limited table level is chosen, so strong warps can alias a little (Serum has the
//!   same trade-off in its cheap modes).
//! - **Bent partials.** `Pull`, `Shift` and `Smear` move the partials themselves ([`crate::wavetable::Bent`]): the osc
//!   keeps a small table of its own that is written anew while they or the position move.

use std::sync::{Arc, OnceLock};

use crate::ProcessContext;
use crate::fm_mod::{AmountEnv, EnvRates, MAX_RATE, RING_GAIN, driven, soft};
use crate::fm_tone::{Hiss, Patch};
use crate::halfband::{HalfBand, down_all, up_all};
use crate::instrument::Instrument;
use crate::wavetable::{Bent, FrameTable, near_log2};
use crate::wavetable_factory;

/// The module's type id (the fork's ids run from 1005: Modulator, Snake, MSEG).
pub const WAVETABLE_OSC: u16 = 1011;

/// Params: Enable, Level, Pan, Table, Position, Oct, Semi, Fine, Phase, Rand, Unison, Detune, Blend, Spread, then
/// warp 1 mode and amount and warp 2 mode and amount, then the envelope of the level: Attack, Decay, Sustain, Release.
pub const PARAMS: usize = 32;
pub const ENABLE: usize = 0;
pub const LEVEL: usize = 1;
pub const PAN: usize = 2;
pub const TABLE: usize = 3;
pub const POSITION: usize = 4;
pub const OCT: usize = 5;
pub const SEMI: usize = 6;
pub const FINE: usize = 7;
pub const PHASE: usize = 8;
pub const RAND: usize = 9;
pub const UNISON: usize = 10;
pub const DETUNE: usize = 11;
pub const BLEND: usize = 12;
pub const SPREAD: usize = 13;
pub const WARP1_MODE: usize = 14;
pub const WARP1_AMOUNT: usize = 15;
pub const WARP2_MODE: usize = 16;
pub const WARP2_AMOUNT: usize = 17;
pub const ATTACK: usize = 18;
pub const DECAY: usize = 19;
pub const SUSTAIN: usize = 20;
pub const RELEASE: usize = 21;
/// The skew of the attack, the decay and the release (0.5 is straight, see [`skew_exponent`]).
pub const ATTACK_SKEW: usize = 22;
pub const DECAY_SKEW: usize = 23;
pub const RELEASE_SKEW: usize = 24;
/// How keys share the voices ([`PLAY_MODES`]), the time from one pitch to the next, the intervals of the unison voices
/// ([`STACKS`]), a sine an octave below, and how far the pitch of a voice wanders by itself.
pub const PLAY: usize = 25;
pub const GLIDE: usize = 26;
pub const STACK: usize = 27;
pub const SUB: usize = 28;
pub const DRIFT: usize = 29;
/// How long the envelope stays at its top ([`hold_seconds`]).
pub const HOLD: usize = 30;
/// How far apart the unison voices stand in the table and in the warps.
pub const VARY: usize = 31;

/// How far VARY at full takes the outermost voices from the middle, in the table and in a warp's amount.
const VARY_POSITION: f32 = 0.25;
const VARY_WARP: f32 = 0.2;

/// Where each unison voice starts in its cycle, for 1 to 8 voices. They must not all start at one place (that is a loud
/// click) nor evenly spread (that takes the fundamental away): with these the first overtones add up as if by chance, left,
/// right and in the middle.
const STARTS: [&[f32]; MAX_UNISON] = [
    &[0.0],
    &[0.955, 0.0],
    &[0.955, 0.0, 0.321],
    &[0.548, 0.375, 0.0, 0.3],
    &[0.257, 0.96, 0.0, 0.819, 0.346],
    &[0.023, 0.348, 0.873, 0.0, 0.618, 0.056],
    &[0.986, 0.856, 0.305, 0.0, 0.232, 0.821, 0.231],
    &[0.409, 0.542, 0.176, 0.417, 0.0, 0.741, 0.539, 0.492],
];

/// How long the last note of MONO takes to make way for the next (s).
const CUT_SECONDS: f32 = 0.003;

/// The seconds a HOLD knob at `v` stands for: none at 0, else as [`envelope_seconds`].
pub fn hold_seconds(v: f32) -> f32 {
    match v > 0.0 {
        true => envelope_seconds(v),
        false => 0.0,
    }
}
/// HOLD's start: 10 ms, as long as a hit takes to be one.
pub const HOLD_DEFAULT: f32 = 0.270_34;

/// A module saved with its first `saved` params: what it had none of yet stays as it sounded.
pub fn upgrade(params: &mut [f32], saved: usize) {
    if saved <= HOLD
        && let Some(hold) = params.get_mut(HOLD)
    {
        *hold = 0.0;
    }
}

/// Poly: every key a voice. Mono: one voice, each key starts the envelope again. Legato: one voice, a key played while
/// another is held only moves the pitch.
pub const PLAY_MODES: [&str; 3] = ["POLY", "MONO", "LEGATO"];
/// What the unison voices play: all the key, or every other one an octave up or down, or fifths and octaves.
pub const STACKS: [&str; 4] = ["OFF", "OCT +", "OCT -", "FIFTH"];

/// The seconds a Glide of `v` takes from key to key (none at 0): 5 ms to 2 s.
pub fn glide_seconds(v: f32) -> f32 {
    if v <= 0.0 {
        0.0
    } else {
        0.005 * 400.0_f32.powf(v.min(1.0))
    }
}

/// The semitones unison voice `u` of `unison` stands off the key with stack `stack`: counted from the middle outwards, so
/// that the loudest voice always plays the key itself.
pub fn stack_semitones(stack: usize, unison: usize, u: usize) -> f32 {
    let off = (2 * u).abs_diff(unison.saturating_sub(1));
    let upper = usize::from(2 * u + 1 > unison);
    let rank = (off + upper).saturating_sub(1);
    match stack {
        1 if rank % 2 == 1 => 12.0,
        2 if rank % 2 == 1 => -12.0,
        3 => [0.0, 7.0, 12.0][rank % 3],
        _ => 0.0,
    }
}

/// The defaults, normalized: level 70 %, centre, `Basic Shapes`, position 0, no transpose, phase 0, random 0 % (the same phase on every note), one voice,
/// detune 25 %, blend 75 %, spread 50 %, both warps off, an envelope of 1 ms attack, 10 ms hold, 0.9 s decay (to a sustain
/// of 100 %, so it does nothing) and 60 ms release.
pub const DEFAULTS: [f32; PARAMS] = [
    1.0,
    0.7,
    0.5,
    table_value(BASIC_TABLE),
    0.0,
    0.5,
    0.5,
    0.5,
    0.0,
    0.0,
    0.0,
    0.25,
    0.75,
    0.5,
    0.0,
    0.0,
    0.0,
    0.0,
    0.0,
    0.8,
    1.0,
    0.48,
    0.5,
    0.5,
    0.5,
    0.0,
    0.0,
    0.0,
    0.0,
    0.0,
    HOLD_DEFAULT,
    0.0,
];

/// The exponent of a stage's curve for a skew knob `s` (0…1): 0.5 is 1 (a straight stage), 0 is 1/4, 1 is 4.
pub fn skew_exponent(s: f32) -> f32 {
    4.0_f32.powf(2.0 * s.clamp(0.0, 1.0) - 1.0)
}

/// A stage that rises, `x` (0…1) of the way through: slow at first with a skew above one half, quick at first below it.
pub fn rise(x: f32, skew: f32) -> f32 {
    let x = x.clamp(0.0, 1.0);
    // Straight, as it mostly is, and asked for with every sample.
    match skew == 0.5 {
        true => x,
        false => x.powf(skew_exponent(skew)),
    }
}

/// A stage that falls, `x` (1 at its start, 0 at its end) of the way left: quick at first with a skew above one half.
pub fn fall(x: f32, skew: f32) -> f32 {
    let x = x.clamp(0.0, 1.0);
    match skew == 0.5 {
        true => x,
        false => x.powf(1.0 / skew_exponent(skew)),
    }
}

/// The level of an envelope whose linear state is `env`, with its stage's skew: `attacking` rises with the attack's skew,
/// a held key falls to `sustain` with the decay's, a released key falls from `released_from` (the state when the key
/// went up, 0 if unknown) with the release's. `skews` are the attack's, decay's and release's.
pub fn shaped_level(
    env: f32,
    attacking: bool,
    gate: bool,
    released_from: f32,
    sustain: f32,
    skews: [f32; 3],
) -> f32 {
    if !gate {
        return if released_from > 0.0 {
            released_from * fall(env / released_from, skews[2])
        } else {
            env
        };
    }
    if attacking {
        return rise(env, skews[0]);
    }
    if sustain >= 1.0 || env <= sustain {
        return env;
    }
    sustain + (1.0 - sustain) * fall((env - sustain) / (1.0 - sustain), skews[1])
}

/// Where an envelope of [`shaped_level`]'s kind is, for the light in its window: whole numbers are its stages (rise, hold,
/// fall, held, release), the rest how far it is in the stage; 0 while it rests. `kept`: how much of its hold is left.
pub fn envelope_place(
    env: f32,
    (attacking, gate): (bool, bool),
    kept: f32,
    released_from: f32,
    sustain: f32,
) -> f32 {
    if !gate {
        return match env > 1e-4 {
            true => 4.0 + (1.0 - env / released_from.max(env)).clamp(0.0, 0.999),
            false => 0.0,
        };
    }
    if attacking {
        return env.clamp(1e-4, 0.999);
    }
    if kept > 0.0 {
        return 1.0 + (1.0 - kept).clamp(0.0, 0.999);
    }
    let left = ((env - sustain) / (1.0 - sustain).max(1e-4)).max(1e-6);
    let t = -left.ln() / 4.6;
    match t < 1.0 {
        true => 2.0 + t.max(0.0),
        // Held, the light goes on slowly and stays short of the end.
        false => 3.0 + (0.8 * (t - 1.0) / 2.0).min(0.8),
    }
}

/// The time of an envelope knob `v` (0…1) in seconds: 1 ms to 5 s on an exponential scale (the knobs' display reads the
/// same law, `Display::exp(1, 5000)` in milliseconds).
pub fn envelope_seconds(v: f32) -> f32 {
    0.001 * 5000.0_f32.powf(v.clamp(0.0, 1.0))
}

/// The warp modes a song can hold: a mode is kept as its place in this list from 0 to 1.
///
/// The list once had nine modes, then seventeen. Each time new ones went between those that were there, so every old song still
/// names the mode it named. [`WARPS_OFFERED`] are the ones to choose from; the others are for the songs that use them, and a
/// place nobody has taken yet is `Off`.
pub const WARP_MODES: [&str; 33] = [
    "Off", "Stutter", "Mirror", "Shuffle", "Sync", "Fold", "Vowel", "Odd", "Bend", "Boost",
    "Bend 2x", "Pull", "Bend -", "Shift", "Steps", "Smear", "PWM", "Off", "PWM Wide", "Off",
    "Pinch", "Off", "PM 3x", "Off", "Stretch", "Off", "PM 5x", "Off", "PM", "Off", "PM 8x", "Off",
    "Twist",
];
/// The modes the card offers, in its list's order: each does something of its own (owner, 29.12.).
pub const WARPS_OFFERED: [usize; 16] = [
    0, 2, 4, 6, 8, 16, 14, 28, STUTTER, SHUFFLE, FOLD, ODD_EVEN, BOOST, PULL, SHIFT, SMEAR,
];
/// These bend the partials before the table is read: they are pulled apart, moved up, or smeared into one another.
const PULL: usize = 11;
const SHIFT: usize = 13;
const SMEAR: usize = 15;
const STUTTER: usize = 1;
const SHUFFLE: usize = 3;
/// This one, [`ODD_EVEN`] and [`BOOST`] bend what is read, not where: [`Late`].
const FOLD: usize = 5;
const ODD_EVEN: usize = 7;
const BOOST: usize = 9;

/// What the two warp slots of a module with `params` do to the partials: [`crate::wavetable::Bent`]'s kind and amount.
pub fn partials(params: &[f32]) -> [(usize, f32); 2] {
    let at = |index: usize| params.get(index).copied().unwrap_or(0.0);
    [(WARP1_MODE, WARP1_AMOUNT), (WARP2_MODE, WARP2_AMOUNT)].map(|(mode, amount)| {
        let kind = match item(at(mode), WARP_MODES.len()) {
            PULL => crate::wavetable::PULL,
            SHIFT => crate::wavetable::SHIFT,
            SMEAR => crate::wavetable::SMEAR,
            _ => return (0, 0.0),
        };
        (kind, at(amount))
    })
}
/// Where SHUFFLE takes each eighth of the cycle from. The first and the last stay, so the wave stays closed.
const SHUFFLED: [f32; 8] = [0.0, 5.0, 3.0, 1.0, 6.0, 4.0, 2.0, 7.0];
/// The most unison voices.
pub const MAX_UNISON: usize = 8;
/// The most notes at once.
pub const MAX_VOICES: usize = 16;
/// The widest detune (full knob), in semitones.
const DETUNE_SEMITONES: f32 = 1.0;
/// One-pole smoothing per sample of the wavetable position (about 4 ms at 44.1 kHz, as the GM Synth's): a knob dragged
/// fast glides to its new position instead of switching the wave in one sample, which clicks and zippers.
const POSITION_SMOOTHING: f32 = 0.005;

/// The older built-in tables. They are no longer offered, and songs that use one still play it.
const OLD_TABLES: usize = wavetable_factory::NAMES.len();
/// The Table param's items: the old tables at every other place, where songs hold them (they had this menu alone), then
/// [`BASIC_TABLE`] and [`CUSTOM_TABLE`].
pub const TABLE_ITEMS: usize = 2 * OLD_TABLES + 1;
/// The item `Basic Shapes`, the one standard table.
pub const BASIC_TABLE: usize = TABLE_ITEMS - 2;
/// The item `Custom`: the table of the file the module took (the GM Synth's way: the app registers the table and hands it
/// over with [`WavetableOsc::set_custom_table`]).
pub const CUSTOM_TABLE: usize = TABLE_ITEMS - 1;

/// The built tables: the old ones, then `Basic Shapes`.
static BUILT: [OnceLock<Arc<FrameTable>>; OLD_TABLES + 1] =
    [const { OnceLock::new() }; OLD_TABLES + 1];

/// The Table param's value of `item`.
pub const fn table_value(item: usize) -> f32 {
    item as f32 / (TABLE_ITEMS - 1) as f32
}

/// The item the Table param's `value` names.
pub fn table_item(value: f32) -> usize {
    item(value, TABLE_ITEMS)
}

/// Where the built-in table of `item` stands in [`BUILT`] (`Custom` has none and reads as `Basic Shapes`).
const fn place(item: usize) -> usize {
    if item >= BASIC_TABLE {
        OLD_TABLES
    } else {
        item / 2
    }
}

/// The name of the built-in table of `item`.
pub const fn table_name(item: usize) -> &'static str {
    match place(item) {
        OLD_TABLES => wavetable_factory::BASIC,
        old => wavetable_factory::NAMES[old],
    }
}

/// App thread: the built-in table of `item`, building it on first use.
pub fn table(item: usize) -> Arc<FrameTable> {
    let at = place(item);
    Arc::clone(BUILT[at].get_or_init(|| {
        let cycles = wavetable_factory::cycles(at).unwrap_or_else(wavetable_factory::basic_shapes);
        Arc::new(FrameTable::from_cycles(&cycles).expect("a built-in table builds"))
    }))
}

/// Any thread: the table of `item` if it is built; never builds, allocates or blocks.
fn built(item: usize) -> Option<Arc<FrameTable>> {
    BUILT.get(place(item))?.get().cloned()
}

/// The menu item of a normalized `value` among `count` items.
fn item(value: f32, count: usize) -> usize {
    ((value.clamp(0.0, 1.0) * (count - 1) as f32).round() as usize).min(count - 1)
}

/// Where unison voice `u` of `unison` stands from -1 (the lowest) to 1 (the highest); one voice stands in the middle.
pub fn unison_place(unison: usize, u: usize) -> f32 {
    if unison <= 1 {
        0.0
    } else {
        (u as f32 / (unison - 1) as f32) * 2.0 - 1.0
    }
}

/// The level of unison voice `u` of `unison` before the common normalising: 1 for the voice in the middle, and for the
/// outer ones `blend` (0…1). With an even count there is no voice in the middle: the two nearest to it are the full
/// ones (else two voices would have no level at Blend 0 and four would sound unlike three).
pub fn unison_weight(unison: usize, u: usize, blend: f32) -> f32 {
    let x = unison_place(unison, u).abs();
    let inner = if unison.is_multiple_of(2) && unison > 1 {
        1.0 / (unison - 1) as f32
    } else {
        0.0
    };
    let centre = if inner >= 1.0 {
        1.0
    } else {
        1.0 - ((x - inner) / (1.0 - inner)).max(0.0)
    };
    centre + (1.0 - centre) * blend
}

/// A warp mode applied to a phase `p` in 0…1 with `amount` in 0…1; returns a phase in 0…1.
///
/// Low amounts are as they always were; from the middle on it goes much further than it did (owner, 29.12.), so `far` is
/// close to nothing in the lower half.
pub fn warp(mode: usize, p: f32, amount: f32) -> f32 {
    let far = amount * amount * amount;
    let q = match mode {
        // Hard sync: a slave that runs 1…16 times as fast.
        4 => p * (1.0 + amount * 7.0 + far * 8.0),
        // Bend: the cycle is squeezed towards its start (+) or its end (-).
        8 => p.powf(1.0 + amount * 3.0 + far * 8.0),
        12 => 1.0 - (1.0 - p).powf(1.0 + amount * 3.0 + far * 8.0),
        // Pulse width: the first part of the cycle plays the first half of the table, narrowed.
        16 => {
            let duty = (0.5 - 0.45 * amount - 0.035 * far).max(0.015);
            if p < duty {
                0.5 * p / duty
            } else {
                0.5 + 0.5 * (p - duty) / (1.0 - duty)
            }
        }
        // Pinch: the cycle is squeezed towards both its start and its end (the middle is stretched); Stretch is the
        // opposite. Both start at 0 and end at 1, so the wave stays closed (no click at the turn of the cycle).
        20 | 24 => {
            let k = 1.0 + amount * 3.0 + far * 8.0;
            let k = if mode == 20 { k } else { 1.0 / k };
            if p < 0.5 {
                0.5 * (2.0 * p).powf(k)
            } else {
                1.0 - 0.5 * (2.0 * (1.0 - p)).powf(k)
            }
        }
        // Phase Mod (one turn of a sine on the phase) and Twist (two turns): the table is read back and forth a
        // little, as FM does. The sine is 0 at both ends of the cycle, so the wave stays closed.
        28 => p + (amount * 0.12 + far * 0.45) * (std::f32::consts::TAU * p).sin(),
        32 => p + (amount * 0.07 + far * 0.3) * (2.0 * std::f32::consts::TAU * p).sin(),
        // The same with three, five and eight turns: brighter, bell-like.
        22 => p + (amount * 0.08 + far * 0.25) * (3.0 * std::f32::consts::TAU * p).sin(),
        26 => p + (amount * 0.06 + far * 0.2) * (5.0 * std::f32::consts::TAU * p).sin(),
        30 => p + (amount * 0.04 + far * 0.15) * (8.0 * std::f32::consts::TAU * p).sin(),
        // Mirror: the cycle is read to its end and back again, the way back growing to half of the time.
        2 => {
            let turn = 1.0 - 0.5 * amount;
            if p < turn {
                (p / turn).min(0.999_999)
            } else {
                ((1.0 - p) / (1.0 - turn)).min(0.999_999)
            }
        }
        // Formant: the whole cycle in an ever shorter part of the time, then rest: a vowel that keeps its pitch.
        6 => (p / (1.0 - 0.85 * amount - 0.09 * far)).min(0.999_999),
        // Bend 2x: Bend + in either half of the cycle.
        10 => {
            let k = 1.0 + amount * 3.0 + far * 8.0;
            if p < 0.5 {
                0.5 * (2.0 * p).powf(k)
            } else {
                0.5 + 0.5 * (2.0 * p - 1.0).powf(k)
            }
        }
        // Steps: the cycle in ever fewer steps, from 256 down to 2, as an old digital synth reads it.
        14 if amount > 0.0 => {
            let steps = 2.0_f32.powf(8.0 - 6.0 * amount - far);
            (p * steps).floor() / steps
        }
        // The pulse width the other way: the first half of the table takes ever more of the time.
        18 => {
            let duty = 0.5 + 0.45 * amount + 0.035 * far;
            if p < duty {
                0.5 * p / duty
            } else {
                0.5 + 0.5 * (p - duty) / (1.0 - duty)
            }
        }
        // Stutter: each quarter of the cycle is said again and again in its own time, up to twelve times.
        STUTTER => {
            let times = 1.0 + 7.0 * amount + 4.0 * far;
            let part = (4.0 * p).floor();
            (part + ((4.0 * p - part) * times).fract()) / 4.0
        }
        // Shuffle: the eighths of the cycle leave their places for others.
        SHUFFLE => {
            let part = ((8.0 * p) as usize).min(7);
            p + amount * (SHUFFLED[part] - part as f32) / 8.0
        }
        _ => p,
    };
    q - q.floor()
}

/// What a warp slot does to the value read: FOLD, ODD/EVEN and BOOST.
#[derive(Clone, Copy)]
struct Late {
    /// How loud the odd and the even overtones are.
    halves: [f32; 2],
    /// How hard the wave is driven into the fold, how loud it comes back and how much of it there is.
    fold: [f32; 3],
    /// How far the quiet parts of the cycle come up to its loud ones, 0 … 1.
    boost: f32,
}

impl Late {
    const NONE: Self = Self {
        halves: [1.0; 2],
        fold: [1.0, 1.0, 0.0],
        boost: 0.0,
    };

    fn of(mode: usize, amount: f32) -> Self {
        match mode {
            // Up to the middle the even overtones go, a hollow sound; then the odd ones for the even: an octave up.
            ODD_EVEN => Self {
                halves: [(2.0 - 2.0 * amount).min(1.0), (1.0 - 2.0 * amount).abs()],
                ..Self::NONE
            },
            FOLD => {
                let drive = 1.0 + 9.0 * amount * amount;
                Self {
                    fold: [drive, 0.9 * drive.powf(-0.2), (6.0 * amount).min(1.0)],
                    ..Self::NONE
                }
            }
            // Quiet overtones come up and loud ones go down ([`FrameTable::lift`], before the value gets here), and so do
            // the parts of the cycle.
            BOOST => Self {
                boost: amount,
                ..Self::NONE
            },
            _ => Self::NONE,
        }
    }

    /// The value of `read` at `p`.
    fn read(slots: &[Self; 2], read: impl Fn(f32) -> f32, p: f32) -> f32 {
        let halves = [0, 1].map(|k| slots[0].halves[k] * slots[1].halves[k]);
        let mut y = read(p);
        if halves != [1.0; 2] {
            let other = read((p + 0.5).fract());
            y = 0.5 * (halves[0] * (y - other) + halves[1] * (y + other));
        }
        for much in slots.map(|s| s.boost) {
            if much > 0.0 {
                // A sine keeps its top, all below it is raised, and it is brought back to about the loudness it had.
                let k = 4.0 * much * much;
                let top = std::f32::consts::SQRT_2 * crate::wavetable::FRAME_RMS;
                y *= ((1.0 + k * top * top) / (1.0 + k * y * y)).sqrt() / (1.0 + 0.16 * much);
            }
        }
        for [drive, back, much] in slots.map(|s| s.fold) {
            if much > 0.0 {
                let folded = back * (drive * y * std::f32::consts::FRAC_PI_2).sin();
                y += (folded - y) * much;
            }
        }
        y
    }
}

/// How much of BOOST both warp slots of a module with `params` have.
pub fn boosts(params: &[f32]) -> [f32; 2] {
    let at = |index: usize| params.get(index).copied().unwrap_or(0.0);
    [(WARP1_MODE, WARP1_AMOUNT), (WARP2_MODE, WARP2_AMOUNT)].map(|(mode, amount)| {
        match item(at(mode), WARP_MODES.len()) == BOOST {
            true => at(amount),
            false => 0.0,
        }
    })
}

/// The value at `p` of the wave `read` (with BOOST's part in the overtones, [`FrameTable::outline_boosted`]) after both warp slots of a module with `params`, as the engine makes it: what the
/// card's picture shows.
pub fn warped(params: &[f32], read: impl Fn(f32) -> f32, p: f32) -> f32 {
    let at = |index: usize| params.get(index).copied().unwrap_or(0.0);
    let slots = [(WARP1_MODE, WARP1_AMOUNT), (WARP2_MODE, WARP2_AMOUNT)]
        .map(|(mode, amount)| (item(at(mode), WARP_MODES.len()), at(amount)));
    let p = slots.iter().fold(p, |p, s| warp(s.0, p, s.1));
    Late::read(&slots.map(|(mode, amount)| Late::of(mode, amount)), read, p)
}

#[derive(Clone, Copy)]
struct Voice {
    key: u8,
    velocity: f32,
    gate: bool,
    /// The envelope's state when the key went up (the release's skew bends from it).
    released_from: f32,
    /// The envelope is still rising to its peak (attack); afterwards it follows the sustain level (decay).
    attacking: bool,
    active: bool,
    /// It makes way for the next note of MONO.
    cut: bool,
    env: f32,
    /// Frames it still stays at its top.
    held: f32,
    /// The note's start order, to steal the oldest.
    age: u64,
    /// The wavetable position this voice reads now, gliding to the param's.
    position: f32,
    phase: [u32; MAX_UNISON],
    /// The pitch it has now in keys, on its way to `key`, and how far it goes per sample.
    note: f32,
    glide: f32,
    /// The sub's phase, and the pitch's own wandering in semitones: where it is and where it goes.
    sub: u32,
    drift: [f32; 2],
    /// The envelope of the FM Mod's amount (as `env` is the level's), the smoothed amount (negative: not set yet) and
    /// the oversampling factor the filter states below belong to.
    fm_env: AmountEnv,
    fm_amt: f32,
    fm_os: usize,
    /// The last offset each unison voice was read at.
    fm_last: [f32; MAX_UNISON],
    /// The MOD bar's tone: every unison voice has one of its own, tied to it.
    tone: [u32; MAX_UNISON],
    hiss: [Hiss; MAX_UNISON],
    /// Half-band stages of the oversampled FM read: the modulator's offset up, and the carrier's left and right signal back
    /// down.
    hb_up: [HalfBand; 4],
    hb_down: [[HalfBand; 4]; 2],
}

impl Voice {
    const IDLE: Self = Self {
        key: 0,
        velocity: 0.0,
        gate: false,
        released_from: 0.0,
        attacking: false,
        active: false,
        cut: false,
        env: 0.0,
        held: 0.0,
        age: 0,
        position: 0.0,
        phase: [0; MAX_UNISON],
        note: 0.0,
        glide: 0.0,
        sub: 0,
        drift: [0.0; 2],
        fm_env: AmountEnv::IDLE,
        fm_amt: -1.0,
        fm_os: 1,
        fm_last: [0.0; MAX_UNISON],
        tone: [0; MAX_UNISON],
        hiss: [Hiss::START; MAX_UNISON],
        hb_up: [HalfBand::new(); 4],
        hb_down: [[HalfBand::new(); 4]; 2],
    };
}

pub struct WavetableOsc {
    sample_rate: f32,
    params: [f32; PARAMS],
    /// The table being read; `None` for `Custom` without a file (silent) or a built-in one not built yet.
    table: Option<Arc<FrameTable>>,
    custom: Option<Arc<FrameTable>>,
    voices: [Voice; MAX_VOICES],
    counter: u64,
    /// The keys held, in the order they were played (for Mono and Legato), and the last key played (Glide starts there).
    held: [u8; HELD],
    held_count: usize,
    last_key: Option<u8>,
    last_sub: f32,
    rng: u32,
    bend: f32,
    /// The unison gains and warp amounts of the last block: each block ramps from them to its own, so a knob turned
    /// during playback never steps (a per-block step zippers).
    last_gain_l: [f32; MAX_UNISON],
    last_gain_r: [f32; MAX_UNISON],
    last_amount: [f32; 2],
    /// Whether a block has run: the first one has nothing to ramp from and starts on its own values.
    primed: bool,
    /// The FM Mod this osc is the carrier of (below it in the rack), and the buffer for its modulator's signal.
    fm: Option<Arc<crate::fm_mod::FmLink>>,
    fm_buf: Box<[f32]>,
    /// The block the engine rendered ahead when effects sit between the modulator and the Mod (mono).
    fm_pre: Box<[f32]>,
    /// The table as the bent partials have it.
    bent: Option<Box<Bent>>,
    /// Where the newest note is in the envelope, for the card's light.
    place: [f32; 1],
}

/// What a carrier hears of its modulator in one chunk: the signal per modulator voice (`buf`, voices × frames), the
/// key each of those voices plays (-1: none) and the Mod's settings.
struct FmIn<'a> {
    buf: &'a [f32],
    keys: [i16; MAX_VOICES],
    settings: crate::fm_mod::FmSettings,
    /// The MOD bar's tone, and its pitch against the voice it bends: each voice makes its own.
    tone: Option<(Patch<'a>, f64)>,
}

/// The keys Mono and Legato remember to fall back to.
const HELD: usize = 16;
/// How far a full Drift lets a voice's pitch wander, in semitones either way, and how long it takes it (seconds).
const DRIFT_SEMITONES: f32 = 0.18;
const DRIFT_SECONDS: f32 = 0.35;

/// The phase offset in cycles a full Amount gives at the modulator's peak (about 10 radians).
const FM_CYCLES: f32 = 1.6;

impl WavetableOsc {
    /// App thread: builds every built-in table that is not built yet (see the module docs).
    pub fn new(sample_rate: f32) -> Self {
        for item in (0..=BASIC_TABLE).step_by(2).chain([BASIC_TABLE]) {
            let _ = table(item);
        }
        Self {
            sample_rate: sample_rate.max(1.0),
            params: DEFAULTS,
            table: Some(table(BASIC_TABLE)),
            custom: None,
            voices: [Voice::IDLE; MAX_VOICES],
            counter: 0,
            held: [0; HELD],
            held_count: 0,
            last_key: None,
            last_sub: 0.0,
            rng: 0x9e37_79b9,
            bend: 0.0,
            last_gain_l: [0.0; MAX_UNISON],
            last_gain_r: [0.0; MAX_UNISON],
            last_amount: [0.0; 2],
            primed: false,
            fm: None,
            fm_buf: Box::default(),
            fm_pre: Box::default(),
            bent: Some(Box::new(Bent::new())),
            place: [0.0],
        }
    }

    /// App thread: makes this osc the carrier of the FM Mod `link` (the osc above the Mod is the modulator).
    pub fn with_fm(mut self, link: Arc<crate::fm_mod::FmLink>) -> Self {
        self.fm = Some(link.clone());
        self.fm_buf = vec![0.0; MAX_VOICES * crate::fm_mod::FM_CHUNK].into_boxed_slice();
        self.fm_pre = vec![0.0; link.capacity()].into_boxed_slice();
        self
    }

    /// Renders this osc as the modulator of an FM Mod: its voices' signal (unison mixed, before Level and Pan) goes to
    /// `buf` (voice `v`'s sample `i` at `v * frames + i`), its audible mix at `gain` into `left` and `right`. Returns the
    /// key each voice plays (-1 for a voice that is not sounding; a disabled osc is silent).
    pub(crate) fn render_modulator(
        &mut self,
        left: &mut [f32],
        right: &mut [f32],
        buf: &mut [f32],
        gain: f32,
    ) -> [i16; MAX_VOICES] {
        let frames = left.len().min(right.len());
        let mut keys = [-1_i16; MAX_VOICES];
        if self.params[ENABLE] < 0.5 {
            return keys;
        }
        for (key, voice) in keys.iter_mut().zip(&self.voices) {
            if voice.active {
                *key = i16::from(voice.key);
            }
        }
        let used = (MAX_VOICES * frames).min(buf.len());
        self.render(left, right, Some((&mut buf[..used], gain)), None);
        keys
    }

    /// Whether the osc's Enable is on.
    pub(crate) fn is_enabled(&self) -> bool {
        self.params[ENABLE] >= 0.5
    }

    fn random(&mut self) -> u32 {
        // xorshift32: no state beyond one word, no allocation.
        let mut x = self.rng;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.rng = x;
        x
    }

    /// App thread: the table of the file this module took, for the `Custom` item of the Table menu.
    pub fn set_custom_table(&mut self, table: Option<Arc<FrameTable>>) {
        self.custom = table;
        self.pick_table();
    }

    /// The table the Table param names: a built-in one (an `Arc` clone of a built table: no allocation) or the custom one.
    fn pick_table(&mut self) {
        let wanted = table_item(self.params[TABLE]);
        self.table = if wanted == CUSTOM_TABLE {
            self.custom.clone()
        } else {
            // A table that is not built keeps the one read now.
            built(wanted).or_else(|| self.table.clone())
        };
    }

    fn unison(&self) -> usize {
        item(self.params[UNISON], MAX_UNISON) + 1
    }

    /// Whether one voice plays every key, and whether it keeps its envelope between held ones.
    fn play(&self) -> (bool, bool) {
        let mode = item(self.params[PLAY], PLAY_MODES.len());
        (mode > 0, mode == 2)
    }

    /// Sends voice `slot` to `key`, over the Glide time or at once.
    fn go_to(&mut self, slot: usize, key: u8) {
        let samples = glide_seconds(self.params[GLIDE]) * self.sample_rate;
        let voice = &mut self.voices[slot];
        voice.key = key;
        let target = f32::from(key);
        if samples < 1.0 {
            voice.note = target;
        }
        voice.glide = (target - voice.note) / samples.max(1.0);
    }

    fn forget(&mut self, key: u8) {
        if let Some(at) = self.held[..self.held_count].iter().position(|&k| k == key) {
            self.held.copy_within(at + 1..self.held_count, at);
            self.held_count -= 1;
        }
    }

    /// The base pitch of `key` in Hz with the tuning params and the bend.
    fn frequency(&self, key: f32) -> f32 {
        let oct = item(self.params[OCT], 9) as f32 - 4.0;
        let semi = (self.params[SEMI] * 24.0 - 12.0).round();
        let fine = self.params[FINE] * 2.0 - 1.0;
        let note = key + oct * 12.0 + semi + fine + self.bend;
        440.0 * ((note - 69.0) / 12.0).exp2()
    }
}

impl Instrument for WavetableOsc {
    fn set_parameter(&mut self, index: usize, value: f32) {
        if index >= PARAMS || !value.is_finite() {
            return;
        }
        let value = value.clamp(0.0, 1.0);
        self.params[index] = value;
        if index == TABLE {
            self.pick_table();
        }
    }

    fn note_on(&mut self, key: u8, velocity: f32, _pan: f32) {
        self.counter += 1;
        self.forget(key);
        if self.held_count == HELD {
            self.held.copy_within(1.., 0);
            self.held_count -= 1;
        }
        self.held[self.held_count] = key;
        self.held_count += 1;
        let before = self.last_key.replace(key);
        let (mono, legato) = self.play();
        // The pitch of the note it takes over from.
        let mut going = None;
        if mono {
            // The newest voice that is held takes the key; any other (Poly was on) is let go.
            let own = (0..MAX_VOICES)
                .filter(|&i| self.voices[i].active && self.voices[i].gate)
                .max_by_key(|&i| self.voices[i].age);
            for (i, v) in self.voices.iter_mut().enumerate() {
                if Some(i) != own && v.active && v.gate {
                    v.gate = false;
                    v.released_from = v.env;
                }
            }
            if let Some(slot) = own {
                if legato {
                    self.go_to(slot, key);
                    self.voices[slot].age = self.counter;
                    return;
                }
                // The key gets a voice that starts afresh, so that every hit is the same one (owner, 30.12.); the last one
                // goes within a few milliseconds.
                let skews = [ATTACK_SKEW, DECAY_SKEW, RELEASE_SKEW].map(|i| self.params[i]);
                let sustain = self.params[SUSTAIN];
                let voice = &mut self.voices[slot];
                voice.env = shaped_level(voice.env, voice.attacking, true, 0.0, sustain, skews);
                (voice.gate, voice.cut, voice.released_from) = (false, true, 0.0);
                going = Some(voice.note);
            }
        }
        let slot = self
            .voices
            .iter()
            .position(|v| !v.active)
            .or_else(|| (0..MAX_VOICES).min_by_key(|&i| self.voices[i].age))
            .unwrap_or(0);
        let start = self.params[PHASE];
        let rand = self.params[RAND];
        let mut phase = [0_u32; MAX_UNISON];
        // Under FM the voices start as one: their hit is what the ear takes for the transient (owner, 30.12.).
        let bent = (self.fm.as_ref()).is_some_and(|l| l.tone() && l.settings().amount > 0.0);
        let starts = STARTS[self.unison() - 1];
        for (u, p) in phase.iter_mut().enumerate() {
            let own = match bent {
                true => 0.0,
                false => starts.get(u).copied().unwrap_or(0.5),
            };
            let turn = if rand > 0.0 {
                // A random turn scaled by Rand: 0 is the same phase every time.
                (self.random() as f64 / f64::from(u32::MAX)) as f32 * rand
            } else {
                0.0
            };
            let at = (start + own + turn).fract();
            *p = (f64::from(at) * 4_294_967_296.0) as u32;
        }
        let drift = if self.params[DRIFT] > 0.0 {
            (self.random() as f64 / f64::from(u32::MAX)) as f32 * 2.0 - 1.0
        } else {
            0.0
        };
        let from = (going.or(before.map(f32::from)))
            .filter(|_| self.params[GLIDE] > 0.0)
            .unwrap_or(f32::from(key));
        let mut fm_env = AmountEnv::IDLE;
        fm_env.strike();
        self.voices[slot] = Voice {
            key,
            note: from,
            drift: [drift; 2],
            velocity: velocity.clamp(0.0, 1.0),
            gate: true,
            attacking: true,
            active: true,
            age: self.counter,
            // A new note starts on the position as it is, not gliding from where the last note left it.
            position: self.params[POSITION],
            phase,
            fm_env,
            ..Voice::IDLE
        };
        self.go_to(slot, key);
    }

    fn note_off(&mut self, key: u8) {
        self.forget(key);
        // One voice for all keys: it goes back to the last one still held.
        if self.play().0
            && self.held_count > 0
            && let Some(slot) =
                (self.voices.iter()).position(|v| v.active && v.gate && v.key == key)
        {
            let back = self.held[self.held_count - 1];
            self.last_key = Some(back);
            self.go_to(slot, back);
            return;
        }
        for v in &mut self.voices {
            if v.active && v.gate && v.key == key {
                v.gate = false;
                v.released_from = v.env;
            }
        }
    }

    fn all_notes_off(&mut self) {
        self.held_count = 0;
        for v in &mut self.voices {
            if v.gate {
                v.released_from = v.env;
            }
            v.gate = false;
        }
    }

    fn reset(&mut self) {
        self.voices = [Voice::IDLE; MAX_VOICES];
        self.held_count = 0;
        self.last_key = None;
        self.place = [0.0];
    }

    fn analysis(&self) -> &[f32] {
        &self.place
    }

    fn process(&mut self, left: &mut [f32], right: &mut [f32], context: ProcessContext) {
        // A carrier (an osc below an FM Mod) renders the modulator above the Mod first, in chunks the buffers hold.
        let Some(link) = self.fm.clone() else {
            self.render(left, right, None, None);
            return;
        };
        let frames = left.len().min(right.len());
        let settings = link.settings();
        // Effects between the modulator and the Mod: the engine rendered the modulator through them, one mix for all
        // voices, and every carrier voice is bent by that.
        let mut pre = std::mem::take(&mut self.fm_pre);
        let has_pre = link.take_pre(frames, &mut pre);
        let mut start = 0;
        while start < frames {
            let n = (frames - start).min(crate::fm_mod::FM_CHUNK);
            let (l, r) = (&mut left[start..start + n], &mut right[start..start + n]);
            // Taking the buffer out leaves an empty boxed slice behind: no allocation.
            let mut buf = std::mem::take(&mut self.fm_buf);
            let mut modulator = link.modulator.lock().ok();
            if let Some(crate::fm_mod::Modulator::Tone(tone)) = modulator.as_deref_mut() {
                let against = tone.against();
                let high = self.sample_rate * settings.oversample as f32;
                let input = FmIn {
                    buf: &[],
                    keys: [-1; MAX_VOICES],
                    settings,
                    tone: Some((tone.patch(n, high), against)),
                };
                self.render(l, r, None, Some(&input));
                link.show(self.fm_place(&settings));
                self.fm_buf = buf;
                start += n;
                continue;
            }
            let keys = if has_pre {
                let peak = pre[start..start + n]
                    .iter()
                    .fold(0.0_f32, |p, s| p.max(s.abs()));
                buf[..n].copy_from_slice(&pre[start..start + n]);
                let mut keys = [-1; MAX_VOICES];
                if peak > 1e-5 {
                    keys[0] = crate::fm_mod::MIXED_KEY;
                }
                keys
            } else {
                (modulator.as_deref_mut()).map_or([-1; MAX_VOICES], |modulator| {
                    modulator.render(l, r, &mut buf, settings.level, context)
                })
            };
            drop(modulator);
            let input = FmIn {
                buf: &buf,
                keys,
                settings,
                tone: None,
            };
            self.render(l, r, None, Some(&input));
            self.fm_buf = buf;
            start += n;
        }
        self.fm_pre = pre;
    }

    fn set_controller(&mut self, index: usize, value: f32) {
        // Channel param 4 is Pitch Bend: 4v - 2 semitones.
        if index == 4 {
            self.bend = 4.0 * value - 2.0;
        }
    }
}

impl WavetableOsc {
    /// The newest note that is held, else the newest that still sounds.
    fn newest(&self) -> Option<&Voice> {
        (self.voices.iter())
            .filter(|v| v.active && !v.cut)
            .max_by_key(|v| (v.gate, v.age))
    }

    /// Where the newest note is in the envelope of the FM amount.
    fn fm_place(&self, s: &crate::fm_mod::FmSettings) -> f32 {
        let rates = EnvRates::of(s, self.sample_rate);
        self.newest().map_or(0.0, |v| v.fm_env.place(&rates))
    }

    /// Renders one block of up to [`crate::fm_mod::FM_CHUNK`] frames: `modulator` (this osc is the modulator of an FM
    /// Mod: its signal per voice goes there, its audible mix at `gain` into `left` and `right`) or `fm` (this osc is the
    /// carrier: the modulator's signal bends its phase).
    fn render(
        &mut self,
        left: &mut [f32],
        right: &mut [f32],
        mut modulator: Option<(&mut [f32], f32)>,
        fm: Option<&FmIn>,
    ) {
        let frames = left.len().min(right.len());
        let unison = self.unison();
        let detune = self.params[DETUNE] * DETUNE_SEMITONES;
        let blend = self.params[BLEND];
        let spread = self.params[SPREAD];
        let stack = item(self.params[STACK], STACKS.len());
        // The sub: as loud as the osc at full, from the middle. It is not part of what an osc below hears as FM.
        let sub = self.params[SUB] * self.params[LEVEL] * std::f32::consts::FRAC_1_SQRT_2;
        let drift = self.params[DRIFT];
        let pos = self.params[POSITION];
        let level = self.params[LEVEL];
        let pan = self.params[PAN];
        let (mode1, amt1) = (
            item(self.params[WARP1_MODE], WARP_MODES.len()),
            self.params[WARP1_AMOUNT],
        );
        let (mode2, amt2) = (
            item(self.params[WARP2_MODE], WARP_MODES.len()),
            self.params[WARP2_AMOUNT],
        );

        // Per unison voice: pitch ratio, level and the two pan gains (an equal-power pan law).
        let mut ratio = [1.0_f32; MAX_UNISON];
        let mut gain_l = [0.0_f32; MAX_UNISON];
        let mut gain_r = [0.0_f32; MAX_UNISON];
        let mut sum_sq = 0.0;
        let mut weights = [1.0_f32; MAX_UNISON];
        for u in 0..unison {
            let x = unison_place(unison, u);
            ratio[u] = ((x * detune + stack_semitones(stack, unison, u)) / 12.0).exp2();
            weights[u] = unison_weight(unison, u, blend);
            sum_sq += weights[u] * weights[u];
        }
        let norm = 1.0 / sum_sq.max(1e-6).sqrt();
        // The modulator's own signal: the unison voices mixed with their weights, before Level and Pan.
        let mut mono_weight = [0.0_f32; MAX_UNISON];
        for u in 0..unison {
            mono_weight[u] = weights[u] * norm;
        }
        for u in 0..unison {
            let x = if unison == 1 {
                0.0
            } else {
                (u as f32 / (unison - 1) as f32) * 2.0 - 1.0
            };
            let at = ((pan * 2.0 - 1.0 + x * spread).clamp(-1.0, 1.0) + 1.0)
                * 0.25
                * std::f32::consts::PI;
            let g = weights[u] * norm * level;
            gain_l[u] = g * at.cos();
            gain_r[u] = g * at.sin();
        }

        let seconds = |index: usize| envelope_seconds(self.params[index]) * self.sample_rate;
        let attack = 1.0 / seconds(ATTACK);
        let release = 1.0 / seconds(RELEASE);
        // The decay is a one-pole glide to the sustain level that has arrived (within 1 %) after the decay time.
        let decay = (4.6 / seconds(DECAY)).min(1.0);
        let sustain = self.params[SUSTAIN].clamp(0.0, 1.0);
        let skews = [ATTACK_SKEW, DECAY_SKEW, RELEASE_SKEW].map(|i| self.params[i]);
        let hold = hold_seconds(self.params[HOLD]) * self.sample_rate;
        let cut = 1.0 / (CUT_SECONDS * self.sample_rate);
        let Some(whole) = self.table.clone() else {
            return;
        };
        let vary = if unison > 1 { self.params[VARY] } else { 0.0 };
        // Bent partials: the voices read the osc's own table, which goes from its one frame to the other.
        let bends = partials(&self.params);
        let bent = bends.iter().any(|b| b.0 > 0);
        let mut own = self.bent.take();
        let turn_to = own.as_mut().filter(|_| bent).map(|own| {
            let quiet = self.voices.iter().all(|v| !v.active || v.env <= 0.0);
            own.follow(&whole, pos, bends, frames, quiet)
        });
        let table: &FrameTable = match &own {
            Some(own) if bent => own.table(),
            _ => &whole,
        };
        let top_ratio = ratio[..unison].iter().fold(0.0_f32, |top, r| top.max(*r));
        // The envelope of the FM's amount: the same shapes as the level's, with its own times.
        let fm_rates = fm.map(|f| {
            let release = 1.0 / (crate::fm_mod::FM_RELEASE_SECONDS * self.sample_rate);
            (EnvRates::of(&f.settings, self.sample_rate), release)
        });
        if let Some((out, _)) = modulator.as_mut() {
            out.fill(0.0);
        }
        let to_unit = 1.0 / 4_294_967_296.0_f32;
        let position_step = POSITION_SMOOTHING * 44_100.0 / self.sample_rate;
        // Ramps from the last block's gains and amounts to this block's, per sample.
        let (from_l, from_r, from_amt) = if self.primed {
            (self.last_gain_l, self.last_gain_r, self.last_amount)
        } else {
            (gain_l, gain_r, [amt1, amt2])
        };
        let from_sub = if self.primed { self.last_sub } else { sub };
        let ramp = 1.0 / frames.max(1) as f32;
        let late = [mode1, mode2]
            .iter()
            .any(|m| [FOLD, ODD_EVEN, BOOST].contains(m));
        // How much of the way to its next place a wandering pitch goes in this block.
        let wander = (frames as f32 / (DRIFT_SECONDS * self.sample_rate)).min(1.0);
        // One-pole glide of the FM amount: about 5 ms.
        let amount_glide = 1.0 - (-1.0 / (0.005 * self.sample_rate)).exp();

        for v in 0..MAX_VOICES {
            if !self.voices[v].active {
                continue;
            }
            // The pitch at the start and the end of the block: it moves on a straight line between them.
            let pitch = |v: &Voice| v.note + v.drift[0] * drift * DRIFT_SEMITONES;
            let start = self.frequency(pitch(&self.voices[v]));
            if drift > 0.0 && (self.voices[v].drift[1] - self.voices[v].drift[0]).abs() < 0.05 {
                let next = (self.random() as f64 / f64::from(u32::MAX)) as f32 * 2.0 - 1.0;
                self.voices[v].drift[1] = next;
            }
            let voice = &mut self.voices[v];
            voice.drift[0] += (voice.drift[1] - voice.drift[0]) * wander;
            let target = f32::from(voice.key);
            let moved = voice.note + voice.glide * frames as f32;
            // Past the key, or there (or no way to go): it stands on it.
            voice.note = if voice.glide == 0.0 || (target - moved) * voice.glide <= 0.0 {
                voice.glide = 0.0;
                target
            } else {
                moved
            };
            let end = self.frequency(pitch(&self.voices[v]));
            let table_level = FrameTable::level_for(start.max(end) * top_ratio, self.sample_rate);
            let turn = |freq: f32| f64::from(freq / self.sample_rate) * 4_294_967_296.0;
            let (from_inc, to_inc) = (turn(start), turn(end));
            let voice = &mut self.voices[v];
            // The modulator voice that plays this voice's key (a different key's, or none: all of them mixed).
            let slot = fm.and_then(|f| f.keys.iter().position(|&k| k == i16::from(voice.key)));
            // The amount's scaling by the note: velocity and key (high notes get less FM).
            let (velocity_scale, key_scale, oversample) = fm.map_or((1.0, 1.0, 1), |f| {
                let s = &f.settings;
                let key = ((f32::from(voice.key) - 36.0) / 72.0).clamp(0.0, 1.0);
                // Only while a modulator voice sounds: without one there is nothing to alias, and the plain read stays exact.
                let os = if f.tone.is_some() || s.amount > 0.0 && f.keys.iter().any(|&k| k >= 0) {
                    s.oversample
                } else {
                    1
                };
                (
                    1.0 - s.velocity * (1.0 - voice.velocity),
                    1.0 - s.key_track * key,
                    os,
                )
            });
            // What these modes add above the highest note there is folds back unless they are read finer than it is played.
            let oversample = if late
                || [mode1, mode2]
                    .iter()
                    .any(|m| [STUTTER, SHUFFLE].contains(m))
            {
                oversample.max(2)
            } else {
                oversample
            };
            // Other factor than the filters' history belongs to: start them clean (no click, no stale tail).
            if voice.fm_os != oversample {
                voice.fm_os = oversample;
                voice.hb_up = [HalfBand::new(); 4];
                voice.hb_down = [[HalfBand::new(); 4]; 2];
            }
            // Twice the highest overtone the voice's table has, and how far one reading goes, for the tone alone: the FM Mod's
            // songs keep the sound they were made with.
            let tone = fm.and_then(|f| f.tone.as_ref());
            let clean = tone.is_some();
            let ring = fm.is_some_and(|f| f.settings.ring);
            // What folds back stays above 20 kHz up to a rate less that, and the way down takes it out.
            let high = self.sample_rate * oversample as f32;
            let free = (0.5 / (1.0 - 20_000.0 / high)).clamp(0.5, 1.0);
            let top_harmonic = free * (crate::wavetable::FRAME_LEN >> table_level) as f32;
            let bite = fm.map_or(0.0, |f| f.settings.bite);
            let (hard, back) = driven(bite);
            // Without a warp the phase needs no way through numbers between 0 and 1.
            let straight = clean && !late && mode1 == 0 && mode2 == 0;
            let tone_way = |step: u32, bent: f32| match clean {
                true => step as f32 * to_unit + bent,
                false => 0.0,
            };
            for i in 0..frames {
                let t = (i + 1) as f32 * ramp;
                let base_inc = from_inc + (to_inc - from_inc) * f64::from(t);
                let amount1 = from_amt[0] + (amt1 - from_amt[0]) * t;
                let amount2 = from_amt[1] + (amt2 - from_amt[1]) * t;
                let bends = match late {
                    true => [Late::of(mode1, amount1), Late::of(mode2, amount2)],
                    false => [Late::NONE; 2],
                };
                voice.position += position_step * (pos - voice.position);
                let spot = match turn_to {
                    Some(way) => (0, way.at(i)),
                    None => table.spot(voice.position),
                };
                let boosts = bends.map(|b| b.boost);
                let lift = (boosts != [0.0; 2]).then(|| {
                    let gains = table.lift(table_level, spot, boosts);
                    (gains, table.lifted(table_level, spot, gains))
                });
                voice.env = if !voice.gate {
                    (voice.env - if voice.cut { cut } else { release }).max(0.0)
                } else if voice.attacking {
                    let rising = voice.env + attack;
                    voice.attacking = rising < 1.0;
                    voice.held = hold;
                    rising.min(1.0)
                } else if voice.held >= 1.0 {
                    voice.held -= 1.0;
                    voice.env
                } else {
                    voice.env + (sustain - voice.env) * decay
                };
                let shaped = shaped_level(
                    voice.env,
                    voice.attacking,
                    voice.gate,
                    voice.released_from,
                    sustain,
                    skews,
                );
                let amp = shaped * voice.velocity;
                let mut offsets = [0.0; MAX_RATE];
                // Phase modulation: the modulator's sample moves the read phase by up to 1.6 cycles at full Amount.
                let depth = match (fm, &fm_rates) {
                    (Some(f), Some((rates, release))) => {
                        // The MOD bar's tone goes on through the release, which the osc's own level fades out; the FM Mod's
                        // songs keep the sound they were made with.
                        let env = match !voice.gate && !clean {
                            true => {
                                voice.fm_env.env = (voice.fm_env.env - release).max(0.0);
                                voice.fm_env.env
                            }
                            false => voice.fm_env.step(rates),
                        };
                        // The amount glides to its target (about 5 ms), so a moved knob or a modulated Amount
                        // makes no zipper noise.
                        let target = f.settings.amount * f.settings.multiplier;
                        voice.fm_amt = if voice.fm_amt < 0.0 {
                            target
                        } else {
                            voice.fm_amt + (target - voice.fm_amt) * amount_glide
                        };
                        voice.fm_amt * env * velocity_scale * key_scale
                    }
                    _ => 0.0,
                };
                // RING turns the voice's own wave down as it brings the product up.
                let (offset, product) = match ring {
                    true => (0.0, depth.clamp(0.0, 1.0)),
                    false => (depth * FM_CYCLES, 0.0),
                };
                let (mut l, mut r, mut mono) = (0.0, 0.0, 0.0);
                // FM makes a wide spectrum. With anti-alias on, the modulator's offset is interpolated up to 2x or
                // 4x by half-band filters, the carrier is read at that rate (its phase moving by the upsampled
                // offset, step by step) and its left and right signals come back down through the same filters.
                if let Some(f) = fm.filter(|_| !clean) {
                    let sample: f32 = match slot {
                        Some(s) => f.buf[s * frames + i],
                        None => (0..MAX_VOICES)
                            .filter(|&s| f.keys[s] >= 0)
                            .map(|s| f.buf[s * frames + i])
                            .sum(),
                    };
                    offsets[0] = offset * sample;
                }
                if !clean {
                    up_all(&mut voice.hb_up, &mut offsets[..oversample]);
                }
                let (mut high_l, mut high_r) = ([0.0_f32; MAX_RATE], [0.0_f32; MAX_RATE]);
                let alone = unison == 1 && oversample > 1;
                let mut sides = [1.0; 2];
                for u in 0..unison {
                    let inc = (base_inc * f64::from(ratio[u])) as u32;
                    // Apart from one another in the table and in the warps.
                    let (spot, amount1, amount2, bends) = match vary > 0.0 {
                        true => {
                            let off = vary * unison_place(unison, u);
                            let spot = match bent {
                                true => spot,
                                false => table.spot(voice.position + off * VARY_POSITION),
                            };
                            let [a, b] =
                                [amount1, amount2].map(|a| (a + off * VARY_WARP).clamp(0.0, 1.0));
                            let bends = match late {
                                true => [Late::of(mode1, a), Late::of(mode2, b)],
                                false => bends,
                            };
                            (spot, a, b, bends)
                        }
                        false => (spot, amount1, amount2, bends),
                    };
                    let pair = table.pair_at(table_level, spot);
                    // The tone's next value: what it moves the phase by, and what the wave is multiplied by.
                    let (from, noise) = (&mut voice.tone[u], &mut voice.hiss[u]);
                    let mut push = |sub: u32| {
                        let (patch, against) = tone?;
                        let step = (f64::from(sub) * against).min(0.45 * 4_294_967_296.0);
                        let m = patch.read(*from, step as f32 * to_unit, noise);
                        *from = from.wrapping_add(step as u32);
                        Some((offset * m, 1.0 - product + product * RING_GAIN * m))
                    };
                    let read = |phase: u32, offset: f32, way: f32| {
                        if straight {
                            let at = phase.wrapping_add((offset * 4_294_967_296.0) as i64 as u32);
                            let over = way.abs() * top_harmonic;
                            if over <= 1.0 {
                                return pair.read(at);
                            }
                            let level = (table_level as f32 + near_log2(over))
                                .min((crate::wavetable::LEVELS - 1) as f32);
                            let k = level as usize;
                            let [a, b] = [k, k + 1].map(|k| table.pair_at(k, spot).read(at));
                            return a + (b - a) * (level - k as f32);
                        }
                        let mut p = phase as f32 * to_unit + offset;
                        p -= p.floor();
                        p = warp(mode1, p, amount1);
                        p = warp(mode2, p, amount2);
                        let place = |p: f32| (f64::from(p.min(0.999_999)) * 4_294_967_296.0) as u32;
                        // Where the tone drives the reading faster than the rate can carry, the wave has fewer overtones:
                        // what would come out above it folds back as notes nobody played.
                        let over = way.abs() * top_harmonic;
                        if over <= 1.0 {
                            let one = |p: f32| {
                                let (full, at) = (pair.read(place(p)), place(p));
                                lift.map_or(full, |(_, l)| l.read(full, at))
                            };
                            return match late {
                                true => Late::read(&bends, one, p),
                                false => pair.read(place(p)),
                            };
                        }
                        let level = table_level as f32 + near_log2(over);
                        let level = level.min((crate::wavetable::LEVELS - 1) as f32);
                        let pairs = [0, 1].map(|k| table.pair_at(level as usize + k, spot));
                        let low = lift.map(|(g, _)| table.lifted(level.ceil() as usize, spot, g));
                        let both = |p: f32| {
                            let at = place(p);
                            let [a, b] = pairs.map(|pair| pair.read(at));
                            let full = a + (b - a) * level.fract();
                            low.map_or(full, |l| l.read(full, at))
                        };
                        Late::read(&bends, both, p)
                    };
                    let gl = from_l[u] + (gain_l[u] - from_l[u]) * t;
                    let gr = from_r[u] + (gain_r[u] - from_r[u]) * t;
                    // One voice alone comes down once and takes its sides after.
                    let (gl, gr) = match alone {
                        true => {
                            let top = gl.max(gr).max(1e-9);
                            sides = [gl / top, gr / top];
                            (top, 0.0)
                        }
                        false => (gl, gr),
                    };
                    if oversample <= 1 {
                        voice.phase[u] = voice.phase[u].wrapping_add(inc);
                        let (moved, times) = push(inc).unwrap_or((offsets[0], 1.0));
                        let way = tone_way(inc, moved - voice.fm_last[u]);
                        voice.fm_last[u] = moved;
                        let s = times * read(voice.phase[u], moved, way);
                        l += s * gl;
                        r += s * gr;
                        mono += s * mono_weight[u];
                    } else {
                        let sub = inc / oversample as u32;
                        for k in 0..oversample {
                            voice.phase[u] = voice.phase[u].wrapping_add(sub);
                            let (moved, times) = push(sub).unwrap_or((offsets[k], 1.0));
                            let way = tone_way(sub, moved - voice.fm_last[u]);
                            voice.fm_last[u] = moved;
                            let s = times * read(voice.phase[u], moved, way);
                            high_l[k] += s * gl;
                            if !alone {
                                high_r[k] += s * gr;
                            }
                        }
                    }
                }
                if oversample > 1 {
                    for (k, high) in [&mut high_l, &mut high_r].into_iter().enumerate() {
                        let high = &mut high[..oversample];
                        if alone && k == 1 {
                            continue;
                        }
                        if bite > 0.0 {
                            high.iter_mut().for_each(|v| *v = back * soft(hard * *v));
                        }
                        let low = down_all(&mut voice.hb_down[k], high);
                        match k {
                            0 => l = low,
                            _ => r = low,
                        }
                    }
                    if alone {
                        (l, r) = (l * sides[0], l * sides[1]);
                    }
                } else if bite > 0.0 {
                    [l, r] = [l, r].map(|v| back * soft(hard * v));
                }
                if sub > 0.0 || from_sub > 0.0 {
                    voice.sub = voice.sub.wrapping_add((base_inc * 0.5) as u32);
                    let s = (voice.sub as f32 * to_unit * std::f32::consts::TAU).sin()
                        * (from_sub + (sub - from_sub) * t);
                    l += s;
                    r += s;
                }
                let out_gain = modulator.as_ref().map_or(1.0, |(_, gain)| *gain);
                if let Some((out, _)) = modulator.as_mut() {
                    out[v * frames + i] = mono * amp;
                }
                left[i] += l * amp * out_gain;
                right[i] += r * amp * out_gain;
                if !voice.gate && voice.env <= 0.0 {
                    voice.active = false;
                    break;
                }
            }
        }
        self.bent = own;
        self.place = [self.newest().map_or(0.0, |v| {
            let kept = if hold > 0.0 { v.held / hold } else { 0.0 };
            let on = (v.attacking, v.gate);
            envelope_place(v.env, on, kept, v.released_from, sustain)
        })];
        self.last_gain_l = gain_l;
        self.last_gain_r = gain_r;
        self.last_amount = [amt1, amt2];
        self.last_sub = sub;
        self.primed = true;
    }
}

#[cfg(test)]
mod skew_tests {
    use super::*;

    #[test]
    fn a_straight_skew_changes_nothing() {
        for x in [0.0, 0.2, 0.5, 0.9, 1.0] {
            assert!((rise(x, 0.5) - x).abs() < 1e-6);
            assert!((fall(x, 0.5) - x).abs() < 1e-6);
        }
        let straight = [0.5; 3];
        // A rising attack, a falling decay to the sustain and a release from where the key went up: the raw state.
        assert!((shaped_level(0.3, true, true, 0.0, 0.6, straight) - 0.3).abs() < 1e-6);
        assert!((shaped_level(0.8, false, true, 0.0, 0.6, straight) - 0.8).abs() < 1e-6);
        assert!((shaped_level(0.2, false, false, 0.6, 0.6, straight) - 0.2).abs() < 1e-6);
    }

    #[test]
    fn the_skew_bends_a_stage_but_keeps_its_ends() {
        // A high attack skew starts slowly, a low one quickly; both reach 0 and 1.
        assert!(rise(0.5, 1.0) < 0.2 && rise(0.5, 0.0) > 0.8);
        assert_eq!((rise(0.0, 0.9), rise(1.0, 0.9)), (0.0, 1.0));
        // A fall is quick at first with a high skew; at its start it is 1 and at its end 0.
        assert!(fall(0.5, 1.0) > 0.8 && fall(0.5, 0.0) < 0.2);
        assert_eq!((fall(0.0, 0.1), fall(1.0, 0.1)), (0.0, 1.0));
        // The decay ends on the sustain, and the release starts on the level the key went up at.
        let skews = [0.5, 0.9, 0.2];
        assert!((shaped_level(0.6, false, true, 0.0, 0.6, skews) - 0.6).abs() < 1e-6);
        assert!((shaped_level(0.6, false, false, 0.6, 0.6, skews) - 0.6).abs() < 1e-6);
        assert_eq!(shaped_level(0.0, false, false, 0.6, 0.6, skews), 0.0);
    }
}

#[cfg(test)]
mod voice_tests {
    use super::*;

    const RATE: f32 = 48_000.0;

    fn osc(set: &[(usize, f32)]) -> WavetableOsc {
        let mut osc = WavetableOsc::new(RATE);
        set.iter().for_each(|&(i, v)| osc.set_parameter(i, v));
        osc
    }

    fn play(osc: &mut WavetableOsc, frames: usize) -> Vec<f32> {
        let context = ProcessContext {
            sample_rate: RATE,
            tempo_bpm: 120.0,
            start_beat: 0.0,
            playing: false,
        };
        let mut out = Vec::new();
        while out.len() < frames {
            let (mut l, mut r) = ([0.0; 256], [0.0; 256]);
            osc.process(&mut l, &mut r, context);
            assert!(l.iter().chain(&r).all(|s| s.is_finite() && s.abs() < 8.0));
            out.extend(l);
        }
        out
    }

    /// The pitch in Hz by the upward zero crossings of a sine.
    fn hz(wave: &[f32]) -> f32 {
        let ups = wave.windows(2).filter(|w| w[0] <= 0.0 && w[1] > 0.0);
        ups.count() as f32 * RATE / wave.len() as f32
    }

    fn sounding(osc: &WavetableOsc) -> usize {
        osc.voices.iter().filter(|v| v.active && v.gate).count()
    }

    #[test]
    fn mono_plays_one_voice_and_goes_back_to_the_held_key() {
        for mode in [0.5, 1.0] {
            let mut o = osc(&[(PLAY, mode)]);
            o.note_on(57, 1.0, 0.0);
            play(&mut o, 4096);
            o.note_on(69, 1.0, 0.0);
            assert_eq!(sounding(&o), 1);
            let high = play(&mut o, 24_000);
            assert!((hz(&high) - 440.0).abs() < 5.0, "{}", hz(&high));
            o.note_off(69);
            let back = play(&mut o, 24_000);
            assert!((hz(&back) - 220.0).abs() < 5.0, "{}", hz(&back));
            o.note_off(57);
            assert_eq!(sounding(&o), 0);
        }
    }

    #[test]
    fn a_glide_is_on_its_way_and_arrives() {
        let mut o = osc(&[(PLAY, 1.0), (GLIDE, 0.8)]);
        o.note_on(57, 1.0, 0.0);
        play(&mut o, 2048);
        o.note_on(69, 1.0, 0.0);
        play(&mut o, 9600);
        let note = o.voices[0].note;
        assert!(note > 57.5 && note < 68.5, "{note}");
        play(&mut o, 48_000);
        assert_eq!(o.voices[0].note, 69.0);
    }

    #[test]
    fn the_middle_voice_of_a_stack_keeps_the_key() {
        for unison in 1..=MAX_UNISON {
            for stack in 0..STACKS.len() {
                let all: Vec<f32> = (0..unison)
                    .map(|u| stack_semitones(stack, unison, u))
                    .collect();
                assert_eq!(all[(unison - 1) / 2], 0.0, "{stack} {all:?}");
                assert!(stack == 0 || unison == 1 || all.iter().any(|s| *s != 0.0));
            }
        }
    }

    #[test]
    fn the_sub_sounds_an_octave_below() {
        let mut o = osc(&[(SUB, 1.0)]);
        o.note_on(69, 1.0, 0.0);
        play(&mut o, 2048);
        let both = play(&mut o, 24_000);
        let power = |f: f32| {
            let (mut a, mut b) = (0.0, 0.0);
            for (i, s) in both.iter().enumerate() {
                let p = std::f32::consts::TAU * f * i as f32 / RATE;
                (a, b) = (a + s * p.sin(), b + s * p.cos());
            }
            a.hypot(b)
        };
        assert!(power(220.0) > 0.5 * power(440.0));
    }

    /// BOOST is an upward and a downward compressor on the overtones: a dull saw opens up and does not get louder, and what
    /// is not there is not made up.
    #[test]
    fn boost_raises_quiet_overtones_and_keeps_the_loudness() {
        let n = crate::wavetable::FRAME_LEN;
        let tau = std::f32::consts::TAU;
        let saw: Vec<f32> = (0..n)
            .map(|i| {
                let x = tau * i as f32 / n as f32;
                (1..200)
                    .map(|h| (h as f32 * x).sin() / (h as f32).powf(1.4))
                    .sum()
            })
            .collect();
        let table = Arc::new(FrameTable::from_cycles(&[saw]).unwrap());
        let heard = |amount: f32| {
            let mut osc = osc(&[
                (WARP1_MODE, BOOST as f32 / (WARP_MODES.len() - 1) as f32),
                (WARP1_AMOUNT, amount),
            ]);
            osc.table = Some(table.clone());
            osc.note_on(45, 1.0, 0.5);
            play(&mut osc, 24_000)[8_000..].to_vec()
        };
        let part = |out: &[f32], from: f32| {
            // What a high pass at `from` leaves of it, against all of it.
            let k = 1.0 - (-tau * from / RATE).exp();
            let (mut low, mut high, mut all) = ([0.0; 2], 0.0, 0.0);
            for &x in out {
                low[0] += k * (x - low[0]);
                low[1] += k * (low[0] - low[1]);
                high += (x - low[1]).powi(2);
                all += x * x;
            }
            ((high / all).sqrt(), (all / out.len() as f32).sqrt())
        };
        let [none, half, full] = [0.0, 0.5, 1.0].map(|a| part(&heard(a), 3_000.0));
        assert!(
            half.0 > 1.4 * none.0 && full.0 > 1.8 * none.0,
            "{none:?} {half:?} {full:?}"
        );
        for some in [half, full] {
            assert!((some.1 / none.1 - 1.0).abs() < 0.2, "{none:?} {some:?}");
        }
    }

    #[test]
    fn old_songs_name_the_warp_they_named_and_every_warp_starts_as_none() {
        let old = [
            "Off", "Sync", "Bend", "Bend -", "PWM", "Pinch", "Stretch", "PM", "Twist",
        ];
        for (k, name) in old.iter().enumerate() {
            assert_eq!(WARP_MODES[item(k as f32 / 8.0, WARP_MODES.len())], *name);
        }
        // The list of seventeen, by the numbers it had. FORMANT is called VOWEL now, the same warp.
        for (k, name) in [(1, "Mirror"), (3, "Vowel"), (7, "Steps"), (15, "PM 8x")] {
            assert_eq!(WARP_MODES[item(k as f32 / 16.0, WARP_MODES.len())], name);
        }
        let mut offered: Vec<&str> = WARPS_OFFERED.map(|k| WARP_MODES[k]).to_vec();
        offered.sort_unstable();
        offered.dedup();
        assert_eq!(offered.len(), WARPS_OFFERED.len());
        for mode in 0..WARP_MODES.len() {
            for k in 0..100 {
                let p = k as f32 / 100.0;
                assert!((warp(mode, p, 0.0) - p).abs() < 1e-4, "{mode} {p}");
                let none = [Late::of(mode, 0.0), Late::NONE];
                assert!((Late::read(&none, |p| p, p) - p).abs() < 1e-6, "{mode} {p}");
                assert!((0.0..1.0).contains(&warp(mode, p, 1.0)), "{mode} {p}");
            }
        }
    }
}
