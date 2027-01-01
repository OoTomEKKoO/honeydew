//! Limiter One's params (type 1023). The order is the audio crate's (`honeydew_audio::limiter_one`).

use honeydew_audio::limiter_one as l;

use super::{Display, ModuleSpec, ParamSpec as P, TextCx};

/// SAFE only catches what is too much: what the other knobs do is not done there.
fn safe(cx: TextCx) -> bool {
    l::target(cx.param(l::TARGET, l::DEFAULTS[l::TARGET])) == l::SAFE
}

fn loud(v: f32, cx: TextCx) -> String {
    match safe(cx) && cx.param(l::AUTO, l::DEFAULTS[l::AUTO]) >= 0.5 {
        true => "OFF".into(),
        false => format!("{:+.1} dB", l::loud_db(v)),
    }
}

fn share(v: f32, cx: TextCx) -> String {
    match safe(cx) {
        true => "OFF".into(),
        false => format!("{:.0} %", 100.0 * v),
    }
}

fn heard(v: f32, _: TextCx) -> String {
    format!("{:.0} %", 100.0 * v)
}

static PARAM_SPECS: [P; l::PARAMS] = {
    let mut p = [P::ENABLE; l::PARAMS];
    let d = l::DEFAULTS;
    p[l::TARGET] = P::menu("Target", d[l::TARGET], &l::TARGETS);
    p[l::AUTO] = P::toggle("Auto", d[l::AUTO]);
    p[l::LOUD] = P::cont("Loud", d[l::LOUD], Display::CustomCx(loud));
    p[l::BODY] = P::cont("Body", d[l::BODY], Display::CustomCx(share));
    p[l::BITE] = P::cont("Bite", d[l::BITE], Display::CustomCx(share));
    p[l::CEILING] = P::cont(
        "Ceiling",
        d[l::CEILING],
        Display::linear(-6.0, 0.0, 1, " dB"),
    );
    p[l::HEARD] = P::cont("Heard", d[l::HEARD], Display::CustomCx(heard));
    p
};

/// The module. Not in [`super::modules`]: that is FL Studio Mobile's effects.
pub static MODULE: ModuleSpec = ModuleSpec::effect(
    l::LIMITER,
    "Limiter One",
    "Limiter One",
    false,
    &PARAM_SPECS,
    &[],
);
