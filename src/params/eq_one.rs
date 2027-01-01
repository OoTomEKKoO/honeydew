//! EQ One's params (type 1022). The order is the audio crate's (`honeydew_audio::eq_one`): eight for each of the six bands.

use honeydew_audio::eq_one as e;

use super::{Display, ModuleSpec, ParamSpec as P, TextCx};

/// The names of every band's params, in their order.
const NAMES: [[&str; e::PER_BAND]; e::BANDS] = [
    [
        "Low Cut On",
        "Low Cut Shape",
        "Low Cut Freq",
        "Low Cut Gain",
        "Low Cut Width",
        "Low Cut Dynamic",
        "Low Cut Mid - Side",
        "Low Cut Make Room",
    ],
    [
        "Low On",
        "Low Shape",
        "Low Freq",
        "Low Gain",
        "Low Width",
        "Low Dynamic",
        "Low Mid - Side",
        "Low Make Room",
    ],
    [
        "Mid 1 On",
        "Mid 1 Shape",
        "Mid 1 Freq",
        "Mid 1 Gain",
        "Mid 1 Width",
        "Mid 1 Dynamic",
        "Mid 1 Mid - Side",
        "Mid 1 Make Room",
    ],
    [
        "Mid 2 On",
        "Mid 2 Shape",
        "Mid 2 Freq",
        "Mid 2 Gain",
        "Mid 2 Width",
        "Mid 2 Dynamic",
        "Mid 2 Mid - Side",
        "Mid 2 Make Room",
    ],
    [
        "High On",
        "High Shape",
        "High Freq",
        "High Gain",
        "High Width",
        "High Dynamic",
        "High Mid - Side",
        "High Make Room",
    ],
    [
        "High Cut On",
        "High Cut Shape",
        "High Cut Freq",
        "High Cut Gain",
        "High Cut Width",
        "High Cut Dynamic",
        "High Cut Mid - Side",
        "High Cut Make Room",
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
