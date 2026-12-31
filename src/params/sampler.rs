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

/// The way of the head: backwards, standing in the middle, forwards.
const fn scan(name: &'static str, which: usize) -> P {
    P::cont(
        name,
        s::DEFAULTS[which],
        Display::linear(-200.0, 200.0, 0, " %"),
    )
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

static PARAM_SPECS: [P; s::PARAMS] = {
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
    p[s::R_FOLD] = percent("Fold", s::R_FOLD);
    p[s::R_CRUSH] = percent("Bit Crush", s::R_CRUSH);
    p[s::R_RING] = percent("Ring", s::R_RING);
    p[s::R_GATE] = percent("Gate", s::R_GATE);
    p[s::R_SMEAR] = percent("Smear", s::R_SMEAR);
    p[s::R_MIX] = percent("Form Mix", s::R_MIX);
    p[s::R_RING_TO] = choice("Ring To", s::R_RING_TO, &s::RINGS);
    p[s::C_WARP2] = percent("Warp 2", s::C_WARP2);
    p[s::C_FM] = percent("Cycle FM", s::C_FM);
    p[s::C_FOLD] = percent("Cycle Fold", s::C_FOLD);
    p[s::C_UNISON] = P::cont("Unison", 0.0, Display::linear(1.0, 7.0, 0, ""));
    p[s::C_DETUNE] = percent("Detune", s::C_DETUNE);
    p[s::C_STEREO] = percent("Cycle Stereo", s::C_STEREO);
    p[s::C_WARP2_KIND] = choice("Warp 2 Mode", s::C_WARP2_KIND, &s::WARPS2);
    p[s::X_SHIFT] = sides("Shift", 100.0, "");
    p[s::X_GATE] = percent("Thin", s::X_GATE);
    p[s::X_SCATTER] = percent("Scramble", s::X_SCATTER);
    p[s::X_ROBOT] = percent("Robot", s::X_ROBOT);
    p[s::X_STRETCH] = P::cont("Stretch", 0.0, Display::exp(1.0, 100.0, 0, " x"));
    p[s::X_MIRROR] = percent("Flip", s::X_MIRROR);
    p[s::X_KEEP] = choice("Keep", s::X_KEEP, &s::KEEPS);
    p[s::G_SIZE_RND] = percent("Size Random", s::G_SIZE_RND);
    p[s::G_BURST] = percent("Burst", s::G_BURST);
    p[s::G_ECHO] = percent("Grain Echo", s::G_ECHO);
    p[s::G_STEREO] = percent("Grain Stereo", s::G_STEREO);
    p[s::G_NOTES] = choice("Grain Notes", s::G_NOTES, &s::GRAIN_NOTES);
    p[s::G_POSITION] = P::cont("Grain Position", 0.0, Display::linear(0.0, 100.0, 0, " %"));
    p[s::G_SPEED] =
        P::cont("Grain Speed", 0.5, Display::linear(0.0, 200.0, 0, " %")).with_reset(0.5);
    p[s::G_SHAPE] = choice("Grain Shape", s::G_SHAPE, &s::SHAPES);
    p[s::C_SCAN] = scan("Cycle Scan", s::C_SCAN);
    p[s::G_SCAN] = scan("Grain Scan", s::G_SCAN);
    p[s::G_EDGE] = percent("Grain Edge", s::G_EDGE);
    p[s::G_TIMING] = percent("Grain Timing", s::G_TIMING);
    p[s::G_COLOR] = percent("Grain Color", s::G_COLOR);
    p[s::R_PUNCH] = percent("Form Punch", s::R_PUNCH);
    p[s::X_POSITION] = P::cont(
        "Spectral Position",
        0.0,
        Display::linear(0.0, 100.0, 0, " %"),
    );
    p[s::X_SCAN] = scan("Spectral Scan", s::X_SCAN);
    p[s::G_PACK] = choice("Grain Density", s::G_PACK, &s::PACKS);
    p[s::G_OVERLAP] = P::cont(
        "Grain Overlap",
        s::DEFAULTS[s::G_OVERLAP],
        Display::exp(1.0, 16.0, 1, " x"),
    );
    p[s::G_GLIDE] = sides("Grain Glide", 30.0, "");
    p[s::G_EVEN] = percent("Grain Even", s::G_EVEN);
    p[s::G_SWARM] = percent("Swarm", s::G_SWARM);
    p[s::G_FEEDBACK] = percent("Grain Feedback", s::G_FEEDBACK);
    p[s::G_FORMANT] = sides("Grain Formant", 12.0, "");
    p[s::G_HITS] = choice("Grain Hits", s::G_HITS, &OFF_ON);
    p[s::X_LIFE] = percent("Life", s::X_LIFE);
    p[s::X_RELEASE] = percent("Space Release", s::X_RELEASE);
    p[s::X_DELAY] = P::cont("Space Delay", 0.0, Display::linear(0.0, 640.0, 0, " ms"));
    p[s::X_TILT] = sides("Space Low / High", 100.0, "");
    p[s::X_FEEDBACK] = percent("Space Feedback", s::X_FEEDBACK);
    p[s::BENDS[0]] = sides("Attack Curve", 100.0, "");
    p[s::BENDS[1]] = sides("Decay Curve", 100.0, "");
    p[s::BENDS[2]] = sides("Release Curve", 100.0, "");
    p[s::F_HOLD] = time("Filter Hold", s::F_HOLD);
    p[s::F_SUSTAIN] = percent("Filter Sustain", s::F_SUSTAIN);
    p[s::F_BENDS[0]] = sides("Filter Attack Curve", 100.0, "");
    p[s::F_BENDS[1]] = sides("Filter Decay Curve", 100.0, "");
    p
};

pub static MODULE: ModuleSpec =
    ModuleSpec::instrument(s::SAMPLER, "Sampler", "Sampler", &PARAM_SPECS, &[]);
