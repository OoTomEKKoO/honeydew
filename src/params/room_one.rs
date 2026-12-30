//! ROOM ONE's params (type 1021). The order is the audio crate's (`honeydew_audio::room_one`).

use honeydew_audio::room_one as r;

use super::{Display, ModuleSpec, ParamSpec as P, TextCx};

const fn percent(name: &'static str, which: usize) -> P {
    let display = Display::linear(0.0, 100.0, 0, " %");
    P::cont(name, r::DEFAULTS[which], display)
}

const fn sides(name: &'static str, which: usize) -> P {
    let display = Display::linear(-100.0, 100.0, 0, "");
    P::cont(name, r::DEFAULTS[which], display).with_reset(0.5)
}

const fn own(name: &'static str, which: usize, text: fn(f32, TextCx) -> String) -> P {
    P::cont(name, r::DEFAULTS[which], Display::CustomCx(text))
}

const fn menu(name: &'static str, which: usize, items: &'static [&'static str]) -> P {
    P::menu(name, r::DEFAULTS[which], items)
}

fn level(v: f32, _: TextCx) -> String {
    match r::level(v) {
        g if g < 0.001 => "OFF".into(),
        g => format!("{:+.1} dB", 20.0 * g.log10()),
    }
}

fn tone(v: f32, _: TextCx) -> String {
    match (200.0 * v - 100.0).round() {
        t if t < 0.0 => format!("DARK {}", -t),
        t if t > 0.0 => format!("THIN {t}"),
        _ => "NEUTRAL".into(),
    }
}

/// How long the chosen kind of room rings.
fn length(v: f32, cx: TextCx) -> String {
    let kind = r::step(cx.param(r::KIND, r::DEFAULTS[r::KIND]), r::KINDS.len());
    match r::secs(kind, v) {
        s if s < 1.0 => format!("{:.0} ms", 1000.0 * s),
        s if s < 10.0 => format!("{s:.1} s"),
        s => format!("{s:.0} s"),
    }
}

fn duck(v: f32, _: TextCx) -> String {
    match r::DUCK_DB * v {
        d if d < 0.05 => "OFF".into(),
        d => format!("-{d:.1} dB"),
    }
}

fn hertz(hz: f32) -> String {
    if hz < 1000.0 {
        format!("{hz:.0} Hz")
    } else {
        format!("{:.1} kHz", hz / 1000.0)
    }
}

fn low(v: f32, _: TextCx) -> String {
    if v <= 0.0 {
        "OFF".into()
    } else {
        hertz(r::low_hz(v))
    }
}

fn high(v: f32, _: TextCx) -> String {
    if v >= 1.0 {
        "OFF".into()
    } else {
        hertz(r::high_hz(v))
    }
}

/// Knob `knob` of effect `kind` at `v`.
fn knob(kind: usize, knob: usize, v: f32) -> String {
    match (kind, knob) {
        (r::PITCH, 0) => format!("{:+.0} st", (r::STEPS * (2.0 * v - 1.0)).round()),
        (r::STUTTER, 0) => format!("{} x", r::COUNTS[r::step(v, r::COUNTS.len())]),
        (r::REVERSE, 0) => ["1/8", "1/4", "1/2", "WHOLE"][r::step(v, r::PARTS.len())].into(),
        (r::FILTER, 1) => format!("{} x", r::TURNS[r::step(v, r::TURNS.len())]),
        (r::SHIFT, 0) => format!("{:.0} Hz", 900.0 * v * v * v + 2.0 * v),
        _ => format!("{:.0} %", 100.0 * v),
    }
}

fn of<const FX: usize, const K: usize>(v: f32, cx: TextCx) -> String {
    let kind = r::step(cx.param(FX, 0.0), r::EFFECTS.len());
    knob(kind, K, v)
}

const PARAM_SPECS: [P; r::PARAMS] = {
    let mut p = [P::ENABLE; r::PARAMS];
    p[r::TIME] = menu("Time", r::TIME, &r::TIMES);
    p[r::BACK] = percent("Repeats", r::BACK);
    p[r::LEAN] = sides("L - R", r::LEAN);
    p[r::TONE] = own("Echo Tone", r::TONE, tone).with_reset(0.5);
    p[r::WIDTH] = percent("Echo Width", r::WIDTH);
    p[r::ECHO] = own("Echo", r::ECHO, level);
    p[r::SOUND] = menu("Sound", r::SOUND, &r::SOUNDS);
    p[r::SIDES] = menu("Sides", r::SIDES, &r::SIDE_ITEMS);
    p[r::HOLD] = P::toggle("Hold", 0.0);
    p[r::FX_1] = menu("FX 1", r::FX_1, &r::EFFECTS);
    p[r::FX_1 + 1] = own("FX 1 Knob 1", r::FX_1 + 1, of::<{ r::FX_1 }, 0>);
    p[r::FX_1 + 2] = own("FX 1 Knob 2", r::FX_1 + 2, of::<{ r::FX_1 }, 1>);
    p[r::FX_1 + 3] = own("FX 1 Knob 3", r::FX_1 + 3, of::<{ r::FX_1 }, 2>);
    p[r::FX_1 + r::WHEN] = menu("FX 1 Echoes", r::FX_1 + r::WHEN, &r::WHENS);
    p[r::FX_2] = menu("FX 2", r::FX_2, &r::EFFECTS);
    p[r::FX_2 + 1] = own("FX 2 Knob 1", r::FX_2 + 1, of::<{ r::FX_2 }, 0>);
    p[r::FX_2 + 2] = own("FX 2 Knob 2", r::FX_2 + 2, of::<{ r::FX_2 }, 1>);
    p[r::FX_2 + 3] = own("FX 2 Knob 3", r::FX_2 + 3, of::<{ r::FX_2 }, 2>);
    p[r::FX_2 + r::WHEN] = menu("FX 2 Echoes", r::FX_2 + r::WHEN, &r::WHENS);
    p[r::LENGTH] = own("Length", r::LENGTH, length);
    p[r::DISTANCE] = percent("Distance", r::DISTANCE);
    p[r::BRIGHT] = percent("Bright", r::BRIGHT);
    p[r::MOTION] = percent("Motion", r::MOTION);
    p[r::CLEAR] = percent("Clear", r::CLEAR);
    p[r::ROOM] = own("Room", r::ROOM, level);
    p[r::KIND] = menu("Kind", r::KIND, &r::KINDS);
    p[r::PLACE] = menu("Place", r::PLACE, &r::PLACES);
    p[r::DUCK] = own("Duck", r::DUCK, duck);
    p[r::RETURN] = menu("Return", r::RETURN, &r::RETURNS);
    p[r::LOW] = own("Low Cut", r::LOW, low);
    p[r::HIGH] = own("High Cut", r::HIGH, high);
    p[r::SPREAD] = sides("Width", r::SPREAD);
    p[r::MIX] = percent("Mix", r::MIX);
    p[r::DUCKED] = menu("Ducked", r::DUCKED, &r::DUCKS);
    p
};

/// The module. Not in [`super::modules`]: that is the song format's effects, which have reverbs and delays of their own.
pub static MODULE: ModuleSpec = ModuleSpec::effect(
    r::ROOM_ONE,
    "Room One",
    "Room One",
    false,
    &PARAM_SPECS,
    &[],
);
