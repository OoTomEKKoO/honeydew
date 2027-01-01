//! A module's symbol (owner): a picture of what it does to the sound (a bell for an
//! equalizer, arrows on bars for a compressor, fading dots for a delay …), in the colour of its kind: green makes sound, rose
//! makes notes, sky shapes the tone, ochre the loudness, coral bites, violet moves, blue repeats, indigo is a room, teal
//! gates, and sand is a tool. A module that is off has its symbol in grey.

use std::collections::HashMap;
use std::sync::LazyLock;

use eframe::egui::{Color32, Painter, Pos2, Rect, Shape, Stroke, pos2, vec2};

use crate::song::ModuleInstance;
use crate::theme::Tint;
use crate::ui::UiCtx;
use crate::ui::widgets::gear;

/// A module's symbol.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum Sign {
    Synth,
    ThreeOsc,
    Saws,
    Bass,
    Wavetable,
    Fm,
    Sting,
    Keys,
    Sampler,
    Slicer,
    Drums,
    Arp,
    Snake,
    Transpose,
    Scale,
    Dice,
    NoteEcho,
    Eq,
    Bands,
    Tuned,
    Dynamic,
    Filter,
    DualFilter,
    Comb,
    Comp,
    Limiter,
    Multiband,
    Ott,
    Duck,
    DeEsser,
    Transient,
    Drive,
    Shaper,
    Clipper,
    Chorus,
    Phaser,
    Flanger,
    Tremolo,
    Wow,
    Pitch,
    Delay,
    Echo,
    HalfTime,
    TapeStop,
    Reverb,
    Width,
    Spread,
    Gate,
    TranceGate,
    Lfo,
    Envelope,
    Random,
    Gain,
    Spectrum,
    Tuner,
    Denoise,
    Multi,
    Balance,
    Vocoder,
    Plugin,
}

/// The symbol of module type `type_id`; a built-in plugin's by its id `uid`.
pub(crate) fn sign(type_id: u16, uid: Option<&str>) -> Sign {
    if let Some(uid) = uid.filter(|_| crate::song::plugin::is_plugin(type_id)) {
        return plugin_sign(uid);
    }
    match type_id {
        0 => Sign::Synth,
        1 => Sign::Sampler,
        honeydew_audio::sampler::SAMPLER => Sign::Sampler,
        2 | 52 => Sign::Keys,
        3 => Sign::Eq,
        4 => Sign::Multi,
        5 | 28 | 1003 => Sign::Limiter,
        6 => Sign::Drive,
        7 => Sign::Bands,
        8 => Sign::Comp,
        9 => Sign::Filter,
        10 | 29 => Sign::Duck,
        11 => Sign::Chorus,
        12 | 32 | 35 | 1002 => Sign::Reverb,
        13 => Sign::Flanger,
        14 => Sign::Phaser,
        15 | 34 => Sign::Width,
        16 => Sign::Echo,
        18 => Sign::Delay,
        19 => Sign::Bass,
        20 => Sign::Gain,
        23 => Sign::Saws,
        24 => Sign::Tuner,
        25 | 45 => Sign::Pitch,
        26 => Sign::Spectrum,
        27 => Sign::Gate,
        30 => Sign::Tuned,
        33 => Sign::Slicer,
        36 => Sign::Multiband,
        39 => Sign::ThreeOsc,
        40 => Sign::Comb,
        41 => Sign::Shaper,
        42 => Sign::TapeStop,
        43 => Sign::Wow,
        44 => Sign::Spread,
        46 => Sign::Tremolo,
        47 => Sign::NoteEcho,
        48 => Sign::Transpose,
        49 => Sign::Dice,
        50 => Sign::Scale,
        51 => Sign::Arp,
        1004 => Sign::Dynamic,
        1005 => Sign::Lfo,
        1006 => Sign::DeEsser,
        1007 => Sign::Denoise,
        1008 => Sign::HalfTime,
        1009 => Sign::Snake,
        1010 => Sign::Envelope,
        1011 => Sign::Wavetable,
        1012 => Sign::Fm,
        1013 | 1019 => Sign::DualFilter,
        1014 => Sign::Random,
        1015 => Sign::Ott,
        1016 => Sign::TranceGate,
        1017 => Sign::Sting,
        1020 => Sign::Drive,
        1021 => Sign::Reverb,
        1022 => Sign::Eq,
        1023 => Sign::Limiter,
        _ => Sign::Plugin,
    }
}

/// [`sign`] of a module in a rack.
pub(crate) fn of(module: &ModuleInstance) -> Sign {
    let uid = module.file.plugin.as_deref().map(|p| p.uid());
    sign(module.type_id, uid.as_deref())
}

/// The built-in plugins say in their ids what they are; any other keeps the plug.
fn plugin_sign(uid: &str) -> Sign {
    const KNOWN: [(&str, Sign); 28] = [
        ("tesla", Sign::Sampler),
        ("3x-osc", Sign::ThreeOsc),
        ("drum-sampler", Sign::Drums),
        ("sampler", Sign::Sampler),
        ("slicer", Sign::Slicer),
        ("parametric-eq", Sign::Eq),
        ("formula", Sign::Lfo),
        ("peak", Sign::Envelope),
        ("soft-clipper", Sign::Clipper),
        ("distortion", Sign::Drive),
        ("balance", Sign::Balance),
        ("stereo", Sign::Width),
        ("transient", Sign::Transient),
        ("chorus", Sign::Chorus),
        ("filter", Sign::Filter),
        ("flanger", Sign::Flanger),
        ("phaser", Sign::Phaser),
        ("delay", Sign::Delay),
        ("vocoder", Sign::Vocoder),
        ("press", Sign::Comp),
        ("citrus", Sign::Fm),
        ("reverb", Sign::Reverb),
        ("reeverb", Sign::Reverb),
        ("limiter", Sign::Limiter),
        ("compressor", Sign::Comp),
        ("gate", Sign::Gate),
        ("wave", Sign::Spectrum),
        ("synth", Sign::Synth),
    ];
    if !uid.contains("openstudio") {
        return Sign::Plugin;
    }
    let found = KNOWN.iter().find(|(word, _)| uid.contains(word));
    found.map_or(Sign::Plugin, |f| f.1)
}

/// The colour of a symbol's kind.
pub(crate) fn tint(sign: Sign) -> Tint {
    use Sign::*;
    match sign {
        Synth | ThreeOsc | Saws | Bass | Wavetable | Fm | Sting | Keys | Sampler | Slicer
        | Drums => Tint::Green,
        Arp | Snake | Transpose | Scale | Dice | NoteEcho => Tint::Rose,
        Eq | Bands | Tuned | Dynamic | Filter | DualFilter | Comb | Vocoder => Tint::Sky,
        Comp | Limiter | Multiband | Ott | Duck | DeEsser | Transient => Tint::Ochre,
        Drive | Shaper | Clipper => Tint::Coral,
        Chorus | Phaser | Flanger | Tremolo | Wow | Pitch => Tint::Violet,
        Delay | Echo | HalfTime | TapeStop => Tint::Blue,
        Reverb | Width | Spread => Tint::Indigo,
        Gate | TranceGate => Tint::Teal,
        Lfo | Envelope | Random | Gain | Spectrum | Tuner | Denoise | Multi | Balance | Plugin => {
            Tint::Sand
        }
    }
}

/// A stroke, a dot or a block of a symbol, in a box of 40 × 40 round its middle; the last number is how strong it is.
#[derive(Clone, Debug)]
enum Mark {
    Line(Vec<Pos2>, f32, f32),
    Dot(Pos2, f32, f32),
    Block(Rect, f32, f32),
}

/// The strokes `d` writes: `M`, `L`, `H`, `V`, `C` and `Z` with places, as in an SVG path.
fn path(d: &str, w: f32, strength: f32, out: &mut Vec<Mark>) {
    let mut line: Vec<Pos2> = Vec::new();
    let mut letter = 'M';
    let mut nums: Vec<f32> = Vec::new();
    let mut done = |line: &mut Vec<Pos2>| {
        if line.len() > 1 {
            out.push(Mark::Line(std::mem::take(line), w, strength));
        }
        line.clear();
    };
    for word in d.split_whitespace() {
        if let Some(c) = word.chars().next().filter(char::is_ascii_alphabetic) {
            letter = c;
            nums.clear();
            if c == 'Z' {
                line.push(line[0]);
                done(&mut line);
            }
            continue;
        }
        nums.push(word.parse().expect("a number"));
        let last = line.last().copied().unwrap_or_default();
        match (letter, nums.as_slice()) {
            ('M', &[x, y]) => {
                done(&mut line);
                line.push(pos2(x, y));
            }
            ('L', &[x, y]) => line.push(pos2(x, y)),
            ('H', &[x]) => line.push(pos2(x, last.y)),
            ('V', &[y]) => line.push(pos2(last.x, y)),
            ('C', &[ax, ay, bx, by, x, y]) => {
                for k in 1..=10 {
                    let t = k as f32 / 10.0;
                    let u = 1.0 - t;
                    let [p, q, r, s] = [u * u * u, 3.0 * u * u * t, 3.0 * u * t * t, t * t * t];
                    line.push(pos2(
                        p * last.x + q * ax + r * bx + s * x,
                        p * last.y + q * ay + r * by + s * y,
                    ));
                }
            }
            _ => continue,
        }
        nums.clear();
    }
    done(&mut line);
}

/// An arc round `(x, y)` of radius `r` from angle `from` to `to`, in turns clockwise from the right.
fn arc((x, y): (f32, f32), r: f32, (from, to): (f32, f32)) -> Vec<Pos2> {
    (0..=16)
        .map(|k| {
            let a = (from + (to - from) * k as f32 / 16.0) * std::f32::consts::TAU;
            pos2(x + r * a.cos(), y + r * a.sin())
        })
        .collect()
}

/// The curve of `f` over 0…1 from `x.0` to `x.1`.
fn plot(x: (f32, f32), f: impl Fn(f32) -> f32) -> Vec<Pos2> {
    (0..=28)
        .map(|k| k as f32 / 28.0)
        .map(|t| pos2(x.0 + (x.1 - x.0) * t, f(t)))
        .collect()
}

fn marks(sign: Sign) -> Vec<Mark> {
    use std::f32::consts::TAU;
    const W: f32 = 3.2;
    let mut out = Vec::new();
    let o = &mut out;
    let dot = |x: f32, y: f32, r: f32, a: f32| Mark::Dot(pos2(x, y), r, a);
    let block = |x: f32, y: f32, w: f32, h: f32, r: f32, a: f32| {
        Mark::Block(Rect::from_min_size(pos2(x, y), vec2(w, h)), r, a)
    };
    match sign {
        Sign::Synth => {
            path("M -18 9 V -9 H -7 V 9 H 1", W, 1.0, o);
            path("M 1 9 L 9 -10 L 18 9", W, 1.0, o);
        }
        Sign::ThreeOsc => {
            o.push(Mark::Line(
                plot((-16.0, 16.0), |t| -11.0 - 4.0 * (2.0 * TAU * t).sin()),
                2.8,
                1.0,
            ));
            path(
                "M -16 4 L -8 -4 V 4 L 0 -4 V 4 L 8 -4 V 4 L 16 -4",
                2.6,
                0.75,
                o,
            );
            path("M -16 15 V 8 H -8 V 15 H 0 V 8 H 8 V 15 H 16", 2.6, 0.5, o);
        }
        Sign::Saws => path("M -18 9 L -6 -11 V 9 L 6 -11 V 9 L 18 -11 V 9", W, 1.0, o),
        Sign::Bass => {
            path(
                "M -18 9 H -11 C -5 9 -6 -9 0 -9 H 6 C 11 -9 9 3 13 3 H 18",
                W,
                1.0,
                o,
            );
            o.push(dot(0.0, 9.0, 2.6, 0.5));
            o.push(dot(9.0, 12.0, 2.6, 0.5));
        }
        Sign::Wavetable => {
            for k in (0..3).rev() {
                let (x, y) = (k as f32 * 4.0 - 4.0, k as f32 * -7.0 + 8.0);
                let wave = plot((x - 14.0, x + 14.0), |t| y + 6.0 * (6.3 * t).sin());
                o.push(Mark::Line(wave, W, 1.0 - 0.3 * k as f32));
            }
        }
        Sign::Fm => {
            o.push(Mark::Line(arc((-9.0, 0.0), 7.5, (0.0, 1.0)), 2.8, 1.0));
            o.push(dot(-9.0, 0.0, 2.4, 1.0));
            path("M -1 0 H 3", 2.8, 0.7, o);
            o.push(Mark::Line(
                plot((3.0, 19.0), |t| 9.0 * (2.5 * TAU * t).sin()),
                2.8,
                1.0,
            ));
        }
        Sign::Sting => path("M 4 -17 L -9 3 H 0 L -5 17 L 10 -4 H 1 Z", 2.8, 1.0, o),
        Sign::Keys => {
            path(
                "M -16 -12 H 16 V 12 H -16 Z M -5.5 1 V 12 M 5.5 1 V 12",
                2.6,
                1.0,
                o,
            );
            o.push(block(-9.0, -12.0, 7.0, 13.0, 0.0, 1.0));
            o.push(block(2.0, -12.0, 7.0, 13.0, 0.0, 1.0));
        }
        Sign::Sampler | Sign::Slicer => {
            for (x, h) in [(-15, 3), (-9, 13), (-3, 8), (3, 11), (9, 5), (15, 2)] {
                let strong = if sign == Sign::Slicer { 0.75 } else { 1.0 };
                let (x, h) = (x as f32, h as f32);
                let bar = vec![pos2(x, -h), pos2(x, h)];
                o.push(Mark::Line(bar, 3.0, strong));
            }
            if sign == Sign::Slicer {
                path("M -12 -17 V 17 M 0 -17 V 17 M 12 -17 V 17", 1.8, 1.0, o);
            }
        }
        Sign::Drums => {
            for (x, y, a) in [(-16, -14, 1.0), (2, -14, 0.5), (-16, 2, 0.5), (2, 2, 1.0)] {
                o.push(block(x as f32, y as f32, 14.0, 12.0, 3.0, a));
            }
        }
        Sign::Arp => {
            for (x, y) in [(-18, 9), (-9, 2), (0, -5), (9, -12)] {
                o.push(block(x as f32, y as f32, 8.0, 5.0, 1.5, 1.0));
            }
        }
        Sign::Snake => {
            path("M -17 11 H -6 V 0 H 5 V -11 H 14", 4.0, 1.0, o);
            o.push(dot(16.0, -11.0, 4.0, 1.0));
        }
        Sign::Transpose => {
            o.push(block(-18.0, 7.0, 12.0, 5.0, 1.5, 0.5));
            o.push(block(-18.0, -12.0, 12.0, 5.0, 1.5, 1.0));
            path("M 8 13 V -12 M 1 -5 L 8 -12 L 15 -5", W, 1.0, o);
        }
        Sign::Scale => {
            for (k, y) in [12, 7, 2, -1, -6, -11].into_iter().enumerate() {
                let strong = if k % 5 == 0 { 1.0 } else { 0.6 };
                o.push(dot(-16.0 + 6.4 * k as f32, y as f32, 3.2, strong));
            }
        }
        Sign::Dice => {
            path(
                "M -11 -14 H 11 C 14 -14 14 -14 14 -11 V 11 C 14 14 14 14 11 14 H -11 C -14 14 -14 14 -14 11 V -11 C -14 -14 -14 -14 -11 -14",
                2.8,
                1.0,
                o,
            );
            for (x, y) in [(-6, -6), (6, 6), (0, 0), (6, -6), (-6, 6)] {
                o.push(dot(x as f32, y as f32, 2.4, 1.0));
            }
        }
        Sign::NoteEcho => {
            for (k, a) in [1.0, 0.7, 0.45, 0.25].into_iter().enumerate() {
                o.push(block(-18.0 + 9.5 * k as f32, -3.0, 7.0, 6.0, 1.5, a));
            }
        }
        Sign::Eq | Sign::Dynamic => {
            path(
                "M -18 6 H -11 C -6 6 -7 -11 -2 -11 C 3 -11 2 11 8 11 C 12 11 12 2 18 2",
                W,
                1.0,
                o,
            );
            if sign == Sign::Eq {
                o.push(dot(-2.0, -11.0, 3.4, 1.0));
                o.push(dot(8.0, 11.0, 3.4, 1.0));
            } else {
                path("M 13 -4 V -16 M 9 -12 L 13 -16 L 17 -12", 2.4, 0.8, o);
                o.push(dot(-2.0, -11.0, 3.4, 1.0));
            }
        }
        Sign::Bands => {
            for (x, y) in [(-16, 3), (-8, -7), (0, -2), (8, 6), (16, -4)] {
                let (x, y) = (x as f32, y as f32);
                o.push(Mark::Line(vec![pos2(x, -14.0), pos2(x, 14.0)], 1.8, 0.5));
                o.push(block(x - 3.4, y - 2.2, 6.8, 4.4, 1.2, 1.0));
            }
        }
        Sign::Tuned => {
            path(
                "M -18 11 C -14 11 -15 -11 -12 -11 C -9 -11 -10 9 -6 9 C -2 9 -3 -6 0 -6 C 3 -6 2 9 6 9 C 10 9 9 -1 12 -1 C 15 -1 14 11 18 11",
                2.8,
                1.0,
                o,
            );
        }
        Sign::Filter => {
            path(
                "M -18 -6 H -4 C 2 -6 2 -13 6 -13 C 10 -13 11 4 16 12",
                W,
                1.0,
                o,
            );
            o.push(dot(6.0, -13.0, 3.0, 1.0));
        }
        Sign::DualFilter => {
            path("M -18 -9 H -4 C 4 -9 5 -13 8 -8 L 15 13", W, 1.0, o);
            path("M -18 13 L -11 -1", 2.2, 1.0, o);
        }
        Sign::Comb => path(
            "M -17 -12 H 17 M -17 -12 V 12 M -8.5 -12 V 8 M 0 -12 V 12 M 8.5 -12 V 8 M 17 -12 V 12",
            2.8,
            1.0,
            o,
        ),
        Sign::Vocoder => {
            for (x, h) in [(-16, 5), (-10, 12), (-3, 7), (3, 14), (10, 9), (16, 4)] {
                let (x, h) = (x as f32, h as f32);
                o.push(Mark::Line(
                    vec![pos2(x, 14.0), pos2(x, 14.0 - 2.0 * h)],
                    3.4,
                    0.55,
                ));
            }
            o.push(Mark::Line(
                plot((-18.0, 18.0), |t| 2.0 - 9.0 * (1.5 * TAU * t).sin()),
                2.6,
                1.0,
            ));
        }
        Sign::Comp => {
            path(
                "M -13 -17 V -6 M -17.5 -10 L -13 -5.5 L -8.5 -10 M -13 17 V 6 M -17.5 10 L -13 5.5 L -8.5 10",
                W,
                1.0,
                o,
            );
            path(
                "M -1 -7 V 7 M 5 -12 V 12 M 11 -5 V 5 M 17 -9 V 9",
                W,
                1.0,
                o,
            );
        }
        Sign::Limiter => {
            path("M -18 -12 H 18", W, 1.0, o);
            path(
                "M -18 12 L -11 -5 H -6 L 0 12 L 6 -5 H 11 L 18 12",
                W,
                1.0,
                o,
            );
        }
        Sign::Multiband => {
            for (x, a) in [(-12.5, 1.0), (0.0, 0.75), (12.5, 1.0)] {
                let hill = plot((x - 6.0, x + 6.0), |t| 11.0 - 13.0 * (0.5 * TAU * t).sin());
                o.push(Mark::Line(hill, 2.8, a));
                path(
                    &format!(
                        "M {x} -16 V -8 M {} -11 L {x} -7.5 L {} -11",
                        x - 3.4,
                        x + 3.4
                    ),
                    2.2,
                    a,
                    o,
                );
            }
        }
        Sign::Ott => {
            path("M -12 -15 V 15 M 0 -15 V 15 M 12 -15 V 15", 2.0, 1.0, o);
            path(
                "M -16 -5 H -8 M -16 5 H -8 M -4 -10 H 4 M -4 1 H 4 M 8 -2 H 16 M 8 9 H 16",
                4.0,
                1.0,
                o,
            );
        }
        Sign::Duck => path("M -18 -9 H -12 L -9 11 C -3 11 0 -9 9 -9 H 18", W, 1.0, o),
        Sign::DeEsser => {
            path(
                "M 6 -11 C 2 -16 -11 -15 -11 -7 C -11 1 8 -2 8 7 C 8 15 -8 16 -12 9",
                3.4,
                1.0,
                o,
            );
            path("M 12 -13 V -3 M 17 -10 V -6", 2.4, 0.6, o);
        }
        Sign::Transient => {
            path("M -16 12 V -14 L -9 1 C -4 8 6 11 17 12", W, 1.0, o);
            o.push(dot(-16.0, -14.0, 3.0, 1.0));
        }
        Sign::Drive => path(
            "M -18 11 H -12 L -7 -11 H -1 L 4 11 H 10 L 15 -11 H 18",
            3.6,
            1.0,
            o,
        ),
        Sign::Shaper => {
            path("M -15 0 H 15 M 0 -15 V 15", 1.6, 0.4, o);
            path("M -16 13 C -4 13 -6 5 0 0 C 6 -5 4 -13 16 -13", W, 1.0, o);
        }
        Sign::Clipper => {
            path("M -18 -10 H 18 M -18 10 H 18", 1.8, 0.5, o);
            o.push(Mark::Line(
                plot((-18.0, 18.0), |t| {
                    (-16.0 * (1.5 * TAU * t).sin()).clamp(-7.5, 7.5)
                }),
                W,
                1.0,
            ));
        }
        Sign::Chorus => {
            o.push(Mark::Line(
                plot((-18.0, 18.0), |t| 5.0 + 9.0 * (9.4 * t + 0.9).sin()),
                W,
                0.5,
            ));
            o.push(Mark::Line(
                plot((-18.0, 18.0), |t| -4.0 + 9.0 * (9.4 * t).sin()),
                W,
                1.0,
            ));
        }
        Sign::Phaser => path(
            "M -18 -8 C -14 -8 -14 10 -10 10 C -6 10 -7 -8 -2 -8 C 3 -8 2 10 6 10 C 10 10 9 -8 18 -8",
            W,
            1.0,
            o,
        ),
        Sign::Flanger => path(
            "M -16 -12 V 12 M -11 -9 V 9 M -5.5 -12 V 12 M 1 -7 V 7 M 8 -12 V 12 M 16 -5 V 5",
            W,
            1.0,
            o,
        ),
        Sign::Tremolo => {
            let swell = |t: f32| 3.0 + 10.0 * (0.5 * TAU * t).sin().abs();
            o.push(Mark::Line(
                (0..=64)
                    .map(|k| k as f32 / 64.0)
                    .map(|t| pos2(-18.0 + 36.0 * t, swell(t) * (6.0 * TAU * t).sin()))
                    .collect(),
                2.4,
                1.0,
            ));
        }
        Sign::Wow => {
            let bend = |t: f32| (TAU * (1.2 * t + 1.6 * t * t)).sin();
            o.push(Mark::Line(plot((-18.0, 18.0), |t| -9.0 * bend(t)), W, 1.0));
        }
        Sign::Pitch => {
            path("M -9 14 V -12 M -16 -5 L -9 -12 L -2 -5", W, 1.0, o);
            path("M 9 -14 V 12 M 2 5 L 9 12 L 16 5", W, 0.55, o);
        }
        Sign::Delay => {
            for (x, r, a) in [
                (-13.0, 6.0, 1.0),
                (0.0, 4.4, 0.75),
                (9.5, 3.2, 0.5),
                (17.0, 2.2, 0.3),
            ] {
                o.push(dot(x, 0.0, r, a));
            }
        }
        Sign::Echo => {
            path("M -16 -13 V 13", 4.6, 1.0, o);
            path("M -6 -9 V 9", 3.8, 1.0, o);
            path("M 4 -6 V 6", W, 0.65, o);
            path("M 14 -3 V 3", 2.6, 0.4, o);
        }
        Sign::HalfTime => {
            o.push(Mark::Line(arc((0.0, 0.0), 14.0, (0.0, 1.0)), 2.8, 1.0));
            path("M 0 -8 V 0 L 6 5", W, 1.0, o);
        }
        Sign::TapeStop => {
            for x in [-9.5, 9.5] {
                o.push(Mark::Line(arc((x, -2.0), 7.0, (0.0, 1.0)), 2.8, 1.0));
                o.push(dot(x, -2.0, 2.2, 1.0));
            }
            path("M -15 12 H 15", 2.8, 0.6, o);
        }
        Sign::Reverb => {
            o.push(dot(-13.0, 0.0, 3.6, 1.0));
            for (r, a) in [(10.0, 1.0), (18.0, 0.7), (26.0, 0.4)] {
                o.push(Mark::Line(arc((-13.0, 0.0), r, (-0.12, 0.12)), W, a));
            }
        }
        Sign::Width => {
            path("M -10 -8 L -18 0 L -10 8 M 10 -8 L 18 0 L 10 8", W, 1.0, o);
            path("M 0 -13 V 13", 2.4, 0.5, o);
            path("M -17 0 H -5 M 5 0 H 17", W, 1.0, o);
        }
        Sign::Spread => {
            o.push(dot(0.0, 12.0, 3.4, 1.0));
            path("M 0 12 L -16 -12 M 0 12 L 16 -12", 2.8, 1.0, o);
            path("M 0 12 L -6 -14 M 0 12 L 6 -14", 2.4, 0.5, o);
        }
        Sign::Gate => {
            path("M -18 -5 H 18", 1.8, 0.45, o);
            path("M -18 11 H -10 V -12 H 6 V 11 H 18", W, 1.0, o);
        }
        Sign::TranceGate => {
            for (x, h, a) in [
                (-18, 12, 1.0),
                (-10, 2, 0.45),
                (-2, 12, 1.0),
                (6, 12, 1.0),
                (14, 2, 0.45),
            ] {
                o.push(block(x as f32, -h as f32, 6.0, h as f32 + 12.0, 1.5, a));
            }
        }
        Sign::Lfo => {
            o.push(Mark::Line(
                plot((-18.0, 18.0), |t| -10.0 * (TAU * t).sin()),
                W,
                1.0,
            ));
            o.push(dot(-9.0, -10.0, 3.4, 1.0));
        }
        Sign::Envelope => {
            path("M -17 12 L -8 -11 L 1 2 H 8 L 17 12", W, 1.0, o);
            for (x, y) in [(-8, -11), (1, 2), (8, 2)] {
                o.push(dot(x as f32, y as f32, 3.2, 1.0));
            }
        }
        Sign::Random => {
            path(
                "M -18 4 H -11 V -9 H -4 V 10 H 3 V -4 H 10 V 6 H 18",
                2.8,
                1.0,
                o,
            );
            o.push(dot(-7.5, -9.0, 3.0, 1.0));
        }
        Sign::Gain => {
            o.push(Mark::Line(arc((0.0, 1.0), 16.0, (0.38, 1.12)), W, 1.0));
            path("M 0 2 L 9 -8", 3.6, 1.0, o);
        }
        Sign::Spectrum => {
            for (k, h) in [10, 22, 26, 17, 20, 11, 6].into_iter().enumerate() {
                o.push(block(
                    -18.0 + 5.2 * k as f32,
                    13.0 - h as f32,
                    3.8,
                    h as f32,
                    0.8,
                    1.0,
                ));
            }
        }
        Sign::Tuner => {
            path(
                "M -7 -16 V -5 C -7 5 7 5 7 -5 V -16 M 0 3 V 16",
                3.4,
                1.0,
                o,
            );
            path("M -14 -13 V -7 M 14 -13 V -7", 2.2, 0.5, o);
        }
        Sign::Denoise => {
            for (x, y) in [(-17, -6), (-13, 7), (-9, -10), (-8, 1), (-4, 9), (-3, -5)] {
                o.push(dot(x as f32, y as f32, 1.8, 0.7));
            }
            path("M 3 0 H 18", W, 1.0, o);
        }
        Sign::Multi => {
            path("M -11 0 L 0 -11 L 11 0 L 0 11 Z", 2.4, 0.6, o);
            for (x, y) in [(-12, 0), (0, -12), (12, 0), (0, 12)] {
                o.push(dot(x as f32, y as f32, 4.4, 1.0));
            }
        }
        Sign::Balance => {
            path("M -17 0 H 17", 2.6, 0.6, o);
            path("M 0 -6 V 6", 2.2, 0.6, o);
            o.push(dot(7.0, 0.0, 5.0, 1.0));
        }
        Sign::Plugin => {
            path(
                "M -6 -15 V -7 M 6 -15 V -7 M -11 -7 H 11 M 0 9 V 16",
                W,
                1.0,
                o,
            );
            path("M -9 -7 V 0 C -9 11 9 11 9 0 V -7", W, 1.0, o);
        }
    }
    out
}

/// Every symbol's marks, made once.
static MARKS: LazyLock<std::sync::Mutex<HashMap<Sign, std::sync::Arc<Vec<Mark>>>>> =
    LazyLock::new(Default::default);

/// Draws `sign` in the middle of `rect`, `edge` points wide, in the colour of its kind, or in grey while the module is not
/// `on`. It lies on the dark `back`.
pub(crate) fn paint(
    painter: &Painter,
    cx: &UiCtx,
    (rect, edge): (Rect, f32),
    sign: Sign,
    on: bool,
) {
    let color = match on {
        true => gear::mix(gear::tint(cx, tint(sign)), Color32::WHITE, 0.1),
        false => gear::mix(gear::shade(cx, -0.36), gear::ink(cx, 1.0), 0.24),
    };
    paint_in(painter, cx, (rect, edge), sign, color);
}

/// [`paint`] in a colour of the caller's.
pub(crate) fn paint_in(
    painter: &Painter,
    cx: &UiCtx,
    (rect, edge): (Rect, f32),
    sign: Sign,
    color: Color32,
) {
    // On light metal a dot or a block turns dark as the lines do: [`crate::ui::contrast`] takes a `Vec` for a sign.
    let light = crate::ui::contrast::on_light();
    let part = |s: Shape| {
        painter.add(if light { Shape::Vec(vec![s]) } else { s });
    };
    let all = {
        let mut made = MARKS
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        (made.entry(sign))
            .or_insert_with(|| std::sync::Arc::new(marks(sign)))
            .clone()
    };
    let (c, k) = (rect.center(), edge / 40.0);
    let at = |p: Pos2| c + p.to_vec2() * k;
    // Weaker marks are mixed, not see-through, so that no joint of two shows.
    let back = gear::shade(cx, -0.4);
    let ink = |a: f32| {
        if a >= 1.0 {
            color
        } else {
            gear::mix(back, color, a)
        }
    };
    for mark in all.iter() {
        match mark {
            Mark::Line(points, w, a) => {
                let (w, ink) = ((w * k).max(1.0 / cx.m.ppp()), ink(*a));
                let points: Vec<Pos2> = points.iter().map(|p| at(*p)).collect();
                // Round ends, and round corners where a stroke turns.
                if w * cx.m.ppp() > 2.0 {
                    let ends = [points[0], points[points.len() - 1]];
                    let corners = points.windows(3).filter_map(|p| {
                        let (a, b) = ((p[1] - p[0]).normalized(), (p[2] - p[1]).normalized());
                        (a.dot(b) < 0.8).then_some(p[1])
                    });
                    for p in ends.into_iter().chain(corners) {
                        part(Shape::circle_filled(p, w / 2.0, ink));
                    }
                }
                painter.add(Shape::line(points, Stroke::new(w, ink)));
            }
            Mark::Dot(p, r, a) => {
                part(Shape::circle_filled(at(*p), r * k, ink(*a)));
            }
            Mark::Block(r, round, a) => {
                let r = Rect::from_min_max(at(r.min), at(r.max));
                part(Shape::rect_filled(r, round * k, ink(*a)));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every module that can be added has a symbol of its own kind; only hosted plugins keep the plug.
    #[test]
    fn every_built_in_module_has_a_symbol() {
        for id in 0..=u16::MAX {
            if crate::params::module_spec(id).is_some() && !crate::song::plugin::is_plugin(id) {
                let sign = sign(id, None);
                assert_ne!(sign, Sign::Plugin, "module {id}");
                assert!(!marks(sign).is_empty());
            }
        }
        for b in crate::plugins::builtin::all() {
            assert_ne!(plugin_sign(b.uid), Sign::Plugin, "{}", b.uid);
        }
        assert_eq!(plugin_sign("vst3:something"), Sign::Plugin);
    }
}
