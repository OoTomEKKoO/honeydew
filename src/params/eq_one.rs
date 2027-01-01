//! EQ One's params (type 1022). The order is the audio crate's (`honeydew_audio::eq_one`): eight for each of the six bands.

use honeydew_audio::eq_one as e;

use super::{Display, ModuleSpec, ParamSpec as P, TextCx};

/// The names of every band's params, in their order. By number, as on the card: where a band is moved to, its name would be
/// wrong there (owner, 1.1.).
const NAMES: [[&str; e::PER_BAND]; e::BANDS] = [
    [
        "Band 1 On",
        "Band 1 Shape",
        "Band 1 Freq",
        "Band 1 Gain",
        "Band 1 Width",
        "Band 1 Dynamic",
        "Band 1 Mid - Side",
        "Band 1 Make Room",
    ],
    [
        "Band 2 On",
        "Band 2 Shape",
        "Band 2 Freq",
        "Band 2 Gain",
        "Band 2 Width",
        "Band 2 Dynamic",
        "Band 2 Mid - Side",
        "Band 2 Make Room",
    ],
    [
        "Band 3 On",
        "Band 3 Shape",
        "Band 3 Freq",
        "Band 3 Gain",
        "Band 3 Width",
        "Band 3 Dynamic",
        "Band 3 Mid - Side",
        "Band 3 Make Room",
    ],
    [
        "Band 4 On",
        "Band 4 Shape",
        "Band 4 Freq",
        "Band 4 Gain",
        "Band 4 Width",
        "Band 4 Dynamic",
        "Band 4 Mid - Side",
        "Band 4 Make Room",
    ],
    [
        "Band 5 On",
        "Band 5 Shape",
        "Band 5 Freq",
        "Band 5 Gain",
        "Band 5 Width",
        "Band 5 Dynamic",
        "Band 5 Mid - Side",
        "Band 5 Make Room",
    ],
    [
        "Band 6 On",
        "Band 6 Shape",
        "Band 6 Freq",
        "Band 6 Gain",
        "Band 6 Width",
        "Band 6 Dynamic",
        "Band 6 Mid - Side",
        "Band 6 Make Room",
    ],
];

const fn own(name: &'static str, which: usize, text: fn(f32, TextCx) -> String) -> P {
    P::cont(name, e::DEFAULTS[which], Display::CustomCx(text))
}

/// A pitch as a knob says it.
pub(crate) fn hertz(hz: f32) -> String {
    match hz {
        h if h < 100.0 => format!("{h:.1} Hz"),
        h if h < 1000.0 => format!("{h:.0} Hz"),
        h => format!("{:.2} kHz", h / 1000.0),
    }
}

fn freq(v: f32, _: TextCx) -> String {
    hertz(e::hz(v))
}

fn shape(b: usize, cx: TextCx) -> usize {
    let at = e::band(b, e::SHAPE);
    e::shape_of(b, cx.param(at, e::DEFAULTS[at]))
}

/// A cut takes all there is, and so does a notch: a gain means nothing to them.
fn gain<const B: usize>(v: f32, cx: TextCx) -> String {
    match e::is_cut(B) || shape(B, cx) == e::NOTCH {
        true => "-".into(),
        false => format!("{:+.1} dB", e::gain_db(v)),
    }
}

fn width<const B: usize>(v: f32, cx: TextCx) -> String {
    match e::has_width(B, shape(B, cx)) {
        true => format!("{:.2} oct", e::octaves(v)),
        false => format!("Q {:.2}", e::q(v)),
    }
}

fn dynamic(v: f32, _: TextCx) -> String {
    match (100.0 * v).round() {
        0.0 => "OFF".into(),
        p => format!("{p:.0} %"),
    }
}

fn side(v: f32, _: TextCx) -> String {
    match (200.0 * v - 100.0).round() {
        -100.0 => "MID".into(),
        100.0 => "SIDE".into(),
        0.0 => "BOTH".into(),
        s if s < 0.0 => format!("MID {}", -s),
        s => format!("SIDE {s}"),
    }
}

const fn band<const B: usize>(p: &mut [P; e::PARAMS]) {
    let n = &NAMES[B];
    let at = e::band(B, 0);
    p[at + e::ON] = P::toggle(n[e::ON], e::DEFAULTS[at + e::ON]);
    p[at + e::SHAPE] = P::menu(n[e::SHAPE], e::DEFAULTS[at + e::SHAPE], e::shapes(B));
    p[at + e::FREQ] = own(n[e::FREQ], at + e::FREQ, freq);
    p[at + e::GAIN] = own(n[e::GAIN], at + e::GAIN, gain::<B>);
    p[at + e::WIDTH] = own(n[e::WIDTH], at + e::WIDTH, width::<B>);
    p[at + e::DYNAMIC] = own(n[e::DYNAMIC], at + e::DYNAMIC, dynamic);
    p[at + e::SIDE] = own(n[e::SIDE], at + e::SIDE, side);
    p[at + e::KEYED] = P::toggle(n[e::KEYED], 0.0);
}

const PARAM_SPECS: [P; e::PARAMS] = {
    let mut p = [P::ENABLE; e::PARAMS];
    band::<0>(&mut p);
    band::<1>(&mut p);
    band::<2>(&mut p);
    band::<3>(&mut p);
    band::<4>(&mut p);
    band::<5>(&mut p);
    p[e::OUT] = P::cont("Out", 0.5, Display::linear(-12.0, 12.0, 1, " dB"));
    p[e::SAME_LEVEL] = P::toggle("Same Level", 0.0);
    p
};

static SPECS: [P; e::PARAMS] = PARAM_SPECS;

/// The module. Not in [`super::modules`]: that is FL Studio Mobile's effects.
pub static MODULE: ModuleSpec =
    ModuleSpec::effect(e::EQ_ONE, "EQ One", "EQ One", false, &SPECS, &[]);
