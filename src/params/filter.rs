//! FILTER's params (type 1019). The order is the audio crate's (`honeydew_audio::filter`).

use honeydew_audio::filter as f;

use super::{Display, ModuleSpec, ParamSpec as P};

const fn percent(name: &'static str, which: usize) -> P {
    P::cont(
        name,
        f::DEFAULTS[which],
        Display::linear(0.0, 100.0, 0, " %"),
    )
}

const fn time(name: &'static str, which: usize) -> P {
    P::cont(
        name,
        f::DEFAULTS[which],
        Display::exp(1.0, 5000.0, 0, " ms"),
    )
}

/// What came after the ten types, over them.
const MORE: [&str; 3] = ["Off", "Morph", "Drops"];
/// [`f::GROWL_RATIOS`] as words.
const RATIOS: [&str; 9] = [
    "1/4 x", "1/2 x", "1 x", "1.5 x", "2 x", "3 x", "4 x", "5 x", "7 x",
];

/// The three keys as their places; what each says is the type's ([`f::options`]).
const KEYS: [&str; 3] = ["1", "2", "3"];

const PARAM_SPECS: [P; f::PARAMS] = {
    let mut p = [P::ENABLE; f::PARAMS];
    p[f::TYPE] = P::menu("Type", f::DEFAULTS[f::TYPE], &f::TYPES);
    p[f::CHARACTER] = P::menu("Character", f::DEFAULTS[f::CHARACTER], &f::CHARACTERS);
    p[f::CUTOFF] = P::cont(
        "Cutoff",
        f::DEFAULTS[f::CUTOFF],
        Display::exp(20.0, 20_000.0, 0, " Hz"),
    );
    p[f::RESO] = percent("Resonance", f::RESO);
    p[f::SHAPE] = percent("Shape", f::SHAPE);
    p[f::DRIVE] = percent("Drive", f::DRIVE);
    p[f::STEREO] = percent("Stereo", f::STEREO);
    p[f::LEVEL] = P::cont(
        "Level",
        f::DEFAULTS[f::LEVEL],
        Display::linear(-24.0, 12.0, 1, " dB"),
    );
    p[f::OPTION] = P::menu("Option", f::DEFAULTS[f::OPTION], &KEYS);
    p[f::ENV_AMOUNT] = P::cont(
        "Env Amount",
        f::DEFAULTS[f::ENV_AMOUNT],
        Display::linear(-100.0, 100.0, 0, ""),
    )
    .with_reset(0.5);
    p[f::ATTACK] = time("Attack", f::ATTACK);
    p[f::DECAY] = time("Decay", f::DECAY);
    p[f::SUSTAIN] = percent("Sustain", f::SUSTAIN);
    p[f::RELEASE] = time("Release", f::RELEASE);
    p[f::KEY] = percent("Key Track", f::KEY);
    p[f::CURVE] = P::cont(
        "Env Curve",
        f::DEFAULTS[f::CURVE],
        Display::linear(-100.0, 100.0, 0, ""),
    )
    .with_reset(0.5);
    p[f::HOLD] = P::cont(
        "Hold",
        f::DEFAULTS[f::HOLD],
        Display::exp(1.0, 5000.0, 0, " ms"),
    );
    p[f::MORE] = P::menu("Type 2", f::DEFAULTS[f::MORE], &MORE);
    p[f::GROWL] = percent("Growl", f::GROWL);
    p[f::GROWL_PITCH] = P::menu("Growl Pitch", f::DEFAULTS[f::GROWL_PITCH], &RATIOS);
    p[f::RANGE] = percent("Env Range", f::RANGE);
    let names = ["Attack Bend", "Decay Bend", "Release Bend"];
    let mut k = 0;
    while k < 3 {
        let which = f::BENDS[k];
        p[which] = P::cont(
            names[k],
            f::DEFAULTS[which],
            Display::linear(-100.0, 100.0, 0, ""),
        )
        .with_reset(0.5);
        k += 1;
    }
    p
};

/// The module. Not in [`super::modules`]: that is the song format's effects, which have a Filter of their own.
pub static MODULE: ModuleSpec = ModuleSpec::effect(
    f::FILTER,
    "Filter One",
    "Filter One",
    false,
    &PARAM_SPECS,
    &[],
);
