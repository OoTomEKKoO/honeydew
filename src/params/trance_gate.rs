//! The Trance Gate's params and value texts (module type 1016, Honeydew's own effect), in the engine's order and laws
//! (`honeydew_audio::trance_gate`). The step levels and ties have no names (nothing to automate or to read as text):
//! they are the pattern, drawn and edited in the card's window.

use honeydew_audio::trance_gate as g;

use super::{Display, Fmt, ModuleSpec, ParamSpec as P};

/// The Rate list, in the engine's order (`g::RATES`).
const RATES: &[&str] = &["1/32", "1/16", "1/8", "1/4", "1/16T", "1/8T"];

/// The play modes (`g::MODES`) and the renewal of a random pattern (`g::REGENS`).
const MODES: &[&str] = &[
    "Forward",
    "Backward",
    "Ping-Pong",
    "Pendulum",
    "Random",
    "Drunk",
];
const REGENS: &[&str] = &["Off", "Every round", "Every 2", "Every 4", "Every 8"];

/// One pattern for both channels, or one for each.
const LANES: &[&str] = &["Linked", "Split"];

static PARAM_SPECS: [P; g::PARAMS] = {
    let mut p = [P::plain("", 0.0); g::PARAMS];
    p[0] = P::ENABLE;
    p[g::RATE] = P::menu("Rate", g::DEFAULTS[g::RATE], RATES);
    p[g::STEPS] = P::cont(
        "Steps",
        g::DEFAULTS[g::STEPS],
        Display::Steps {
            min: 1,
            count: g::MAX_STEPS as u32,
            fmt: Fmt::new(0, ""),
        },
    );
    // 0.5 … 50 ms.
    p[g::ATTACK] = P::cont(
        "Attack",
        g::DEFAULTS[g::ATTACK],
        Display::exp(0.5, 50.0, 1, " ms"),
    );
    p[g::RELEASE] = P::cont(
        "Release",
        g::DEFAULTS[g::RELEASE],
        Display::exp(0.5, 50.0, 1, " ms"),
    );
    p[g::DEPTH] = P::cont(
        "Depth",
        g::DEFAULTS[g::DEPTH],
        Display::linear(0.0, 100.0, 0, " %"),
    );
    p[g::MODE] = P::menu("Mode", g::DEFAULTS[g::MODE], MODES);
    p[g::REGEN] = P::menu("New Pattern", g::DEFAULTS[g::REGEN], REGENS);
    p[g::DENSITY] = P::cont(
        "Density",
        g::DEFAULTS[g::DENSITY],
        Display::linear(0.0, 100.0, 0, " %"),
    );
    p[g::SWING] = P::cont(
        "Swing",
        g::DEFAULTS[g::SWING],
        Display::linear(0.0, 100.0, 0, " %"),
    );
    p[g::LANES] = P::menu("Lanes", g::DEFAULTS[g::LANES], LANES);
    let mut i = 0;
    while i < g::MAX_STEPS {
        p[g::R_LEVEL0 + i] = P::plain("", g::DEFAULTS[g::R_LEVEL0 + i]);
        p[g::R_TIE0 + i] = P::plain("", 0.0);
        p[g::LEVEL0 + i] = P::plain("", g::DEFAULTS[g::LEVEL0 + i]);
        p[g::TIE0 + i] = P::plain("", 0.0);
        i += 1;
    }
    p
};

/// The module.
pub static MODULE: ModuleSpec = ModuleSpec::effect(
    g::TRANCE_GATE,
    "Trance Gate",
    "Trance Gate",
    false,
    &PARAM_SPECS,
    &[],
);
