//! The Analyzer's params (type 26). FL Studio Mobile's has only its switch, which stays the first; the rest is Honeydew's,
//! in the order of the audio crate (`honeydew_audio::analyzer`).

use honeydew_audio::analyzer as a;

use super::{Display, ParamSpec as P, TextCx, hertz};

fn shift(v: f32, _: TextCx) -> String {
    format!("{:.1} ms", a::shift_ms(v))
}

fn mono_to(v: f32, _: TextCx) -> String {
    a::mono_hz(v).map_or("OFF".into(), hertz)
}

fn up_to(v: f32, _: TextCx) -> String {
    hertz(a::up_to_hz(v))
}

fn zoom(v: f32, _: TextCx) -> String {
    format!("{:.1}x", a::zoom(v))
}

fn height(v: f32, _: TextCx) -> String {
    format!("{:+.0} dB", a::height_db(v))
}

fn target(v: f32, _: TextCx) -> String {
    format!("{:.1} LUFS", a::target_lufs(v))
}

fn time(v: f32, _: TextCx) -> String {
    format!("{:.0} s", a::time_s(v))
}

fn speed(v: f32, _: TextCx) -> String {
    match v {
        v if v < 0.34 => "SLOW".into(),
        v if v < 0.67 => "MEDIUM".into(),
        _ => "FAST".into(),
    }
}

fn tilt(v: f32, _: TextCx) -> String {
    format!("{:.1} dB", a::tilt_db(v))
}

fn gain(v: f32, _: TextCx) -> String {
    format!("{:+.1} dB", 20.0 * a::gain(v).log10())
}

fn tuning(v: f32, _: TextCx) -> String {
    format!("{:.0} Hz", a::tuning_hz(v))
}

fn share(v: f32, _: TextCx) -> String {
    format!("{:.0} %", 100.0 * v)
}

pub(super) static PARAM_SPECS: [P; a::PARAMS] = {
    let mut p = [P::ENABLE; a::PARAMS];
    let d = a::DEFAULTS;
    p[a::PAGE] = P::menu("Page", d[a::PAGE], &a::PAGES);
    p[a::SHIFT] = P::cont("Shift", d[a::SHIFT], Display::CustomCx(shift));
    p[a::FLIP] = P::toggle("Flip", d[a::FLIP]);
    p[a::MONO_TO] = P::cont("Mono To", d[a::MONO_TO], Display::CustomCx(mono_to));
    p[a::UP_TO] = P::cont("Up To", d[a::UP_TO], Display::CustomCx(up_to));
    p[a::BEATS] = P::menu("Beats", d[a::BEATS], &a::BEAT_ITEMS);
    p[a::SPAN] = P::menu("Span", d[a::SPAN], &a::SPAN_ITEMS);
    p[a::ZOOM] = P::cont("Zoom", d[a::ZOOM], Display::CustomCx(zoom));
    p[a::PLACE] = P::cont("Place", d[a::PLACE], Display::CustomCx(share));
    p[a::HEIGHT] = P::cont("Height", d[a::HEIGHT], Display::CustomCx(height));
    p[a::HOLD] = P::menu("Hold", d[a::HOLD], &a::HOLD_ITEMS);
    p[a::TARGET] = P::cont("Target", d[a::TARGET], Display::CustomCx(target));
    p[a::TIME] = P::cont("Time", d[a::TIME], Display::CustomCx(time));
    p[a::CLOUD] = P::menu("Show", d[a::CLOUD], &a::CLOUD_ITEMS);
    p[a::SPEED] = P::cont("Speed", d[a::SPEED], Display::CustomCx(speed));
    p[a::TILT] = P::cont("Tilt", d[a::TILT], Display::CustomCx(tilt));
    p[a::CHANNEL] = P::menu("Channel", d[a::CHANNEL], &a::CHANNEL_ITEMS);
    p[a::DC_BLOCK] = P::toggle("DC Block", d[a::DC_BLOCK]);
    p[a::GAIN] = P::cont("Input Gain", d[a::GAIN], Display::CustomCx(gain));
    p[a::TUNING] = P::cont("Tuning", d[a::TUNING], Display::CustomCx(tuning));
    p[a::LINEAR] = P::menu("Scale", d[a::LINEAR], &a::SCALE_ITEMS);
    p[a::METER] = P::menu("Meter", d[a::METER], &a::METER_ITEMS);
    p
};
