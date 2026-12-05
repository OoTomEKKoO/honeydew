//! The FM Mod's params (type 1012), the second module of the modular rack: phase modulation of the osc below it by the
//! osc above it. The order is the audio crate's (`honeydew_audio::fm_mod`).

use honeydew_audio::fm_mod as f;

use super::{Display, ModuleSpec, ParamSpec as P};

const PARAM_SPECS: [P; f::PARAMS] = {
    let mut p = [P::ENABLE; f::PARAMS];
    p[f::AMOUNT] = P::cont(
        "Amount",
        f::DEFAULTS[f::AMOUNT],
        Display::linear(0.0, 100.0, 0, " %"),
    );
    p[f::MOD_LEVEL] = P::cont(
        "Mod Level",
        f::DEFAULTS[f::MOD_LEVEL],
        Display::linear(0.0, 100.0, 0, " %"),
    );
    p[f::VELOCITY] = P::cont(
        "Velocity",
        f::DEFAULTS[f::VELOCITY],
        Display::linear(0.0, 100.0, 0, " %"),
    );
    p[f::KEY_TRACK] = P::cont(
        "Key Track",
        f::DEFAULTS[f::KEY_TRACK],
        Display::linear(0.0, 100.0, 0, " %"),
    );
    p[f::ALIAS] = P::menu("Anti-Alias", f::DEFAULTS[f::ALIAS], &f::ALIAS_ITEMS);
    // The amount's envelope times on the law of the Wavetable Osc's (1 ms…5 s).
    p[f::ATTACK] = P::cont(
        "Attack",
        f::DEFAULTS[f::ATTACK],
        Display::exp(1.0, 5000.0, 0, " ms"),
    );
    // Decay at 100 % holds the Amount; less fades it out, the sooner the lower (the engine's law is the Attack's).
    p[f::DECAY] = P::cont(
        "Decay",
        f::DEFAULTS[f::DECAY],
        Display::linear(0.0, 100.0, 0, " %"),
    );
    // Sustain and Release have no knob any more (the engine ignores them); the slots keep older songs loading.
    p[f::SUSTAIN] = P::cont(
        "Sustain",
        f::DEFAULTS[f::SUSTAIN],
        Display::linear(0.0, 100.0, 0, " %"),
    );
    p[f::RELEASE] = P::cont(
        "Release",
        f::DEFAULTS[f::RELEASE],
        Display::exp(1.0, 5000.0, 0, " ms"),
    );
    p[f::MULTIPLIER] = P::menu(
        "Amount Multiplier",
        f::DEFAULTS[f::MULTIPLIER],
        &f::MULTIPLIER_ITEMS,
    );
    p
};

/// The module. Not in [`super::instruments`]: that is FL Studio Mobile's instruments.
pub static MODULE: ModuleSpec =
    ModuleSpec::instrument(f::FM_MOD, "FM Mod", "FM Mod", &PARAM_SPECS, &[]);
