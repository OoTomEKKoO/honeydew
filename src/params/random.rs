//! Random modulator ([`honeydew_audio::mseg::RANDOM`]): an MSEG's machinery with a random wave. Its params are the MSEG's
//! (rate, trigger, polarity, amount, smooth, phase, colour) with the curve's point slots holding the shape, chaos, steps
//! and seed ([`honeydew_audio::mseg::R_SHAPE`] …), in the engine's order and laws.

use honeydew_audio::mseg::{self as m, MODULE_PARAMS, PAGES, PARAMS};

use super::mseg::{COLORS, PAGE_SPECS};
use super::{Display, ModuleSpec, ParamSpec as P};

/// The trigger: the MSEG's menu law reads 0 as Sync and 1 as Free (Hz); a random wave has no audio or note trigger of
/// its own (Note Random counts the notes that arrive).
const TRIGGERS: &[&str] = &["Sync", "Free"];
const SHAPES: &[&str] = &m::R_SHAPES;

/// One page's params.
const PAGE: [P; PARAMS] = {
    let mut p = PAGE_SPECS;
    p[m::TRIGGER] = P::menu("Trigger", 0.0, TRIGGERS);
    p[m::RATE] = P::menu("Rate", m::rate(6), super::mseg::DIVISION_NAMES);
    p[m::R_SHAPE] = P::menu("Shape", 0.0, SHAPES);
    p[m::R_CHAOS] = P::cont("Chaos", 1.0, Display::linear(0.0, 100.0, 0, " %"));
    p[m::R_STEPS] = P::cont("Steps", 0.3, Display::linear(2.0, 16.0, 0, ""));
    p[m::R_SEED] = P::cont("Pattern", 0.0, Display::linear(1.0, 256.0, 0, ""));
    p
};

static PARAM_SPECS: [P; MODULE_PARAMS] = {
    let mut p = [P::ENABLE; MODULE_PARAMS];
    let mut k = 0;
    while k < PAGES {
        let base = m::page_base(k);
        let mut i = 0;
        while i < PARAMS {
            p[base + i] = PAGE[i];
            i += 1;
        }
        if k > 0 {
            p[base] = P::toggle("Enable", 0.0);
        }
        p[base + m::COLOR] = P::menu("Color", 3.0 / (m::COLORS - 1) as f32, COLORS);
        k += 1;
    }
    p
};

/// The module. Not in [`super::modules`]: that is FL Studio Mobile's effects.
pub static MODULE: ModuleSpec =
    ModuleSpec::effect(m::RANDOM, "Random", "Random", false, &PARAM_SPECS, &[]);
