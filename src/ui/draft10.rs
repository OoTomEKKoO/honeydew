//! Drafts for the owner (28.12.), for the picture rig alone; nothing works yet: CAPTURE as a tape, the MOD bar's troughs and
//! sources that show what they do, FM as a source, and the Wavetable Osc with a table that can be read.

use std::cell::Cell;
use std::f32::consts::TAU;

use eframe::egui::{self, Align2, Color32, Id, Painter, Pos2, Rect, Stroke, Ui, pos2, vec2};

use crate::theme::Tint;
use crate::ui::block::{self, Key, Knob};
use crate::ui::widgets::gear;
use crate::ui::widgets::{Control, Modulation, knob};
use crate::ui::{UiCtx, sheet};

thread_local! {
    /// 1: CAPTURE. 10: FOLLOW, 11: LFO, 12: MSEG, 13: FM, 14: RANDOM, 15: MOTION. 20, 21: the osc's table, two ways; 22: its
    /// unison, 23: its warp.
    pub(crate) static DRAFT: Cell<u8> = const { Cell::new(0) };
}

const MID: Align2 = Align2::CENTER_CENTER;

fn text(p: &Painter, cx: &UiCtx, r: Rect, a: Align2, word: &str, pt: u8, ink: Color32) {
    gear::label(p, cx, r, a, word, pt, ink);
}

/// Rows of `room` from its top, `h` and the gap under it in U.
struct Rows(Rect, f32);
impl Rows {
    fn next(&mut self, cx: &UiCtx, h: f32, gap: f32) -> Rect {
        let r = Rect::from_x_y_ranges(self.0.x_range(), self.1..=self.1 + cx.m.u(h));
        self.1 = r.bottom() + cx.m.u(gap);
        r
    }
}

pub(crate) fn show(ctx: &egui::Context, cx: &UiCtx) {
    let which = DRAFT.get();
    if which == 0 {
        return;
    }
    let free = crate::ui::main_screen::deck::free(ctx).unwrap_or(ctx.content_rect());
    let area = egui::Area::new(Id::new("draft 10")).order(egui::Order::Foreground);
    area.fixed_pos(free.min).show(ctx, |ui| {
        ui.set_clip_rect(ctx.content_rect());
        match which {
            1 => capture(ui, cx, free),
            10..=15 => {
                let row = free.with_min_y(free.bottom() - cx.m.u(2.3));
                bar(ui, cx, row, which);
                source(ui, cx, free.with_max_y(row.top()), which);
            }
            30..=33 => browser(ui, cx, free, which >= 32, which % 2 == 1, None),
            34..=36 => browser(ui, cx, free, false, true, Some((which - 34) as f32 * 0.5)),
            _ => osc(ui, cx, free, which),
        }
    });
}

/// A plate of the housing `h` U high on `bottom`, with its slot, its words and its arrow; gives the room in it.
fn plate(ui: &mut Ui, cx: &UiCtx, free: Rect, h: f32, words: (&str, &str), ink: Color32) -> Rect {
    let m = cx.m;
    let p = ui.painter().clone();
    let r = free.with_min_y(free.bottom() - m.u(h));
    let round = m.u(0.42);
    let under = r.with_max_y(r.bottom() + round);
    let p = p.with_clip_rect(r.expand2(vec2(0.0, m.u(0.4))).with_max_y(r.bottom()));
    gear::front(&p, cx, under, round);
    let slot = Rect::from_center_size(
        pos2(r.center().x, r.top() + m.u(0.2)),
        vec2(m.u(1.0), m.u(0.09)),
    );
    p.rect_filled(slot, m.u(0.05), gear::shade(cx, -0.75));
    let head = r
        .shrink2(vec2(m.u(0.3), 0.0))
        .with_max_y(r.top() + m.u(1.55));
    let line = Rect::from_min_size(
        pos2(head.left(), head.top() + m.u(0.5)),
        vec2(m.u(0.09), m.u(0.8)),
    );
    p.rect_filled(line, m.u(0.05), ink);
    let name = head.with_min_x(head.left() + m.u(0.26));
    text(
        &p,
        cx,
        name.with_min_y(name.top() + m.u(0.32))
            .with_max_y(name.top() + m.u(1.0)),
        Align2::LEFT_CENTER,
        words.0,
        11,
        gear::engraved(cx, 0.95),
    );
    text(
        &p,
        cx,
        name.with_min_y(name.top() + m.u(0.98)),
        Align2::LEFT_CENTER,
        words.1,
        7,
        gear::engraved(cx, 0.6),
    );
    r.shrink2(vec2(m.u(0.3), m.u(0.2)))
        .with_min_y(head.bottom() + m.u(0.1))
}

fn dial(
    ui: &mut Ui,
    cx: &UiCtx,
    r: Rect,
    of: (&str, f32, &str),
    ink: Color32,
    moved: Option<(f32, bool, Color32)>,
) {
    let c = Control {
        gear: true,
        value_text: true,
        modulation: moved.map(|(amount, bipolar, color)| Modulation {
            amount,
            color,
            now: Some(of.1 + 0.7 * amount),
            bipolar,
        }),
        label_color: Some(gear::engraved(cx, 0.9)),
        ..Control::new(
            Id::new(("draft", of.0)),
            r,
            of.0,
            ink,
            if of.2 == "0" { 0.5 } else { 0.0 },
        )
    };
    knob(ui, cx, &c, &mut of.1.clone(), |_| of.2.to_owned());
}

fn dials(ui: &mut Ui, cx: &UiCtx, r: Rect, all: &[(&str, f32, &str)], ink: Color32) {
    let texts: Vec<Box<dyn Fn(f32) -> String>> = (all.iter())
        .map(|k| {
            let s = k.2.to_owned();
            Box::new(move |_| s.clone()) as Box<dyn Fn(f32) -> String>
        })
        .collect();
    let knobs: Vec<Knob> = (all.iter().zip(&texts))
        .map(|(k, t)| Knob {
            name: k.0,
            value: k.1,
            default: if k.2 == "0" { 0.5 } else { 0.0 },
            text: &**t,
            steps: None,
            off: false,
        })
        .collect();
    block::knobs(ui, cx, (Id::new("draft knobs"), r), &knobs, ink, false);
}

fn loud(x: f32) -> f32 {
    let at = x * 11.0;
    let k = at.floor() as usize;
    let top = [0.9, 0.35, 0.7, 0.0, 0.0, 1.0, 0.45, 0.8, 0.5, 0.95, 0.4][k.min(10)];
    top * (0.1 + 0.9 * (-at.fract() * 2.4).exp()) * (0.7 + 0.3 * (x * 7919.3).sin())
}

fn wave(p: &Painter, cx: &UiCtx, r: Rect, of: impl Fn(f32) -> f32, ink: impl Fn(f32) -> Color32) {
    let step = cx.m.u(gear::WAVE_STEP);
    let n = (r.width() / step) as usize;
    for k in 0..n {
        let x = (k as f32 + 0.5) / n as f32;
        let v = of(x);
        gear::wave_bar(
            p,
            (r.left() + x * r.width(), step),
            (r.center().y, 0.5 * r.height()),
            (-0.88 * v, v),
            ink(x),
        );
    }
}

fn capture(ui: &mut Ui, cx: &UiCtx, free: Rect) {
    let m = cx.m;
    let steel = gear::tint(cx, Tint::Steel);
    let room = plate(
        ui,
        cx,
        free,
        14.9,
        ("CAPTURE", "what you heard last"),
        steel,
    );
    let p = ui.painter().clone();
    let p = &p;
    let mut rows = Rows(room, room.top());
    // The tape.
    let window = rows.next(cx, 4.9, 0.16);
    gear::glass(p, cx, window, m.u(0.24));
    let field = window.shrink2(vec2(m.u(0.2), m.u(0.14)));
    let ruler = field.with_max_y(field.top() + m.u(0.62));
    let tape = field.with_min_y(ruler.bottom() + m.u(0.1));
    let (a, b) = (0.455, 0.818);
    for k in 0..=11 {
        let x = field.left() + field.width() * k as f32 / 11.0;
        let line = Rect::from_x_y_ranges(x..=x + 0.5 * m.t(), tape.y_range());
        p.rect_filled(line, 0.0, gear::grid(cx, Color32::WHITE, 0.08));
    }
    for (x, w) in [(0.0, "-14 s"), (0.27, "-10 s")] {
        let r = ruler.with_min_x(ruler.left() + x * ruler.width() + m.u(0.05));
        text(p, cx, r, Align2::LEFT_CENTER, w, 7, gear::ink(cx, 0.5));
    }
    text(
        p,
        cx,
        ruler,
        Align2::RIGHT_CENTER,
        "NOW",
        7,
        gear::ink(cx, 0.5),
    );
    let at = |x: f32| tape.left() + x * tape.width();
    let picked = Rect::from_x_y_ranges(at(a)..=at(b), tape.y_range());
    p.rect_filled(picked, m.u(0.1), steel.gamma_multiply(0.14));
    let now = 0.62;
    let coral = gear::tint(cx, Tint::Coral);
    wave(
        p,
        cx,
        tape.shrink2(vec2(0.0, m.u(0.12))),
        |x| (1.5 * loud(x)).min(1.0),
        |x| {
            let base = coral.gamma_multiply(if (a..b).contains(&x) { 1.0 } else { 0.32 });
            let back = now - x;
            match (a..b).contains(&x) && (0.0..0.11).contains(&back) {
                true => gear::mix(Color32::WHITE, base, back / 0.11),
                false => base,
            }
        },
    );
    gear::rim(p, cx, picked, m.u(0.12), m.u(0.07));
    for x in [at(a), at(b)] {
        let grip = Rect::from_center_size(pos2(x, tape.center().y), vec2(m.u(0.28), m.u(1.15)));
        gear::cap(p, cx, grip);
    }
    let word = Rect::from_x_y_ranges(picked.x_range(), ruler.y_range());
    text(p, cx, word, MID, "2 BARS", 8, gear::ink(cx, 0.95));
    // What sounded in it.
    let r = rows.next(cx, 2.75, 0.16);
    gear::glass(p, cx, r, m.u(0.24));
    let inner = r.shrink(m.u(0.08));
    let all = [
        ("All", Tint::Steel),
        ("Drums", Tint::Coral),
        ("Wavetable Osc", Tint::Green),
        ("SuperSaw", Tint::Ochre),
    ];
    for (k, (name, tint)) in all.into_iter().enumerate() {
        let w = inner.width() / 4.0;
        let slot =
            Rect::from_min_size(inner.min + vec2(w * k as f32, 0.0), vec2(w, inner.height()))
                .shrink(m.u(0.05));
        gear::seated(p, cx, slot, false);
        let pic = slot.shrink(m.u(0.12)).with_max_y(slot.bottom() - m.u(0.66));
        gear::glass(p, cx, pic, m.u(0.1));
        let c = gear::tint(cx, tint).gamma_multiply(if k == 1 { 1.0 } else { 0.5 });
        wave(
            p,
            cx,
            pic.shrink(m.u(0.1)),
            |x| match k {
                2 => 0.5 + 0.2 * (x * 9.0).sin(),
                3 => 0.6 * (1.0 - (x * 3.0).fract()),
                _ => loud(a + x * (b - a)),
            },
            |_| c,
        );
        let low = slot
            .with_min_y(slot.bottom() - m.u(0.64))
            .shrink2(vec2(m.u(0.16), 0.0));
        text(
            p,
            cx,
            low,
            Align2::LEFT_CENTER,
            name,
            7,
            gear::engraved(cx, if k == 1 { 1.0 } else { 0.7 }),
        );
        if k == 1 {
            gear::rim(p, cx, pic, m.u(0.1), m.u(0.06));
        }
    }
    let keys = rows.next(cx, 1.6, 0.3);
    let light = gear::light(cx);
    block::keys(
        ui,
        cx,
        (Id::new("cap keys"), keys),
        &[
            Key::new("STOP"),
            Key {
                weight: 2.0,
                ..Key::new("INTO SONG")
            },
            Key {
                weight: 1.3,
                ..Key::new("+ TRAY")
            },
        ],
        light,
    );
    gear::groove(p, cx, room.x_range(), keys.bottom() + m.u(0.15));
    let tray = rows.next(cx, 2.5, 0.0);
    gear::glass(p, cx, tray, m.u(0.24));
    let inner = tray.shrink(m.u(0.08));
    let w = inner.width() / 4.0;
    for k in 0..4 {
        let slot =
            Rect::from_min_size(inner.min + vec2(w * k as f32, 0.0), vec2(w, inner.height()))
                .shrink(m.u(0.05));
        if k > 1 {
            text(p, cx, slot, MID, "EMPTY", 7, gear::ink(cx, 0.35));
            continue;
        }
        gear::seated(p, cx, slot, false);
        let pic = slot.shrink(m.u(0.12)).with_max_y(slot.bottom() - m.u(0.8));
        gear::glass(p, cx, pic, m.u(0.1));
        let c = gear::tint(cx, [Tint::Green, Tint::Coral][k]);
        wave(
            p,
            cx,
            pic.shrink(m.u(0.1)),
            |x| loud((x + 0.2 * k as f32) * 0.8),
            |_| c,
        );
        let low = slot
            .with_min_y(slot.bottom() - m.u(0.78))
            .shrink2(vec2(m.u(0.16), m.u(0.06)));
        text(
            p,
            cx,
            low,
            Align2::LEFT_CENTER,
            ["Osc", "Drums"][k],
            7,
            gear::engraved(cx, 0.85),
        );
        // Its way out: a key of its own let into the cap.
        let key = Rect::from_min_max(
            pos2(low.right() - m.u(0.95), low.top()),
            low.max + vec2(m.u(0.06), 0.0),
        );
        gear::trough(p, cx, key);
        text(p, cx, key, MID, "\u{d7}", 9, sheet::DANGER);
    }
}

const HUES: [Tint; 5] = [
    Tint::Violet,
    Tint::Rose,
    Tint::Coral,
    Tint::Violet,
    Tint::Green,
];

/// The bar, its two keys in troughs of their own.
fn bar(ui: &mut Ui, cx: &UiCtx, r: Rect, which: u8) {
    let m = cx.m;
    let p = ui.painter().clone();
    let p = &p;
    gear::metal(p, cx, r, (0.08, 0.02));
    gear::joint(p, cx, r.x_range(), r.top());
    let r = r.shrink(m.u(0.16));
    let gap = m.u(0.12);
    let left = r.with_max_x(r.left() + m.u(1.95));
    let right = r.with_min_x(r.right() - m.u(1.65));
    let row = Rect::from_x_y_ranges(left.right() + gap..=right.left() - gap, r.y_range());
    for t in [left, row, right] {
        gear::glass(p, cx, t, m.u(0.24));
    }
    for t in [left, right] {
        gear::seated(p, cx, t.shrink(m.u(0.1)), false);
    }
    let (up, low) = left
        .shrink2(vec2(0.0, m.u(0.2)))
        .split_top_bottom_at_fraction(0.5);
    text(p, cx, up, MID, "MOD", 9, gear::engraved(cx, 0.95));
    text(p, cx, low, MID, "TRACK", 7, gear::engraved(cx, 0.6));
    text(p, cx, right, MID, "+", 14, gear::engraved(cx, 0.9));
    let q = p.with_clip_rect(row.shrink(m.u(0.05)));
    let names = ["LFO", "STEPS", "FOLLOW", "FM", "MSEG"];
    let open = match which {
        10 => 2,
        11 => 0,
        12 => 4,
        13 => 3,
        _ => 1,
    };
    for (k, name) in names.into_iter().enumerate() {
        let c = Rect::from_min_size(
            row.min + vec2(m.u(0.08) + k as f32 * m.u(2.7) - m.u(0.9), m.u(0.08)),
            vec2(m.u(2.62), row.height() - m.u(0.16)),
        );
        let on = k == open;
        if !on {
            gear::seated(&q, cx, c, false);
        }
        let ink = gear::tint(cx, HUES[k]);
        let word = c
            .with_max_y(c.top() + m.u(0.6))
            .shrink2(vec2(m.u(0.14), 0.0));
        text(
            &q,
            cx,
            word,
            Align2::LEFT_CENTER,
            name,
            7,
            if on { ink } else { gear::engraved(cx, 0.85) },
        );
        let pic = c.with_min_y(word.bottom()).shrink(m.u(0.1));
        gear::glass(&q, cx, pic, m.u(0.08));
        let f = move |x: f32| match k {
            0 => 0.5 + 0.4 * (2.0 * TAU * x).sin(),
            1 => [0.8, 0.3, 0.6, 0.9, 0.2, 0.7][(x * 6.0) as usize % 6],
            2 => 0.1 + 0.8 * loud(x),
            3 => 0.5 + 0.4 * (3.0 * TAU * x + 1.6 * (TAU * x).sin()).sin(),
            _ => mseg(x),
        };
        line(&q, cx, pic.shrink(m.u(0.1)), f, ink, 1.2, true);
    }
    gear::fade(&q, cx, row.right(), -m.u(0.6), row.y_range());
    gear::fade(&q, cx, row.left(), m.u(0.6), row.y_range());
}

/// A line over `r` on fine bars.
fn line(
    p: &Painter,
    cx: &UiCtx,
    r: Rect,
    f: impl Fn(f32) -> f32,
    ink: Color32,
    wide: f32,
    bars: bool,
) {
    let n = 160;
    let at = |k: usize| {
        let x = k as f32 / n as f32;
        pos2(
            r.left() + x * r.width(),
            r.bottom() - f(x.min(0.9999)).clamp(0.0, 1.0) * r.height(),
        )
    };
    if bars {
        let step = cx.m.u(gear::WAVE_STEP);
        let c = (r.width() / step) as usize;
        for k in 0..c {
            let a = at((k as f32 / c as f32 * n as f32) as usize);
            p.line_segment(
                [a, pos2(a.x, r.bottom())],
                Stroke::new(0.45 * step, ink.gamma_multiply(0.22)),
            );
        }
    }
    p.add(gear::wire((0..=n).map(at).collect(), wide * cx.m.t(), ink));
}

const POINTS: [(f32, f32, f32); 7] = [
    (0.0, 0.05, 0.4),
    (0.14, 0.95, -0.5),
    (0.3, 0.45, 0.0),
    (0.5, 0.45, 0.6),
    (0.62, 0.8, 0.0),
    (0.76, 0.2, 0.5),
    (1.0, 0.05, 0.0),
];

fn mseg(x: f32) -> f32 {
    let k = POINTS.iter().rposition(|p| p.0 <= x).unwrap_or(0).min(5);
    let ((a, v, bend), (b, w, _)) = (POINTS[k], POINTS[k + 1]);
    let t = (x - a) / (b - a);
    v + (w - v) * t.powf((2.0 * bend).exp())
}

fn grid(p: &Painter, cx: &UiCtx, r: Rect, n: usize) {
    for k in 0..=n {
        let x = r.left() + r.width() * k as f32 / n as f32;
        let l = Rect::from_x_y_ranges(x..=x + 0.5 * cx.m.t(), r.y_range());
        p.rect_filled(
            l,
            0.0,
            gear::grid(cx, Color32::WHITE, if k % 4 == 0 { 0.16 } else { 0.06 }),
        );
    }
}

fn head(p: &Painter, cx: &UiCtx, r: Rect, x: f32, v: f32, ink: Color32) {
    let at = pos2(r.left() + x * r.width(), r.bottom() - v * r.height());
    let l = Rect::from_x_y_ranges(at.x - 0.5 * cx.m.t()..=at.x + 0.5 * cx.m.t(), r.y_range());
    p.rect_filled(l, 0.0, Color32::from_white_alpha(90));
    gear::grip(p, cx, at, cx.m.u(0.24), Some(ink));
}

fn source(ui: &mut Ui, cx: &UiCtx, free: Rect, which: u8) {
    let m = cx.m;
    let (name, sub, tint) = match which {
        10 => ("FOLLOW", "hears Drums", Tint::Coral),
        11 => ("LFO", "MiniSynth", Tint::Violet),
        12 => ("MSEG", "MiniSynth", Tint::Green),
        13 => ("FM", "a tone that bends the osc", Tint::Violet),
        14 => ("RANDOM", "MiniSynth", Tint::Steel),
        _ => ("MOTION", "records while you turn", Tint::Ochre),
    };
    let ink = gear::tint(cx, tint);
    let room = plate(ui, cx, free, 12.0, (name, sub), ink);
    let p = ui.painter().clone();
    let p = &p;
    let mut rows = Rows(room, room.top());
    let window = rows.next(cx, 3.9, 0.14);
    gear::glass(p, cx, window, m.u(0.24));
    let field = window.shrink2(vec2(m.u(0.3), m.u(0.35)));
    let ghost = gear::ink(cx, 0.28);
    match which {
        10 => {
            // What is heard, and what is made of it.
            grid(p, cx, field, 8);
            let mid = Rect::from_x_y_ranges(
                field.x_range(),
                field.top()..=field.bottom() + field.height(),
            );
            let q = p.with_clip_rect(field);
            wave(&q, cx, mid, loud, |_| gear::ink(cx, 0.2));
            let mut v: f32 = 0.0;
            let made: Vec<f32> = (0..=160)
                .map(|k| {
                    let x = loud(k as f32 / 160.0);
                    v = if x > v { v + 0.6 * (x - v) } else { v * 0.955 };
                    v
                })
                .collect();
            let f = move |x: f32| made[(x * 160.0) as usize];
            let end = f(0.999);
            line(p, cx, field, f, ink, 1.8, false);
            head(p, cx, field, 1.0, end, ink);
            let y = field.bottom() - 0.22 * field.height();
            p.extend(egui::Shape::dashed_line(
                &[pos2(field.left(), y), pos2(field.right(), y)],
                Stroke::new(0.7 * m.t(), gear::ink(cx, 0.55)),
                6.0,
                5.0,
            ));
            let word = Rect::from_min_size(
                pos2(field.left() + 0.3 * field.width(), y + m.u(0.05)),
                vec2(m.u(2.4), m.u(0.45)),
            );
            text(
                p,
                cx,
                word,
                Align2::LEFT_CENTER,
                "OPENS AT",
                6,
                gear::ink(cx, 0.85),
            );
        }
        11 => {
            grid(p, cx, field, 8);
            let hard = |x: f32| if (x * 2.0).fract() < 0.5 { 0.92 } else { 0.08 };
            line(p, cx, field, hard, ghost, 0.8, false);
            let soft = |x: f32| {
                let t = (x * 2.0).fract();
                let k = 9.0;
                let one = |t: f32| 1.0 - (-t * k).exp();
                if t < 0.5 {
                    0.08 + 0.84 * one(t)
                } else {
                    0.92 - 0.84 * one(t - 0.5)
                }
            };
            line(p, cx, field, soft, ink, 1.8, true);
            head(p, cx, field, 0.31, soft(0.31), ink);
        }
        12 => {
            grid(p, cx, field, 16);
            line(p, cx, field, mseg, ink, 1.8, true);
            for (k, w) in POINTS.windows(2).enumerate() {
                let x = 0.5 * (w[0].0 + w[1].0);
                let c = pos2(
                    field.left() + x * field.width(),
                    field.bottom() - mseg(x) * field.height(),
                );
                p.circle_filled(c, m.u(0.1), gear::shade(cx, -0.5));
                p.circle_stroke(c, m.u(0.1), Stroke::new(m.t(), ink));
                let _ = k;
            }
            for q in POINTS {
                let c = pos2(
                    field.left() + q.0 * field.width(),
                    field.bottom() - q.1 * field.height(),
                );
                gear::grip(p, cx, c, m.u(0.24), Some(ink));
            }
            // The part that goes round while a key is held.
            let (a, b) = (0.3, 0.76);
            let r = Rect::from_x_y_ranges(
                field.left() + a * field.width()..=field.left() + b * field.width(),
                window.top() + m.u(0.06)..=window.top() + m.u(0.28),
            );
            p.rect_filled(r, m.u(0.08), gear::hue(Tint::Ochre).gamma_multiply(0.45));
            for x in [r.left(), r.right()] {
                gear::cap(
                    p,
                    cx,
                    Rect::from_center_size(pos2(x, r.center().y), vec2(m.u(0.26), m.u(0.4))),
                );
            }
        }
        13 => {
            grid(p, cx, field, 8);
            line(
                p,
                cx,
                field,
                |x| 0.5 + 0.42 * (2.0 * TAU * x).sin(),
                ghost,
                0.8,
                false,
            );
            line(
                p,
                cx,
                field,
                |x| 0.5 + 0.42 * (2.0 * TAU * x + 1.9 * (4.0 * TAU * x).sin()).sin(),
                ink,
                1.8,
                true,
            );
        }
        14 => {
            grid(p, cx, field, 8);
            let f = |x: f32| [0.7, 0.25, 0.9, 0.5, 0.1, 0.62, 0.38, 0.82][(x * 8.0) as usize % 8];
            line(p, cx, field, f, ink, 1.8, true);
            head(p, cx, field, 0.44, f(0.44), ink);
        }
        _ => {
            grid(p, cx, field, 16);
            let f = |x: f32| 0.5 + 0.28 * (x * 9.0).sin() + 0.15 * (x * 23.0).sin();
            let done = field.with_max_x(field.left() + 0.68 * field.width());
            line(p, cx, done, |x| f(x * 0.68), ink, 1.8, true);
            head(p, cx, field, 0.68, f(0.68), sheet::DANGER);
            let r = Rect::from_min_size(field.min, vec2(field.width(), m.u(0.5)));
            text(
                p,
                cx,
                r,
                Align2::LEFT_CENTER,
                "RECORDING  5.3 BARS",
                7,
                sheet::DANGER,
            );
        }
    }
    let list = |a, b| Key {
        list: true,
        ..Key::of(a, b)
    };
    let on = Key {
        weight: 0.7,
        ..Key::lit("ON", true)
    };
    let keys = match which {
        10 => vec![list("HEARS", "DRUMS"), list("SWINGS", "ONE WAY"), on],
        11 => vec![
            list("SHAPE", "SQUARE"),
            list("SWINGS", "BOTH WAYS"),
            list("STARTS", "SONG"),
            on,
        ],
        12 => vec![
            list("PLAYS", "HOLD LOOP"),
            list("SNAP", "1/16"),
            list("STARTS", "NOTE"),
            on,
        ],
        13 => vec![
            list("WAVE", "SINE"),
            list("RATIO", "2 : 1"),
            list("INTO", "OSC PHASE"),
            on,
        ],
        14 => vec![
            list("MODE", "HOLD"),
            list("SWINGS", "BOTH WAYS"),
            list("STARTS", "NOTE"),
            on,
        ],
        _ => vec![
            list("STARTS", "SONG"),
            Key {
                disabled: true,
                ..Key::of("LENGTH", "AS LONG AS YOU TURN")
            },
            Key::new("STOP"),
        ],
    };
    let light = gear::light(cx);
    block::keys(
        ui,
        cx,
        (Id::new("src keys"), rows.next(cx, 1.6, 0.1)),
        &keys,
        light,
    );
    let k = rows.next(cx, 3.4, 0.12);
    match which {
        10 => dials(
            ui,
            cx,
            k,
            &[
                ("GAIN", 0.6, "+6 dB"),
                ("OPENS AT", 0.22, "-24 dB"),
                ("RISE", 0.15, "8 ms"),
                ("FALL", 0.45, "180 ms"),
                ("DEPTH", 0.8, "80 %"),
            ],
            ink,
        ),
        11 => dials(
            ui,
            cx,
            k,
            &[
                ("RATE", 0.5, "1/2"),
                ("DEPTH", 0.9, "90 %"),
                ("SKEW", 0.5, "0"),
                ("SMOOTH", 0.4, "40 %"),
                ("FADE IN", 0.0, "OFF"),
            ],
            ink,
        ),
        12 => dials(
            ui,
            cx,
            k,
            &[
                ("RATE", 0.6, "1 BAR"),
                ("DEPTH", 0.8, "80 %"),
                ("SKEW", 0.5, "0"),
                ("SMOOTH", 0.1, "10 %"),
                ("PHASE", 0.0, "0\u{b0}"),
            ],
            ink,
        ),
        13 => dials(
            ui,
            cx,
            k,
            &[
                ("AMOUNT", 0.45, "45 %"),
                ("FINE", 0.5, "0"),
                ("FEEDBACK", 0.12, "12 %"),
                ("ATTACK", 0.1, "3 ms"),
                ("DECAY", 0.6, "420 ms"),
            ],
            ink,
        ),
        14 => dials(
            ui,
            cx,
            k,
            &[
                ("RATE", 0.6, "1/8"),
                ("DEPTH", 0.7, "70 %"),
                ("SKEW", 0.5, "0"),
                ("GLIDE", 0.0, "OFF"),
                ("CHANCE", 1.0, "100 %"),
            ],
            ink,
        ),
        _ => dials(
            ui,
            cx,
            k,
            &[
                ("SPEED", 0.5, "x1"),
                ("DEPTH", 1.0, "100 %"),
                ("SMOOTH", 0.2, "20 %"),
            ],
            ink,
        ),
    }
    // A knob both ways and one that goes one way only.
    let _ = &rows;
}

/// Wave `at` (0 … 1) of the shown table at `x`: sine, triangle, saw, square, narrow pulse, by their partials.
fn table(at: f32, x: f32) -> f32 {
    let part = |shape: usize, k: usize| {
        let (n, odd) = (k as f32, k % 2 == 1);
        match shape {
            0 => f32::from(u8::from(k == 1)),
            1 if odd => 0.8 / (n * n) * if k % 4 == 1 { 1.0 } else { -1.0 },
            2 => 0.6 / n,
            3 if odd => 1.15 / n,
            4 => 1.1 / n * (0.18 * TAU * 0.5 * n).sin().abs().sqrt(),
            _ => 0.0,
        }
    };
    let at = at.clamp(0.0, 1.0) * 4.0;
    let s = (at as usize).min(3);
    let t = at - s as f32;
    (1..=28)
        .map(|k| {
            (part(s, k) * (1.0 - t) + part(s + 1, k) * t)
                * (TAU * k as f32 * x).sin()
                * (1.0 - k as f32 / 30.0)
        })
        .sum::<f32>()
        .clamp(-1.0, 1.0)
}

fn osc(ui: &mut Ui, cx: &UiCtx, free: Rect, which: u8) {
    let m = cx.m;
    let light = gear::tint(cx, Tint::Green);
    let p = ui.painter().clone();
    let p = &p;
    let all = free.with_min_y(free.bottom() - m.u(14.2));
    let under = all.with_max_y(all.bottom() + m.u(0.4));
    let q = p.with_clip_rect(all.expand2(vec2(0.0, m.u(0.4))).with_max_y(all.bottom()));
    gear::front(&q, cx, under, m.u(0.42));
    let card = all.shrink(m.u(0.16)).with_min_y(all.top() + m.u(0.45));
    gear::glass(p, cx, card, m.u(0.3));
    let card = card.shrink(m.u(0.06));
    gear::plate(p, cx, card, m.u(0.28));
    let room = card.shrink2(vec2(m.u(0.2), m.u(0.1)));
    let mut rows = Rows(room, room.top());
    let head = rows.next(cx, 1.35, 0.05);
    gear::lens(
        p,
        cx,
        pos2(head.left() + m.u(0.35), head.center().y),
        m.u(0.16),
        Some(light),
    );
    text(
        p,
        cx,
        head.with_min_x(head.left() + m.u(0.9)),
        Align2::LEFT_CENTER,
        "Wavetable Osc",
        12,
        gear::engraved(cx, 0.95),
    );
    text(
        p,
        cx,
        head,
        Align2::RIGHT_CENTER,
        "<   Default   >",
        9,
        gear::engraved(cx, 0.8),
    );
    let window = rows.next(cx, 5.2, 0.14);
    gear::glass(p, cx, window, m.u(0.24));
    let field = window.shrink2(vec2(m.u(0.3), m.u(0.25)));
    let name = field.with_max_y(field.top() + m.u(0.6));
    let pos = 0.5;
    let words = match which {
        22 => "DETUNE  28 %",
        23 => "BEND +  45 %",
        _ => "Basic Shapes",
    };
    text(
        p,
        cx,
        name,
        Align2::LEFT_CENTER,
        words,
        8,
        gear::ink(cx, 0.95),
    );
    text(
        p,
        cx,
        name,
        Align2::RIGHT_CENTER,
        if which < 22 { "LOAD" } else { "" },
        8,
        gear::ink(cx, 0.6),
    );
    let body = field.with_min_y(name.bottom() + m.u(0.15));
    match which {
        20 => {
            // The wave heard, seen from the front; the whole table as a strip of small pictures under it.
            let (big, strip) = body.split_top_bottom_at_fraction(0.7);
            grid(p, cx, big, 8);
            line(
                p,
                cx,
                big.shrink2(vec2(0.0, m.u(0.12))),
                |x| 0.5 + 0.48 * table(pos, x),
                light,
                2.0,
                true,
            );
            let strip = strip.with_min_y(strip.top() + m.u(0.18));
            for k in 0..9 {
                let w = strip.width() / 9.0;
                let c = Rect::from_min_size(
                    strip.min + vec2(w * k as f32, 0.0),
                    vec2(w, strip.height()),
                )
                .shrink2(vec2(m.u(0.05), 0.0));
                let a = k as f32 / 8.0;
                let near = (1.0 - (a - pos).abs() * 8.0).max(0.0);
                p.rect_filled(
                    c,
                    m.u(0.08),
                    Color32::from_white_alpha(8 + (18.0 * near) as u8),
                );
                line(
                    p,
                    cx,
                    c.shrink(m.u(0.12)),
                    |x| 0.5 + 0.46 * table(a, x),
                    light.gamma_multiply(0.4 + 0.6 * near),
                    1.0,
                    false,
                );
            }
            let x = strip.left() + (pos * 8.0 + 0.5) / 9.0 * strip.width();
            gear::cap(
                p,
                cx,
                Rect::from_center_size(pos2(x, strip.top()), vec2(m.u(0.5), m.u(0.24))),
            );
        }
        21 => {
            // Eleven waves standing behind each other, seen from the front and a little above.
            let n = 11;
            for k in (0..n).rev() {
                let a = k as f32 / (n - 1) as f32;
                let deep = a * 0.95;
                let w = body.width() * (1.0 - 0.2 * deep);
                let base = body.bottom() - m.u(0.65) - deep * body.height() * 0.62;
                let r = Rect::from_x_y_ranges(
                    body.center().x - 0.5 * w..=body.center().x + 0.5 * w,
                    base - m.u(0.62)..=base + m.u(0.62),
                );
                let on = (a - pos).abs() < 0.03;
                let pts: Vec<Pos2> = (0..=120)
                    .map(|i| {
                        let x = i as f32 / 120.0;
                        pos2(
                            r.left() + x * r.width(),
                            r.center().y - 0.5 * r.height() * table(a, x.min(0.999)),
                        )
                    })
                    .collect();
                // What stands behind is hidden by it.
                for s in pts.windows(2) {
                    let quad = vec![
                        s[0],
                        s[1],
                        pos2(s[1].x, r.bottom()),
                        pos2(s[0].x, r.bottom()),
                    ];
                    p.add(egui::Shape::convex_polygon(
                        quad,
                        gear::shade(cx, -0.55),
                        Stroke::NONE,
                    ));
                }
                let ink = if on {
                    light
                } else {
                    gear::mix(gear::shade(cx, -0.45), light, 0.55 - 0.3 * a)
                };
                p.add(gear::wire(pts, if on { 2.4 } else { 1.0 } * m.t(), ink));
            }
        }
        22 => {
            grid(p, cx, body, 8);
            for k in 0..5 {
                let d = (k as f32 - 2.0) * 0.045;
                let ink = if k == 2 {
                    light
                } else {
                    light.gamma_multiply(0.42)
                };
                line(
                    p,
                    cx,
                    body.shrink2(vec2(0.0, m.u(0.2))),
                    |x| 0.5 + 0.46 * table(pos, (x * 2.0 * (1.0 + d) + 0.5 * d).rem_euclid(1.0)),
                    ink,
                    if k == 2 { 2.0 } else { 1.0 },
                    k == 2,
                );
            }
        }
        _ => {
            grid(p, cx, body, 8);
            let r = body.shrink2(vec2(0.0, m.u(0.2)));
            line(
                p,
                cx,
                r,
                |x| 0.5 + 0.46 * table(pos, x),
                gear::ink(cx, 0.28),
                0.9,
                false,
            );
            line(
                p,
                cx,
                r,
                |x| 0.5 + 0.46 * table(pos, x.powf(1.9)),
                light,
                2.0,
                true,
            );
        }
    }
    let page = match which {
        22 => 1,
        23 => 2,
        _ => 0,
    };
    let tabs = ["TABLE", "UNISON", "WARP", "ENV"];
    let keys: Vec<_> = tabs
        .iter()
        .enumerate()
        .map(|(k, w)| gear::Key::new(w, (k == page).then_some(light)))
        .collect();
    gear::rail(
        ui,
        cx,
        Id::new("osc tabs"),
        rows.next(cx, 1.45, 0.12),
        &keys,
    );
    let k = rows.next(cx, 3.4, 0.1);
    match page {
        0 => {
            let violet = gear::tint(cx, Tint::Violet);
            let all: [(&str, f32, &str, Option<(f32, bool, Color32)>); 5] = [
                ("WT POS", pos, "50 %", Some((0.25, true, violet))),
                ("PHASE", 0.2, "72\u{b0}", Some((0.4, false, violet))),
                ("RAND", 0.0, "0 %", None),
                ("PAN", 0.5, "0", None),
                ("LEVEL", 0.75, "75 %", None),
            ];
            for (r, (w, v, s, moved)) in block::cells(k, &[1.0; 5], block::KNOBS_H, m)
                .into_iter()
                .zip(all)
            {
                dial(ui, cx, r, (w, v, s), light, moved);
            }
        }
        1 => dials(
            ui,
            cx,
            k,
            &[
                ("VOICES", 0.57, "5"),
                ("DETUNE", 0.28, "28 %"),
                ("BLEND", 0.75, "75 %"),
                ("SPREAD", 0.5, "50 %"),
            ],
            light,
        ),
        _ => dials(
            ui,
            cx,
            k,
            &[("WARP 1", 0.45, "45 %"), ("WARP 2", 0.0, "0 %")],
            light,
        ),
    }
    let list = |a, b| Key {
        list: true,
        ..Key::of(a, b)
    };
    let foot = rows.next(cx, 1.5, 0.0);
    let keys = match page {
        2 => vec![
            list("WARP 1", "BEND +"),
            list("WARP 2", "OFF"),
            Key::new("SWAP"),
        ],
        1 => vec![list("SPREAD", "WIDE"), list("STACK", "UNISON")],
        _ => vec![
            Key::of("OCTAVE", "0"),
            Key::of("SEMI", "0"),
            Key::of("FINE", "0 ct"),
            list("PLAY", "POLY"),
        ],
    };
    block::keys(ui, cx, (Id::new("osc foot"), foot), &keys, light);
}

/// The sample browser as it is, for wavetables and for a module's `presets`: its start page, or an open `folder`.
fn browser(ui: &mut Ui, cx: &UiCtx, free: Rect, presets: bool, folder: bool, sweep: Option<f32>) {
    use honeydew_audio::{wavetable::FrameTable, wavetable_factory as f, wavetable_osc as w};
    let m = cx.m;
    let green = gear::hue(Tint::Green);
    let words = match (presets, folder) {
        (false, false) => ("SAMPLES", "for Wavetable Osc"),
        (false, true) => ("FACTORY", "Samples / Wavetable"),
        (true, false) => ("PRESETS", "for Wavetable Osc"),
        (true, true) => ("BASS", "Presets / Factory"),
    };
    let mut room = plate(ui, cx, free, 11.9, words, green);
    let p = ui.painter().clone();
    let left = Align2::LEFT_CENTER;
    let right = Align2::RIGHT_CENTER;
    let split = |r: Rect, n: usize| -> Vec<Rect> {
        let w = r.width() / n as f32;
        (0..n)
            .map(|k| {
                let x = r.left() + k as f32 * w;
                r.with_min_x(x)
                    .with_max_x(x + w)
                    .shrink2(vec2(m.u(0.03), 0.0))
            })
            .collect()
    };
    // The keys of the head, as the browser has them.
    let head = Rect::from_min_max(
        pos2(room.right() - m.u(5.4), room.top() - m.u(1.35)),
        pos2(room.right(), room.top() - m.u(0.12)),
    );
    gear::trough(&p, cx, head);
    for (k, r) in split(head.shrink(m.u(0.08)), 4).into_iter().enumerate() {
        gear::seated(&p, cx, r, false);
        let ink = gear::engraved(cx, 0.9);
        let c = r.center();
        let line = egui::Stroke::new(m.t() * 1.2, ink);
        match k {
            0 => {
                p.circle_stroke(c - vec2(m.u(0.06), m.u(0.06)), m.u(0.22), line);
                let from = c + vec2(m.u(0.1), m.u(0.1));
                p.line_segment([from, from + vec2(m.u(0.17), m.u(0.17))], line);
            }
            1 => crate::panels::die(&p, cx, c, ink, green),
            2 => {
                text(&p, cx, r, MID, "SAVE", 8, ink);
            }
            _ => {
                let (x, y) = (m.u(0.2), m.u(0.1));
                p.add(egui::Shape::line(
                    vec![c + vec2(-x, -y), c + vec2(0.0, y), c + vec2(x, -y)],
                    line,
                ));
            }
        }
    }
    room = room.with_max_y(free.bottom() - m.u(0.2));
    let mut rows = Rows(room, room.top());
    // The kinds, each with its colour, as the drums' are.
    let kinds: [(&str, Tint); 6] = match presets {
        false => [
            ("WAVETABLE", Tint::Teal),
            ("KICK", Tint::Red),
            ("SNARE", Tint::Ochre),
            ("HAT", Tint::Grass),
            ("PERC", Tint::Magenta),
            ("808", Tint::Violet),
        ],
        true => [
            ("BASS", Tint::Coral),
            ("LEAD", Tint::Ochre),
            ("PAD", Tint::Sky),
            ("KEYS", Tint::Green),
            ("PLUCK", Tint::Rose),
            ("FX", Tint::Violet),
        ],
    };
    let row = rows.next(cx, 1.05, 0.12);
    gear::trough(&p, cx, row);
    for (k, r) in split(row.shrink(m.u(0.07)), 6).into_iter().enumerate() {
        let (word, tint) = kinds[k];
        let on = (folder || !presets) && k == 0;
        if !on {
            gear::seated(&p, cx, r, false);
        }
        let ink = if on {
            gear::hue(tint)
        } else {
            gear::engraved(cx, 0.9)
        };
        text(
            &p,
            cx,
            r.with_max_y(r.bottom() - m.u(0.2)),
            MID,
            word,
            8,
            ink,
        );
        let dash = Rect::from_center_size(
            pos2(r.center().x, r.bottom() - m.u(0.2)),
            vec2(m.u(0.5), m.t()),
        );
        p.rect_filled(dash, 0.0, gear::tint(cx, tint));
    }
    let star = |r: Rect, on: bool| {
        let at = pos2(r.right() - m.u(0.55), r.center().y);
        let points: Vec<_> = (0..10)
            .map(|k| {
                let a = k as f32 * std::f32::consts::PI / 5.0 - std::f32::consts::FRAC_PI_2;
                at + vec2(a.cos(), a.sin()) * m.u(if k % 2 == 0 { 0.27 } else { 0.12 })
            })
            .collect();
        let ink = if on {
            gear::hue(Tint::Ochre)
        } else {
            gear::ink(cx, 0.35)
        };
        p.add(egui::Shape::closed_line(
            points,
            egui::Stroke::new(m.t(), ink),
        ));
    };
    let table = |k: usize| -> (String, std::sync::Arc<FrameTable>) {
        if k < 12 {
            return (w::table_name(2 * k).to_owned(), w::table(2 * k));
        }
        let (name, cycles) = f::random_table(k as u64);
        let table = FrameTable::from_cycles(&cycles).expect("a table");
        (name, std::sync::Arc::new(table))
    };
    let picked = if sweep.is_some() { 0 } else { 1 };
    if folder {
        // The list in its glass, then the player.
        let list = rows.next(cx, 6.05, 0.12);
        gear::glass(&p, cx, list, m.u(0.2));
        let inner = list.shrink(m.u(0.1));
        let h = inner.height() / 5.0;
        let sounds = [
            ("Copper Bass", "saw, mono", "Bass"),
            ("Night Bus", "sub, legato", "Bass"),
            ("Rubber Sub", "sine, glide", "Bass"),
            ("Iron Growl", "FM, dirty", "Bass"),
            ("Low Fog", "soft, wide", "Bass"),
        ];
        for k in 0..5 {
            let y = inner.top() + k as f32 * h;
            let r = Rect::from_x_y_ranges(inner.x_range(), y..=y + h).shrink2(vec2(0.0, m.u(0.03)));
            let on = k == picked;
            if on {
                gear::seated(&p, cx, r, false);
            }
            let ink = |t: f32| {
                if on {
                    gear::engraved(cx, t)
                } else {
                    gear::ink(cx, t)
                }
            };
            let (tint, kind) = match presets {
                true => (Tint::Coral, sounds[k].2),
                false => (Tint::Teal, "Wavetable"),
            };
            let window = r.shrink2(vec2(m.u(0.12), m.u(0.1)));
            let window = window.with_max_x(window.left() + m.u(3.1));
            if on {
                gear::glass(&p, cx, window, m.u(0.12));
            }
            let (name, shape) = table(3 + k + if presets { 10 } else { 0 });
            let light = gear::hue(tint);
            crate::panels::small(
                &p,
                cx,
                window.shrink(m.u(0.08)),
                &shape,
                light,
                sweep.unwrap_or(0.0),
            );
            let words = r.with_min_x(window.right() + m.u(0.4));
            let (name, about) = match presets {
                true => (sounds[k].0.to_owned(), sounds[k].1.to_owned()),
                false => (name, "32 waves".to_owned()),
            };
            let up = words.with_max_y(words.center().y + m.u(0.05));
            let low = words.with_min_y(words.center().y);
            text(&p, cx, up, left, &name, 10, ink(1.0));
            text(&p, cx, low, left, &about, 7, ink(0.6));
            let at = words.with_max_x(words.right() - m.u(1.2));
            let light = if on { gear::tint(cx, tint) } else { light };
            text(&p, cx, at, right, kind, 8, light);
            star(r, k == 1 || k == 3);
        }
        let foot = rows.next(cx, 1.95, 0.0);
        let glass = foot.with_max_x(foot.right() - m.u(5.0));
        gear::glass(&p, cx, glass, m.u(0.2));
        let (name, shape) = table(if presets { 14 } else { 3 + picked });
        let light = gear::hue(if presets { Tint::Coral } else { Tint::Teal });
        crate::panels::small(
            &p,
            cx,
            glass
                .shrink(m.u(0.1))
                .with_min_x(glass.center().x - m.u(0.8)),
            &shape,
            light,
            sweep.unwrap_or(0.0),
        );
        let name = if presets {
            "Night Bus".to_owned()
        } else {
            name
        };
        let words = glass.shrink(m.u(0.25));
        let about = match sweep {
            Some(at) => format!("SWEEP  {:.0} %", at * 100.0),
            None => "playing in the track".to_owned(),
        };
        text(
            &p,
            cx,
            words.with_max_y(words.center().y),
            left,
            &name,
            10,
            gear::ink(cx, 1.0),
        );
        text(
            &p,
            cx,
            words.with_min_y(words.center().y),
            left,
            &about,
            7,
            gear::ink(cx, 0.6),
        );
        let keys = foot.with_min_x(glass.right() + m.u(0.12));
        gear::trough(&p, cx, keys);
        for (k, r) in split(keys.shrink(m.u(0.08)), 3).into_iter().enumerate() {
            if k < 2 {
                gear::seated(&p, cx, r, false);
                let way = [-1.0, 1.0][k];
                crate::panels::arrow(&p, cx, r.center(), way, gear::engraved(cx, 0.9));
            } else {
                let (c, s) = (r.center(), m.u(0.3));
                let points = vec![
                    c + vec2(-s * 0.8, -s),
                    c + vec2(s, 0.0),
                    c + vec2(-s * 0.8, s),
                ];
                p.add(egui::Shape::convex_polygon(
                    points,
                    green,
                    egui::Stroke::NONE,
                ));
            }
        }
        return;
    }
    // The drawers.
    let row = rows.next(cx, 2.6, 0.05);
    gear::trough(&p, cx, row);
    let drawers = match presets {
        false => [
            ("FACTORY", "13 wavetables", Tint::Green),
            ("MY SAMPLES", "4 wavetables", Tint::Sky),
            ("RECORDINGS", "empty", Tint::Red),
        ],
        true => [
            ("FACTORY", "48 presets", Tint::Green),
            ("MY PRESETS", "7 presets", Tint::Sky),
            ("LAST USED", "12 presets", Tint::Violet),
        ],
    };
    for (r, (word, about, tint)) in split(row.shrink(m.u(0.07)), 3).into_iter().zip(drawers) {
        gear::seated(&p, cx, r, false);
        let line = |y: f32, h: f32| {
            Rect::from_x_y_ranges(r.x_range(), r.top() + m.u(y)..=r.top() + m.u(y + h))
        };
        text(
            &p,
            cx,
            line(0.3, 0.6),
            MID,
            word,
            10,
            gear::engraved(cx, 0.95),
        );
        text(
            &p,
            cx,
            line(0.85, 0.4),
            MID,
            about,
            7,
            gear::engraved(cx, 0.6),
        );
        let dash = Rect::from_center_size(line(1.35, 0.1).center(), vec2(m.u(0.5), m.t()));
        p.rect_filled(dash, 0.0, gear::tint(cx, tint));
        let pull = Rect::from_center_size(line(1.75, 0.4).center(), vec2(m.u(2.1), m.u(0.36)));
        gear::trough(&p, cx, pull);
    }
    let title = rows.next(cx, 0.8, 0.0);
    text(
        &p,
        cx,
        title.translate(vec2(m.u(0.15), m.u(0.05))),
        left,
        "FAVOURITES",
        8,
        gear::engraved(cx, 0.75),
    );
    let names = match presets {
        false => [
            ("Vowels", "Wavetable", 3),
            ("Silka 75", "Wavetable", 22),
            ("Hollow Bell", "Wavetable", 10),
        ],
        true => [
            ("Copper Bass", "Bass", 13),
            ("Cold Choir", "Pad", 14),
            ("Bent Bell", "Keys", 15),
        ],
    };
    let trough = rows.next(cx, 4.1, 0.0);
    gear::trough(&p, cx, trough);
    let inner = trough.shrink(m.u(0.08));
    let h = inner.height() / 3.0;
    for (k, (name, kind, shape)) in names.into_iter().enumerate() {
        let y = inner.top() + k as f32 * h;
        let r = Rect::from_x_y_ranges(inner.x_range(), y..=y + h).shrink2(vec2(0.0, m.u(0.03)));
        gear::seated(&p, cx, r, false);
        let window = r.shrink2(vec2(m.u(0.12), m.u(0.12)));
        let window = window.with_max_x(window.left() + m.u(3.0));
        gear::glass(&p, cx, window, m.u(0.12));
        let light = gear::hue(if presets { Tint::Coral } else { Tint::Teal });
        crate::panels::small(
            &p,
            cx,
            window.shrink(m.u(0.08)),
            &table(shape).1,
            light,
            sweep.unwrap_or(0.0),
        );
        let words = r.with_min_x(window.right() + m.u(0.4));
        text(&p, cx, words, left, name, 10, gear::engraved(cx, 0.95));
        let at = words.with_max_x(words.right() - m.u(1.2));
        text(&p, cx, at, right, kind, 8, gear::engraved(cx, 0.6));
        star(r, true);
    }
}
