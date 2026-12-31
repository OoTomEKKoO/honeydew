//! The Wavetable Osc's params (type 1011), the first module of the modular rack (ROADMAP section A).
//!
//! The order is the audio crate's (`honeydew_audio::wavetable_osc`): the engine sets param `i` on its param `i`.

use honeydew_audio::wavetable_osc as w;

use super::{Display, ModuleSpec, ParamSpec as P};

/// The Table param's items, as `honeydew_audio::wavetable_osc` lays them out. The card opens the sample browser instead of
/// a menu of them.
const TABLE_NAMES: [&str; w::TABLE_ITEMS] = {
    let mut names = ["Custom"; w::TABLE_ITEMS];
    let mut i = 0;
    while i < w::CUSTOM_TABLE {
        names[i] = w::table_name(i);
        i += 1;
    }
    names
};
const OCTAVES: &[&str] = &["-4", "-3", "-2", "-1", "0", "+1", "+2", "+3", "+4"];
const VOICES: &[&str] = &["1", "2", "3", "4", "5", "6", "7", "8"];

/// A fine knob: ±100 cents shown as whole cents; the middle is 0.
const fn tune(name: &'static str, span: f64, unit: &'static str) -> P {
    P::cont(name, 0.5, Display::linear(-span, span, 0, unit)).with_reset(0.5)
}

/// A skew knob: shown -100…+100, its reset the middle.
const fn skew_spec(name: &'static str, which: usize) -> P {
    P::cont(
        name,
        w::DEFAULTS[which],
        Display::linear(-100.0, 100.0, 0, ""),
    )
    .with_reset(0.5)
}

const PARAM_SPECS: [P; w::PARAMS] = {
    let mut p = [P::ENABLE; w::PARAMS];
    p[w::LEVEL] = P::cont(
        "Level",
        w::DEFAULTS[w::LEVEL],
        Display::linear(0.0, 100.0, 0, " %"),
    );
    p[w::PAN] = P::cont("Pan", 0.5, Display::linear(-100.0, 100.0, 0, " %")).with_reset(0.5);
    p[w::TABLE] = P::menu("Table", w::DEFAULTS[w::TABLE], &TABLE_NAMES);
    p[w::POSITION] = P::cont("WT Pos", 0.0, Display::linear(0.0, 100.0, 0, " %"));
    p[w::OCT] = P::menu("Octave", 0.5, OCTAVES);
    p[w::SEMI] = tune("Semi", 12.0, "");
    p[w::FINE] = tune("Fine", 100.0, " ct");
    p[w::PHASE] = P::cont("Phase", 0.0, Display::linear(0.0, 360.0, 0, "°"));
    p[w::RAND] = P::cont("Rand", 0.0, Display::linear(0.0, 100.0, 0, ""));
    p[w::UNISON] = P::menu("Unison", 0.0, VOICES);
    p[w::DETUNE] = P::cont("Detune", 0.25, Display::linear(0.0, 100.0, 0, " %"));
    p[w::BLEND] = P::cont("Blend", 0.75, Display::linear(0.0, 100.0, 0, " %"));
    p[w::SPREAD] = P::cont("Stereo", 0.5, Display::linear(0.0, 100.0, 0, " %"));
    p[w::WARP1_MODE] = P::menu("Warp 1", 0.0, &w::WARP_MODES);
    p[w::WARP1_AMOUNT] = P::cont("Warp 1 Amount", 0.0, Display::linear(0.0, 100.0, 0, " %"));
    p[w::WARP2_MODE] = P::menu("Warp 2", 0.0, &w::WARP_MODES);
    p[w::WARP2_AMOUNT] = P::cont("Warp 2 Amount", 0.0, Display::linear(0.0, 100.0, 0, " %"));
    // The envelope times on the exponential law of `honeydew_audio::wavetable_osc::envelope_seconds` (1 ms…5 s).
    p[w::ATTACK] = P::cont(
        "Attack",
        w::DEFAULTS[w::ATTACK],
        Display::exp(1.0, 5000.0, 0, " ms"),
    );
    p[w::DECAY] = P::cont(
        "Decay",
        w::DEFAULTS[w::DECAY],
        Display::exp(1.0, 5000.0, 0, " ms"),
    );
    p[w::SUSTAIN] = P::cont(
        "Sustain",
        w::DEFAULTS[w::SUSTAIN],
        Display::linear(0.0, 100.0, 0, " %"),
    );
    p[w::RELEASE] = P::cont(
        "Release",
        w::DEFAULTS[w::RELEASE],
        Display::exp(1.0, 5000.0, 0, " ms"),
    );
    // The skew of a stage, shown -100…+100 (0 is straight): the Level knob turns into one while an envelope knob is held.
    p[w::ATTACK_SKEW] = skew_spec("Attack Skew", w::ATTACK_SKEW);
    p[w::DECAY_SKEW] = skew_spec("Decay Skew", w::DECAY_SKEW);
    p[w::RELEASE_SKEW] = skew_spec("Release Skew", w::RELEASE_SKEW);
    p[w::PLAY] = P::menu("Play", 0.0, &w::PLAY_MODES);
    p[w::GLIDE] = P::cont("Glide", 0.0, Display::linear(0.0, 100.0, 0, " %"));
    p[w::STACK] = P::menu("Stack", 0.0, &w::STACKS);
    p[w::SUB] = P::cont("Sub", 0.0, Display::linear(0.0, 100.0, 0, " %"));
    p[w::DRIFT] = P::cont("Drift", 0.0, Display::linear(0.0, 100.0, 0, " %"));
    p[w::HOLD] = P::cont(
        "Hold",
        w::DEFAULTS[w::HOLD],
        Display::exp(1.0, 5000.0, 0, " ms"),
    );
    p[w::VARY] = P::cont("Vary", 0.0, Display::linear(0.0, 100.0, 0, " %"));
    p
};

/// The module. Not in [`super::instruments`]: that is FL Studio Mobile's instruments.
pub static MODULE: ModuleSpec = ModuleSpec::instrument(
    w::WAVETABLE_OSC,
    "Wavetable Osc",
    "Wavetable Osc",
    &PARAM_SPECS,
    &[],
);
