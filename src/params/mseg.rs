//! MSEG ([`honeydew_audio::mseg`]), Honeydew's own effect: its params and value texts, in the engine's order and laws.
//! The curve's points and skews are params too (a value each, no display of their own: the panel draws and edits
//! them), so that the audio gets every edit of the curve as a plain param change, with no rebuild.

use honeydew_audio::mseg::{self as m, DIVISIONS, GRIDS, MAX_POINTS, MODULE_PARAMS, PAGES, PARAMS};

use super::{Display, Fmt, ModuleSpec, ParamSpec as P, Sign};

const MODES: &[&str] = &["Loop", "One-Shot", "Envelope"];
const TRIGGERS: &[&str] = &["Sync", "Audio", "MIDI", "Free"];
const MULTIPLIER_NAMES: &[&str] = &{
    let mut names = [""; m::MULTIPLIERS.len()];
    let mut i = 0;
    while i < names.len() {
        names[i] = m::MULTIPLIERS[i].1;
        i += 1;
    }
    names
};
const POLARITIES: &[&str] = &["Unipolar", "Bipolar"];
/// The editor's colours, in the order of the panel's palette (`panels::fx::mseg::palette`).
pub(super) const COLORS: &[&str] = &[
    "Green", "Blue", "Orange", "Red", "Pink", "Yellow", "Cyan", "Purple", "Brown", "Lime",
];
pub(super) const DIVISION_NAMES: &[&str] = &{
    let mut names = [""; DIVISIONS.len()];
    let mut i = 0;
    while i < names.len() {
        names[i] = DIVISIONS[i].1;
        i += 1;
    }
    names
};
const GRID_NAMES: &[&str] = &{
    let mut names = [""; GRIDS.len()];
    let mut i = 0;
    while i < names.len() {
        names[i] = GRIDS[i].1;
        i += 1;
    }
    names
};

/// One page's params (its own on/off first), as a new module's first page has them.
pub(super) const PAGE_SPECS: [P; PARAMS] = {
    let mut p = [P::ENABLE; PARAMS];
    p[m::MODE] = P::menu("Mode", 0.0, MODES);
    p[m::TRIGGER] = P::menu("Trigger", 0.0, TRIGGERS);
    p[m::RATE] = P::menu("Rate", m::rate(4), DIVISION_NAMES);
    p[m::AMOUNT] = P::cont(
        "Amount",
        1.0,
        Display::Linear {
            min: -100.0,
            max: 100.0,
            fmt: Fmt::new(0, " %").sign(Sign::Positive),
        },
    )
    .with_reset(0.5);
    p[m::POLARITY] = P::menu("Polarity", 0.0, POLARITIES);
    p[m::THRESHOLD] = P::cont("Threshold", 0.3, Display::linear(0.0, 100.0, 0, " %"));
    p[m::MULT] = P::menu(
        "Rate",
        m::MULT_ONE as f32 / (m::MULTIPLIERS.len() - 1) as f32,
        MULTIPLIER_NAMES,
    );
    p[m::HZ] = P::cont(
        "Hz",
        0.5407,
        Display::Exp {
            min: 0.01,
            max: 50.0,
            fmt: Fmt::new(2, " Hz"),
        },
    );
    p[m::GRID] = P::menu("Grid", 2.0 / 6.0, GRID_NAMES);
    p[m::COUNT] = P::cont(
        "Points",
        1.0 / (MAX_POINTS - 2) as f32,
        Display::linear(2.0, MAX_POINTS as f64, 0, ""),
    );
    p[m::SMOOTH] = P::cont("Smooth", 0.0, Display::linear(0.0, 100.0, 0, " %"));
    p[m::PHASE] = P::cont("Phase", 0.0, Display::linear(0.0, 100.0, 0, " %"));
    p[m::COLOR] = P::menu("Color", 0.0, COLORS);
    p[m::SKEW] = skew(0.5);
    let mut i = m::POINT;
    while i < m::SEGMENT {
        p[i] = curve(0.0);
        i += 1;
    }
    while i < m::MULT {
        p[i] = skew(0.5);
        i += 1;
    }
    // A new module's curve is a triangle: the points (0, 0), (½, 1) and (1, 0), both segments straight.
    p[m::POINT + 3] = curve(1.0);
    p[m::POINT + 2] = curve(0.5);
    p[m::POINT + 4] = curve(1.0);
    p
};

/// The module's params: its own on/off, then [`PAGES`] pages, the first on and the others off, each with its own colour
/// (green, blue, red).
static PARAM_SPECS: [P; MODULE_PARAMS] = {
    let mut p = [P::ENABLE; MODULE_PARAMS];
    let mut k = 0;
    while k < PAGES {
        let base = m::page_base(k);
        let mut i = 0;
        while i < PARAMS {
            p[base + i] = PAGE_SPECS[i];
            i += 1;
        }
        if k > 0 {
            p[base] = P::toggle("Enable", 0.0);
        }
        p[base + m::COLOR] = P::menu(
            "Color",
            m::PAGE_COLORS[k] as f32 / (m::COLORS - 1) as f32,
            COLORS,
        );
        k += 1;
    }
    p
};

/// A curve param (a point's x or y): a value the panel draws, shown as a percent.
const fn curve(default: f32) -> P {
    P::cont("Curve", default, Display::linear(0.0, 100.0, 0, " %"))
}

/// A segment's skew (and the editor's skew knob): −100 … +100 %, the middle straight.
const fn skew(default: f32) -> P {
    P::cont(
        "Skew",
        default,
        Display::Linear {
            min: -100.0,
            max: 100.0,
            fmt: Fmt::new(0, " %").sign(Sign::Positive),
        },
    )
    .with_reset(0.5)
}

/// The module. Not in [`super::modules`]: that is FL Studio Mobile's effects.
pub static MODULE: ModuleSpec =
    ModuleSpec::effect(m::MSEG, "MSEG", "MSEG", false, &PARAM_SPECS, &[]);
