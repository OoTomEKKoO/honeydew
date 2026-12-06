//! The Dual Filter's params (type 1013): two parallel filters of the modular rack. The order is the audio crate's
//! (`honeydew_audio::dual_filter`).

use honeydew_audio::dual_filter as d;

use super::{Display, ModuleSpec, ParamSpec as P};

/// A knob shown as 0…100 %.
const fn percent(name: &'static str, which: usize) -> P {
    P::cont(
        name,
        d::DEFAULTS[which],
        Display::linear(0.0, 100.0, 0, " %"),
    )
}

/// A knob or field that is centred: shown −100…+100, its reset the middle.
const fn centred(name: &'static str, which: usize) -> P {
    P::cont(
        name,
        d::DEFAULTS[which],
        Display::linear(-100.0, 100.0, 0, ""),
    )
    .with_reset(0.5)
}

const PARAM_SPECS: [P; d::PARAMS] = {
    let mut p = [P::ENABLE; d::PARAMS];
    p[d::TYPE1] = P::menu("Type 1", d::DEFAULTS[d::TYPE1], &d::TYPES);
    p[d::TYPE2] = P::menu("Type 2", d::DEFAULTS[d::TYPE2], &d::TYPES);
    p[d::CUTOFF] = P::cont(
        "Cutoff 1",
        d::DEFAULTS[d::CUTOFF],
        Display::exp(d::CUTOFF_MIN as f64, d::CUTOFF_MAX as f64, 0, " Hz"),
    );
    p[d::RES] = percent("Resonance 1", d::RES);
    p[d::DRIVE] = percent("Drive 1", d::DRIVE);
    p[d::CUTOFF2] = P::cont(
        "Cutoff 2",
        d::DEFAULTS[d::CUTOFF2],
        Display::exp(d::CUTOFF_MIN as f64, d::CUTOFF_MAX as f64, 0, " Hz"),
    );
    p[d::RES2] = percent("Resonance 2", d::RES2);
    p[d::DRIVE2] = percent("Drive 2", d::DRIVE2);
    p[d::FAT] = percent("Fat", d::FAT);
    p[d::PAN] = centred("Pan", d::PAN);
    p[d::VAR1] = percent("Var 1", d::VAR1);
    p[d::VAR2] = percent("Var 2", d::VAR2);
    p[d::DRY_WET] = percent("Dry/Wet", d::DRY_WET);
    p[d::LINK] = P::menu("Link", d::DEFAULTS[d::LINK], &d::LINKS);
    p[d::P_BAL] = centred("Balance", d::P_BAL);
    p[d::KEY] = percent("Key", d::KEY);
    p[d::ENV_AMOUNT] = centred("Env", d::ENV_AMOUNT);
    p[d::OFFSET] = P::cont(
        "Offset",
        d::DEFAULTS[d::OFFSET],
        Display::linear(-48.0, 48.0, 0, " st"),
    )
    .with_reset(0.5);
    p[d::DRIFT] = percent("Drift", d::DRIFT);
    p[d::ATTACK] = P::cont(
        "Attack",
        d::DEFAULTS[d::ATTACK],
        Display::exp(1.0, 5000.0, 0, " ms"),
    );
    p[d::DECAY] = P::cont(
        "Decay",
        d::DEFAULTS[d::DECAY],
        Display::exp(1.0, 5000.0, 0, " ms"),
    );
    p[d::SUSTAIN] = percent("Sustain", d::SUSTAIN);
    p[d::LEVEL] = P::cont(
        "Level",
        d::DEFAULTS[d::LEVEL],
        Display::linear(-24.0, 12.0, 1, " dB"),
    );
    p[d::RELEASE] = P::cont(
        "Release",
        d::DEFAULTS[d::RELEASE],
        Display::exp(1.0, 5000.0, 0, " ms"),
    );
    p[d::ATTACK_SKEW] = centred("Attack Skew", d::ATTACK_SKEW);
    p[d::DECAY_SKEW] = centred("Decay Skew", d::DECAY_SKEW);
    p[d::RELEASE_SKEW] = centred("Release Skew", d::RELEASE_SKEW);
    p
};

/// The module. Not in [`super::modules`]: that is the song format's effects.
pub static MODULE: ModuleSpec = ModuleSpec::effect(
    d::DUAL_FILTER,
    "Dual Filter",
    "Dual Filter",
    false,
    &PARAM_SPECS,
    &[],
);
