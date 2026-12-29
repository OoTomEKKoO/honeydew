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

fn field(p: &Painter, cx: &UiCtx, r: Rect, cap: &str, value: &str) {
    let m = cx.m;
    gear::trough(p, cx, r);
    gear::key_cap(p, cx, r.shrink(m.u(0.07)), None, false);
    let (up, low) = r.shrink(m.u(0.1)).split_top_bottom_at_fraction(0.42);
    gear::label(p, cx, up, MID, cap, 6, gear::key_ink(cx, None, 0.6));
    gear::label(p, cx, low, MID, value, 9, gear::key_ink(cx, None, 1.0));
}

fn turn(k: f32, x: f32) -> f32 {
    let s = |n: f32, a: f32| a * (TAU * n * x).sin();
    s(1.0, 1.0) + s(2.0, 0.6 * k) + s(3.0, 0.5 * (1.0 - k)) + s(5.0, 0.35 * k * k)
}

/// The window: its row of handles, and the sound as this way of playing has it.
fn window(p: &Painter, cx: &UiCtx, r: Rect, page: Page, light: Color32) {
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
        Page::Sample | Page::Spectral | Page::Amp => {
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
            let n = 13;
            for k in (0..n).rev() {
                let z = k as f32 / (n - 1) as f32;
                let base = low.bottom() - m.u(0.75) - z * (low.height() - m.u(2.0));
                let (from, to) = (
                    low.left() + m.u(0.5 + 1.6 * z),
                    low.right() - m.u(2.1 - 1.6 * z),
                );
                let line: Vec<Pos2> = (0..=140)
                    .map(|q| {
                        let t = q as f32 / 140.0;
                        let bent = t + 0.09 * (TAU * t).sin();
                        pos2(from + t * (to - from), base - m.u(0.6) * turn(z, bent))
                    })
                    .collect();
                let now = k == 4;
                let ground = gear::shade(cx, -0.42);
                area(p, &line, (base + m.u(0.75)).min(low.bottom()), ground);
                let ink = match now {
                    true => gear::mix(light, Color32::WHITE, 0.75),
                    false => light.gamma_multiply(0.3 + 0.6 * (1.0 - z)),
                };
                p.add(gear::wire(line, if now { 0.9 } else { 0.6 } * m.t(), ink));
            }
            name("TURN 34 OF 96");
        }
        Page::Grains => {
            // Where the grains come from, how wide they are strewn, and each one as it sounds, in its own shape.
            let (at, spray) = (0.42, 0.12);
            let band = Rect::from_x_y_ranges(x(at - spray)..=x(at + spray), low.y_range());
            p.rect_filled(band, m.u(0.1), Color32::from_white_alpha(12));
            wave(p, cx, low, |_| 1.0, |_| light.gamma_multiply(0.45));
            for k in 0..9 {
                let q = (k as f32 * 0.618).fract();
                let mid = at + (2.0 * q - 1.0) * spray * 0.92;
                let (wide, tall) = (0.045, 0.45 + 0.5 * (k as f32 * 0.37).fract());
                let foot = low.bottom() - m.u(0.05);
                let line: Vec<Pos2> = (0..=30)
                    .map(|s| {
                        let t = s as f32 / 30.0;
                        let v = (PI * t).sin().powi(2) * tall;
                        pos2(x(mid + (t - 0.5) * wide), foot - v * 0.86 * low.height())
                    })
                    .collect();
                area(p, &line, foot, light.gamma_multiply(0.22));
                p.add(gear::wire(
                    line,
                    0.8 * m.t(),
                    gear::mix(light, Color32::WHITE, 0.6),
                ));
            }
            grip(at, Some(light));
            grip(at - spray, None);
            grip(at + spray, None);
            head(at);
            name("9 GRAINS");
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
    }
}

pub(crate) fn card(ui: &mut Ui, cx: &UiCtx, content: Rect, page: Page, column: bool) {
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
    let mut top = room.with_max_y(tabs.top() - gap);
    let mode = match page {
        Page::Cycles => 1,
        Page::Spectral => 2,
        Page::Grains => 3,
        _ => 0,
    };
    let mut row = tabs;
    if column {
        let side = top.with_max_x(top.left() + m.u(3.1));
        gear::glass(&p, cx, side, m.u(0.24));
        let h = side.height() / 4.0;
        for (k, word) in MODES.iter().enumerate() {
            let r = Rect::from_min_size(side.min + vec2(0.0, h * k as f32), vec2(side.width(), h));
            gear::key_cap(&p, cx, r.shrink(m.u(0.08)), on(k == mode), false);
            gear::label(
                &p,
                cx,
                r,
                MID,
                word,
                8,
                gear::key_ink(cx, on(k == mode), 0.8),
            );
        }
        top.min.x = side.right() + m.u(0.1);
    } else {
        let at = tabs.with_min_x(tabs.right() - m.u(4.4));
        field(&p, cx, at, "MODE", MODES[mode]);
        row.max.x = at.left() - m.u(0.1);
    }
    window(&p, cx, top, page, light);

    let tab = match page {
        Page::Slice => 4,
        Page::Amp => 3,
        _ => 0,
    };
    let words = ["PLAY", "PITCH", "FILTER", "AMP", "SLICE"];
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
    field(&p, cx, at, pick.0, pick.1);
    let keys: Vec<Key> = keys.iter().map(|&(w, yes)| Key::new(w, on(yes))).collect();
    gear::rail(
        ui,
        cx,
        Id::new("next keys"),
        keys_row.with_min_x(at.right() + m.u(0.1)),
        &keys,
    );
}
