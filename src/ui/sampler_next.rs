//! Drafts of the Sampler on one block, for the picture rig alone (owner, 29.12.): the window, a row of pages, one row of
//! knobs and one of keys, each always at the same place as in the audio editor. Nothing works yet.

use std::f32::consts::{PI, TAU};

use eframe::egui::{Align2, Color32, Id, Mesh, Painter, Pos2, Rect, Shape, Ui, pos2, vec2};

use crate::theme::Tint;
use crate::ui::UiCtx;
use crate::ui::widgets::gear::{self, Key};
use crate::ui::widgets::{Control, knob};

#[derive(Clone, Copy, PartialEq)]
pub(crate) enum Page {
    Sample,
    Cycles,
    Spectral,
    Grains,
    Slice,
    Amp,
    /// The way's extreme knobs.
    SampleForm,
    CyclesForm,
    SpectralForm,
    GrainsForm,
}

impl Page {
    /// The way to play whose window stands over it.
    fn way(self) -> Self {
        match self {
            Self::SampleForm => Self::Sample,
            Self::CyclesForm => Self::Cycles,
            Self::SpectralForm => Self::Spectral,
            Self::GrainsForm => Self::Grains,
            page => page,
        }
    }
}

const MODES: [&str; 4] = ["SAMPLE", "CYCLES", "SPECTRAL", "GRAINS"];
const CUTS: [f32; 9] = [0.0, 0.125, 0.25, 0.36, 0.44, 0.5, 0.625, 0.75, 0.875];
const MID: Align2 = Align2::CENTER_CENTER;

/// How loud the made-up sound is at `x` (0 … 1): a beat of falling hits.
fn loud(x: f32) -> f32 {
    let k = CUTS.iter().rposition(|&c| c <= x).unwrap_or(0);
    let top = [1.0, 0.45, 0.85, 0.4, 0.6, 0.95, 0.5, 0.8, 0.55][k];
    let fall = (-(x - CUTS[k]) * 20.0).exp();
    let grain = (x * 7919.3).sin() * 0.5 + 0.5;
    top * (0.06 + 0.94 * fall) * (0.68 + 0.32 * grain)
}

fn wave(p: &Painter, cx: &UiCtx, r: Rect, gain: impl Fn(f32) -> f32, ink: impl Fn(f32) -> Color32) {
    let step = cx.m.u(gear::WAVE_STEP);
    let n = (r.width() / step) as usize;
    for k in 0..n {
        let x = (k as f32 + 0.5) / n as f32;
        let v = loud(x) * gain(x);
        let at = (r.left() + x * r.width(), step);
        gear::wave_bar(
            p,
            at,
            (r.center().y, 0.48 * r.height()),
            (-0.88 * v, v),
            ink(x),
        );
    }
}

/// The area between `line` and `floor` over `r`.
fn area(p: &Painter, line: &[Pos2], floor: f32, ink: Color32) {
    let mut mesh = Mesh::default();
    for (k, q) in line.iter().enumerate() {
        mesh.colored_vertex(*q, ink);
        mesh.colored_vertex(pos2(q.x, floor), ink);
        if k > 0 {
            let i = 2 * k as u32;
            mesh.add_triangle(i - 2, i - 1, i);
            mesh.add_triangle(i - 1, i, i + 1);
        }
    }
    p.add(Shape::mesh(mesh));
}

/// A field that opens a list: a trough, its value, and the sign of a list in the track's colour.
fn field(p: &Painter, cx: &UiCtx, r: Rect, cap: &str, value: &str, light: Color32) {
    let m = cx.m;
    gear::trough(p, cx, r);
    let inner = r.shrink2(vec2(m.u(0.28), m.u(0.14)));
    let (up, low) = inner.split_top_bottom_at_fraction(0.42);
    gear::label(p, cx, up, Align2::LEFT_CENTER, cap, 6, gear::ink(cx, 0.5));
    gear::label(
        p,
        cx,
        low,
        Align2::LEFT_CENTER,
        value,
        9,
        gear::ink(cx, 1.0),
    );
    let at = pos2(inner.right() - m.u(0.3), inner.center().y);
    gear::list_sign(p, cx, at, light);
}

/// The table as a surface: every turn hides what lies behind it, the one that sounds is bright.
fn relief(p: &Painter, cx: &UiCtx, r: Rect, light: Color32) {
    let m = cx.m;
    let n = 18;
    let back = vec2(0.13 * r.width(), -0.4 * r.height());
    let wide = r.width() - back.x - m.u(0.8);
    let tall = 0.21 * r.height();
    for k in (0..n).rev() {
        let z = k as f32 / (n - 1) as f32;
        let from = pos2(r.left() + m.u(0.4), r.bottom() - 1.35 * tall) + back * z;
        let line: Vec<Pos2> = (0..=160)
            .map(|q| {
                let t = q as f32 / 160.0;
                pos2(from.x + t * wide, from.y - tall * turn(z, t) / 1.35)
            })
            .collect();
        let near = 1.0 - z;
        area(
            p,
            &line,
            from.y + 1.15 * tall,
            gear::shade(cx, -0.5 + 0.06 * near),
        );
        let glow = light.gamma_multiply(0.05 + 0.1 * near);
        area(p, &line, from.y + 1.15 * tall, glow);
        let now = k == 6;
        let ink = match now {
            true => gear::mix(light, Color32::WHITE, 0.85),
            false => light.gamma_multiply(0.3 + 0.55 * near),
        };
        p.add(gear::wire(line, if now { 1.0 } else { 0.55 } * m.t(), ink));
    }
}

/// The turn that sounds, large and as bars like every sound of the app; behind it the ones before and after.
fn single(p: &Painter, cx: &UiCtx, r: Rect, light: Color32) {
    let m = cx.m;
    let r = r.shrink2(vec2(m.u(0.3), m.u(0.15)));
    let (mid, half) = (r.center().y, 0.33 * r.height());
    for (z, a) in [(0.05, 0.12), (0.2, 0.18), (0.65, 0.12), (0.5, 0.18)] {
        let line = (0..=200)
            .map(|q| q as f32 / 200.0)
            .map(|t| pos2(r.left() + t * r.width(), mid - half * turn(z, t)))
            .collect();
        p.add(gear::wire(line, 0.6 * m.t(), gear::ink(cx, 2.0 * a)));
    }
    let step = m.u(gear::WAVE_STEP);
    let n = (r.width() / step) as usize;
    for k in 0..n {
        let t = (k as f32 + 0.5) / n as f32;
        let v = turn(0.34, t);
        let bar = (v.min(0.0), v.max(0.0));
        let ink = light.gamma_multiply(0.55);
        gear::wave_bar(p, (r.left() + t * r.width(), step), (mid, half), bar, ink);
    }
    let line = (0..=240)
        .map(|q| q as f32 / 240.0)
        .map(|t| pos2(r.left() + t * r.width(), mid - half * turn(0.34, t)))
        .collect();
    p.add(gear::wire(
        line,
        0.9 * m.t(),
        gear::mix(light, Color32::WHITE, 0.85),
    ));
}

/// What comes out of the voices now, by its height: measured, not made up.
fn spectrum(p: &Painter, cx: &UiCtx, r: Rect, light: Color32) {
    let step = cx.m.u(gear::WAVE_STEP);
    let n = (r.width() / step) as usize;
    for k in 0..n {
        let t = (k as f32 + 0.5) / n as f32;
        let hz = 40.0 * 400.0_f32.powf(t);
        let hump = 0.34 * (-((t - 0.42) / 0.26).powi(2)).exp();
        let mut v = 0.06 + hump * (0.8 + 0.2 * (k as f32 * 2.7).sin());
        for h in 1..40 {
            let at = 110.0 * h as f32 * (1.0 + 0.012 * h as f32);
            let near = (hz / at).log2() / 0.075;
            let body = (h as f32).powf(-0.3) * (0.55 + 0.45 * (h as f32 * 1.9).cos().abs());
            v = v.max(body * (-near * near).exp());
        }
        let v = (v * (1.0 - 0.72 * t * t)).min(1.0);
        let at = (r.left() + t * r.width(), step);
        gear::wave_bar(p, at, (r.bottom(), 0.86 * r.height()), (0.0, v), light);
    }
    for (hz, word) in [(100.0, "100"), (1000.0, "1K"), (10_000.0, "10K")] {
        let t = (hz / 40.0_f32).log(400.0);
        let at = Rect::from_center_size(
            pos2(r.left() + t * r.width(), r.top() + cx.m.u(0.55)),
            vec2(cx.m.u(1.6), cx.m.u(0.5)),
        );
        gear::label(p, cx, at, MID, word, 6, gear::ink(cx, 0.35));
    }
}

fn turn(k: f32, x: f32) -> f32 {
    let s = |n: f32, a: f32| a * (TAU * n * x).sin();
    s(1.0, 1.0) + s(2.0, 0.6 * k) + s(3.0, 0.5 * (1.0 - k)) + s(5.0, 0.35 * k * k)
}

/// The window: its row of handles, and the sound as this way of playing has it.
fn window(p: &Painter, cx: &UiCtx, r: Rect, page: Page, light: Color32, look: u8) {
    let m = cx.m;
    gear::glass(p, cx, r, m.u(0.24));
    let inner = r.shrink(m.u(0.16));
    let (row, rest) = inner.split_top_bottom_at_y(inner.top() + m.u(0.95));
    let x = |f: f32| rest.left() + f * rest.width();
    let slot = Rect::from_x_y_ranges(row.x_range(), row.top()..=row.bottom() - m.u(0.1));
    p.rect_filled(slot, m.u(0.12), Color32::from_black_alpha(90));
    let white = gear::ink(cx, 0.95);
    let grip = |at: f32, lit: Option<Color32>| {
        crate::ui::timeline::slim_grip(p, cx, slot, x(at), lit);
    };
    let field = rest.with_max_y(rest.bottom() - m.u(0.05));
    let name = |right: &str| {
        let line = Rect::from_min_size(field.min, vec2(field.width(), m.u(0.7)));
        let line = line.shrink2(vec2(m.u(0.2), 0.0));
        gear::label(
            p,
            cx,
            line,
            Align2::LEFT_CENTER,
            "<  Dusty Break  >",
            8,
            white,
        );
        let dim = gear::ink(cx, 0.55);
        gear::label(p, cx, line, Align2::RIGHT_CENTER, right, 8, dim);
    };
    let low = field.with_min_y(field.top() + m.u(0.45));
    let head = |at: f32| {
        let line = Rect::from_x_y_ranges(x(at) - 0.6 * m.t()..=x(at) + 0.6 * m.t(), low.y_range());
        p.rect_filled(line, 0.0, Color32::WHITE);
    };
    match page {
        Page::Sample | Page::Amp => {
            let (a, l, b) = (0.02, 0.5, 0.9);
            let loop_ink = crate::ui::main_screen::deck::loop_ink();
            let band =
                Rect::from_x_y_ranges(x(l)..=x(b), slot.y_range()).shrink2(vec2(0.0, m.u(0.2)));
            if page != Page::Amp {
                p.rect_filled(band, m.u(0.08), loop_ink.gamma_multiply(0.55));
                gear::label(p, cx, band, MID, "LOOP", 6, Color32::from_black_alpha(220));
                grip(l, Some(loop_ink));
            }
            grip(a, None);
            grip(b, None);
            let env = |t: f32| {
                let t = (t - a) / (b - a);
                match t {
                    t if t < 0.0 => 0.0,
                    t if t < 0.06 => t / 0.06,
                    t if t < 0.42 => 0.55 + 0.45 * (-(t - 0.06) * 9.0).exp(),
                    t if t < 0.74 => 0.565,
                    t => 0.565 * (-(t - 0.74) * 14.0).exp(),
                }
            };
            let gain = |t: f32| if page == Page::Amp { env(t) } else { 1.0 };
            wave(p, cx, low, gain, |t| match (a..b).contains(&t) {
                true => light,
                false => light.gamma_multiply(0.3),
            });
            if page == Page::Amp {
                let line: Vec<Pos2> = (0..=200)
                    .map(|k| k as f32 / 200.0)
                    .filter(|t| (a..=b).contains(t))
                    .map(|t| pos2(x(t), low.center().y - 0.46 * low.height() * env(t)))
                    .collect();
                p.add(gear::wire(line, 1.2 * m.t(), white));
            }
            head(0.3);
            name(if page == Page::Amp {
                "KEY HELD 0.9 s"
            } else {
                "2 BARS   120 BPM"
            });
        }
        Page::Cycles => {
            // The table itself fills the window, always; the row over it says from where in the sound its turns come.
            wave(
                p,
                cx,
                slot.shrink2(vec2(0.0, m.u(0.06))),
                |_| 1.0,
                |_| gear::ink(cx, 0.3),
            );
            grip(0.34, Some(light));
            match look {
                0 => relief(p, cx, low, light),
                _ => single(p, cx, low, light),
            }
            name("TURN 34 OF 96");
        }
        Page::Slice => {
            for (k, &c) in CUTS.iter().enumerate() {
                let end = CUTS.get(k + 1).copied().unwrap_or(1.0);
                let gap = m.u(0.05);
                let r = Rect::from_x_y_ranges(x(c) + gap..=x(end) - gap, field.y_range());
                let on = k == 5;
                p.rect_filled(
                    r,
                    m.u(0.14),
                    light.gamma_multiply(if on { 0.32 } else { 0.1 }),
                );
                if on {
                    let line = eframe::egui::Stroke::new(1.0 * m.t(), white);
                    p.rect_stroke(r, m.u(0.14), line, eframe::egui::StrokeKind::Inside);
                }
                let tag = Rect::from_min_size(
                    r.min + vec2(m.u(0.08), m.u(0.08)),
                    vec2(m.u(0.62), m.u(0.58)),
                );
                let ground = if on { light } else { gear::shade(cx, 0.12) };
                p.rect_filled(tag, m.u(0.1), ground);
                let ink = if on {
                    Color32::from_black_alpha(220)
                } else {
                    white
                };
                gear::label(p, cx, tag, MID, &(k + 1).to_string(), 7, ink);
                let key = ["C5", "C#5", "D5", "D#5", "E5", "F5", "F#5", "G5", "G#5"][k];
                let foot = r.with_min_y(r.bottom() - m.u(0.6));
                gear::label(p, cx, foot, MID, key, 6, gear::ink(cx, 0.6));
                if k > 0 {
                    grip(c, (on || k == 6).then_some(light));
                }
            }
            let mid = low.with_max_y(low.bottom() - m.u(0.5));
            wave(p, cx, mid, |_| 1.0, |_| light);
        }
        Page::Spectral => {
            wave(
                p,
                cx,
                slot.shrink2(vec2(0.0, m.u(0.06))),
                |_| 1.0,
                |_| gear::ink(cx, 0.3),
            );
            grip(0.02, None);
            grip(0.9, None);
            grip(0.34, Some(light));
            spectrum(p, cx, low, light);
            name("LIVE");
        }
        _ => {
            // Where the grains come from and how wide they are strewn: the handles. Each grain as it sounds: the piece of the
            // sound it plays, lit as loud as it is now (0), or a small dash as long as it, by its pitch (1).
            let (at, spray) = (0.42_f32, 0.2_f32);
            let grains: Vec<(f32, f32, f32)> = (0..12)
                .map(|k| {
                    let r = |n: f32| (k as f32 * n + 0.13).fract();
                    (at + (2.0 * r(0.618) - 1.0) * spray, r(0.414), r(0.271))
                })
                .collect();
            let wide = 0.03_f32;
            let lit = |t: f32| {
                let mut sum = 0.0_f32;
                for &(mid, age, _) in &grains {
                    let d = (t - mid) / (0.5 * wide);
                    if d.abs() < 1.0 {
                        sum = sum.max(
                            (0.5 + 0.5 * (PI * d).cos()).sqrt() * (0.45 + 0.55 * (PI * age).sin()),
                        );
                    }
                }
                sum
            };
            let dim = |t: f32| if (t - at).abs() <= spray { 0.5 } else { 0.24 };
            if look == 0 {
                wave(
                    p,
                    cx,
                    low,
                    |_| 1.0,
                    |t| {
                        let base = gear::mix(gear::shade(cx, -0.45), light, dim(t));
                        let hot = gear::mix(light, Color32::WHITE, 0.75);
                        gear::mix(base, hot, lit(t))
                    },
                );
            } else {
                wave(
                    p,
                    cx,
                    low,
                    |_| 1.0,
                    |t| gear::mix(gear::shade(cx, -0.45), light, dim(t)),
                );
                for &(mid, age, pitch) in &grains {
                    let y = low.center().y + (pitch - 0.5) * 0.8 * low.height();
                    let r = Rect::from_center_size(
                        pos2(x(mid), y),
                        vec2(wide * low.width(), m.u(0.13)),
                    );
                    let hot = gear::mix(light, Color32::WHITE, 0.75);
                    p.rect_filled(
                        r,
                        r.height(),
                        hot.gamma_multiply(0.35 + 0.65 * (PI * age).sin()),
                    );
                }
            }
            grip(at, Some(light));
            grip(at - spray, None);
            grip(at + spray, None);
            name("12 GRAINS");
        }
    }
}

pub(crate) fn card(ui: &mut Ui, cx: &UiCtx, content: Rect, page: Page, look: u8) {
    let m = cx.m;
    let p = ui.painter().clone();
    let light = gear::tint(cx, Tint::Coral);
    let on = |yes: bool| yes.then_some(light);
    let room = content.shrink2(vec2(m.u(0.12), m.u(0.08)));
    let room = room.with_max_y(room.bottom() + m.u(0.32));
    let (tabs_h, knobs_h, keys_h, gap) = (m.u(1.4), m.u(3.35), m.u(1.45), m.u(0.1));
    let keys_row = room.with_min_y(room.bottom() - keys_h);
    let knobs = Rect::from_x_y_ranges(
        room.x_range(),
        keys_row.top() - gap - knobs_h..=keys_row.top() - gap,
    );
    let tabs = Rect::from_x_y_ranges(
        room.x_range(),
        knobs.top() - gap - tabs_h..=knobs.top() - gap,
    );
    let top = room.with_max_y(tabs.top() - gap);
    let mode = match page.way() {
        Page::Cycles => 1,
        Page::Spectral => 2,
        Page::Grains => 3,
        _ => 0,
    };
    let at = tabs.with_min_x(tabs.right() - m.u(4.1));
    field(&p, cx, at, "MODE", MODES[mode], light);
    let row = tabs.with_max_x(at.left() - m.u(0.1));
    window(&p, cx, top, page.way(), light, look);

    let tab = match page {
        Page::Slice => 5,
        Page::Amp => 4,
        page if page.way() != page => 1,
        _ => 0,
    };
    let words = ["PLAY", "FORM", "PITCH", "FILTER", "AMP", "SLICE"];
    let keys: Vec<Key> = (words.iter().enumerate())
        .map(|(k, w)| Key::new(w, on(k == tab)))
        .collect();
    gear::rail(ui, cx, Id::new("next tabs"), row, &keys);

    type Own = (
        [(&'static str, f32, &'static str); 6],
        (&'static str, &'static str),
        [(&'static str, bool); 5],
    );
    let (dials, pick, keys): Own = match page {
        Page::Sample => (
            [
                ("SPEED", 0.5, "100 %"),
                ("DRIVE", 0.3, "30"),
                ("WOBBLE", 0.15, "15"),
                ("AGE", 0.2, "20"),
                ("TONE", 0.5, "0"),
                ("LEVEL", 0.7, "0 dB"),
            ],
            ("SOUND", "TAPE"),
            [
                ("LOOP", true),
                ("REV", false),
                ("FREEZE", false),
                ("TO BEAT", false),
                ("KEY", true),
            ],
        ),
        Page::Cycles => (
            [
                ("POSITION", 0.34, "34 %"),
                ("SPEED", 0.2, "20 %"),
                ("WIDTH", 0.4, "40"),
                ("WARP", 0.45, "45"),
                ("ODD / EVEN", 0.5, "0"),
                ("LEVEL", 0.7, "0 dB"),
            ],
            ("WARP", "SYNC"),
            [
                ("LOOP", true),
                ("REV", false),
                ("FREEZE", false),
                ("TO BEAT", false),
                ("KEY", true),
            ],
        ),
        Page::Spectral => (
            [
                ("SPEED", 0.25, "50 %"),
                ("FORMANT", 0.62, "+3"),
                ("BEND", 0.4, "-20"),
                ("BLUR", 0.3, "30"),
                ("TO NOTE", 0.6, "60"),
                ("LEVEL", 0.7, "0 dB"),
            ],
            ("QUALITY", "FINE"),
            [
                ("LOOP", true),
                ("REV", false),
                ("FREEZE", false),
                ("TO BEAT", true),
                ("KEY", true),
            ],
        ),
        Page::Grains => (
            [
                ("POSITION", 0.42, "42 %"),
                ("SPEED", 0.0, "0 %"),
                ("SIZE", 0.4, "80 ms"),
                ("DENSITY", 0.55, "40 /s"),
                ("SPRAY", 0.24, "24"),
                ("PITCH RND", 0.1, "2"),
            ],
            ("SHAPE", "ROUND"),
            [
                ("LOOP", false),
                ("REV", false),
                ("FREEZE", true),
                ("TO BEAT", false),
                ("KEY", true),
            ],
        ),
        Page::SampleForm => (
            [
                ("FOLD", 0.35, "35"),
                ("CRUSH", 0.2, "20"),
                ("RING", 0.0, "0"),
                ("GATE", 0.0, "OFF"),
                ("SMEAR", 0.4, "40"),
                ("MIX", 1.0, "100"),
            ],
            ("RING", "TO NOTE"),
            [
                ("LOOP", true),
                ("REV", false),
                ("FREEZE", false),
                ("TO BEAT", false),
                ("KEY", true),
            ],
        ),
        Page::CyclesForm => (
            [
                ("WARP 2", 0.4, "40"),
                ("FM", 0.25, "25"),
                ("FOLD", 0.0, "0"),
                ("UNISON", 0.45, "5"),
                ("DETUNE", 0.3, "30"),
                ("STEREO", 0.7, "70"),
            ],
            ("WARP 2", "MIRROR"),
            [
                ("LOOP", true),
                ("REV", false),
                ("FREEZE", false),
                ("TO BEAT", false),
                ("KEY", true),
            ],
        ),
        Page::SpectralForm => (
            [
                ("SHIFT", 0.6, "+80 Hz"),
                ("GATE", 0.35, "35"),
                ("SCATTER", 0.2, "20"),
                ("ROBOT", 0.0, "0"),
                ("STRETCH", 0.5, "1.0"),
                ("MIRROR", 0.0, "0"),
            ],
            ("KEEP", "TONES"),
            [
                ("LOOP", true),
                ("REV", false),
                ("FREEZE", false),
                ("TO BEAT", true),
                ("KEY", true),
            ],
        ),
        Page::GrainsForm => (
            [
                ("SIZE RND", 0.3, "30"),
                ("REVERSE", 0.25, "25 %"),
                ("BURST", 0.0, "0"),
                ("ECHO", 0.4, "40"),
                ("STEREO", 0.8, "80"),
                ("LEVEL", 0.7, "0 dB"),
            ],
            ("GRAIN NOTES", "OCTAVES"),
            [
                ("LOOP", false),
                ("REV", false),
                ("FREEZE", true),
                ("TO BEAT", false),
                ("KEY", true),
            ],
        ),
        Page::Slice => (
            [
                ("GAIN", 0.6, "+0.0 dB"),
                ("PITCH", 0.5, "0 st"),
                ("REPEAT", 0.0, "x1"),
                ("DECAY", 1.0, "100 %"),
                ("FADE", 0.05, "2 ms"),
                ("FILTER", 0.5, "OPEN"),
            ],
            ("CUT AT", "HITS"),
            [
                ("M", false),
                ("SPLIT", false),
                ("JOIN", false),
                ("REV", false),
                ("MORE", false),
            ],
        ),
        Page::Amp => (
            [
                ("ATTACK", 0.2, "12 ms"),
                ("HOLD", 0.0, "0 ms"),
                ("DECAY", 0.5, "240 ms"),
                ("SUSTAIN", 0.56, "56"),
                ("RELEASE", 0.4, "160 ms"),
                ("LEVEL", 0.7, "0 dB"),
            ],
            ("KEYS", "POLY"),
            [
                ("VELOCITY", true),
                ("PUNCH", false),
                ("PAN  C", false),
                ("PLAY ON", false),
                ("SNAP", true),
            ],
        ),
    };
    for (k, (r, (word, v, shown))) in (gear::key_rects(knobs, &[1.0; 6]).into_iter())
        .zip(dials)
        .enumerate()
    {
        let c = Control {
            gear: true,
            value_text: true,
            label_color: Some(gear::engraved(cx, 0.9)),
            ..Control::new(Id::new(("next", k)), r, word, light, 0.0)
        };
        knob(ui, cx, &c, &mut { v }, |_| shown.to_owned());
    }
    let at = keys_row.with_max_x(keys_row.left() + m.u(3.3));
    field(&p, cx, at, pick.0, pick.1, light);
    let keys: Vec<Key> = keys.iter().map(|&(w, yes)| Key::new(w, on(yes))).collect();
    gear::rail(
        ui,
        cx,
        Id::new("next keys"),
        keys_row.with_min_x(at.right() + m.u(0.1)),
        &keys,
    );
}

/// One turn of the made-up table the looks are compared with: from a sine over a saw to a hollow, ringing one.
fn table(z: f32, x: f32) -> f32 {
    let mut sum = 0.0;
    for n in 1..=14 {
        let h = n as f32;
        let saw = 1.0 / h;
        let ring =
            (-(h - 5.0 - 4.0 * z).powi(2) / 5.0).exp() * 0.8 + if n == 1 { 0.6 } else { 0.0 };
        let sine = if n == 1 { 1.0 } else { 0.0 };
        let a = match z {
            z if z < 0.5 => sine + (saw - sine) * 2.0 * z,
            z => saw + (ring - saw) * (2.0 * z - 1.0),
        };
        sum += a * (TAU * h * x).sin();
    }
    (sum / 1.55).clamp(-1.0, 1.0)
}

pub(crate) const LOOKS: [&str; 6] = [
    "1  WAVE",
    "2  WAVE + TABLE",
    "3  STAIRS",
    "4  TAPE",
    "5  LAMPS",
    "6  MIRROR",
];

/// Ways to show a wavetable in bars (owner, 29.12.), each on a window of its own.
pub(crate) fn bars_look(p: &Painter, cx: &UiCtx, window: Rect, k: usize) {
    let m = cx.m;
    let light = gear::tint(cx, Tint::Coral);
    let hot = gear::mix(light, Color32::WHITE, 0.7);
    let deep = gear::shade(cx, -0.45);
    gear::glass(p, cx, window, m.u(0.24));
    let inner = window.shrink(m.u(0.3));
    let word = Rect::from_min_size(inner.min, vec2(inner.width(), m.u(0.6)));
    gear::label(
        p,
        cx,
        word,
        Align2::LEFT_CENTER,
        LOOKS[k],
        8,
        gear::ink(cx, 0.6),
    );
    let r = inner.with_min_y(inner.top() + m.u(0.75));
    let step = m.u(gear::WAVE_STEP);
    let n = (r.width() / step) as usize;
    let spot = |q: usize| (q as f32 + 0.5) / n as f32;
    let at = |t: f32| (r.left() + t * r.width(), step);
    let (mid, half) = (r.center().y, 0.48 * r.height());
    let from_zero = |v: f32| (v.min(0.0), v.max(0.0));
    let now = 0.42;
    match k {
        // The turn that sounds, from the middle line out, brighter the further it goes.
        0 => {
            for t in (0..n).map(spot) {
                let v = table(now, t);
                let ink = gear::mix(gear::mix(deep, light, 0.55), hot, v.abs());
                gear::wave_bar(p, at(t), (mid, half), from_zero(v), ink);
            }
        }
        // The turn that sounds, large, and the whole table small under it: which of its turns that is.
        1 => {
            let (up, low) = r.split_top_bottom_at_fraction(0.7);
            let up = (up.center().y, 0.47 * up.height());
            let low = low.with_min_y(low.top() + m.u(0.25));
            let low = (low.center().y, 0.48 * low.height());
            let turns = 12;
            for t in (0..n).map(spot) {
                let v = table(now, t);
                gear::wave_bar(p, at(t), up, from_zero(v), gear::mix(light, hot, v.abs()));
                let place = t * turns as f32;
                let (turn, x) = (place.floor(), place.fract());
                let v = table(turn / (turns - 1) as f32, x);
                let ink = if turn as usize == 5 {
                    hot
                } else {
                    gear::ink(cx, 0.3)
                };
                gear::wave_bar(p, at(t), low, from_zero(v), ink);
            }
        }
        // The turns as stairs going back, every bar on one grid: the one that sounds is bright.
        2 => {
            let (rows, shift) = (6_usize, 5_usize);
            let columns = n - (rows - 1) * shift;
            let rise = 0.098 * r.height();
            let tall = r.height() - rise * (rows - 1) as f32;
            for row in (0..rows).rev() {
                let z = row as f32 / (rows - 1) as f32;
                let foot = r.bottom() - rise * row as f32;
                let ink = match row {
                    2 => hot,
                    _ => gear::mix(deep, light, 0.9 - 0.68 * z),
                };
                let room = gear::shade(cx, -0.43);
                for c in 0..columns {
                    let t = (c as f32 + 0.5) / columns as f32;
                    let v = 0.04 + 0.92 * (0.5 + 0.5 * table(z, t));
                    let x = r.left() + (c + row * shift) as f32 * step + 0.5 * step;
                    let hole = Rect::from_x_y_ranges(
                        x - 0.5 * step..=x + 0.5 * step,
                        foot - v * tall - m.u(0.14)..=foot,
                    );
                    p.rect_filled(hole, 0.0, room);
                    gear::wave_bar(p, (x, step), (foot, tall), (0.0, v), ink);
                }
            }
        }
        // The table as a tape: its turns one after the other, as a sound; the one that sounds is lit.
        3 => {
            let turns = 12;
            for t in (0..n).map(spot) {
                let place = t * turns as f32;
                let (turn, x) = (place.floor(), place.fract());
                let v = table(turn / (turns - 1) as f32, x);
                let ink = match turn as usize == 5 {
                    true => hot,
                    false => gear::mix(deep, light, 0.62),
                };
                gear::wave_bar(p, at(t), (mid, half), from_zero(v), ink);
            }
        }
        // As columns of small lamps, like a level meter.
        4 => {
            let columns = 64;
            let wide = r.width() / columns as f32;
            let rows = 17;
            let high = r.height() / rows as f32;
            for c in 0..columns {
                let v = table(now, (c as f32 + 0.5) / columns as f32);
                let top = (v * 8.0).round() as i32;
                for l in -8..=8 {
                    let on = if top >= 0 {
                        (0..=top).contains(&l)
                    } else {
                        (top..=0).contains(&l)
                    };
                    let ink = match on {
                        true => gear::mix(gear::mix(deep, light, 0.75), hot, l.abs() as f32 / 8.0),
                        false => Color32::from_white_alpha(7),
                    };
                    let place = pos2(r.left() + (c as f32 + 0.5) * wide, mid - l as f32 * high);
                    let lamp = Rect::from_center_size(place, vec2(0.68 * wide, 0.6 * high));
                    p.rect_filled(lamp, 0.25 * high, ink);
                }
            }
        }
        // Mirrored about the middle as every sample of the app, three rows of the table deep.
        _ => {
            for (z, ink, scale) in [
                (0.8, gear::mix(deep, light, 0.22), 1.0),
                (0.6, gear::mix(deep, light, 0.42), 0.82),
                (now, light, 0.62),
            ] {
                for t in (0..n).map(spot) {
                    let v = scale * (0.06 + 0.94 * table(z, t).abs());
                    gear::wave_bar(p, at(t), (mid, half), (-v, v), ink);
                }
            }
        }
    }
}
