//! The Sampler's params (type 1018), in the order of the audio crate (`honeydew_audio::sampler`).

use honeydew_audio::sampler as s;

use super::{Display, ModuleSpec, ParamSpec as P};

const MODES: [&str; 5] = ["Repitch", "Cycles", "Texture", "Spectral", "Grains"];
const CHARACTERS: [&str; 3] = ["1", "2", "3"];
const LOOPS: [&str; 3] = ["Off", "Forward", "Ping"];
const RELEASES: [&str; 2] = ["Stop", "Play On"];
const OFF_ON: [&str; 2] = ["Off", "On"];

/// A knob from 0 to 100.
const fn percent(name: &'static str, which: usize) -> P {
    P::cont(name, s::DEFAULTS[which], Display::linear(0.0, 100.0, 0, ""))
}

/// A knob to either side of its middle.
const fn sides(name: &'static str, span: f64, unit: &'static str) -> P {
    P::cont(name, 0.5, Display::linear(-span, span, 0, unit)).with_reset(0.5)
}

const fn time(name: &'static str, which: usize) -> P {
    P::cont(
        name,
        s::DEFAULTS[which],
        Display::exp(1.0, 5000.0, 0, " ms"),
    )
}

const fn choice(name: &'static str, which: usize, of: &'static [&'static str]) -> P {
    P::menu(name, s::DEFAULTS[which], of)
}

const PARAM_SPECS: [P; s::PARAMS] = {
    let mut p = [P::ENABLE; s::PARAMS];
    p[s::LEVEL] = percent("Level", s::LEVEL);
    p[s::PAN] = sides("Pan", 100.0, "");
    p[s::MODE] = choice("Mode", s::MODE, &MODES);
    p[s::CHARACTER] = choice("Character", s::CHARACTER, &CHARACTERS);
    p[s::SPEED] = P::cont("Speed", 0.5, Display::exp(25.0, 400.0, 0, " %")).with_reset(0.5);
    p[s::DRIVE] = percent("Drive", s::DRIVE);
    p[s::WOBBLE] = percent("Wobble", s::WOBBLE);
    p[s::AGE] = percent("Age", s::AGE);
    p[s::TONE] = sides("Tone", 100.0, "");
    p[s::T_SPEED] =
        P::cont("Texture Speed", 0.5, Display::linear(0.0, 200.0, 0, " %")).with_reset(0.5);
    p[s::T_SIZE] = P::cont("Texture Size", 0.5, Display::exp(10.0, 500.0, 0, " ms"));
    p[s::T_SCATTER] = percent("Scatter", s::T_SCATTER);
    p[s::T_SHIMMER] = percent("Shimmer", s::T_SHIMMER);
    p[s::T_WIDTH] = percent("Texture Width", s::T_WIDTH);
    p[s::DENSITY] = P::cont("Density", 0.5, Display::exp(2.0, 200.0, 0, " /s"));
    p[s::G_SIZE] = P::cont("Grain Size", 0.5, Display::exp(10.0, 500.0, 0, " ms"));
    p[s::G_SPREAD] = percent("Spread", s::G_SPREAD);
    p[s::G_PITCH] = percent("Pitch Random", s::G_PITCH);
    p[s::G_REVERSE] = P::cont("Grain Reverse", 0.0, Display::linear(0.0, 100.0, 0, " %"));
    p[s::START] = P::cont("Start", 0.0, Display::linear(0.0, 100.0, 1, " %"));
    p[s::END] = P::cont("End", 1.0, Display::linear(0.0, 100.0, 1, " %"));
    p[s::LOOP_START] = P::cont("Loop Start", 0.0, Display::linear(0.0, 100.0, 1, " %"));
    p[s::LOOP] = choice("Loop", s::LOOP, &LOOPS);
    p[s::LOOP_FADE] = percent("Loop Fade", s::LOOP_FADE);
    p[s::REVERSE] = choice("Reverse", s::REVERSE, &OFF_ON);
    p[s::FREEZE] = choice("Freeze", s::FREEZE, &OFF_ON);
    p[s::SLICE] = choice("Slice", s::SLICE, &OFF_ON);
    p[s::TO_BEAT] = choice("To Beat", s::TO_BEAT, &OFF_ON);
    p[s::KEY] = choice("Key Track", s::KEY, &OFF_ON);
    p[s::ROOT] = P::cont(
        "Root",
        s::DEFAULTS[s::ROOT],
        Display::linear(0.0, 127.0, 0, ""),
    );
    p[s::BEATS] = choice("Beats", s::BEATS, &s::BEAT_LENGTHS);
    p[s::ON_RELEASE] = choice("Release Mode", s::ON_RELEASE, &RELEASES);
    p[s::PLAY] = choice("Play", s::PLAY, &s::PLAYS);
    p[s::GLIDE] = percent("Glide", s::GLIDE);
    p[s::SEMI] = sides("Semi", 24.0, "");
    p[s::FINE] = sides("Fine", 100.0, " ct");
    p[s::PITCH_ENV] = sides("Pitch Env", 24.0, "");
    p[s::PITCH_DECAY] = time("Pitch Decay", s::PITCH_DECAY);
    p[s::DRIFT] = percent("Drift", s::DRIFT);
    p[s::SHAPER] = choice("Shaper", s::SHAPER, &s::SHAPERS);
    p[s::S_DRIVE] = percent("Shaper Drive", s::S_DRIVE);
    p[s::S_BIAS] = sides("Shaper Bias", 100.0, "");
    p[s::S_CRUSH] = percent("Crush", s::S_CRUSH);
    p[s::S_TONE] = percent("Shaper Tone", s::S_TONE);
    p[s::S_MIX] = percent("Shaper Mix", s::S_MIX);
    p[s::FILTER] = choice("Filter", s::FILTER, &s::FILTERS);
    p[s::CUTOFF] = P::cont("Cutoff", 1.0, Display::exp(20.0, 20_000.0, 0, " Hz"));
    p[s::RESO] = percent("Resonance", s::RESO);
    p[s::F_ENV] = sides("Filter Env", 100.0, "");
    p[s::F_KEY] = percent("Filter Key", s::F_KEY);
    p[s::F_DRIVE] = percent("Filter Drive", s::F_DRIVE);
    p[s::F_VELOCITY] = percent("Filter Velocity", s::F_VELOCITY);
    p[s::F_ATTACK] = time("Filter Attack", s::F_ATTACK);
    p[s::F_DECAY] = time("Filter Decay", s::F_DECAY);
    p[s::ATTACK] = time("Attack", s::ATTACK);
    p[s::HOLD] = time("Hold", s::HOLD);
    p[s::DECAY] = time("Decay", s::DECAY);
    p[s::SUSTAIN] = percent("Sustain", s::SUSTAIN);
    p[s::RELEASE] = time("Release", s::RELEASE);
    p[s::VELOCITY] = percent("Velocity", s::VELOCITY);
    p[s::PUNCH] = percent("Punch", s::PUNCH);
    p[s::C_POSITION] = P::cont("Position", 0.0, Display::linear(0.0, 100.0, 0, " %"));
    p[s::C_SPEED] = P::cont(
        "Cycle Speed",
        s::DEFAULTS[s::C_SPEED],
        Display::linear(0.0, 200.0, 0, " %"),
    );
    p[s::C_WIDTH] = percent("Cycle Width", s::C_WIDTH);
    p[s::C_WARP] = percent("Warp", s::C_WARP);
    p[s::C_EVEN] = sides("Odd / Even", 100.0, "");
    p[s::X_SPEED] =
        P::cont("Spectral Speed", 0.5, Display::linear(0.0, 200.0, 0, " %")).with_reset(0.5);
    p[s::X_FORMANT] = sides("Formant", 12.0, "");
    p[s::X_BEND] = sides("Bend", 100.0, "");
    p[s::X_BLUR] = percent("Blur", s::X_BLUR);
    p[s::X_NOTE] = percent("To Note", s::X_NOTE);
    p
};

pub static MODULE: ModuleSpec =
    ModuleSpec::instrument(s::SAMPLER, "Sampler", "Sampler", &PARAM_SPECS, &[]);
