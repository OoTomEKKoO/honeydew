//! Snake ([`honeydew_audio::snake`]), Honeydew's own note effect: its params and value texts, in the engine's order
//! and laws.

use honeydew_audio::snake::{
    self as s, DEFAULTS, DIRECTIONS, DIVISIONS, PAGES, PARAMS, SCALES, SHAPES,
};

use super::{Display, Fmt, ModuleSpec, ParamSpec as P, Sign};

const NOTES_NAMES: [&str; 16] = [
    "Note 1", "Note 2", "Note 3", "Note 4", "Note 5", "Note 6", "Note 7", "Note 8", "Note 9",
    "Note 10", "Note 11", "Note 12", "Note 13", "Note 14", "Note 15", "Note 16",
];
const GATES_NAMES: [&str; 16] = [
    "Gate 1", "Gate 2", "Gate 3", "Gate 4", "Gate 5", "Gate 6", "Gate 7", "Gate 8", "Gate 9",
    "Gate 10", "Gate 11", "Gate 12", "Gate 13", "Gate 14", "Gate 15", "Gate 16",
];
const VELOCITIES_NAMES: [&str; 16] = [
    "Velocity 1",
    "Velocity 2",
    "Velocity 3",
    "Velocity 4",
    "Velocity 5",
    "Velocity 6",
    "Velocity 7",
    "Velocity 8",
    "Velocity 9",
    "Velocity 10",
    "Velocity 11",
    "Velocity 12",
    "Velocity 13",
    "Velocity 14",
    "Velocity 15",
    "Velocity 16",
];
const CUSTOM_NAMES: [&str; 16] = [
    "Custom 1",
    "Custom 2",
    "Custom 3",
    "Custom 4",
    "Custom 5",
    "Custom 6",
    "Custom 7",
    "Custom 8",
    "Custom 9",
    "Custom 10",
    "Custom 11",
    "Custom 12",
    "Custom 13",
    "Custom 14",
    "Custom 15",
    "Custom 16",
];
const PROBABILITY_NAMES: [&str; 16] = [
    "Chance 1",
    "Chance 2",
    "Chance 3",
    "Chance 4",
    "Chance 5",
    "Chance 6",
    "Chance 7",
    "Chance 8",
    "Chance 9",
    "Chance 10",
    "Chance 11",
    "Chance 12",
    "Chance 13",
    "Chance 14",
    "Chance 15",
    "Chance 16",
];
const RATCHETS_NAMES: [&str; 16] = [
    "Ratchet 1",
    "Ratchet 2",
    "Ratchet 3",
    "Ratchet 4",
    "Ratchet 5",
    "Ratchet 6",
    "Ratchet 7",
    "Ratchet 8",
    "Ratchet 9",
    "Ratchet 10",
    "Ratchet 11",
    "Ratchet 12",
    "Ratchet 13",
    "Ratchet 14",
    "Ratchet 15",
    "Ratchet 16",
];
const STEP_NAMES: [&str; 16] = [
    "Step 1", "Step 2", "Step 3", "Step 4", "Step 5", "Step 6", "Step 7", "Step 8", "Step 9",
    "Step 10", "Step 11", "Step 12", "Step 13", "Step 14", "Step 15", "Step 16",
];

const WAY_NAMES: [&str; 16] = [
    "Way 1", "Way 2", "Way 3", "Way 4", "Way 5", "Way 6", "Way 7", "Way 8", "Way 9", "Way 10",
    "Way 11", "Way 12", "Way 13", "Way 14", "Way 15", "Way 16",
];

/// The pages' switches, in the order of [`PAGES`].
const LANE_NAMES: [&str; 6] = [
    "Notes On",
    "Gates On",
    "Velocities On",
    "Custom On",
    "Chance On",
    "Ratchets On",
];

const DIVISION_NAMES: &[&str] = &{
    let mut names = [""; DIVISIONS.len()];
    let mut i = 0;
    while i < names.len() {
        names[i] = DIVISIONS[i].1;
        i += 1;
    }
    names
};
const SCALE_NAMES: &[&str] = &{
    let mut names = [""; SCALES.len()];
    let mut i = 0;
    while i < names.len() {
        names[i] = SCALES[i].0;
        i += 1;
    }
    names
};

static PARAM_SPECS: [P; PARAMS] = {
    let mut p = [P::ENABLE; PARAMS];
    let mut i = 0;
    while i < s::CELLS {
        p[s::NOTES + i] = P::cont(
            NOTES_NAMES[i],
            DEFAULTS[s::NOTES + i],
            Display::linear(0.0, 24.0, 0, " st"),
        );
        p[s::GATES + i] = P::cont(
            GATES_NAMES[i],
            DEFAULTS[s::GATES + i],
            Display::linear(10.0, 100.0, 0, " %"),
        );
        p[s::VELOCITIES + i] = P::cont(
            VELOCITIES_NAMES[i],
            DEFAULTS[s::VELOCITIES + i],
            Display::linear(0.0, 100.0, 0, " %"),
        );
        p[s::CUSTOM + i] = P::cont(
            CUSTOM_NAMES[i],
            DEFAULTS[s::CUSTOM + i],
            Display::linear(0.0, 100.0, 0, " %"),
        );
        p[s::PROBABILITY + i] = P::cont(
            PROBABILITY_NAMES[i],
            DEFAULTS[s::PROBABILITY + i],
            Display::linear(0.0, 100.0, 0, " %"),
        );
        p[s::RATCHETS + i] = P::cont(
            RATCHETS_NAMES[i],
            DEFAULTS[s::RATCHETS + i],
            Display::Custom(|v| format!("{}x", 1 + (3.0 * v).round() as u32)),
        );
        p[s::STEP_ON + i] = P::toggle(STEP_NAMES[i], DEFAULTS[s::STEP_ON + i]);
        p[s::WAY + i] = P::cont(
            WAY_NAMES[i],
            DEFAULTS[s::WAY + i],
            Display::linear(1.0, 16.0, 0, ""),
        );
        i += 1;
    }
    p[s::DIRECTION] = P::menu("Direction", DEFAULTS[s::DIRECTION], &DIRECTIONS);
    p[s::SPEED] = P::menu("Speed", DEFAULTS[s::SPEED], DIVISION_NAMES);
    p[s::STEPS] = P::cont(
        "Steps",
        DEFAULTS[s::STEPS],
        Display::linear(1.0, 16.0, 0, ""),
    );
    p[s::SHIFT] = P::cont(
        "Shift",
        DEFAULTS[s::SHIFT],
        Display::Linear {
            min: -15.0,
            max: 15.0,
            fmt: Fmt::new(0, "").sign(Sign::Positive),
        },
    )
    .with_reset(0.5);
    p[s::SHAPE] = P::menu("Shape", DEFAULTS[s::SHAPE], &SHAPES);
    p[s::FUNDAMENTAL] = P::menu("Fundamental", DEFAULTS[s::FUNDAMENTAL], &s::KEYS);
    p[s::SCALE] = P::menu("Scale", DEFAULTS[s::SCALE], SCALE_NAMES);
    p[s::OCTAVE] = P::cont(
        "Octave",
        DEFAULTS[s::OCTAVE],
        Display::Custom(|v| format!("C{}", (6.0 * v).round() as u32)),
    );
    p[s::RANGE] = P::cont(
        "Range",
        DEFAULTS[s::RANGE],
        Display::Custom(|v| format!("{} oct", 1 + (5.0 * v).round() as u32)),
    );
    p[s::GATE_LENGTH] = P::cont(
        "Gate Length",
        DEFAULTS[s::GATE_LENGTH],
        Display::Custom(|v| format!("{:.2}x", 0.25 * 8f32.powf(v))),
    );
    p[s::SWING] = P::cont(
        "Swing",
        DEFAULTS[s::SWING],
        Display::linear(0.0, 100.0, 0, " %"),
    );
    p[s::PAGE] = P::menu("Page", DEFAULTS[s::PAGE], &PAGES);
    p[s::LAYOUT] = P::menu("Size", DEFAULTS[s::LAYOUT], &["Compact", "Expanded"]);
    let mut i = 0;
    while i < s::TARGETS {
        p[s::AMOUNTS[i]] = P::cont(
            ["M.Amount", "M.Amount 2", "M.Amount 3"][i],
            DEFAULTS[s::AMOUNTS[i]],
            Display::Linear {
                min: -100.0,
                max: 100.0,
                fmt: Fmt::new(0, " %").sign(Sign::Positive),
            },
        )
        .with_reset(0.5);
        i += 1;
    }
    p[s::DRAWN] = P::toggle("Draw", DEFAULTS[s::DRAWN]);
    p[s::GLIDE] = P::cont(
        "Glide",
        DEFAULTS[s::GLIDE],
        Display::Custom(|v| format!("{:.0} ms", 1000.0 * s::glide_seconds(v))),
    );
    let mut i = 0;
    while i < LANE_NAMES.len() {
        p[s::LANES + i] = P::toggle(LANE_NAMES[i], DEFAULTS[s::LANES + i]);
        i += 1;
    }
    p
};

/// The module: a note effect, as FL Studio Mobile's Arpeggiator is. Not in [`super::modules`], which is theirs.
pub static MODULE: ModuleSpec =
    ModuleSpec::note_effect(s::SNAKE, "Snake", "Snake", &PARAM_SPECS, &[]);
