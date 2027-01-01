//! Sting's params (type 1017), in the order of the audio crate (`honeydew_audio::sting`).

use honeydew_audio::{sting as s, sting_effects as fx, sting_line as line, sting_voice as voice};

use super::{Display, Fmt, ModuleSpec, ParamSpec as P};

const fn percent(name: &'static str, which: usize) -> P {
    let p = P::cont(name, s::DEFAULTS[which], Display::linear(0.0, 100.0, 0, ""));
    // A reset of exactly the middle would make it a knob with two sides ([`P::bipolar`]), and none of these is.
    if p.reset == 0.5 {
        p.with_reset(0.499_99)
    } else {
        p
    }
}

const fn choice(name: &'static str, which: usize, of: &'static [&'static str]) -> P {
    P::menu(name, s::DEFAULTS[which], of)
}

/// A whole number from `min` on, one of `count`.
const fn number(name: &'static str, which: usize, min: i32, count: u32) -> P {
    let fmt = Fmt::new(0, "");
    P::cont(name, s::DEFAULTS[which], Display::Steps { min, count, fmt })
}

const PLACES: [[&str; s::PLACE_PARAMS]; s::PLACES] = [
    [
        "FX 1",
        "FX 1 Knob 1",
        "FX 1 Knob 2",
        "FX 1 Accent",
        "FX 1 Mix",
    ],
    [
        "FX 2",
        "FX 2 Knob 1",
        "FX 2 Knob 2",
        "FX 2 Accent",
        "FX 2 Mix",
    ],
    [
        "FX 3",
        "FX 3 Knob 1",
        "FX 3 Knob 2",
        "FX 3 Accent",
        "FX 3 Mix",
    ],
];
const CHANGES: [&str; 5] = [
    "Change Rhythm",
    "Change Note",
    "Change Accent",
    "Change Slide",
    "Change Roll",
];

static PARAM_SPECS: [P; s::PARAMS] = {
    let mut p = [P::plain("", 0.0); s::PARAMS];
    // The chain's entries, the steps and the mark have no knob.
    let mut k = 0;
    while k < s::PARAMS {
        p[k] = P::plain("", s::DEFAULTS[k]);
        k += 1;
    }
    p[0] = P::ENABLE;
    p[s::WAVE] = choice("Wave", s::WAVE, &voice::WAVES);
    p[s::SHAPE] = percent("Shape", s::SHAPE);
    p[s::SUB] = percent("Sub", s::SUB);
    p[s::THICK] = percent("Thick", s::THICK);
    p[s::GLIDE] = percent("Glide", s::GLIDE);
    p[s::FILTER] = choice("Filter", s::FILTER, &voice::FILTERS);
    p[s::CUTOFF] = percent("Cutoff", s::CUTOFF);
    p[s::RESO] = percent("Reso", s::RESO);
    p[s::ENV] = percent("Env", s::ENV);
    p[s::ATTACK] = percent("Attack", s::ATTACK);
    p[s::DECAY] = percent("Decay", s::DECAY);
    p[s::ACCENT] = percent("Accent", s::ACCENT);
    p[s::BITE] = percent("Bite", s::BITE);
    p[s::DRIVE_KIND] = choice("Drive Type", s::DRIVE_KIND, &voice::DRIVES);
    p[s::DRIVE] = percent("Drive", s::DRIVE);
    k = 0;
    while k < s::PLACES {
        let at = s::FX0 + k * s::PLACE_PARAMS;
        p[at] = choice(PLACES[k][0], at, &fx::KINDS);
        let mut n = 1;
        while n < s::PLACE_PARAMS {
            p[at + n] = percent(PLACES[k][n], at + n);
            n += 1;
        }
        k += 1;
    }
    p[s::SCALE] = choice("Scale", s::SCALE, &s::SCALES);
    p[s::ROOT] = choice("Key", s::ROOT, &s::ROOTS);
    p[s::OCTAVE] = number("Octave", s::OCTAVE, -2, 5);
    p[s::RATE] = choice("Rate", s::RATE, &s::RATE_NAMES);
    p[s::GATE] = percent("Gate", s::GATE);
    p[s::SLOT] = choice("Pattern", s::SLOT, &["A", "B", "C", "D"]);
    p[s::ENGINE] = choice("Engine", s::ENGINE, &line::ENGINES);
    p[s::WILD] = percent("Wild", s::WILD);
    p[s::DENSITY] = percent("Density", s::DENSITY);
    p[s::RANGE] = percent("Range", s::RANGE);
    p[s::ACCENTS] = percent("Accents", s::ACCENTS);
    p[s::SLIDES] = percent("Slides", s::SLIDES);
    p[s::VARY] = percent("Vary", s::VARY);
    k = 0;
    while k < CHANGES.len() {
        p[s::CHANGE0 + k] = P::toggle(CHANGES[k], 1.0);
        k += 1;
    }
    p[s::CHAIN_ON] = P::toggle("Chain", 0.0);
    p[s::GROOVE] = choice("Groove", s::GROOVE, &line::GROOVES);
    p[s::MORPH] = percent("Morph", s::MORPH);
    p[s::DEPTH] = percent("Depth", s::DEPTH);
    p[s::PLAY] = choice("Play", s::PLAY, &line::PLAYS);
    p[s::LENGTH] = number("Steps", s::LENGTH, 1, 16);
    p[s::REPEAT] = number("Repeat", s::REPEAT, 0, 5);
    p[s::TURN_RHYTHM] = number("Turn Rhythm", s::TURN_RHYTHM, 0, 16);
    p[s::TURN_NOTE] = number("Turn Note", s::TURN_NOTE, 0, 16);
    p[s::TURN_ACCENT] = number("Turn Accent", s::TURN_ACCENT, 0, 16);
    p[s::MIRROR] = percent("Mirror", s::MIRROR);
    p[s::SPREAD] = percent("Spread", s::SPREAD);
    p[s::THIN] = percent("Thin", s::THIN);
    p[s::FILL] = P::toggle("Fill", 0.0);
    p
};

pub static MODULE: ModuleSpec = ModuleSpec::instrument(
    s::STING,
    "Sting",
    "Sting",
    &PARAM_SPECS,
    &["SEQ", "SOUND", "DRIVE"],
);

#[cfg(test)]
mod tests {
    use super::*;

    /// The Sting's own copy of the project scales (the audio crate cannot read the song module) stays equal to it.
    #[test]
    fn the_scales_are_the_projects() {
        use crate::song::scales as project;
        assert_eq!(s::SCALES, project::SCALES);
        assert_eq!(s::SCALE_MASKS, project::SCALE_MASKS);
        assert_eq!(s::SCALES[s::DEFAULT_SCALE], "Minor Natural");
    }

    /// Every param has a spec, and the defaults of the specs are the audio crate's.
    #[test]
    fn the_specs_cover_every_param() {
        assert_eq!(MODULE.params.len(), s::PARAMS);
    }
}
