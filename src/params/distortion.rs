//! DISTORTION ONE's params (type 1020). The order is the audio crate's (`honeydew_audio::distortion`).

use honeydew_audio::distortion as d;

use super::{Display, ModuleSpec, ParamSpec as P};

const fn percent(name: &'static str, which: usize) -> P {
    let display = Display::linear(0.0, 100.0, 0, " %");
    P::cont(name, d::DEFAULTS[which], display)
}

const fn edge(name: &'static str, which: usize) -> P {
    let display = Display::exp(20.0, 20_000.0, 0, " Hz");
    P::cont(name, d::DEFAULTS[which], display)
}

const PARAM_SPECS: [P; d::PARAMS] = {
    let mut p = [P::ENABLE; d::PARAMS];
    p[d::TYPE_A] = P::menu("Type A", d::DEFAULTS[d::TYPE_A], &d::TYPES);
    p[d::TYPE_B] = P::menu("Type B", d::DEFAULTS[d::TYPE_B], &d::TYPES);
    p[d::DRIVE] = P::cont(
        "Drive A",
        d::DEFAULTS[d::DRIVE],
        Display::linear(0.0, d::DRIVE_DB as f64, 1, " dB"),
    );
    p[d::SHAPE] = percent("Shape", d::SHAPE);
    p[d::SKEW] = P::cont(
        "Skew",
        d::DEFAULTS[d::SKEW],
        Display::linear(-100.0, 100.0, 0, ""),
    )
    .with_reset(0.5);
    p[d::BLEND] = percent("A - B", d::BLEND);
    p[d::MIX] = percent("Mix", d::MIX);
    p[d::LEVEL] = P::cont(
        "Level",
        d::DEFAULTS[d::LEVEL],
        Display::linear(-d::LEVEL_DB as f64, d::LEVEL_DB as f64, 1, " dB"),
    )
    .with_reset(0.5);
    p[d::LOW] = edge("Low", d::LOW);
    p[d::HIGH] = edge("High", d::HIGH);
    p[d::ROUTE] = P::menu("Route", d::DEFAULTS[d::ROUTE], &d::ROUTES);
    p[d::DRIVE_B] = P::cont(
        "Drive B",
        d::DEFAULTS[d::DRIVE_B],
        Display::linear(0.0, d::DRIVE_DB as f64, 1, " dB"),
    );
    p[d::PUNCH] = percent("Punch", d::PUNCH);
    p[d::FEEDBACK] = percent("Feedback", d::FEEDBACK);
    p[d::ON_A] = P::toggle("A On", d::DEFAULTS[d::ON_A]);
    p[d::ON_B] = P::toggle("B On", d::DEFAULTS[d::ON_B]);
    p
};

/// The module. Not in [`super::modules`]: that is the song format's effects, which have a Distortion of their own.
pub static MODULE: ModuleSpec = ModuleSpec::effect(
    d::DISTORTION,
    "Distortion One",
    "Distortion One",
    false,
    &PARAM_SPECS,
    &[],
);
