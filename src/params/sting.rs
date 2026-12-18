//! Sting's params (type 1017): the Transistor Bass's fourteen, the voice extras, the generator's controls and the
//! pattern slots. The order is the audio crate's (`honeydew_audio::sting`): the engine sets param `i` on its param `i`.

use honeydew_audio::sting as s;

use super::{Display, Fmt, ModuleSpec, ParamSpec as P};

const PERCENT: Display = Display::linear(0.0, 100.0, 0, "");
const BIPOLAR: Display = Display::linear(-100.0, 100.0, 0, "");

static PARAM_SPECS: [P; s::PARAMS] = {
    let mut p = [P::plain("", 0.0); s::PARAMS];
    p[0] = P::ENABLE;
    p[1] = P::plain("Waveform", s::DEFAULTS[1]);
    p[2] = P::plain("Cutoff", s::DEFAULTS[2]);
    p[3] = P::plain("Reso", s::DEFAULTS[3]);
    p[4] = P::plain("Env Mod", s::DEFAULTS[4]);
    p[5] = P::plain("Decay", s::DEFAULTS[5]);
    p[6] = P::plain("Accent", s::DEFAULTS[6]);
    p[7] = P::toggle("", 0.0);
    p[8] = P::plain("", s::DEFAULTS[8]);
    p[9] = P::plain("", s::DEFAULTS[9]);
    p[10] = P::plain("", s::DEFAULTS[10]);
    p[11] = P::plain("", s::DEFAULTS[11]);
    p[12] = P::plain("", s::DEFAULTS[12]);
    p[13] = P::plain("", s::DEFAULTS[13]);
    p[s::SUB] = P::cont("Sub", 0.0, PERCENT);
    p[s::DETUNE] = P::cont("Detune", 0.0, PERCENT);
    p[s::SLOPE] = P::menu(
        "Filter",
        0.0,
        // The six of the first version keep the places an old song's value rounds to on ten items (0, 2, 4, 5, 7, 9).
        &[
            "LP 24",
            "LP 18",
            "LP 12",
            "LP 12 Peak",
            "LP 6",
            "Band",
            "Band 12",
            "High",
            "High 12",
            "Notch",
        ],
    );
    p[s::SLIDE_TIME] = P::cont("Slide Time", 0.5, PERCENT);
    p[s::WOBBLE] = P::cont("Wobble", 0.0, PERCENT);
    p[s::KEY_TRACK] = P::cont("Key Track", 0.5, PERCENT);
    p[s::SCALE] = P::menu("Scale", s::DEFAULTS[s::SCALE], &s::SCALES);
    p[s::ROOT] = P::menu("Root", s::DEFAULTS[s::ROOT], &s::ROOTS);
    p[s::LENGTH] = P::cont(
        "Length",
        1.0,
        Display::Steps {
            min: 1,
            count: 16,
            fmt: Fmt::new(0, ""),
        },
    );
    p[s::DIRECTION] = P::menu("Direction", 0.0, &s::DIRECTIONS);
    p[s::RATE] = P::menu("Rate", 0.0, &s::RATE_NAMES);
    p[s::LOOP] = P::menu("Loop", 0.0, &s::LOOPS);
    p[s::DENSITY] = P::cont("Density", s::DEFAULTS[s::DENSITY], PERCENT);
    p[s::TYPES] = P::cont("Types", 0.0, PERCENT);
    p[s::JUMPS] = P::cont("Jumps", s::DEFAULTS[s::JUMPS], PERCENT);
    p[s::ACCENTS] = P::cont("Accents", s::DEFAULTS[s::ACCENTS], PERCENT);
    p[s::SLIDES] = P::cont("Slides", s::DEFAULTS[s::SLIDES], PERCENT);
    p[s::SWING] = P::cont("Swing", 0.0, PERCENT);
    p[s::SLOT] = P::menu("Pattern", 0.0, &["A", "B", "C", "D"]);
    p[s::FILL] = P::toggle("", 0.0);
    p[s::LOCK] = P::toggle("Lock", 0.0);
    let mut i = s::PATTERN0;
    while i < s::SEED {
        p[i] = P::plain("", s::DEFAULTS[i]);
        i += 1;
    }
    p[s::SEED] = P::cont(
        "Seed",
        0.0,
        Display::Steps {
            min: 1,
            count: s::SEEDS as u32,
            fmt: Fmt::new(0, ""),
        },
    );
    // The fill's number: 1 … 16, one variation each; a press of FILL rolls a new one.
    p[s::FILL_NUM] = P::cont(
        "Fill",
        0.0,
        Display::Steps {
            min: 1,
            count: s::FILLS as u32,
            fmt: Fmt::new(0, ""),
        },
    );
    p[s::LIVE] = P::toggle("Live", 0.0);
    // The order the four FX stages run in, as one of the 24 permutations (the panel shows one layout per item).
    p[s::FX_ORDER] = P::menu(
        "FX Order",
        0.0,
        &[
            "GRIT > RES > SHIFT > SPACE",
            "GRIT > RES > SPACE > SHIFT",
            "GRIT > SHIFT > RES > SPACE",
            "GRIT > SHIFT > SPACE > RES",
            "GRIT > SPACE > RES > SHIFT",
            "GRIT > SPACE > SHIFT > RES",
            "RES > GRIT > SHIFT > SPACE",
            "RES > GRIT > SPACE > SHIFT",
            "RES > SHIFT > GRIT > SPACE",
            "RES > SHIFT > SPACE > GRIT",
            "RES > SPACE > GRIT > SHIFT",
            "RES > SPACE > SHIFT > GRIT",
            "SHIFT > GRIT > RES > SPACE",
            "SHIFT > GRIT > SPACE > RES",
            "SHIFT > RES > GRIT > SPACE",
            "SHIFT > RES > SPACE > GRIT",
            "SHIFT > SPACE > GRIT > RES",
            "SHIFT > SPACE > RES > GRIT",
            "SPACE > GRIT > RES > SHIFT",
            "SPACE > GRIT > SHIFT > RES",
            "SPACE > RES > GRIT > SHIFT",
            "SPACE > RES > SHIFT > GRIT",
            "SPACE > SHIFT > GRIT > RES",
            "SPACE > SHIFT > RES > GRIT",
        ],
    );
    p[s::CHAIN_VIEW] = P::menu("Chain View", 0.0, &["Off", "On"]);
    p[s::PATTERN_VIEW] = P::menu("Pattern View", 0.0, &["A", "B", "C", "D", "Chain"]);
    p[s::CHAIN_ON] = P::menu("Chain", 0.0, &["Off", "On"]);
    let mut c = 0;
    while c < 4 {
        p[s::CHAIN0 + c] = P::plain("", 0.0);
        c += 1;
    }
    p[s::TRANSPOSE] = P::cont(
        "Transpose",
        0.5,
        Display::Steps {
            min: -12,
            count: 25,
            fmt: Fmt::new(0, " st"),
        },
    );
    p[s::OCTAVE] = P::cont(
        "Octave",
        0.5,
        Display::Steps {
            min: -2,
            count: 5,
            fmt: Fmt::new(0, ""),
        },
    );
    p[s::RATCHET] = P::cont("Ratchet", 0.0, PERCENT);
    p[s::NOISE] = P::cont("Noise", 0.0, PERCENT);
    p[s::UNISON] = P::cont("Unison", 0.0, PERCENT);
    p[s::ENV_ATTACK] = P::cont("Env Attack", 0.0, PERCENT);
    p[s::ENV_CURVE] = P::cont("Env Curve", 0.0, PERCENT);
    p[s::ENV_SHAPE] = P::menu(
        "Env Shape",
        0.0,
        &["Exp", "Lin", "Reverse", "Pump", "Bounce"],
    );
    p[s::SMACK] = P::cont("Smack", 0.0, PERCENT);
    p[s::ENV_WAVE] = P::cont("Env to Wave", 0.5, PERCENT);
    p[s::ENV_PITCH] = P::cont("Env to Pitch", 0.5, PERCENT);
    p[s::EXPAND_VIEW] = P::menu("Expand", 0.0, &["Off", "On"]);
    p[s::BODY] = P::cont("Body", 0.0, PERCENT);
    p[s::LFO_POLAR] = P::menu("LFO Polarity", 0.0, &["Unipolar", "Bipolar"]);
    p[s::GATE] = P::cont(
        "Gate",
        s::DEFAULTS[s::GATE],
        Display::linear(2.0, 98.0, 0, "%"),
    );
    let mut t = 0;
    while t < 4 {
        p[s::TIE0 + t] = P::plain("", 0.0);
        t += 1;
    }
    p[s::LFO_SHAPE] = P::menu(
        "LFO Shape",
        0.0,
        &["Sine", "Tri", "Saw", "Square", "S&H", "Note"],
    );
    p[s::LFO_SYNC] = P::menu(
        "LFO Sync",
        0.0,
        &[
            "Free", "1/16", "1/8", "1/4", "1/2", "1 Bar", "2 Bars", "4 Bars",
        ],
    );
    p[s::LFO_SEL] = P::menu(
        "LFO Target",
        0.0,
        &[
            "Cutoff", "Reso", "Env Mod", "Decay", "PW", "Sub", "Detune", "Unison", "Noise",
            "Drive", "Res Freq", "Wave",
        ],
    );
    let mut a = 0;
    while a < s::LFO_TARGETS.len() {
        p[s::lfo_amt(a)] = P::cont("LFO Depth", 0.5, BIPOLAR);
        a += 1;
    }
    p[s::FX_ON] = P::toggle("FX", 1.0);
    p[s::DIST_MODE] = P::menu(
        "Dist Mode",
        0.0,
        &["Off", "Tube", "303", "Clip", "Fold", "Crush"],
    );
    p[s::DIST_MIX] = P::cont("Dist Mix", 1.0, PERCENT);
    p[s::RES_MODE] = P::menu(
        "Res Mode",
        0.0,
        &[
            "Off", "Phaser 2", "Phaser 4", "Phaser 6", "Phaser 8", "Comb +", "Comb 2x", "Comb -",
            "Bell", "Formant",
        ],
    );
    p[s::RES_FREQ] = P::cont("Res Freq", s::DEFAULTS[s::RES_FREQ], PERCENT);
    p[s::RES_FB] = P::cont("Res FB", s::DEFAULTS[s::RES_FB], PERCENT);
    p[s::RES_MIX] = P::cont("Res Mix", s::DEFAULTS[s::RES_MIX], PERCENT);
    p[s::SHIFT_MODE] = P::menu("Shift Mode", 0.0, &["Off", "Ring", "Shift", "FM", "Square"]);
    p[s::BANK] = P::menu(
        "Osc Bank",
        0.0,
        &[
            "Acid",
            "Sine>Saw",
            "Fold",
            "FM 1:1",
            "FM 1:2",
            "FM 1:3",
            "FM 1:5",
            "Sync",
            "Reso",
            "Tri>Pulse",
            "Organ",
            "Ring",
            "Digital",
            "Saw Stack",
            "5th Stack",
            "Tanh",
            "Rect",
            "Half",
            "Squash",
            "FB Saw",
            "FM 2:3",
            "FM 3:2",
            "FM 1:7",
            "FM Chain",
            "Vowel",
            "Pluck",
            "Random",
            "Stairs",
            "Spike",
            "Spectra",
        ],
    );
    p[s::ACC_FX] = P::cont("Grit Accent", 0.0, PERCENT);
    p[s::ACC_FX + 1] = P::cont("Resonator Accent", 0.0, PERCENT);
    p[s::ACC_FX + 2] = P::cont("Shift Accent", 0.0, PERCENT);
    p[s::ACC_FX + 3] = P::cont("Space Accent", 0.0, PERCENT);
    p[s::SHIFT_AMT] = P::cont("Shift Amount", s::DEFAULTS[s::SHIFT_AMT], PERCENT);
    p[s::SHIFT_MIX] = P::cont("Shift Mix", s::DEFAULTS[s::SHIFT_MIX], PERCENT);
    p[s::MOD_MODE] = P::menu("Mod Mode", 0.0, &["Off", "Chorus", "Flanger", "Widener"]);
    p[s::MOD_RATE] = P::cont("Mod Rate", s::DEFAULTS[s::MOD_RATE], PERCENT);
    p[s::MOD_DEPTH] = P::cont("Mod Depth", s::DEFAULTS[s::MOD_DEPTH], PERCENT);
    p[s::MOD_MIX] = P::cont("Mod Mix", s::DEFAULTS[s::MOD_MIX], PERCENT);
    // The drive's low-pass (open at 100 %), the four places of the FX page and the creative stage.
    p[s::DRIVE_LP] = P::cont("Drive LP", 0.0, PERCENT);
    let mut k = 0;
    while k < 4 {
        p[s::FX_SLOT0 + k] = P::menu(
            "FX Place",
            s::DEFAULTS[s::FX_SLOT0 + k],
            &["Drive", "Resonator", "Shift", "Space"],
        );
        k += 1;
    }
    p[s::CR_MODE] = P::menu(
        "Creative Mode",
        0.0,
        &["Off", "Stutter", "Reverse", "Grain"],
    );
    p[s::CR_A] = P::cont("Creative A", s::DEFAULTS[s::CR_A], PERCENT);
    p[s::CR_B] = P::cont("Creative B", s::DEFAULTS[s::CR_B], PERCENT);
    p[s::CR_MIX] = P::cont("Creative Mix", s::DEFAULTS[s::CR_MIX], PERCENT);
    p[s::CR_EVERY] = P::menu(
        "Creative When",
        0.0,
        &["Always", "Steps", "Accents", "Fill"],
    );
    p[s::CR_STEPS0] = P::plain("Creative Steps 1-8", 0.0);
    p[s::CR_STEPS0 + 1] = P::plain("Creative Steps 9-16", 0.0);
    p[s::CR_LEN] = P::cont("Creative Length", s::DEFAULTS[s::CR_LEN], PERCENT);
    p[s::CR_CHANCE] = P::cont("Creative Chance", 1.0, PERCENT);
    p[s::ACC_CR] = P::cont("Creative Accent", 0.0, PERCENT);
    // The FX page's own LFO.
    p[s::LFO2_SHAPE] = P::menu(
        "FX LFO Shape",
        0.0,
        &["Sine", "Tri", "Saw", "Square", "S&H", "Note"],
    );
    p[s::LFO2_SYNC] = P::menu(
        "FX LFO Sync",
        0.0,
        &[
            "Free", "1/16", "1/8", "1/4", "1/2", "1 Bar", "2 Bars", "4 Bars",
        ],
    );
    p[s::LFO2_RATE] = P::cont("FX LFO Rate", s::DEFAULTS[s::LFO2_RATE], PERCENT);
    p[s::LFO2_POLAR] = P::menu("FX LFO Polarity", 0.0, &["Unipolar", "Bipolar"]);
    p[s::LFO2_SEL] = P::menu(
        "FX LFO Target",
        0.0,
        &[
            "Drive",
            "Drive HP",
            "Drive LP",
            "Drive Mix",
            "Res Freq",
            "Res FB",
            "Res Mix",
            "Shift Amount",
            "Shift Mix",
            "Space Rate",
            "Space Depth",
            "Space Mix",
            "Drive Vol",
            "Drive Accent",
            "Res Accent",
            "Shift Accent",
            "Space Accent",
        ],
    );
    let mut a = 0;
    while a < s::FX_TARGETS.len() {
        p[s::lfo2_amt(a)] = P::cont("FX LFO Depth", 0.5, BIPOLAR);
        a += 1;
    }
    let mut v = 0;
    while v < 4 {
        p[s::FX_VIEW0 + v] = P::menu(
            "FX View",
            (v * 2) as f32 / 7.0,
            &["D", "D2", "R", "R2", "S", "S2", "M", "M2"],
        );
        v += 1;
    }
    // The second set of the FX knobs (a category in two places) is a copy of the first.
    let mut k = 0;
    while k < s::FX_SET_A.len() {
        p[s::FX_B0 + k] = p[s::FX_SET_A[k]];
        k += 1;
    }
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
