//! The OTT's params and value texts (module type 1015, Honeydew's own effect), in the engine's order and laws
//! (`honeydew_audio::ott`). Output level and dry/wet mix are the rack's common Post Gain and Mix.

use honeydew_audio::ott as o;

use super::{Display, ModuleSpec, ParamSpec as P};

const PERCENT: Display = Display::linear(0.0, 100.0, 0, " %");
const DECIBELS: Display = Display::linear(-12.0, 12.0, 1, " dB");

static PARAM_SPECS: [P; o::PARAMS] = {
    let mut p = [P::ENABLE; o::PARAMS];
    p[o::DEPTH] = P::cont("Depth", o::DEFAULTS[o::DEPTH], PERCENT);
    // 0.25x…4x the detectors' times: low is fast, high slow.
    p[o::TIME] = P::cont(
        "Time",
        o::DEFAULTS[o::TIME],
        Display::exp(0.25, 4.0, 2, " x"),
    );
    p[o::IN_GAIN] = P::cont("In", o::DEFAULTS[o::IN_GAIN], DECIBELS);
    p[o::UP] = P::cont("Up", o::DEFAULTS[o::UP], PERCENT);
    p[o::DOWN] = P::cont("Down", o::DEFAULTS[o::DOWN], PERCENT);
    p[o::LOW] = P::cont("Low", o::DEFAULTS[o::LOW], DECIBELS);
    p[o::MID] = P::cont("Mid", o::DEFAULTS[o::MID], DECIBELS);
    p[o::HIGH] = P::cont("High", o::DEFAULTS[o::HIGH], DECIBELS);
    p[o::FAT] = P::cont("Fat", o::DEFAULTS[o::FAT], PERCENT);
    // The bands' own lines, moved by dragging them in the picture (the knobs' lines stay): ±24 dB.
    let names = [
        "Low Down",
        "Mid Down",
        "High Down",
        "Low Up",
        "Mid Up",
        "High Up",
    ];
    let mut b = 0;
    while b < 6 {
        p[o::DOWN_OFF + b] = P::cont(
            names[b],
            o::DEFAULTS[o::DOWN_OFF + b],
            Display::linear(-24.0, 24.0, 1, " dB"),
        );
        b += 1;
    }
    p
};

/// The module. Not in [`super::modules`]: that is FL Studio Mobile's effects.
pub static MODULE: ModuleSpec = ModuleSpec::effect(o::OTT, "OTT", "OTT", false, &PARAM_SPECS, &[]);
