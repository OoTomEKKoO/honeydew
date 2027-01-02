//! Drafts for the owner (2.1.): two or three sounds in the audio editor, and a swipe that says which one plays when. Drawn
//! over the real editor; nothing of it is in the app.

use eframe::egui::{Align2, Color32, Id, Rect, Stroke, Ui, pos2, vec2};

use super::blocks::audio;
use super::*;
use crate::ui::UiCtx;
use crate::ui::block::{self, Key, Knob};
use crate::ui::snapshot::Canvas;
use crate::ui::widgets::gear;
use crate::ui::{housing, sheet};

const LANES: [Color32; 3] = [
    Color32::from_rgb(206, 116, 84),
    Color32::from_rgb(74, 146, 178),
    Color32::from_rgb(196, 158, 72),
];
const NAMES: [&str; 3] = ["A", "B", "C"];
/// The waves' room and the column of the lanes' keys, as the editor has them on the owner's phone.
const X: (f32, f32) = (77.0, 853.0);
const Y: (f32, f32) = (1018.0, 1462.0);
/// How much of the width a slice in the focus has.
const SHARE: f32 = 0.7;
const CUTS: [f32; 9] = [
    173.0, 271.0, 363.0, 419.0, 471.0, 570.0, 667.0, 755.0, 802.0,
];

/// Who plays from where to where.
type Parts = Vec<(f32, f32, usize)>;

#[derive(Clone, Copy, PartialEq)]
enum Scene {
    Ask,
    Flip,
    /// One slice of a take in the focus: the editor itself, its view on the slice.
    Slice,
    Comp(usize),
}

/// How loud lane `k` is at `t` (0 ... 1) of its bar.
fn level(k: usize, t: f32) -> f32 {
    let wobble = |f: f32| 0.72 + 0.28 * (t * f).sin().abs();
    let hit = |at: f32, gain: f32, fall: f32| match t >= at {
        true => gain * (-(t - at) * fall).exp(),
        false => 0.0,
    };
    match k {
        0 => {
            let hits = [
                (0.0, 1.0),
                (0.125, 0.8),
                (0.25, 0.95),
                (0.375, 0.5),
                (0.44, 0.45),
            ];
            let more = [
                (0.507, 0.6),
                (0.632, 0.7),
                (0.757, 1.0),
                (0.87, 0.5),
                (0.93, 0.6),
            ];
            let all = hits.iter().chain(&more);
            all.fold(0.0f32, |m, &(a, g)| m.max(hit(a, g, 22.0))) * wobble(470.0)
        }
        1 => {
            let notes = [
                (0.03, 0.1),
                (0.16, 0.06),
                (0.27, 0.2),
                (0.53, 0.08),
                (0.64, 0.05),
            ];
            let more = [(0.72, 0.05), (0.79, 0.19)];
            (notes.iter().chain(&more)).fold(0.04f32, |m, &(a, len)| {
                let on = t >= a && t < a + len;
                m.max(if on {
                    0.85 - 2.2 * (t - a)
                } else {
                    hit(a + len, 0.4, 60.0)
                })
            }) * wobble(310.0)
        }
        _ => (0.25 + 0.6 * (t * 13.0).sin().abs() * (1.0 - 0.4 * t)) * wobble(190.0),
    }
}

fn wave(ui: &Ui, r: Rect, k: usize, ink: impl Fn(f32) -> Color32) {
    let n = ((r.width()) / 6.0) as usize;
    for i in 0..n {
        let x = X.0 + 3.0 + 6.0 * i as f32 + (r.left() - X.0);
        let t = (x - X.0) / (X.1 - X.0);
        let v = level(k, t);
        gear::wave_bar(
            ui.painter(),
            (x, 6.0),
            (r.center().y, 0.44 * r.height()),
            (-v, v),
            ink(t),
        );
    }
}

/// The parts of a bar in sixteenths: where each ends, and whose it is.
fn parts(list: &[(u8, usize)]) -> Parts {
    let mut from = 0.0;
    let all = list.iter().map(|&(to, k)| {
        let part = (from, f32::from(to) / 16.0, k);
        from = part.1;
        part
    });
    all.collect()
}

fn strip(ui: &Ui, cx: &UiCtx, r: Rect, list: &[(f32, f32, usize)], on: f32, names: bool) {
    for &(a, b, k) in list {
        let x = |t: f32| r.left() + t * r.width();
        let part = Rect::from_x_y_ranges(x(a) + 1.0..=x(b) - 1.0, r.y_range());
        ui.painter()
            .rect_filled(part, cx.m.u(0.1), LANES[k].gamma_multiply(on));
        if names {
            let ink = Color32::from_rgb(18, 18, 20);
            gear::label(
                ui.painter(),
                cx,
                part,
                Align2::CENTER_CENTER,
                NAMES[k],
                9,
                ink,
            );
        }
    }
}

fn lanes(ui: &mut Ui, cx: &UiCtx, scene: Scene) {
    let m = cx.m;
    let painter = ui.painter().clone();
    let (count, comp) = match scene {
        Scene::Comp(n) => (n, true),
        _ => (2, false),
    };
    let top = if comp { 938.0 } else { Y.0 };
    let room = Rect::from_min_max(pos2(6.0, top), pos2(X.1, Y.1));
    painter.rect_filled(room, m.u(0.15), Color32::from_rgb(10, 10, 12));
    let foot = if comp { m.u(1.25) } else { 0.0 };
    let high = (room.height() - foot) / count as f32;
    let list = match count {
        3 => parts(&[(4, 0), (6, 2), (8, 1), (12, 0), (14, 1), (16, 2)]),
        _ => parts(&[(4, 0), (6, 1), (10, 0), (12, 1), (13, 0), (16, 1)]),
    };
    let x = |t: f32| X.0 + t * (X.1 - X.0);
    for k in 0..count {
        let ink = LANES[k];
        let top = room.top() + k as f32 * high;
        let lane = Rect::from_x_y_ranges(X.0..=X.1, top + 2.0..=top + high - 2.0);
        let head = Rect::from_x_y_ranges(8.0..=X.0 - 7.0, top + 3.0..=top + high - 3.0);
        let picked = !comp && k == 1;
        let key = Key {
            on: picked,
            ..Key::new(NAMES[k])
        };
        block::key(ui, cx, (Id::new(("lane", k)), head), &key, ink);
        if !comp {
            let dot = Rect::from_center_size(
                head.center_bottom() - vec2(0.0, m.u(0.5)),
                vec2(m.u(0.5), m.u(0.12)),
            );
            painter.rect_filled(dot, 2.0, ink);
        } else {
            let dot = Rect::from_x_y_ranges(
                head.left() + 6.0..=head.right() - 6.0,
                head.bottom() - 14.0..=head.bottom() - 8.0,
            );
            painter.rect_filled(dot, 2.0, ink);
        }
        for q in 1..4 {
            let line = [
                pos2(x(q as f32 / 4.0), lane.top()),
                pos2(x(q as f32 / 4.0), lane.bottom()),
            ];
            painter.line_segment(line, Stroke::new(1.0_f32, Color32::from_gray(34)));
        }
        if comp {
            for &(a, b, _) in list.iter().filter(|p| p.2 == k) {
                let part = Rect::from_x_y_ranges(x(a) + 2.0..=x(b) - 2.0, lane.y_range());
                painter.rect_filled(part, m.u(0.15), ink.gamma_multiply(0.24));
                painter.rect_stroke(
                    part,
                    m.u(0.15),
                    Stroke::new(1.5_f32, ink.gamma_multiply(0.8)),
                    egui::StrokeKind::Inside,
                );
            }
            let plays = |t: f32| list.iter().any(|&(a, b, o)| o == k && t >= a && t < b);
            wave(ui, lane, k, |t| {
                if plays(t) {
                    ink
                } else {
                    Color32::from_gray(62)
                }
            });
        } else {
            if picked {
                let all: Vec<f32> = [X.0].into_iter().chain(CUTS).chain([X.1]).collect();
                for w in all.windows(2) {
                    let part = Rect::from_x_y_ranges(w[0] + 3.0..=w[1] - 2.0, lane.y_range());
                    painter.rect_filled(part, m.u(0.15), ink.gamma_multiply(0.16));
                    painter.rect_stroke(
                        part,
                        m.u(0.15),
                        Stroke::new(1.5_f32, ink.gamma_multiply(0.6)),
                        egui::StrokeKind::Inside,
                    );
                }
            }
            wave(ui, lane, k, |_| {
                if picked { ink } else { ink.gamma_multiply(0.4) }
            });
            if picked {
                for (n, x) in [X.0].into_iter().chain(CUTS).enumerate() {
                    let seat = Rect::from_min_size(
                        pos2(x + 8.0, lane.top() + 6.0),
                        vec2(m.u(0.72), m.u(0.66)),
                    );
                    painter.rect_filled(seat, m.u(0.12), Color32::from_gray(70));
                    gear::label(
                        &painter,
                        cx,
                        seat,
                        Align2::CENTER_CENTER,
                        &(n + 1).to_string(),
                        9,
                        Color32::from_gray(225),
                    );
                }
            }
        }
    }
    if comp {
        let y = room.bottom() - foot + 5.0..=room.bottom() - 4.0;
        let name = Rect::from_x_y_ranges(6.0..=X.0 - 5.0, y.clone());
        gear::label(
            &painter,
            cx,
            name,
            Align2::CENTER_CENTER,
            "PLAYS",
            7,
            gear::ink(cx, 0.7),
        );
        strip(
            ui,
            cx,
            Rect::from_x_y_ranges(X.0..=X.1, y),
            &list,
            1.0,
            true,
        );
        // The finger that swipes the last part.
        let at = pos2(x(0.955), room.top() + high * (count as f32 - 0.45));
        let from = pos2(x(0.83), at.y);
        painter.line_segment(
            [from, at],
            Stroke::new(m.u(0.16), Color32::from_white_alpha(120)),
        );
        painter.circle_filled(at, m.u(0.62), Color32::from_white_alpha(70));
        painter.circle_stroke(
            at,
            m.u(0.62),
            Stroke::new(2.5_f32, Color32::from_white_alpha(210)),
        );
    }
}

const PAGE: Rect = Rect {
    min: pos2(5.0, 1465.0),
    max: pos2(855.0, 1770.0),
};

fn well(ui: &Ui, cx: &UiCtx, r: Rect, on: bool) -> Rect {
    let m = cx.m;
    gear::glass(ui.painter(), cx, r, m.u(0.2));
    if on {
        gear::rim(ui.painter(), cx, r.shrink(m.u(0.03)), m.u(0.18), m.u(0.06));
    }
    r.shrink2(vec2(m.u(0.2), m.u(0.28)))
}

fn lower(ui: &mut Ui, cx: &UiCtx, comp: Option<usize>, slice: bool) {
    let m = cx.m;
    let ink = LANES[usize::from(!slice)];
    housing::block_at(ui.painter(), cx, PAGE);
    let bar = Rect::from_min_max(pos2(18.0, 1471.0), pos2(842.0, 1530.0));
    let names = ["CLIP", "WARP", "SLICE", "FLIP", "COMP"];
    let on = if comp.is_some() { 4 } else { 3 };
    let light = if comp.is_some() { LANES[0] } else { ink };
    let tabs: Vec<gear::Key> = (names.iter().enumerate())
        .map(|(k, n)| gear::Key::new(n, (k == on).then_some(light)))
        .collect();
    let rail = bar.with_max_x(595.0);
    gear::rail(ui, cx, Id::new("draft tabs"), rail, &tabs);
    let says = if comp.is_some() { "swipe" } else { "lane B" };
    let seat = Rect::from_x_y_ranges(600.0..=690.0, bar.y_range());
    if slice {
        // Where MODE stands on the other pages: which one it is, and the way back to all of them.
        let key = [gear::Key::new("SLICE 7", Some(ink))];
        gear::rail(
            ui,
            cx,
            Id::new("draft back"),
            seat.expand2(vec2(2.0, 0.0)),
            &key,
        );
    } else {
        gear::label(
            ui.painter(),
            cx,
            seat,
            Align2::CENTER_CENTER,
            says,
            10,
            light,
        );
    }
    let two = [gear::Key::new("S", None), gear::Key::new("v", None)];
    gear::rail(ui, cx, Id::new("draft tail"), bar.with_min_x(695.0), &two);
    let page = PAGE.with_min_y(1535.0);
    let (turn, foot) = block::parts(block::area(page, m), m);
    if let Some(count) = comp {
        let more = count - 1;
        let shapes: [(&str, Parts); 5] = [
            (
                "TRADE",
                parts(&[
                    (4, 0),
                    (8, 1),
                    (12, if more == 2 { 2 } else { 0 }),
                    (16, if more == 2 { 0 } else { 1 }),
                ]),
            ),
            (
                "ANSWER",
                parts(&[(3, 0), (4, 1), (7, 0), (10, more), (13, 0), (16, 1)]),
            ),
            ("3 + 1", parts(&[(12, 0), (16, more)])),
            ("FILL END", parts(&[(14, 0), (16, more)])),
            (
                "HALVES",
                parts(&[(8, 0), (if more == 2 { 12 } else { 16 }, 1), (16, more)]),
            ),
        ];
        for (r, (name, list)) in gear::key_rects(turn, &[1.0; 5]).into_iter().zip(shapes) {
            let r = r.shrink2(vec2(m.u(0.08), m.u(0.04)));
            gear::glass(ui.painter(), cx, r, m.u(0.22));
            gear::key_cap(ui.painter(), cx, r.shrink(m.u(0.06)), None, false);
            let text = r.with_max_y(r.top() + 0.36 * r.height());
            gear::label(
                ui.painter(),
                cx,
                text,
                Align2::CENTER_CENTER,
                name,
                9,
                gear::ink(cx, 0.8),
            );
            let low = Rect::from_min_max(
                pos2(r.left() + m.u(0.28), text.bottom() + m.u(0.05)),
                pos2(r.right() - m.u(0.28), r.bottom() - m.u(0.3)),
            );
            let row = low.height() / count as f32;
            for lane in 0..count {
                let y = low.top() + lane as f32 * row;
                let line = Rect::from_x_y_ranges(low.x_range(), y + 2.0..=y + row - 2.0);
                ui.painter()
                    .rect_filled(line, m.u(0.08), Color32::from_black_alpha(90));
                let mine: Vec<_> = list.iter().copied().filter(|p| p.2 == lane).collect();
                strip(ui, cx, line, &mine, 0.95, false);
            }
        }
        let seats = block::cells(foot, &[1.5, 1.0, 1.0, 1.0, 1.0, 1.2], block::KEYS_H, m);
        let _ = block::keys(
            ui,
            cx,
            (Id::new("dice"), seats[0]),
            &[Key::new("DICE")],
            light,
        );
        let takes = match count {
            3 => vec![
                parts(&[(4, 0), (6, 2), (8, 1), (12, 0), (14, 1), (16, 2)]),
                parts(&[(6, 0), (8, 2), (12, 1), (16, 0)]),
            ],
            _ => vec![
                parts(&[(4, 0), (6, 1), (10, 0), (12, 1), (13, 0), (16, 1)]),
                parts(&[(6, 0), (8, 1), (14, 0), (16, 1)]),
                parts(&[(2, 1), (8, 0), (11, 1), (16, 0)]),
            ],
        };
        for k in 0..4 {
            let inner = well(ui, cx, seats[k + 1].shrink2(vec2(m.u(0.05), 0.0)), k == 0);
            match takes.get(k) {
                Some(list) => strip(ui, cx, inner, list, if k == 0 { 1.0 } else { 0.5 }, false),
                None => {
                    let dash = Rect::from_center_size(inner.center(), vec2(m.u(0.4), m.u(0.05)));
                    ui.painter().rect_filled(dash, 0.0, gear::ink(cx, 0.2));
                }
            }
        }
        let _ = block::keys(
            ui,
            cx,
            (Id::new("keep"), seats[5]),
            &[Key::new("KEEP")],
            light,
        );
        return;
    }
    let says = |v: f32| format!("{:.0} %", v * 100.0);
    let names = ["ORDER", "REVERSE", "ROLL", "PITCH", "TAPE", "GATE"];
    let values = [0.7, 0.2, 0.2, 0.0, 0.1, 0.1];
    let cells: Vec<Knob> = (names.iter().zip(values))
        .map(|(name, value)| Knob {
            name,
            value,
            default: value,
            text: &says,
            steps: None,
            marks: &[],
            off: false,
        })
        .collect();
    let _ = block::knobs(ui, cx, (Id::new("draft knobs"), turn), &cells, ink, false);
    let seats = block::cells(
        foot,
        &[1.3, 1.25, 0.9, 0.9, 0.9, 0.9, 1.1],
        block::KEYS_H,
        m,
    );
    let _ = block::keys(
        ui,
        cx,
        (Id::new("flip"), seats[0]),
        &[Key::new("FLIP")],
        ink,
    );
    for k in 0..5 {
        let inner = well(ui, cx, seats[k + 1].shrink2(vec2(m.u(0.05), 0.0)), k == 1);
        let tone = if k == 1 {
            ink
        } else {
            ink.gamma_multiply(0.45)
        };
        let inner = match k {
            0 => {
                let word = inner
                    .translate(vec2(0.0, -m.u(0.1)))
                    .with_max_y(inner.top() + m.u(0.35));
                gear::label(
                    ui.painter(),
                    cx,
                    word,
                    Align2::CENTER_CENTER,
                    "ORIGINAL",
                    7,
                    gear::ink(cx, 0.85),
                );
                inner.with_min_y(inner.top() + m.u(0.42))
            }
            _ => inner,
        };
        let step = inner.width() / 30.0;
        for b in 0..30 {
            let t = (b as f32 + 0.5) / 30.0;
            let v = level(
                1,
                [
                    t,
                    (t + 0.37) % 1.0,
                    1.0 - t,
                    (t + 0.62) % 1.0,
                    (2.0 * t) % 1.0,
                ][k],
            );
            let bar = Rect::from_center_size(
                pos2(inner.left() + (b as f32 + 0.5) * step, inner.center().y),
                vec2(0.58 * step, (inner.height() * v).max(2.0)),
            );
            ui.painter().rect_filled(bar, 0.0, tone);
        }
    }
    let _ = block::keys(
        ui,
        cx,
        (Id::new("keep"), seats[6]),
        &[Key::new("KEEP")],
        ink,
    );
}

/// The slice's neighbours step back; the slice itself stands where the editor's own view has it.
fn focus(ui: &mut Ui, cx: &UiCtx) {
    let part = 0.5 * (1.0 - SHARE) * (X.1 - X.0);
    for side in [X.0 - 3.0..=X.0 + part - 3.0, X.1 - part + 3.0..=X.1] {
        let r = Rect::from_x_y_ranges(side, Y.0..=Y.1);
        ui.painter()
            .rect_filled(r, cx.m.u(0.1), Color32::from_black_alpha(165));
    }
}

fn ask(ui: &mut Ui, cx: &UiCtx) {
    let m = cx.m;
    let whole = Rect::from_min_max(pos2(0.0, 0.0), pos2(860.0, 1880.0));
    ui.painter()
        .rect_filled(whole, 0.0, Color32::from_black_alpha(120));
    let room = Rect::from_min_max(pos2(0.0, 1215.0), pos2(860.0, 1880.0));
    let painter = ui.painter().clone();
    sheet::metal_face(&painter, cx, room);
    sheet::grip(&painter, cx, room);
    let head = sheet::Head {
        title: "Lead Answer",
        word: "loop is here already",
        color: Some(LANES[0]),
    };
    let top = Rect::from_min_size(room.min, vec2(room.width(), m.u(2.1)));
    sheet::title(ui, cx, Id::new("draft sheet"), top, head);
    let body = Rect::from_min_max(
        pos2(14.0, top.bottom() + 6.0),
        pos2(846.0, room.bottom() - 16.0),
    );
    let texts = [
        ("COMP", "Both stay. You swipe who plays when."),
        ("MIX", "Both at once, as one sound"),
        ("ADD TO END", "One after the other"),
        ("REPLACE", "The new one instead"),
    ];
    for (k, (name, text)) in texts.into_iter().enumerate() {
        let size = vec2(0.5 * body.width(), 0.5 * body.height());
        let at = body.min + vec2((k % 2) as f32 * size.x, (k / 2) as f32 * size.y);
        let r = Rect::from_min_size(at, size).shrink(5.0);
        gear::glass(&painter, cx, r, m.u(0.25));
        gear::key_cap(&painter, cx, r.shrink(m.u(0.06)), None, false);
        let screen = Rect::from_min_max(
            r.min + vec2(18.0, 18.0),
            pos2(r.right() - 18.0, r.bottom() - 92.0),
        );
        gear::glass(&painter, cx, screen, m.u(0.2));
        let inner = screen.shrink(12.0);
        let bars = |r: Rect, lane: usize, from: f32, to: f32, tone: Color32| {
            let n = (r.width() / 5.0) as usize;
            for i in 0..n {
                let t = (i as f32 + 0.5) / n as f32;
                let v = level(lane, from + t * (to - from));
                let bar = Rect::from_center_size(
                    pos2(r.left() + t * r.width(), r.center().y),
                    vec2(3.0, (r.height() * v).max(2.0)),
                );
                painter.rect_filled(bar, 0.0, tone);
            }
        };
        let (left, right) = inner.split_left_right_at_fraction(0.5);
        match k {
            0 => {
                let (up, down) = inner.split_top_bottom_at_fraction(0.5);
                let off = Color32::from_gray(66);
                for (lane, r) in [
                    (0, up.shrink2(vec2(0.0, 3.0))),
                    (1, down.shrink2(vec2(0.0, 3.0))),
                ] {
                    for q in 0..4 {
                        let w = r.width() / 4.0;
                        let part = Rect::from_min_size(
                            r.min + vec2(w * q as f32, 0.0),
                            vec2(w, r.height()),
                        );
                        let on = (q % 2 == 1) == (lane == 1);
                        if on {
                            painter.rect_filled(
                                part.shrink2(vec2(1.0, 0.0)),
                                4.0,
                                LANES[lane].gamma_multiply(0.25),
                            );
                        }
                        let t = q as f32 / 4.0;
                        bars(
                            part.shrink2(vec2(2.0, 2.0)),
                            lane,
                            t,
                            t + 0.25,
                            if on { LANES[lane] } else { off },
                        );
                    }
                }
            }
            1 => {
                bars(inner, 1, 0.0, 1.0, LANES[1]);
                bars(inner, 0, 0.0, 1.0, LANES[0].gamma_multiply(0.85));
            }
            2 => {
                bars(left.with_max_x(left.right() - 3.0), 0, 0.0, 1.0, LANES[0]);
                bars(right.with_min_x(right.left() + 3.0), 1, 0.0, 1.0, LANES[1]);
            }
            _ => bars(inner, 1, 0.0, 1.0, LANES[1]),
        }
        let word = Rect::from_min_size(pos2(r.left(), r.bottom() - 84.0), vec2(r.width(), 34.0));
        gear::label(
            &painter,
            cx,
            word,
            Align2::CENTER_CENTER,
            name,
            11,
            gear::ink(cx, 0.95),
        );
        let small = word.translate(vec2(0.0, 32.0)).shrink2(vec2(8.0, 0.0));
        gear::label(
            &painter,
            cx,
            small,
            Align2::CENTER_CENTER,
            text,
            8,
            gear::ink(cx, 0.6),
        );
    }
}

fn draw(rig: &mut Rig, scene: Scene, name: &str) {
    let size = rig.screen;
    let mut canvas = Canvas::new(size.x as usize, size.y as usize);
    rig.ctx = egui::Context::default();
    crate::fonts::install(&rig.ctx);
    crate::fonts::apply(&rig.ctx, rig.app.settings.font);
    for last in [false, false, false, true] {
        rig.time += 0.1;
        let input = egui::RawInput {
            screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, size)),
            time: Some(rig.time),
            ..Default::default()
        };
        let (app, rec) = (&mut rig.app, &rig.rec);
        let out = rig.ctx.run(input, |ctx| {
            app.frame(
                ctx,
                |_, _| Some(Box::new(rec.clone()) as Box<dyn AudioSink>),
            );
            let m = crate::metrics::Metrics::new(ctx, app.settings.ui_scale);
            let cx = UiCtx {
                theme: &app.theme,
                m: &m,
            };
            egui::Area::new(Id::new("draft"))
                .order(egui::Order::Foreground)
                .fixed_pos(egui::Pos2::ZERO)
                .show(ctx, |ui| {
                    ui.set_clip_rect(ctx.content_rect());
                    match scene {
                        Scene::Ask => ask(ui, &cx),
                        Scene::Flip => {
                            lanes(ui, &cx, scene);
                            lower(ui, &cx, None, false);
                        }
                        Scene::Comp(n) => {
                            lanes(ui, &cx, scene);
                            lower(ui, &cx, Some(n), false);
                        }
                        Scene::Slice => {
                            focus(ui, &cx);
                            lower(ui, &cx, None, true);
                        }
                    }
                });
        });
        canvas.textures(&out);
        if last {
            canvas.paint(&rig.ctx, out);
        }
    }
    println!("wrote {}", canvas.save(name).display());
}

#[test]
fn comp_is_drawn_for_the_owner() {
    let mut rig = audio(5, "draft_comp_base");
    draw(&mut rig, Scene::Ask, "draft_comp_ask");
    draw(&mut rig, Scene::Flip, "draft_comp_flip");
    draw(&mut rig, Scene::Comp(2), "draft_comp_two");
    draw(&mut rig, Scene::Comp(3), "draft_comp_three");
    // The seventh slice: from 2.54 to 3.04 of the bar's beats.
    let (from, to) = (
        (CUTS[5] - X.0) / (X.1 - X.0) * 4.0,
        (CUTS[6] - X.0) / (X.1 - X.0) * 4.0,
    );
    let beat_w = SHARE * (X.1 - X.0) / (to - from);
    let editor = &mut rig.app.slots.audio_editor.editor;
    let view = crate::ui::automation::geom::View {
        left: f64::from(from - 0.5 * (1.0 - SHARE) * (X.1 - X.0) / beat_w),
        beat_w,
        ..editor.view_of()
    };
    editor.set_view((1, 0, 1), view);
    draw(&mut rig, Scene::Slice, "draft_flip_slice");
}
