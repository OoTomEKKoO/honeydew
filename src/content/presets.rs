//! Our instrument preset banks, `Presets/<module folder>/<Category>/<Name>.flmpst`: our own sound design and names,
//! made in code. A bank's category is its folder; a bank without categories (Transistor Bass) lists its presets right
//! in its module folder.
//!
//! A [`Preset`] names its params as the registry does ([`crate::params::module_spec`]): by automation name, or `#n` for
//! a param with no name or one it shares (SuperSaw's two `Osc. Pulse Width`, its unnamed FX Gain `#53`, Transistor
//! Bass's DISTORTION and PULSE WIDTH pages); the common `Post Gain` by its name. Its `settings` are the module's `CSTM`
//! settings by `#n` ([`cstm_from_settings`]). Each file is [`flm::write_preset`] of [`module`], which names the module
//! as a pick from the factory names it, so a template's module ([`find`]) and a pick of the same preset are equal.
//!
//! **Values.** Menu values sit mid-step (MiniSynth `OSC Kind` 0.25 is PULSE, trunc(9v) = 2), clear of the step edges
//! where f32 rounding could tip them. A name that resolves to no param, or to more than one, is a bank error the tests
//! catch; [`module`] skips it.
//!
//! **Levels.** A single C3 peaks at −18 dBFS or more, a C minor triad at −3 dBFS or less, and a C major triad and a C
//! minor seventh at −2 dBFS or less (`tests/content_presets.rs`). Chord presets (keys, bells, pads, plucks, stabs) trim
//! with `Post Gain`, which leaves the sound alone (MiniSynth has no level of its own). A saved Post Gain holds from a
//! module's first sample, so a trimmed preset keeps an instant attack where it is musical; the MiniSynth keys' few-ms
//! attack is their soft onset, not a workaround. Transistor Bass, whose chain ends in ×0.25, makes its level up on the
//! DISTORTION page: on, Drive (`#9`) 0 unless the preset drives it, Drive Vol. (`#10`) as makeup, so the bank peaks at
//! −9 … −11 dBFS like the other basses.
//!
//! GMSynth ([`gm_synth`]) and 3x Osc ([`three_osc`]) keep their banks in their own files.

use std::collections::HashMap;
use std::iter::once;
use std::path::Path;

mod gm_synth;
mod three_osc;

use super::{Entry, PRESETS, ROOT};
use crate::flm;
use crate::panels::cstm::cstm_from_settings;
use crate::params::{COMMON_PARAMS, ModuleSpec, module_spec};
use crate::project_files::{PRESET_EXT, preset_folder};
use crate::song::ModuleInstance;

/// One preset of ours.
pub struct Preset {
    /// Its folder in the bank, `""` for none.
    pub category: &'static str,
    pub name: &'static str,
    /// Normalized values by param name (or `#n`); the rest keep the module's defaults.
    pub params: &'static [(&'static str, f32)],
    /// `CSTM` settings by `#n`.
    pub settings: &'static [(u32, f32)],
}

/// Every bank: a module type and its presets.
fn banks() -> impl Iterator<Item = (u16, &'static [Preset])> {
    once((0, MINISYNTH))
        .chain(once((23, SUPERSAW)))
        .chain(once((19, TRANSISTOR_BASS)))
        .chain(once((2, gm_synth::BANK)))
        .chain(once((39, three_osc::BANK)))
        .chain(once((honeydew_audio::ott::OTT, OTT_BANK)))
        .chain(once((
            honeydew_audio::distortion::DISTORTION,
            DISTORTION_BANK,
        )))
        .chain(once((honeydew_audio::room_one::ROOM_ONE, ROOM_BANK)))
        .chain(once((honeydew_audio::limiter_one::LIMITER, LIMITER_BANK)))
}

/// The module preset `name` of the module `type_id` makes.
#[cfg(test)]
pub(crate) fn named(type_id: u16, name: &str) -> ModuleInstance {
    let (_, bank) = banks().find(|(t, _)| *t == type_id).expect("a bank");
    module(type_id, bank.iter().find(|p| p.name == name).expect(name))
}

/// The param `name` names in `spec`, as [`ModuleInstance::param`] indexes it: `#n` (digits only), or the one param or
/// common param (negative) of that name. `None` for Enable (param 0, which stays on), an empty name, no param or
/// several.
fn resolve(spec: &ModuleSpec, name: &str) -> Option<i32> {
    if let Some(n) = name.strip_prefix('#') {
        let digits = !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit());
        let index = digits.then(|| n.parse::<usize>().ok()).flatten()?;
        return (1..spec.params.len())
            .contains(&index)
            .then_some(index as i32);
    }
    let own = (spec.params.iter().enumerate().skip(1)).map(|(i, p)| (i as i32, p.name));
    let common = (COMMON_PARAMS.iter().enumerate()).map(|(k, p)| (-1 - k as i32, p.name));
    let mut named = own
        .chain(common)
        .filter(|&(_, n)| !name.is_empty() && n == name);
    let (index, _) = named.next()?;
    named.next().is_none().then_some(index)
}

/// `preset`'s path below [`ROOT`]: `Presets/<module folder>/[<Category>/]<Name>.flmpst`.
fn rel(type_id: u16, preset: &Preset) -> Option<String> {
    let folder = preset_folder(type_id)?;
    let category = match preset.category {
        "" => String::new(),
        category => format!("{category}/"),
    };
    Some(format!(
        "{PRESETS}/{folder}/{category}{}.{PRESET_EXT}",
        preset.name
    ))
}

/// The module `preset` of module type `type_id` is, instance id 0, named as a pick of it from the factory.
pub fn module(type_id: u16, preset: &Preset) -> ModuleInstance {
    let mut module = ModuleInstance::new(type_id, 0);
    if let Some(spec) = module_spec(type_id) {
        for &(name, value) in preset.params {
            if let Some(param) = resolve(spec, name).and_then(|i| module.param_mut(i)) {
                *param = value;
            }
        }
    }
    if !preset.settings.is_empty() {
        let settings: HashMap<u32, f32> = preset.settings.iter().copied().collect();
        module.file.custom_data = cstm_from_settings(type_id, &settings, None);
    }
    if let Some(rel) = rel(type_id, preset) {
        module.name_preset(&Path::new(ROOT).join(rel), Path::new(ROOT));
        // As a pick names it (`ProjectFiles::name_module`): the source path relative to its root.
        module.file.source_path = module.file.preset_path.clone();
    }
    module
}

/// Our preset `name` for module type `type_id`, as a module ([`module`]). The templates build with it.
pub fn find(type_id: u16, name: &str) -> Option<ModuleInstance> {
    let (_, bank) = banks().find(|&(t, _)| t == type_id)?;
    let preset = bank.iter().find(|p| p.name == name)?;
    Some(module(type_id, preset))
}

pub(super) fn entries() -> Vec<Entry> {
    let presets = banks().flat_map(|(t, bank)| bank.iter().map(move |p| (t, p)));
    presets
        .filter_map(|(t, preset)| {
            let bytes =
                move || flm::write_preset(&module(t, preset)).expect("a bank preset writes");
            Some(Entry::new(rel(t, preset)?, bytes))
        })
        .collect()
}

/// A preset without `CSTM` settings.
const fn p(
    category: &'static str,
    name: &'static str,
    params: &'static [(&'static str, f32)],
) -> Preset {
    Preset {
        category,
        name,
        params,
        settings: &[],
    }
}

// ---- MiniSynth (0) ----
// `Voices Mode` 0.5 MONO, 1 LEAD. `OSC Kind` by trunc(9v): 0 SAW, 0.15 SAW+SAW, 0.25 PULSE, 0.37 SQR+SAW, 0.48
// SQR+SQR, 0.6 SUPERSAW, 0.7 BELL, 0.82 DEAF SAW, 0.93 SAW SPREAD, 1 SAW SPREAD 2. `OSC Mod` 0.5 is no interval (a
// 7.5 cent detune), 0.795 a fifth up, 1 an octave up; a pulse's width is 1 − v.

const MINISYNTH: &[Preset] = &[
    p(
        "Bass",
        "Rubber Floor",
        &[
            ("Voices Mode", 0.5),
            ("Slide Time", 0.15),
            ("OSC Kind", 0.25),
            ("OSC Mod", 0.62),
            ("FLT Freq", 0.36),
            ("FLT Peak", 0.35),
            ("FLT Kbd", 0.3),
            ("EGF Dec", 0.3),
            ("EGF Sus", 0.0),
            ("EGF Rel", 0.3),
            ("EGF Amnt", 0.68),
            ("AMP Rel", 0.3),
        ],
    ),
    p(
        "Bass",
        "Velvet Sub",
        &[
            ("Voices Mode", 0.5),
            ("Transpose", 0.0),
            ("FLT Freq", 0.4),
            ("FLT Peak", 0.1),
            ("FLT Kbd", 0.5),
            ("EGF Dec", 0.45),
            ("EGF Sus", 0.3),
            ("EGF Amnt", 0.6),
            ("AMP Rel", 0.35),
        ],
    ),
    p(
        "Bass",
        "Gravel Bass",
        &[
            ("Voices Mode", 0.5),
            ("OSC Kind", 0.37),
            ("OSC Mod", 1.0),
            ("FLT Freq", 0.45),
            ("FLT Peak", 0.5),
            ("EGF Dec", 0.22),
            ("EGF Sus", 0.05),
            ("EGF Amnt", 0.72),
            ("AMP Dec", 0.55),
            ("AMP Sus", 0.5),
            ("AMP Rel", 0.25),
            ("DIST", 1.0),
            ("Overdrive", 0.35),
        ],
    ),
    p(
        "Keys",
        "Glass Tines",
        &[
            ("OSC Kind", 0.7),
            ("OSC Mod", 0.35),
            ("FLT Freq", 0.62),
            ("FLT Vel", 0.4),
            ("EGF Dec", 0.45),
            ("EGF Sus", 0.25),
            ("EGF Amnt", 0.62),
            ("AMP Dec", 0.62),
            ("AMP Sus", 0.0),
            ("AMP Rel", 0.55),
            ("CHORUS", 1.0),
            ("CHORUS ModRate", 0.3),
            ("CHORUS ModDepth", 0.5),
            ("CHORUS Mix", 0.5),
            ("Post Gain", 0.375),
            ("AMP Atk", 0.08),
        ],
    ),
    p(
        "Keys",
        "Felt Keys",
        &[
            ("OSC Kind", 0.25),
            ("OSC Mod", 0.55),
            ("FLT Freq", 0.48),
            ("FLT Kbd", 0.5),
            ("FLT Vel", 0.5),
            ("EGF Dec", 0.42),
            ("EGF Sus", 0.15),
            ("EGF Amnt", 0.66),
            ("AMP Dec", 0.58),
            ("AMP Sus", 0.15),
            ("AMP Rel", 0.5),
            ("Post Gain", 0.29),
            ("AMP Atk", 0.1),
        ],
    ),
    p(
        "Keys",
        "Reed Organ",
        &[
            ("OSC Kind", 0.48),
            ("OSC Mod", 0.795),
            ("FLT Freq", 0.55),
            ("AMP Atk", 0.1),
            ("AMP Rel", 0.4),
            ("PHASER", 1.0),
            ("PHASER ModSpeed", 0.3),
            ("PHASER ModWidth", 0.4),
            ("PHASER Mix", 0.35),
            ("Post Gain", 0.24),
        ],
    ),
    p(
        "Lead",
        "Neon Ribbon",
        &[
            ("Voices Mode", 1.0),
            ("Slide Time", 0.3),
            ("OSC Kind", 0.15),
            ("OSC Mod", 0.5),
            ("FLT Freq", 0.68),
            ("FLT Peak", 0.3),
            ("FLT Kbd", 0.4),
            ("EGF Dec", 0.4),
            ("EGF Sus", 0.5),
            ("EGF Amnt", 0.6),
            ("LFO Dest", 0.5),
            ("LFO Rate", 0.15),
            ("LFO Amnt", 0.57),
            ("AMP Rel", 0.35),
            ("DELAY", 1.0),
            ("DELAY Time", 0.4),
            ("DELAY Fdbk", 0.35),
            ("DELAY Filter", 0.6),
            ("DELAY Mix", 0.45),
        ],
    ),
    p(
        "Lead",
        "Hollow Reed",
        &[
            ("Voices Mode", 0.5),
            ("Slide Time", 0.2),
            ("OSC Kind", 0.25),
            ("OSC Mod", 0.5),
            ("OSC Noise", 0.2),
            ("FLT Freq", 0.6),
            ("FLT Peak", 0.2),
            ("FLT Kbd", 0.6),
            ("AMP Atk", 0.12),
            ("AMP Rel", 0.4),
            ("CHORUS", 1.0),
            ("CHORUS ModRate", 0.2),
            ("CHORUS ModDepth", 0.35),
            ("CHORUS Mix", 0.4),
        ],
    ),
    p(
        "Lead",
        "Power Fifths",
        &[
            ("Voices Mode", 1.0),
            ("OSC Kind", 1.0),
            ("OSC Mod", 0.5),
            ("FLT Freq", 0.7),
            ("FLT Peak", 0.45),
            ("EGF Dec", 0.35),
            ("EGF Sus", 0.6),
            ("EGF Amnt", 0.6),
            ("AMP Rel", 0.3),
            ("DIST", 1.0),
            ("Overdrive", 0.4),
            ("DELAY", 1.0),
            ("DELAY Time", 0.7),
            ("DELAY Fdbk", 0.3),
            ("DELAY Mix", 0.35),
        ],
    ),
    p(
        "Pad",
        "Slow Tide",
        &[
            ("OSC Kind", 0.6),
            ("OSC Mod", 0.35),
            ("FLT Freq", 0.5),
            ("FLT Peak", 0.15),
            ("EGF Atk", 0.5),
            ("EGF Dec", 0.7),
            ("EGF Sus", 0.6),
            ("EGF Amnt", 0.62),
            ("LFO Rate", 0.7),
            ("LFO Amnt", 0.65),
            ("AMP Atk", 0.42),
            ("AMP Rel", 0.85),
            ("CHORUS", 1.0),
            ("CHORUS ModRate", 0.2),
            ("CHORUS ModDepth", 0.6),
            ("CHORUS Mix", 0.5),
            ("Post Gain", 0.325),
        ],
    ),
    p(
        "Pad",
        "Dust Halo",
        &[
            ("OSC Kind", 0.82),
            ("OSC Mod", 0.3),
            ("OSC Noise", 0.25),
            ("FLT Freq", 0.55),
            ("FLT Peak", 0.2),
            ("AMP Atk", 0.46),
            ("AMP Rel", 0.9),
            ("PHASER", 1.0),
            ("PHASER ModSpeed", 0.75),
            ("PHASER ModWidth", 0.5),
            ("PHASER Fdbk", 0.3),
            ("PHASER Mix", 0.6),
            ("Post Gain", 0.425),
        ],
    ),
    p(
        "Pad",
        "Octave Bloom",
        &[
            ("OSC Kind", 0.93),
            ("OSC Mod", 0.5),
            ("FLT Freq", 0.45),
            ("EGF Atk", 0.55),
            ("EGF Dec", 0.8),
            ("EGF Sus", 0.7),
            ("EGF Amnt", 0.66),
            ("AMP Atk", 0.38),
            ("AMP Rel", 0.8),
            ("DELAY", 1.0),
            ("DELAY Time", 1.0),
            ("DELAY Fdbk", 0.45),
            ("DELAY Filter", 0.4),
            ("DELAY Mix", 0.35),
            ("Post Gain", 0.275),
        ],
    ),
];

// ---- SuperSaw (23) ----
// `Osc. Unisono` N = int(11v + 1): 0.1 → 2, 0.25 → 3, 0.4 → 5, 0.5 → 6, 0.6 → 7, 0.75 → 9. `#1` is the SUPERSAW page's
// Pulse Width, `#12` the SUPERSYNC page's, `#53` the FX Gain. `LFO Dest` by round(7v): 0.29 Frequency, 0.571 Pulse
// Width. `Transpose` 0 is −12.

const SUPERSAW: &[Preset] = &[
    p(
        "Bass",
        "Stone Floor",
        &[
            ("Osc. Sub Level", 0.6),
            ("Filter Cutoff", 0.32),
            ("Filter Resonance", 0.3),
            ("Filter EG Decay", 0.35),
            ("Filter EG Sustain", 0.1),
            ("Filter EG Amount", 0.72),
            ("Level EG Release", 0.15),
            ("Transpose", 0.0),
            ("Monophonic Mode", 1.0),
            ("Distortion", 0.25),
            ("#53", 0.85),
        ],
    ),
    p(
        "Bass",
        "Wide Growl",
        &[
            ("#1", 0.6),
            ("Osc. Pulse Mode", 1.0),
            ("Osc. Unisono", 0.25),
            ("Osc. Unisono Detune", 0.4),
            ("Filter Cutoff", 0.38),
            ("Filter Resonance", 0.45),
            ("Filter EG Decay", 0.45),
            ("Filter EG Sustain", 0.3),
            ("Filter EG Amount", 0.68),
            ("Level", 0.85),
            ("Slide Held Mode", 1.0),
            ("Slide Time", 0.3),
            ("Monophonic Mode", 1.0),
        ],
    ),
    p(
        "Lead",
        "Skyline",
        &[
            ("Osc. Unisono", 0.6),
            ("Osc. Unisono Detune", 0.55),
            ("Osc. Unisono Pan", 0.6),
            ("Filter Cutoff", 0.7),
            ("Filter Resonance", 0.2),
            ("Filter EG Decay", 0.5),
            ("Filter EG Sustain", 0.6),
            ("Filter EG Amount", 0.6),
            ("Level EG Release", 0.35),
            ("Level", 0.85),
            ("Slide Time", 0.2),
            ("LFO Rate", 0.82),
            ("LFO Amount", 0.56),
            ("LFO Dest", 0.29),
            ("LFO Fade In", 0.5),
            ("Monophonic Mode", 1.0),
            ("Delay Time", 0.5),
            ("Delay Feedback", 0.45),
            ("Delay Mix", 0.45),
        ],
    ),
    p(
        "Lead",
        "Sync Sweep",
        &[
            ("SuperSync Mode", 1.0),
            ("Osc. Sync", 0.2),
            ("#12", 0.8),
            ("Osc. Sync Decay", 0.55),
            ("Osc. Sync Sustain", 0.2),
            ("Osc. Sync EG Amount", 0.85),
            ("Filter Cutoff", 0.75),
            ("Level", 0.8),
            ("Slide Time", 0.25),
            ("Monophonic Mode", 1.0),
            ("Distortion", 0.15),
        ],
    ),
    p(
        "Lead",
        "Square Pipe",
        &[
            ("#1", 1.0),
            ("Osc. Pulse Mode", 1.0),
            ("Osc. Sub Level", 0.3),
            ("Osc. Unisono", 0.1),
            ("Osc. Unisono Detune", 0.25),
            ("Filter Cutoff", 0.62),
            ("Filter KBD", 0.4),
            ("Level EG Attack", 0.15),
            ("Level", 0.75),
            ("Delay Time", 0.3),
            ("Delay Mix", 0.35),
            ("Monophonic Mode", 1.0),
            ("Post Gain", 0.425),
        ],
    ),
    p(
        "Pad",
        "Aurora Wash",
        &[
            ("Osc. Unisono", 0.75),
            ("Osc. Unisono Detune", 0.7),
            ("Osc. Unisono Pan", 1.0),
            ("Osc. Unisono Detune Curve", 0.6),
            ("Filter Cutoff", 0.48),
            ("Filter Resonance", 0.15),
            ("Filter EG Attack", 0.55),
            ("Filter EG Decay", 0.7),
            ("Filter EG Sustain", 0.7),
            ("Filter EG Amount", 0.62),
            ("Level EG Attack", 0.7),
            ("Level EG Release", 0.75),
            ("LFO Rate", 0.3),
            ("LFO Amount", 0.62),
            ("Number Of Voices", 1.0),
            ("Delay Mix", 0.3),
            ("Post Gain", 0.31),
        ],
    ),
    p(
        "Pad",
        "Warm Blanket",
        &[
            ("Osc. Sub Level", 0.4),
            ("Osc. Unisono", 0.4),
            ("Osc. Unisono Detune", 0.45),
            ("Filter Cutoff", 0.4),
            ("Filter Resonance", 0.1),
            ("Filter KBD", 0.3),
            ("Level EG Attack", 0.6),
            ("Level EG Release", 0.7),
            ("Number Of Voices", 1.0),
            ("Post Gain", 0.3),
        ],
    ),
    p(
        "Pad",
        "Pulse Choir",
        &[
            ("#1", 0.7),
            ("Osc. Pulse Mode", 1.0),
            ("Osc. Unisono", 0.5),
            ("Osc. Unisono Detune", 0.5),
            ("Osc. Unisono Pan", 0.8),
            ("Filter Cutoff", 0.55),
            ("Level EG Attack", 0.65),
            ("Level EG Release", 0.7),
            ("LFO Rate", 0.55),
            ("LFO Amount", 0.7),
            ("LFO Dest", 0.571),
            ("Level", 0.75),
            ("Number Of Voices", 1.0),
            ("Post Gain", 0.26),
        ],
    ),
    p(
        "Pluck",
        "Ice Pluck",
        &[
            ("Osc. Unisono", 0.25),
            ("Osc. Unisono Detune", 0.35),
            ("Filter Cutoff", 0.35),
            ("Filter Resonance", 0.35),
            ("Filter EG Decay", 0.3),
            ("Filter EG Sustain", 0.0),
            ("Filter EG Amount", 0.78),
            ("Level EG Decay", 0.42),
            ("Level EG Sustain", 0.0),
            ("Level EG Release", 0.3),
            ("Number Of Voices", 1.0),
            ("Delay Time", 0.3),
            ("Delay Feedback", 0.4),
            ("Delay Mix", 0.45),
            ("Post Gain", 0.45),
        ],
    ),
    p(
        "Pluck",
        "Warehouse Stab",
        &[
            ("Osc. Unisono", 0.6),
            ("Osc. Unisono Detune", 0.5),
            ("Filter Cutoff", 0.55),
            ("Filter EG Decay", 0.35),
            ("Filter EG Sustain", 0.0),
            ("Filter EG Amount", 0.7),
            ("Level EG Decay", 0.45),
            ("Level EG Sustain", 0.0),
            ("Level EG Release", 0.25),
            ("Level", 0.75),
            ("Number Of Voices", 1.0),
            ("Distortion", 0.2),
            ("Post Gain", 0.35),
        ],
    ),
    p(
        "Pluck",
        "Wood Mallet",
        &[
            ("#1", 1.0),
            ("Osc. Pulse Mode", 1.0),
            ("Osc. Sub Level", 0.5),
            ("Filter Cutoff", 0.42),
            ("Filter KBD", 0.5),
            ("Filter VEL", 0.3),
            ("Filter EG Decay", 0.35),
            ("Filter EG Sustain", 0.0),
            ("Filter EG Amount", 0.7),
            ("Level EG Decay", 0.5),
            ("Level EG Sustain", 0.0),
            ("Level EG Release", 0.4),
            ("Number Of Voices", 1.0),
            ("Post Gain", 0.2),
        ],
    ),
];

// ---- Transistor Bass (19) ----
// `#7` the DISTORTION toggle, `#8` Drive HP, `#9` Drive, `#10` Drive Vol., `#11` PW, `#12` LFO Speed, `#13` LFO->PW.

const TRANSISTOR_BASS: &[Preset] = &[
    p(
        "",
        "Acid Drip",
        &[
            ("Waveform", 1.0),
            ("Cutoff", 0.55),
            ("Reso", 0.85),
            ("Env Mod", 0.7),
            ("Decay", 0.45),
            ("Accent", 0.7),
            ("#7", 1.0),
            ("#9", 0.0),
            ("#10", 0.6),
        ],
    ),
    p(
        "",
        "Rubber Square",
        &[
            ("Waveform", 0.0),
            ("Cutoff", 0.6),
            ("Reso", 0.5),
            ("Env Mod", 0.45),
            ("Decay", 0.3),
            ("Accent", 0.4),
            ("#7", 1.0),
            ("#9", 0.0),
            ("#10", 0.79),
        ],
    ),
    p(
        "",
        "Night Squelch",
        &[
            ("Waveform", 1.0),
            ("Cutoff", 0.5),
            ("Reso", 1.0),
            ("Env Mod", 0.9),
            ("Decay", 0.6),
            ("Accent", 0.9),
            ("#7", 1.0),
            ("#8", 0.1),
            ("#9", 0.2),
            ("#10", 0.85),
        ],
    ),
    p(
        "",
        "Low Hum",
        &[
            ("Waveform", 0.3),
            ("Cutoff", 0.7),
            ("Reso", 0.3),
            ("Env Mod", 0.15),
            ("Decay", 1.0),
            ("Accent", 0.1),
            ("#7", 1.0),
            ("#9", 0.0),
            ("#10", 1.0),
        ],
    ),
    p(
        "",
        "Fuzz Line",
        &[
            ("Waveform", 0.8),
            ("Cutoff", 0.65),
            ("Reso", 0.6),
            ("Env Mod", 0.5),
            ("Decay", 0.5),
            ("Accent", 0.5),
            ("#7", 1.0),
            ("#8", 0.25),
            ("#9", 0.25),
            ("#10", 1.0),
        ],
    ),
    p(
        "",
        "Thin Wire",
        &[
            ("Waveform", 0.0),
            ("Cutoff", 0.78),
            ("Reso", 0.55),
            ("Env Mod", 0.5),
            ("Decay", 0.15),
            ("Accent", 0.3),
            ("#11", 0.3),
            ("#12", 0.1),
            ("#13", 0.7),
            ("#7", 1.0),
            ("#9", 0.0),
            ("#10", 0.68),
        ],
    ),
    p(
        "",
        "Bubble Bath",
        &[
            ("Waveform", 0.5),
            ("Cutoff", 0.58),
            ("Reso", 0.92),
            ("Env Mod", 0.8),
            ("Decay", 0.15),
            ("Accent", 0.6),
            ("#7", 1.0),
            ("#9", 0.0),
            ("#10", 0.58),
        ],
    ),
    p(
        "",
        "Warm Tape",
        &[
            ("Waveform", 1.0),
            ("Cutoff", 0.75),
            ("Reso", 0.27),
            ("Env Mod", 0.2),
            ("Decay", 0.8),
            ("Accent", 0.2),
            ("#7", 1.0),
            ("#9", 0.11),
            ("#10", 0.85),
        ],
    ),
];

// ---- Limiter One (1023) ----
// `Target` is SAFE, STREAM, CLUB or MAX (k / 3). On the master AUTO finds `Loud`; on a track it is a fixed drive (36 dB from
// -12), under a ceiling of -1 dB. BITE is what the target is made for in its middle.
const LIMITER_BANK: &[Preset] = &[
    p("Master", "Club Master", &[("Target", 2.0 / 3.0)]),
    p(
        "Master",
        "Streaming",
        &[("Target", 1.0 / 3.0), ("Body", 0.2), ("Bite", 0.4)],
    ),
    p(
        "Master",
        "Loud Clean",
        &[("Target", 2.0 / 3.0), ("Body", 0.1), ("Bite", 0.15)],
    ),
    p("Master", "Safety", &[("Target", 0.0), ("Body", 0.0)]),
    p(
        "Track",
        "Drum Bus",
        &[
            ("Target", 2.0 / 3.0),
            ("Auto", 0.0),
            ("Loud", 0.5),
            ("Body", 0.6),
            ("Bite", 0.7),
            ("Ceiling", 0.833),
        ],
    ),
    p(
        "Track",
        "Bass",
        &[
            ("Target", 2.0 / 3.0),
            ("Auto", 0.0),
            ("Loud", 0.47),
            ("Body", 0.3),
            ("Bite", 0.35),
            ("Ceiling", 0.833),
        ],
    ),
    p(
        "Track",
        "Synth",
        &[
            ("Target", 2.0 / 3.0),
            ("Auto", 0.0),
            ("Loud", 0.47),
            ("Body", 0.4),
            ("Bite", 0.3),
            ("Ceiling", 0.833),
        ],
    ),
    p(
        "Track",
        "Vocal",
        &[
            ("Target", 1.0 / 3.0),
            ("Auto", 0.0),
            ("Loud", 0.5),
            ("Body", 0.7),
            ("Bite", 0.3),
            ("Ceiling", 0.833),
        ],
    ),
];

// ---- Room One (1021) ----
// `Time` is one of fourteen notes (k / 13), an `FX` one of thirteen (k / 12), which echoes it takes one of four (k / 3),
// `Kind` one of nine rooms (k / 8). ECHO and ROOM are at 0 dB at 0.75.
const ROOM_BANK: &[Preset] = &[
    p(
        "Echo",
        "Clear Eighths",
        &[
            ("Time", 7.0 / 13.0),
            ("Repeats", 0.42),
            ("Sides", 0.0),
            ("L - R", 0.52),
            ("Echo Tone", 0.45),
            ("Echo", 0.6),
            ("Kind", 0.0 / 8.0),
            ("Length", 0.5),
            ("#25", 0.3),
            ("Clear", 0.6),
            ("Duck", 0.3),
        ],
    ),
    p(
        "Echo",
        "Wide Ping",
        &[
            ("Time", 5.0 / 13.0),
            ("Repeats", 0.55),
            ("Sides", 0.5),
            ("Echo Tone", 0.46),
            ("Echo", 0.62),
            ("Kind", 2.0 / 8.0),
            ("Length", 0.35),
            ("#25", 0.32),
            ("Clear", 0.6),
            ("Duck", 0.25),
        ],
    ),
    p(
        "Echo",
        "Dub Tape",
        &[
            ("Time", 10.0 / 13.0),
            ("Repeats", 0.72),
            ("Sides", 0.5),
            ("Sound", 1.0 / 3.0),
            ("Echo Tone", 0.34),
            ("Echo", 0.68),
            ("FX 1", 1.0 / 12.0),
            ("FX 1 Knob 1", 0.3),
            ("FX 1 Knob 2", 0.4),
            ("FX 1 Knob 3", 0.6),
            ("FX 1 Echoes", 2.0 / 3.0),
            ("Kind", 4.0 / 8.0),
            ("Length", 0.4),
            ("#25", 0.4),
            ("Duck", 0.3),
            ("Low Cut", 0.4),
        ],
    ),
    p(
        "Echo",
        "Slap + Booth",
        &[
            ("Time", 2.0 / 13.0),
            ("Repeats", 0.08),
            ("Sides", 0.0),
            ("L - R", 0.54),
            ("Sound", 1.0 / 3.0),
            ("Echo Tone", 0.4),
            ("Echo", 0.5),
            ("Kind", 0.0 / 8.0),
            ("Length", 0.35),
            ("Distance", 0.15),
            ("#25", 0.42),
            ("Duck", 0.0),
        ],
    ),
    p(
        "Room",
        "Vocal Plate",
        &[
            ("Echo", 0.0),
            ("Repeats", 0.0),
            ("Kind", 2.0 / 8.0),
            ("Length", 0.5),
            ("Distance", 0.2),
            ("Bright", 0.6),
            ("Clear", 0.75),
            ("#25", 0.55),
            ("Duck", 0.25),
            ("Low Cut", 0.45),
        ],
    ),
    p(
        "Room",
        "Far Hall",
        &[
            ("Time", 11.0 / 13.0),
            ("Repeats", 0.3),
            ("Echo", 0.3),
            ("Echo Tone", 0.35),
            ("Kind", 3.0 / 8.0),
            ("Length", 0.55),
            ("Distance", 0.75),
            ("Bright", 0.42),
            ("Motion", 0.5),
            ("#25", 0.66),
            ("Duck", 0.15),
            ("Low Cut", 0.3),
        ],
    ),
    p(
        "Ear Candy",
        "Star Ladder",
        &[
            ("Time", 7.0 / 13.0),
            ("Repeats", 0.68),
            ("Sides", 0.5),
            ("Echo Tone", 0.55),
            ("Echo", 0.55),
            ("FX 1", 4.0 / 12.0),
            ("FX 1 Knob 1", 1.0),
            ("FX 1 Knob 2", 0.0),
            ("FX 1 Knob 3", 1.0),
            ("FX 1 Echoes", 2.0 / 3.0),
            ("Kind", 6.0 / 8.0),
            ("Length", 0.4),
            ("#25", 0.45),
            ("Duck", 0.35),
            ("Low Cut", 0.4),
        ],
    ),
    p(
        "Ear Candy",
        "Back Bloom",
        &[
            ("Time", 8.0 / 13.0),
            ("Repeats", 0.5),
            ("Sides", 0.0),
            ("L - R", 0.52),
            ("Echo", 0.66),
            ("FX 1", 5.0 / 12.0),
            ("FX 1 Knob 1", 1.0),
            ("FX 1 Knob 2", 0.6),
            ("FX 1 Knob 3", 1.0),
            ("FX 1 Echoes", 0.0 / 3.0),
            ("Kind", 5.0 / 8.0),
            ("Length", 0.3),
            ("Distance", 0.6),
            ("#25", 0.5),
            ("Duck", 0.4),
        ],
    ),
    p(
        "Ear Candy",
        "Dice Glitch",
        &[
            ("Time", 5.0 / 13.0),
            ("Repeats", 0.4),
            ("Sides", 0.5),
            ("Echo Tone", 0.58),
            ("Echo", 0.68),
            ("FX 1", 11.0 / 12.0),
            ("FX 1 Knob 1", 0.5),
            ("FX 1 Knob 2", 0.35),
            ("FX 1 Knob 3", 1.0),
            ("FX 1 Echoes", 1.0),
            ("FX 2", 10.0 / 12.0),
            ("FX 2 Knob 1", 0.4),
            ("FX 2 Knob 2", 0.35),
            ("FX 2 Knob 3", 0.8),
            ("FX 2 Echoes", 1.0),
            ("Kind", 0.0 / 8.0),
            ("Length", 0.3),
            ("#25", 0.2),
            ("Duck", 0.35),
            ("Low Cut", 0.5),
        ],
    ),
    p(
        "Ear Candy",
        "Frozen Cloud",
        &[
            ("Time", 8.0 / 13.0),
            ("Repeats", 0.85),
            ("Sides", 0.5),
            ("Echo Tone", 0.4),
            ("Echo", 0.42),
            ("FX 1", 1.0),
            ("FX 1 Knob 1", 0.7),
            ("FX 1 Knob 2", 0.8),
            ("FX 1 Knob 3", 1.0),
            ("FX 1 Echoes", 0.0 / 3.0),
            ("Kind", 5.0 / 8.0),
            ("Length", 0.85),
            ("Distance", 0.7),
            ("Motion", 0.75),
            ("#25", 0.7),
            ("Duck", 0.2),
            ("Low Cut", 0.35),
        ],
    ),
];

// ---- Distortion One (1020) ----
// `Type A` / `Type B` are places in the list of twelve (k / 11), `Route` one of four (k / 3). The first folder is for what
// is hardly heard as a distortion: a little DRIVE, a low SHAPE, and MIX for how much of it.
const DISTORTION_BANK: &[Preset] = &[
    p(
        "Saturation",
        "Warm Tape",
        &[("Type A", 1.0 / 11.0), ("Drive A", 0.25), ("Shape", 0.35)],
    ),
    p(
        "Saturation",
        "Tube Shine",
        &[
            ("Type A", 0.0 / 11.0),
            ("Drive A", 0.3),
            ("Shape", 0.3),
            ("Skew", 0.6),
            ("#7", 0.8),
        ],
    ),
    p(
        "Saturation",
        "Thick Bus",
        &[
            ("Type A", 1.0 / 11.0),
            ("Type B", 0.0 / 11.0),
            ("B On", 1.0),
            ("A - B", 0.5),
            ("Route", 1.0 / 3.0),
            ("Drive A", 0.15),
            ("Drive B", 0.2),
            ("Shape", 0.25),
            ("#7", 0.7),
        ],
    ),
    p(
        "Saturation",
        "Airy Top",
        &[
            ("Type A", 0.0 / 11.0),
            ("Drive A", 0.4),
            ("Shape", 0.3),
            ("Low", 0.75),
            ("#7", 0.5),
        ],
    ),
    p(
        "Saturation",
        "Bass That Speaks",
        &[
            ("Type A", 0.0 / 11.0),
            ("Drive A", 0.45),
            ("Shape", 0.4),
            ("Skew", 0.62),
            ("Low", 0.28),
            ("High", 0.8),
            ("#7", 0.75),
        ],
    ),
    p(
        "Drive",
        "Amp Bite",
        &[
            ("Type A", 2.0 / 11.0),
            ("Type B", 4.0 / 11.0),
            ("B On", 1.0),
            ("A - B", 0.5),
            ("Route", 1.0 / 3.0),
            ("Drive A", 0.45),
            ("Drive B", 0.3),
            ("Shape", 0.5),
            ("High", 0.85),
        ],
    ),
    p(
        "Drive",
        "808 Grit",
        &[
            ("Type A", 4.0 / 11.0),
            ("Drive A", 0.5),
            ("Shape", 0.35),
            ("Low", 0.18),
            ("High", 0.75),
            ("#7", 0.85),
        ],
    ),
    p(
        "Drive",
        "Wall Of Fuzz",
        &[
            ("Type A", 5.0 / 11.0),
            ("Type B", 7.0 / 11.0),
            ("B On", 1.0),
            ("A - B", 0.35),
            ("Drive A", 0.6),
            ("Drive B", 0.5),
            ("Shape", 0.6),
        ],
    ),
    p(
        "Creative",
        "Folded Metal",
        &[
            ("Type A", 6.0 / 11.0),
            ("Type B", 1.0),
            ("B On", 1.0),
            ("A - B", 0.4),
            ("Route", 1.0 / 3.0),
            ("Drive A", 0.45),
            ("Drive B", 0.3),
            ("Shape", 0.55),
        ],
    ),
    p(
        "Creative",
        "Broken Radio",
        &[
            ("Type A", 9.0 / 11.0),
            ("Type B", 8.0 / 11.0),
            ("B On", 1.0),
            ("A - B", 0.5),
            ("Route", 1.0 / 3.0),
            ("Drive A", 0.3),
            ("Drive B", 0.2),
            ("Shape", 0.55),
            ("Low", 0.42),
            ("High", 0.8),
        ],
    ),
    p(
        "Creative",
        "Clean Low Wild High",
        &[
            ("Type A", 1.0 / 11.0),
            ("Type B", 10.0 / 11.0),
            ("B On", 1.0),
            ("A - B", 0.55),
            ("Route", 2.0 / 3.0),
            ("Drive A", 0.12),
            ("Drive B", 0.5),
            ("Shape", 0.4),
        ],
    ),
];

#[cfg(test)]
mod tests;

// ---- OTT (1015) ----
// `Depth` is the overall amount, `Up` / `Down` how far quiet parts are lifted and loud ones pressed, `Time` the speed
// (0.5 is the middle, 1 slower), `In` and the three band gains ±12 dB (0.5 = 0 dB). `Mix` blends the dry sound in.
const OTT_BANK: &[Preset] = &[
    // What was chosen for a whole beat (owner, 2.1.); a track has the OTT as it starts.
    p("", "Whole Beat", &[("Fat", 0.36), ("High", 0.375)]),
    p(
        "",
        "Classic OTT",
        &[
            ("Depth", 1.0),
            ("Time", 0.5),
            ("Up", 0.5),
            ("Down", 1.0),
            ("Low", 0.58),
            ("High", 0.62),
        ],
    ),
    p(
        "",
        "Gentle Glue",
        &[
            ("Depth", 0.35),
            ("Time", 0.75),
            ("Up", 0.3),
            ("Down", 0.5),
            ("Fat", 0.4),
            ("Mix", 0.8),
        ],
    ),
    p(
        "",
        "Drum Smash",
        &[
            ("Depth", 0.9),
            ("Time", 0.2),
            ("In", 0.6),
            ("Up", 0.6),
            ("Down", 1.0),
            ("Low", 0.6),
            ("Mid", 0.45),
        ],
    ),
    p(
        "",
        "Vocal Air",
        &[
            ("Depth", 0.55),
            ("Time", 0.6),
            ("Up", 0.7),
            ("Down", 0.4),
            ("Mid", 0.45),
            ("High", 0.72),
            ("Fat", 0.4),
            ("Mix", 0.7),
        ],
    ),
    p(
        "",
        "Bass Tamer",
        &[
            ("Depth", 0.7),
            ("Time", 0.4),
            ("Up", 0.2),
            ("Down", 0.9),
            ("Low", 0.42),
            ("Mid", 0.55),
            ("High", 0.4),
        ],
    ),
];
