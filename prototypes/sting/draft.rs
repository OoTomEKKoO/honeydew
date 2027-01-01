//! Drawings of a simpler Sting for the owner (31.12.), with the app's own parts. Not part of the app: to draw them again,
//! export `die` of `wavetable_osc` as `draft_die` from `src/panels/mod.rs`, add
//! `#[path = "../../prototypes/sting/draft.rs"] mod sting_draft;` to `src/ui/snapshot.rs` and run
//! `the_new_sting_is_drawn`.
use super::*;
use crate::ui::UiCtx;
use crate::ui::widgets::{Control, gear, pick};
use egui::{Align2, Id, Painter, Ui};

const W: f32 = CARD_WIDTH_U;
/// Where a page begins under the module's name, and how high the card is.
const TOP: f32 = 1.65;
const BLOCK: f32 = crate::panels::BLOCK;
const KNOBS: f32 = 2.95;

struct Pen<'a> {
    cx: &'a UiCtx<'a>,
    o: egui::Pos2,
    color: Color32,
}

/// A step: the row it stands in, how strong its accent is, slide, held on, hits.
#[derive(Clone, Copy)]
struct Step(Option<i32>, f32, bool, bool, u8);
const N: Step = Step(None, 0.0, false, false, 1);
const LINE: [Step; 16] = [
    Step(Some(0), 1.0, false, false, 1),
    Step(Some(0), 0.0, false, false, 1),
    Step(Some(7), 0.0, true, false, 1),
    Step(Some(4), 0.0, false, false, 1),
    N,
    Step(Some(2), 0.5, false, false, 1),
    Step(Some(0), 1.0, false, false, 1),
    Step(Some(6), 0.0, true, false, 1),
    Step(Some(7), 0.0, false, true, 1),
    Step(Some(7), 0.0, false, false, 1),
    N,
    Step(Some(0), 1.0, false, false, 1),
    Step(Some(2), 0.0, true, false, 1),
    Step(Some(3), 0.0, false, false, 1),
    Step(Some(0), 0.5, false, false, 1),
    Step(Some(7), 1.0, false, false, 3),
];
const NOTES: [&str; 9] = ["D", "E", "F", "G", "A", "A#", "C", "D", "E"];

impl Pen<'_> {
    fn u(&self, v: f32) -> f32 {
        self.cx.m.u(v)
    }
    fn at(&self, x: f32, y: f32, w: f32, h: f32) -> Rect {
        Rect::from_min_size(
            self.o + vec2(self.u(x), self.u(y)),
            vec2(self.u(w), self.u(h)),
        )
    }
    fn rail(&self, ui: &mut Ui, r: Rect, names: &[&str], on: usize, weights: Option<&[f32]>) {
        let keys: Vec<_> = names
            .iter()
            .enumerate()
            .map(|(k, n)| {
                let mut key = gear::Key::new(n, (k == on).then_some(self.color));
                key.weight = weights.map_or(1.0, |w| w[k]);
                key
            })
            .collect();
        gear::rail(
            ui,
            self.cx,
            Id::new((names[0], r.top() as i32, r.left() as i32)),
            r,
            &keys,
        );
    }
    fn knob(&self, p: &Painter, r: Rect, name: &str, v: f32) {
        self.knob_in(p, r, name, v, self.color);
    }
    fn knob_in(&self, p: &Painter, r: Rect, name: &str, v: f32, color: Color32) {
        let bipolar = false;
        let mut c = Control::new(
            Id::new((name, r.left() as i32, r.top() as i32)),
            r,
            name,
            color,
            0.0,
        );
        c.bipolar = bipolar;
        let (up, low) = (
            r.with_max_y(r.top() + self.u(0.62)),
            r.with_min_y(r.top() + self.u(0.62)),
        );
        gear::label(
            p,
            self.cx,
            up,
            Align2::CENTER_CENTER,
            name,
            9,
            gear::engraved(self.cx, 0.8),
        );
        gear::knob_face(
            p,
            self.cx,
            low.center(),
            self.u(2.05).min(r.width()),
            v,
            &c,
            true,
        );
    }
    fn list(&self, p: &Painter, r: Rect, cap: &str, value: &str) {
        pick::paint(p, self.cx, r, (cap, value), Some(self.color), false);
    }
    fn window(&self, p: &Painter, r: Rect) -> Rect {
        let hole = gear::sunk_hole(self.cx, r);
        p.rect_filled(hole, self.u(0.22), gear::shade(self.cx, -0.44));
        gear::sunk_rim(p, self.cx, r, self.u(0.22));
        hole
    }
    fn field(&self, p: &Painter, r: Rect, name: &str, value: &str) {
        gear::glass(p, self.cx, r, self.cx.m.t() * 3.0);
        let r = r.shrink2(vec2(self.u(0.22), 0.0));
        gear::label(
            p,
            self.cx,
            r,
            Align2::LEFT_CENTER,
            name,
            8,
            gear::ink(self.cx, 0.55),
        );
        gear::label(
            p,
            self.cx,
            r,
            Align2::RIGHT_CENTER,
            value,
            11,
            gear::ink(self.cx, 1.0),
        );
    }

    /// The steps with their notes; `small` without the names of the notes.
    fn steps(&self, p: &Painter, r: Rect, small: bool, playing: Option<usize>) {
        let hole = self.window(p, r);
        let cx = self.cx;
        let keys = if small { 0.0 } else { self.u(1.15) };
        let inner = hole.shrink(self.u(0.1));
        let field = inner.with_min_x(inner.left() + keys);
        let rows = if small { 8 } else { 9 };
        let (w, h) = (field.width() / 16.0, field.height() / rows as f32);
        let glass = gear::shade(cx, -0.44);
        let y = |row: i32| field.bottom() - h * (row as f32 + 1.0);
        for s in 0..16 {
            for row in 0..rows {
                let cell =
                    Rect::from_min_size(pos2(field.left() + w * s as f32, y(row)), vec2(w, h));
                let bright = if (s / 4) % 2 == 0 { 0.10 } else { 0.15 };
                let root = if row % 7 == 0 { 0.05 } else { 0.0 };
                p.rect_filled(
                    cell.shrink(cx.m.t() * 0.6),
                    self.u(0.08),
                    gear::mix(glass, Color32::WHITE, bright + root),
                );
            }
        }
        if !small {
            for (row, n) in NOTES.iter().enumerate() {
                let at = Rect::from_min_size(pos2(inner.left(), y(row as i32)), vec2(keys, h));
                let root = row % 7 == 0;
                let ink = if root { self.color } else { gear::ink(cx, 0.6) };
                gear::label(p, cx, at, Align2::CENTER_CENTER, n, 9, ink);
            }
        }
        // Slides first, under the notes.
        let mid = |s: usize, row: i32| pos2(field.left() + w * (s as f32 + 0.5), y(row) + h * 0.5);
        for (s, step) in LINE.iter().enumerate() {
            if let (Some(a), true, Some(Some(b))) = (step.0, step.2, LINE.get(s + 1).map(|n| n.0)) {
                let (a, b) = (mid(s, a), mid(s + 1, b));
                let line: Vec<_> = (0..=20)
                    .map(|i| {
                        let t = i as f32 / 20.0;
                        let e = t * t * (3.0 - 2.0 * t);
                        pos2(a.x + (b.x - a.x) * t, a.y + (b.y - a.y) * e)
                    })
                    .collect();
                p.add(egui::Shape::line(
                    line,
                    egui::Stroke::new(self.u(0.16), gear::mix(glass, self.color, 0.75)),
                ));
            }
        }
        for (s, step) in LINE.iter().enumerate() {
            let Some(row) = step.0 else { continue };
            let fill = gear::mix(
                gear::mix(glass, self.color, 0.55),
                gear::mix(self.color, Color32::WHITE, 0.06),
                step.1,
            );
            let left = field.left() + w * s as f32;
            let whole = Rect::from_min_size(pos2(left, y(row)), vec2(w, h)).shrink(cx.m.t() * 0.6);
            let whole = if step.3 {
                whole.with_max_x(whole.right() + cx.m.t() * 1.4)
            } else {
                whole
            };
            let n = f32::from(step.4);
            for k in 0..step.4 {
                let part = whole.width() / n;
                let r = Rect::from_min_size(
                    pos2(whole.left() + part * f32::from(k), whole.top()),
                    vec2(part - if n > 1.0 { cx.m.t() } else { 0.0 }, whole.height()),
                );
                gear::hit(p, cx, r, self.u(0.08), fill);
            }
        }
        if let Some(s) = playing {
            let column = Rect::from_min_size(
                pos2(field.left() + w * s as f32, field.top()),
                vec2(w, field.height()),
            );
            p.rect_filled(column, self.u(0.08), Color32::from_white_alpha(22));
        }
    }

    /// The bars of one lane, as VALUES in the drum editor.
    fn accents(&self, p: &Painter, r: Rect) {
        let hole = self.window(p, r);
        let cx = self.cx;
        let inner = hole.shrink(self.u(0.1));
        let field = inner.with_min_x(inner.left() + self.u(1.15));
        let glass = gear::shade(cx, -0.44);
        let w = field.width() / 16.0;
        for (row, word) in ["100", "50", "0"].iter().enumerate() {
            let y = field.top() + self.u(0.3) + (field.height() - self.u(0.6)) * row as f32 / 2.0;
            let at = Rect::from_center_size(
                pos2(inner.left() + self.u(0.55), y),
                vec2(self.u(1.0), self.u(0.6)),
            );
            gear::label(
                p,
                cx,
                at,
                Align2::CENTER_CENTER,
                word,
                9,
                gear::ink(cx, 0.6),
            );
        }
        for (s, step) in LINE.iter().enumerate() {
            let column = Rect::from_min_size(
                pos2(field.left() + w * s as f32, field.top()),
                vec2(w, field.height()),
            )
            .shrink2(vec2(self.u(0.07), 0.0));
            let bright = if (s / 4) % 2 == 0 { 0.10 } else { 0.15 };
            p.rect_filled(
                column,
                self.u(0.08),
                gear::mix(
                    glass,
                    Color32::WHITE,
                    if step.0.is_some() { bright } else { 0.03 },
                ),
            );
            if step.0.is_none() {
                continue;
            }
            let top = column.bottom() - (column.height() * step.1).max(self.u(0.16));
            let fill = gear::mix(
                gear::mix(glass, self.color, 0.55),
                gear::mix(self.color, Color32::WHITE, 0.06),
                step.1,
            );
            gear::hit(p, cx, column.with_min_y(top), self.u(0.08), fill);
            let cap = Rect::from_min_size(
                pos2(column.left(), top - self.u(0.05)),
                vec2(column.width(), self.u(0.18)),
            );
            gear::cap(p, cx, cap);
        }
    }

    fn tabs(&self, ui: &mut Ui, y: f32, on: usize) {
        self.rail(
            ui,
            self.at(0.15, y, 10.6, 1.45),
            &["SEQ", "DICE", "SOUND", "FX"],
            on,
            Some(&[1.0, 1.0, 1.25, 0.9]),
        );
        self.rail(
            ui,
            self.at(10.9, y, W - 11.05, 1.45),
            &["A", "B", "C", "D"],
            0,
            None,
        );
    }

    fn seq(&self, ui: &mut Ui, y: f32, h: f32, lane: usize) {
        let p = ui.painter().clone();
        let steps = self.at(0.15, y, W - 0.3, h - 3.1);
        if lane == 1 {
            self.accents(&p, steps);
        } else {
            self.steps(&p, steps, false, Some(5));
        }
        self.rail(
            ui,
            self.at(0.15, y + h - 2.98, W - 0.3, 1.45),
            &["NOTE", "ACCENT", "SLIDE", "HOLD", "ROLL"],
            lane,
            None,
        );
        let mut x = 0.15;
        for (name, value, w) in [
            ("SCALE", "Minor", 4.6),
            ("KEY", "D", 2.5),
            ("OCT", "0", 2.6),
            ("RATE", "1/16", 3.6),
            ("STEPS", "16", 3.0),
        ] {
            self.field(&p, self.at(x, y + h - 1.4, w, 1.3), name, value);
            x += w + 0.1;
        }
    }

    fn dice(&self, ui: &mut Ui, y: f32, with_steps: bool) {
        let p = ui.painter().clone();
        let mut y = y;
        if with_steps {
            self.steps(&p, self.at(0.15, y, W - 0.3, 3.5), true, None);
            y += 3.6;
        } else {
            y += 1.0;
        }
        let w = (W - 0.3) / 6.0;
        for (k, (name, v)) in [
            ("DENSITY", 0.7),
            ("JUMPS", 0.3),
            ("ACCENT", 0.45),
            ("SLIDE", 0.25),
            ("VARY", 0.1),
            ("SWING", 0.0),
        ]
        .iter()
        .enumerate()
        {
            self.knob(&p, self.at(0.15 + w * k as f32, y, w, KNOBS), name, *v);
        }
        y += KNOBS + 0.1;
        self.rail(
            ui,
            self.at(0.15, y, W - 0.3, 1.45),
            &["DICE", "MUTATE", "FILL", "LOCK"],
            9,
            None,
        );
        y += 1.55;
        self.chain(&p, y);
    }

    /// The chain: which pattern follows which.
    fn chain(&self, p: &Painter, y: f32) {
        let r = self.at(0.15, y, W - 0.3, 1.45);
        gear::trough(p, self.cx, r);
        let name = r.shrink2(vec2(self.u(0.3), 0.0));
        gear::label(
            p,
            self.cx,
            name,
            Align2::LEFT_CENTER,
            "CHAIN",
            8,
            gear::ink(self.cx, 0.55),
        );
        for (k, n) in ["A", "A", "B", "A", "C", "FILL", "+"].iter().enumerate() {
            let cell = self.at(2.5 + 2.0 * k as f32, y + 0.15, 1.86, 1.15);
            if *n == "+" {
                gear::label(
                    p,
                    self.cx,
                    cell,
                    Align2::CENTER_CENTER,
                    n,
                    12,
                    gear::ink(self.cx, 0.6),
                );
            } else {
                gear::hit(
                    p,
                    self.cx,
                    cell,
                    self.u(0.14),
                    gear::mix(
                        gear::shade(self.cx, -0.44),
                        self.color,
                        if k == 2 { 0.95 } else { 0.5 },
                    ),
                );
                gear::label(
                    p,
                    self.cx,
                    cell,
                    Align2::CENTER_CENTER,
                    n,
                    10,
                    Color32::WHITE,
                );
            }
        }
    }

    fn sound(&self, ui: &mut Ui, y: f32) {
        use honeydew_audio::fm_tables as f;
        let p = ui.painter().clone();
        let side = 1.35;
        for (x, up) in [(0.15, true), (W - 0.15 - side, false)] {
            for k in 0..2 {
                let r = self.at(x, y + 1.95 * k as f32, side, 1.85);
                gear::glass(&p, self.cx, r, self.u(0.18));
                gear::key_cap(&p, self.cx, r.shrink(self.u(0.05)), None, false);
                let ink = gear::key_ink(self.cx, None, 0.8);
                match (k, up) {
                    (0, true) => crate::panels::draft_die(&p, self.cx, r.center(), ink, self.color),
                    (1, _) => crate::panels::arrow(
                        &p,
                        self.cx,
                        r.center(),
                        if up { -1.0 } else { 1.0 },
                        ink,
                    ),
                    _ => gear::label(&p, self.cx, r, Align2::CENTER_CENTER, "ENV", 8, ink),
                }
            }
        }
        let r = self.at(0.15 + side + 0.15, y, W - 0.6 - 2.0 * side, 3.8);
        let hole = self.window(&p, r);
        let table = f::table(*f::OFFERED.iter().find(|&&n| f::name(n) == "Growl").unwrap());
        let wave = |pos: f32| {
            let pair = table.pair(0, pos.clamp(0.0, 1.0));
            (0..256)
                .map(|i| pair.read((i as u32) << 24))
                .collect::<Vec<f32>>()
        };
        let clip = p.with_clip_rect(hole);
        crate::panels::table_drive(
            &clip,
            self.cx,
            hole.with_min_y(hole.top() + self.u(0.9)),
            &wave,
            0.35,
            self.color,
        );
        let row = Rect::from_min_size(
            hole.min + vec2(self.u(0.25), 0.0),
            vec2(hole.width() - self.u(0.5), self.u(1.0)),
        );
        gear::label(
            &p,
            self.cx,
            row,
            Align2::LEFT_CENTER,
            "Growl",
            10,
            gear::ink(self.cx, 1.0),
        );
        let list = 2.35;
        let w = (W - 0.3 - list) / 6.0;
        for (row, (cap, value, knobs)) in [
            (
                "FILTER",
                "LP 24",
                [
                    ("CUTOFF", 0.55),
                    ("RESO", 0.8),
                    ("ENV", 0.6),
                    ("DECAY", 0.4),
                    ("ATTACK", 0.0),
                    ("ACCENT", 0.7),
                ],
            ),
            (
                "DRIVE",
                "Tube",
                [
                    ("DRIVE", 0.35),
                    ("BITE", 0.3),
                    ("SUB", 0.2),
                    ("THICK", 0.0),
                    ("GLIDE", 0.5),
                    ("WAVE", 0.35),
                ],
            ),
        ]
        .iter()
        .enumerate()
        {
            let y = y + 3.95 + (KNOBS + 0.02) * row as f32;
            self.list(&p, self.at(0.25, y + 0.72, list - 0.25, 1.85), cap, value);
            for (k, (name, v)) in knobs.iter().enumerate() {
                self.knob(
                    &p,
                    self.at(0.15 + list + w * k as f32, y, w, KNOBS),
                    name,
                    *v,
                );
            }
        }
    }

    fn fx(&self, ui: &mut Ui, y: f32) {
        self.places(
            ui,
            y,
            &[
                (
                    "FX 1",
                    "Comb",
                    [("TUNE", 0.5), ("RING", 0.7), ("ACCENT", 0.4), ("MIX", 0.45)],
                ),
                (
                    "FX 2",
                    "Ensemble",
                    [("RATE", 0.3), ("DEPTH", 0.6), ("ACCENT", 0.0), ("MIX", 0.5)],
                ),
                (
                    "FX 3",
                    "Accent Echo",
                    [
                        ("TIME", 0.4),
                        ("REPEAT", 0.55),
                        ("ACCENT", 1.0),
                        ("MIX", 0.35),
                    ],
                ),
            ],
        );
    }

    fn places(&self, ui: &mut Ui, y: f32, rows: &[(&str, &str, [(&str, f32); 4])]) {
        let p = ui.painter().clone();
        let list = 4.3;
        let w = (W - 0.3 - list) / 4.0;
        for (row, (cap, value, knobs)) in rows.iter().enumerate() {
            let y = y + 0.1 + 3.25 * row as f32;
            self.list(&p, self.at(0.25, y + 0.72, list - 0.45, 1.85), cap, value);
            for (k, (name, v)) in knobs.iter().enumerate() {
                self.knob(
                    &p,
                    self.at(0.15 + list + w * k as f32, y, w, KNOBS),
                    name,
                    *v,
                );
            }
        }
    }

    /// Where the filter stands and how far an accent opens it: the finger drags the point, by ear.
    fn pad(&self, p: &Painter, r: Rect) {
        let cx = self.cx;
        let hole = self.window(p, r);
        let glass = gear::shade(cx, -0.44);
        let p = &p.with_clip_rect(hole);
        let curve = |cutoff: f32, reso: f32| -> Vec<egui::Pos2> {
            (0..=160)
                .map(|i| {
                    let t = i as f32 / 160.0;
                    // Ten octaves across, a ladder of four poles.
                    let x = ((t - cutoff) * 10.0).exp2();
                    let a = 4.0 * x.atan();
                    let m = (1.0 + x * x).powi(2);
                    let h = ((m * a.cos() + reso).powi(2) + (m * a.sin()).powi(2)).sqrt();
                    let db = 20.0 * ((1.0 + reso * 0.5) / h).log10();
                    let y = hole.top() + hole.height() * (0.46 - db / 52.0);
                    pos2(hole.left() + hole.width() * t, y)
                })
                .collect()
        };
        for (cutoff, bright) in [(0.80, 0.30), (0.68, 0.48)] {
            let line = egui::Stroke::new(self.u(0.09), gear::mix(glass, self.color, bright));
            p.add(egui::Shape::line(curve(cutoff, 3.2), line));
        }
        let now = curve(0.52, 3.2);
        for pair in now.windows(2) {
            let under = [
                pair[0],
                pair[1],
                pos2(pair[1].x, hole.bottom()),
                pos2(pair[0].x, hole.bottom()),
            ];
            p.add(egui::Shape::convex_polygon(
                under.to_vec(),
                gear::mix(glass, self.color, 0.22),
                egui::Stroke::NONE,
            ));
        }
        p.add(egui::Shape::line(
            now.clone(),
            egui::Stroke::new(self.u(0.14), self.color),
        ));
        let top = now.iter().min_by(|a, b| a.y.total_cmp(&b.y)).unwrap();
        p.circle_filled(*top, self.u(0.34), Color32::WHITE);
        p.circle_filled(*top, self.u(0.2), self.color);
        let row = hole
            .with_max_y(hole.top() + self.u(0.9))
            .shrink2(vec2(self.u(0.25), 0.0));
        gear::label(
            p,
            cx,
            row,
            Align2::LEFT_CENTER,
            "Low Pass 24    Ladder",
            10,
            gear::ink(cx, 1.0),
        );
        gear::label(
            p,
            cx,
            row,
            Align2::RIGHT_CENTER,
            "ACCENT",
            8,
            gear::ink(cx, 0.55),
        );
    }

    fn die(&self, p: &Painter, r: Rect) {
        gear::glass(p, self.cx, r, self.u(0.18));
        gear::key_cap(p, self.cx, r.shrink(self.u(0.05)), None, false);
        let ink = gear::key_ink(self.cx, None, 0.8);
        crate::panels::draft_die(p, self.cx, r.center(), ink, self.color);
    }

    fn row(&self, p: &Painter, x: f32, y: f32, w: f32, knobs: &[(&str, f32)]) {
        for (k, (name, v)) in knobs.iter().enumerate() {
            self.knob(p, self.at(x + w * k as f32, y, w, KNOBS), name, *v);
        }
    }

    fn seq_two(&self, ui: &mut Ui, y: f32, h: f32, lane: usize) {
        self.seq(ui, y, h, lane);
        // The lanes make room for the die: it throws only the lane that is up.
        let p = ui.painter().clone();
        let r = self.at(0.15, y + h - 2.98, W - 0.3, 1.45);
        p.rect_filled(r.expand(self.u(0.07)), 0.0, gear::shade(self.cx, 0.0));
        let names = ["RHYTHM", "NOTE", "ACCENT", "SLIDE", "ROLL"];
        let keys = self.at(0.15, y + h - 2.98, W - 2.35, 1.45);
        self.rail(
            ui,
            keys,
            &names,
            lane + 1,
            Some(&[1.2, 0.9, 1.1, 0.9, 0.85]),
        );
        self.die(&p, self.at(W - 2.05, y + h - 2.98, 1.9, 1.45));
    }

    fn dice_two(&self, ui: &mut Ui, y: f32) {
        let p = ui.painter().clone();
        self.steps(&p, self.at(0.15, y, W - 0.3, 2.15), true, None);
        let list = 3.3;
        self.list(
            &p,
            self.at(0.25, y + 2.97, list - 0.35, 1.85),
            "ENGINE",
            "Acid",
        );
        let w = (W - 0.3 - list) / 5.0;
        let knobs = [
            ("WILD", 0.25),
            ("DENSITY", 0.7),
            ("RANGE", 0.4),
            ("ACCENT", 0.45),
            ("SLIDE", 0.25),
        ];
        self.row(&p, 0.15 + list, y + 2.25, w, &knobs);
        // What the die may change: lit is thrown, dark stays.
        let y = y + 5.25;
        let r = self.at(0.15, y, 2.4, 1.45);
        gear::label(
            &p,
            self.cx,
            r,
            Align2::CENTER_CENTER,
            "CHANGE",
            9,
            gear::engraved(self.cx, 0.8),
        );
        let keys: Vec<_> = [
            ("RHYTHM", true),
            ("NOTE", false),
            ("ACCENT", false),
            ("SLIDE", false),
            ("ROLL", false),
        ]
        .iter()
        .map(|&(n, on)| gear::Key::new(n, on.then_some(self.color)))
        .collect();
        gear::rail(
            ui,
            self.cx,
            Id::new("change"),
            self.at(2.6, y, W - 2.75, 1.45),
            &keys,
        );
        self.rail(
            ui,
            self.at(0.15, y + 1.55, W - 0.3, 1.45),
            &["DICE", "VARIATION", "FILL", "BACK"],
            9,
            None,
        );
        self.chain(&p, y + 3.1);
    }

    fn sound_two(&self, ui: &mut Ui, y: f32) {
        let p = ui.painter().clone();
        self.pad(&p, self.at(0.15, y, W - 0.3, 3.8));
        let w = (W - 0.3) / 6.0;
        let knobs = [
            ("CUTOFF", 0.52),
            ("RESO", 0.8),
            ("ENV", 0.6),
            ("DECAY", 0.4),
            ("ACCENT", 0.7),
            ("BITE", 0.3),
        ];
        self.row(&p, 0.15, y + 3.95, w, &knobs);
        let (y, list) = (y + 3.95 + KNOBS + 0.02, 2.9);
        let w = (W - 0.3 - 2.0 * list) / 5.0;
        self.list(
            &p,
            self.at(0.25, y + 0.72, list - 0.2, 1.85),
            "WAVE",
            "Acid",
        );
        self.row(
            &p,
            0.15 + list,
            y,
            w,
            &[
                ("SHAPE", 0.0),
                ("SUB", 0.2),
                ("THICK", 0.15),
                ("GLIDE", 0.5),
            ],
        );
        let x = 0.15 + list + 4.0 * w;
        self.list(
            &p,
            self.at(x + 0.1, y + 0.72, list - 0.2, 1.85),
            "DRIVE",
            "Tube",
        );
        self.row(&p, x + list, y, w, &[("DRIVE", 0.35)]);
    }

    fn fx_two(&self, ui: &mut Ui, y: f32) {
        self.places(
            ui,
            y,
            &[
                (
                    "STRING",
                    "Steel",
                    [
                        ("RING", 0.5),
                        ("BRIGHT", 0.6),
                        ("ACCENT", 0.7),
                        ("MIX", 0.6),
                    ],
                ),
                (
                    "FX 1",
                    "Ensemble",
                    [("RATE", 0.3), ("DEPTH", 0.6), ("ACCENT", 0.0), ("MIX", 0.5)],
                ),
                (
                    "FX 2",
                    "Accent Echo",
                    [
                        ("TIME", 0.4),
                        ("REPEAT", 0.55),
                        ("ACCENT", 1.0),
                        ("MIX", 0.35),
                    ],
                ),
            ],
        );
    }

    /// A knob with where an accent takes it: the app's own ring of a modulation.
    fn knob_hot(&self, p: &Painter, r: Rect, name: &str, (v, to): (f32, f32), hot: Color32) {
        let id = Id::new((name, r.left() as i32, r.top() as i32));
        let mut c = Control::new(id, r, name, self.color, 0.0);
        c.bipolar = false;
        if v != to {
            c.modulation = Some(crate::ui::widgets::Modulation {
                amount: to - v,
                color: hot,
                now: None,
                bipolar: false,
            });
        }
        let up = r.with_max_y(r.top() + self.u(0.62));
        let low = r.with_min_y(r.top() + self.u(0.62));
        let ink = if v != to {
            hot
        } else {
            gear::engraved(self.cx, 0.8)
        };
        gear::label(p, self.cx, up, Align2::CENTER_CENTER, name, 9, ink);
        gear::knob_face(
            p,
            self.cx,
            low.center(),
            self.u(2.05).min(r.width()),
            v,
            &c,
            true,
        );
    }

    /// The steps as one row: how high is how strong its accent is.
    fn strip(&self, p: &Painter, r: Rect, hot: Color32) {
        let cx = self.cx;
        let inner = self.window(p, r).shrink(self.u(0.12));
        let glass = gear::shade(cx, -0.44);
        let w = inner.width() / 16.0;
        for (s, step) in LINE.iter().enumerate() {
            let at = pos2(inner.left() + w * s as f32, inner.top());
            let column =
                Rect::from_min_size(at, vec2(w, inner.height())).shrink2(vec2(self.u(0.05), 0.0));
            let bright = if (s / 4) % 2 == 0 { 0.10 } else { 0.15 };
            let bright = if step.0.is_some() { bright } else { 0.03 };
            p.rect_filled(
                column,
                self.u(0.08),
                gear::mix(glass, Color32::WHITE, bright),
            );
            if step.0.is_none() {
                continue;
            }
            let low = column.with_min_y(column.bottom() - self.u(0.4));
            if step.1 > 0.0 {
                let bar = column.with_min_y(column.bottom() - column.height() * step.1);
                gear::hit(
                    p,
                    cx,
                    bar,
                    self.u(0.08),
                    gear::mix(glass, hot, 0.55 + 0.35 * step.1),
                );
            } else {
                gear::hit(p, cx, low, self.u(0.08), gear::mix(glass, self.color, 0.6));
            }
        }
    }

    /// The third round: two sounds in one, the accent goes from the one to the other.
    fn two_sounds(
        &self,
        ui: &mut Ui,
        y: f32,
        on: usize,
        rows: &[(&str, &str, &[(&str, f32, f32)])],
    ) {
        let p = ui.painter().clone();
        let hot = gear::tint(self.cx, crate::theme::Tint::Orange);
        self.strip(&p, self.at(0.15, y, W - 0.3, 2.2), hot);
        let keys: Vec<_> = ["NORMAL", "ACCENT"]
            .iter()
            .enumerate()
            .map(|(k, n)| gear::Key::new(n, (k == on).then_some([self.color, hot][k])))
            .collect();
        gear::rail(
            ui,
            self.cx,
            Id::new("which"),
            self.at(0.15, y + 2.32, W - 2.35, 1.45),
            &keys,
        );
        self.die(&p, self.at(W - 2.05, y + 2.32, 1.9, 1.45));
        let list = 2.9;
        for (row, (cap, value, knobs)) in rows.iter().enumerate() {
            let y = y + 3.87 + (KNOBS + 0.02) * row as f32;
            self.list(&p, self.at(0.25, y + 0.72, list - 0.2, 1.85), cap, value);
            let w = (W - 0.3 - list) / knobs.len() as f32;
            for (k, &(name, v, to)) in knobs.iter().enumerate() {
                let r = self.at(0.15 + list + w * k as f32, y, w, KNOBS);
                self.knob_hot(&p, r, name, (v, to), hot);
            }
        }
    }

    /// The last round: the second one's pages with the sound of the first, nothing new on top.
    fn seq_last(&self, ui: &mut Ui, y: f32, h: f32, lane: usize) {
        let p = ui.painter().clone();
        let steps = self.at(0.15, y, W - 0.3, h - 3.1);
        if lane == 2 {
            self.accents(&p, steps);
        } else {
            self.steps(&p, steps, false, Some(5));
        }
        let names = ["RHYTHM", "NOTE", "ACCENT", "SLIDE", "ROLL"];
        let keys = self.at(0.15, y + h - 2.98, W - 2.35, 1.45);
        self.rail(ui, keys, &names, lane, Some(&[1.2, 0.9, 1.1, 0.9, 0.85]));
        self.die(&p, self.at(W - 2.05, y + h - 2.98, 1.9, 1.45));
        let mut x = 0.15;
        for (name, value, w) in [
            ("SCALE", "Minor", 3.8),
            ("KEY", "D", 1.9),
            ("OCT", "0", 1.9),
            ("RATE", "1/16", 3.1),
            ("STEPS", "16", 2.6),
            ("SWING", "20", 2.9),
        ] {
            self.field(&p, self.at(x, y + h - 1.4, w, 1.3), name, value);
            x += w + 0.1;
        }
    }

    fn dice_last(&self, ui: &mut Ui, y: f32) {
        let p = ui.painter().clone();
        self.steps(&p, self.at(0.15, y, W - 0.3, 2.15), true, None);
        let list = 2.9;
        self.list(
            &p,
            self.at(0.25, y + 2.97, list - 0.2, 1.85),
            "ENGINE",
            "Acid",
        );
        let w = (W - 0.3 - list) / 6.0;
        let knobs = [
            ("WILD", 0.25),
            ("DENSITY", 0.7),
            ("RANGE", 0.4),
            ("ACCENT", 0.45),
            ("SLIDE", 0.25),
            ("VARY", 0.1),
        ];
        self.row(&p, 0.15 + list, y + 2.25, w, &knobs);
        let y = y + 5.25;
        let r = self.at(0.15, y, 2.4, 1.45);
        gear::label(
            &p,
            self.cx,
            r,
            Align2::CENTER_CENTER,
            "CHANGE",
            9,
            gear::engraved(self.cx, 0.8),
        );
        let keys: Vec<_> = [
            ("RHYTHM", true),
            ("NOTE", false),
            ("ACCENT", false),
            ("SLIDE", false),
            ("ROLL", false),
        ]
        .iter()
        .map(|&(n, on)| gear::Key::new(n, on.then_some(self.color)))
        .collect();
        gear::rail(
            ui,
            self.cx,
            Id::new("change"),
            self.at(2.6, y, W - 2.75, 1.45),
            &keys,
        );
        self.rail(
            ui,
            self.at(0.15, y + 1.55, W - 0.3, 1.45),
            &["DICE", "VARIATION", "FILL", "BACK"],
            9,
            None,
        );
        self.chain(&p, y + 3.1);
    }

    fn sound_last(&self, ui: &mut Ui, y: f32) {
        let p = ui.painter().clone();
        self.pad(&p, self.at(0.15, y, W - 0.3, 3.8));
        let knobs = [
            ("CUTOFF", 0.52),
            ("RESO", 0.8),
            ("ENV", 0.6),
            ("ATTACK", 0.0),
            ("DECAY", 0.4),
            ("ACCENT", 0.5),
            ("BITE", 0.3),
        ];
        self.row(&p, 0.15, y + 3.95, (W - 0.3) / 7.0, &knobs);
        let (y, list) = (y + 3.95 + KNOBS + 0.02, 2.9);
        let w = (W - 0.3 - 2.0 * list) / 5.0;
        self.list(
            &p,
            self.at(0.25, y + 0.72, list - 0.2, 1.85),
            "WAVE",
            "Acid",
        );
        self.row(
            &p,
            0.15 + list,
            y,
            w,
            &[
                ("SHAPE", 0.0),
                ("SUB", 0.2),
                ("THICK", 0.15),
                ("GLIDE", 0.5),
            ],
        );
        let x = 0.15 + list + 4.0 * w;
        self.list(
            &p,
            self.at(x + 0.1, y + 0.72, list - 0.2, 1.85),
            "DRIVE",
            "Tube",
        );
        self.row(&p, x + list, y, w, &[("DRIVE", 0.35)]);
    }

    /// The line turned over: what is heard in colour, what was written as a shade behind it.
    fn flipped(&self, p: &Painter, r: Rect) {
        let cx = self.cx;
        let field = self.window(p, r).shrink(self.u(0.12));
        let glass = gear::shade(cx, -0.44);
        let (w, h) = (field.width() / 16.0, field.height() / 8.0);
        let note = |s: usize, late: f32, row: i32, wide: f32| {
            let at = pos2(
                field.left() + w * (s as f32 + late),
                field.bottom() - h * (row as f32 + 1.0),
            );
            Rect::from_min_size(at, vec2(w * wide, h)).shrink(cx.m.t() * 0.5)
        };
        for s in 0..16 {
            let bright = if (s / 4) % 2 == 0 { 0.07 } else { 0.12 };
            let at = pos2(field.left() + w * s as f32, field.top());
            let column = Rect::from_min_size(at, vec2(w, field.height()));
            p.rect_filled(
                column.shrink(cx.m.t() * 0.6),
                self.u(0.08),
                gear::mix(glass, Color32::WHITE, bright),
            );
        }
        for (s, step) in LINE.iter().enumerate() {
            if let Some(row) = step.0 {
                p.rect_filled(
                    note(s, 0.0, row, 1.0),
                    self.u(0.06),
                    gear::mix(glass, Color32::WHITE, 0.3),
                );
            }
        }
        let late = [
            0.0, 0.38, -0.06, 0.3, 0.0, 0.4, 0.08, 0.34, 0.0, 0.34, -0.1, 0.38, 0.05, 0.3, 0.0, 0.2,
        ];
        let notes = [0, -1, 0, 7, 3, -1, 5, 0, -1, 1, 0, 0, 6, -1, 0, 5];
        for (s, &row) in notes.iter().enumerate() {
            if row < 0 {
                continue;
            }
            let loud = [1.0, 0.3, 0.6, 0.85][(s * 5 + 1) % 4];
            let fill = gear::mix(gear::mix(glass, self.color, 0.55), self.color, loud);
            gear::hit(p, cx, note(s, late[s], row, 0.8), self.u(0.06), fill);
        }
    }

    fn flip(&self, ui: &mut Ui, y: f32) {
        let p = ui.painter().clone();
        self.flipped(&p, self.at(0.15, y, W - 0.3, 2.3));
        let list = 4.0;
        let w = (W - 0.3 - 2.0 * list) / 4.0;
        let y1 = y + 2.35;
        self.list(
            &p,
            self.at(0.25, y1 + 0.72, list - 0.3, 1.85),
            "GROOVE",
            "Garage",
        );
        self.row(&p, 0.15 + list, y1, w, &[("MORPH", 0.5), ("DEPTH", 0.8)]);
        let x = 0.15 + list + 2.0 * w;
        self.list(
            &p,
            self.at(x + 0.1, y1 + 0.72, list - 0.3, 1.85),
            "PLAY",
            "Zigzag",
        );
        self.row(&p, x + list, y1, w, &[("LENGTH", 1.0), ("REPEAT", 0.0)]);
        let y2 = y1 + KNOBS + 0.02;
        let knobs = [
            ("RHYTHM", 0.3),
            ("NOTE", 0.0),
            ("ACCENT", 0.2),
            ("MIRROR", 1.0),
            ("SPREAD", 0.0),
            ("THIN", 0.15),
        ];
        self.row(&p, 0.15, y2, (W - 0.3) / 6.0, &knobs);
        let keys = self.at(0.15, y2 + KNOBS + 0.05, W - 0.3, 1.45);
        self.rail(ui, keys, &["FLIP", "ORIGINAL", "KEEP"], 9, None);
    }

    fn tabs_five(&self, ui: &mut Ui, y: f32, on: usize) {
        let keys = self.at(0.15, y, 11.9, 1.45);
        let names = ["SEQ", "DICE", "FLIP", "SOUND", "FX"];
        self.rail(ui, keys, &names, on, Some(&[0.9, 1.0, 0.95, 1.25, 0.75]));
        self.rail(
            ui,
            self.at(12.2, y, W - 12.35, 1.45),
            &["A", "B", "C", "D"],
            0,
            None,
        );
    }
}

fn card(name: &str, h: f32, theme: u32, draw: &dyn Fn(&Pen, &mut Ui)) {
    let u = Metrics::from_pixels_per_point(1.0, UI_SCALE_PERCENT).u_px();
    let (w, hh) = (
        (W * u + 2.0 * MARGIN) as usize,
        (h * u + 2.0 * MARGIN) as usize,
    );
    let mut rig = Offscreen::with_app_font();
    rig.ctx.set_pixels_per_point(1.0);
    rig.scale_percent = UI_SCALE_PERCENT;
    rig.theme_id = theme;
    rig.screen = Rect::from_min_size(pos2(0.0, 0.0), vec2(w as f32, hh as f32));
    let mut canvas = Canvas::new(w, hh);
    for _ in 0..3 {
        let out = rig.full_frame(Vec::new(), &mut |ui, cx| {
            let mut theme = cx.theme.clone();
            theme.options.roomy_menus = true;
            let cx = &UiCtx {
                theme: &theme,
                ..*cx
            };
            gear::set_look(&theme);
            let p = ui.painter().clone();
            let card = Rect::from_min_size(pos2(MARGIN, MARGIN), vec2(W * u, h * u));
            gear::plate(&p, cx, card, CARD_RADIUS);
            let color = gear::tint(cx, crate::theme::Tint::Red);
            let header = card.with_max_y(card.top() + 1.5 * u);
            p.rect_filled(header, CARD_RADIUS, color);
            gear::label(
                &p,
                cx,
                header,
                Align2::CENTER_CENTER,
                "STING",
                12,
                Color32::BLACK,
            );
            draw(
                &Pen {
                    cx,
                    o: card.min,
                    color,
                },
                ui,
            );
        });
        canvas.textures(&out);
        canvas = {
            let mut next = Canvas {
                px: Canvas::new(w, hh).px,
                ..canvas
            };
            next.paint(&rig.ctx, out);
            next
        };
    }
    println!("{}", canvas.save(name).display());
}

#[test]
fn the_new_sting_is_drawn() {
    let page = TOP + 1.6;
    let rest = BLOCK - page - 0.15;
    for (theme, end) in [(THEME_ID, ""), (LIGHT, "_light")] {
        card(&format!("sting_new_seq{end}"), BLOCK, theme, &|p, ui| {
            p.tabs(ui, TOP, 0);
            p.seq(ui, page, rest, 0);
        });
        card(&format!("sting_new_accent{end}"), BLOCK, theme, &|p, ui| {
            p.tabs(ui, TOP, 0);
            p.seq(ui, page, rest, 1);
        });
        card(&format!("sting_new_dice{end}"), BLOCK, theme, &|p, ui| {
            p.tabs(ui, TOP, 1);
            p.dice(ui, page, true);
        });
        card(&format!("sting_new_sound{end}"), BLOCK, theme, &|p, ui| {
            p.tabs(ui, TOP, 2);
            p.sound(ui, page);
        });
        card(&format!("sting_new_fx{end}"), BLOCK, theme, &|p, ui| {
            p.tabs(ui, TOP, 3);
            p.fx(ui, page);
        });
    }
    // The second round: no wavetable window, a die for each lane, engines, a struck string.
    for (theme, end) in [(THEME_ID, ""), (LIGHT, "_light")] {
        card(&format!("sting_two_seq{end}"), BLOCK, theme, &|p, ui| {
            p.tabs(ui, TOP, 0);
            p.seq_two(ui, page, rest, 0);
        });
        card(&format!("sting_two_dice{end}"), BLOCK, theme, &|p, ui| {
            p.tabs(ui, TOP, 1);
            p.dice_two(ui, page);
        });
        card(&format!("sting_two_sound{end}"), BLOCK, theme, &|p, ui| {
            p.tabs(ui, TOP, 2);
            p.sound_two(ui, page);
        });
        card(&format!("sting_two_fx{end}"), BLOCK, theme, &|p, ui| {
            p.tabs(ui, TOP, 3);
            p.fx_two(ui, page);
        });
    }
    // The third round.
    card("sting_three_sound", BLOCK, THEME_ID, &|p, ui| {
        p.tabs(ui, TOP, 2);
        let one = [
            ("SHAPE", 0.1, 0.85),
            ("CUTOFF", 0.45, 0.7),
            ("RESO", 0.4, 0.4),
            ("ENV", 0.5, 0.5),
            ("DECAY", 0.35, 0.6),
        ];
        let two = [
            ("DRIVE", 0.1, 0.45),
            ("SUB", 0.4, 0.1),
            ("THICK", 0.0, 0.6),
            ("LOOP", 0.0, 0.7),
            ("TUNE", 0.33, 0.33),
        ];
        p.two_sounds(
            ui,
            page,
            1,
            &[("WAVE", "Vowel", &one), ("DRIVE", "Tube", &two)],
        );
    });
    card("sting_three_fx", BLOCK, THEME_ID, &|p, ui| {
        p.tabs(ui, TOP, 3);
        let one = [
            ("RATE", 0.3, 0.3),
            ("DEPTH", 0.4, 0.8),
            ("COLOR", 0.5, 0.5),
            ("MIX", 0.2, 0.8),
        ];
        let two = [
            ("TIME", 0.4, 0.4),
            ("REPEAT", 0.55, 0.55),
            ("COLOR", 0.6, 0.6),
            ("MIX", 0.0, 0.5),
        ];
        p.two_sounds(
            ui,
            page,
            1,
            &[("FX 1", "Phaser", &one), ("FX 2", "Echo", &two)],
        );
    });
    // The last round.
    for (name, tab, lane) in [
        ("seq", 0, 1),
        ("accent", 0, 2),
        ("dice", 1, 0),
        ("sound", 2, 0),
        ("fx", 3, 0),
    ] {
        card(&format!("sting_last_{name}"), BLOCK, THEME_ID, &|p, ui| {
            p.tabs(ui, TOP, tab);
            match tab {
                0 => p.seq_last(ui, page, rest, lane),
                1 => p.dice_last(ui, page),
                2 => p.sound_last(ui, page),
                _ => p.fx(ui, page),
            }
        });
    }
    card("sting_flip", BLOCK, THEME_ID, &|p, ui| {
        p.tabs_five(ui, TOP, 2);
        p.flip(ui, page);
    });
    card("sting_flip_sound", BLOCK, THEME_ID, &|p, ui| {
        p.tabs_five(ui, TOP, 3);
        p.sound_last(ui, page);
    });
    // The other way: two blocks, the steps always there and the pages under them.
    let high = 2.0 * BLOCK + crate::panels::BLOCK_GAP;
    card("sting_new_double", high, THEME_ID, &|p, ui| {
        let low = high - rest - 0.15;
        p.seq(ui, TOP, low - TOP - 1.7, 0);
        p.rail(
            ui,
            p.at(0.15, low - 1.6, 8.4, 1.45),
            &["DICE", "SOUND", "FX"],
            1,
            None,
        );
        p.rail(
            ui,
            p.at(10.9, low - 1.6, W - 11.05, 1.45),
            &["A", "B", "C", "D"],
            0,
            None,
        );
        p.sound(ui, low);
    });
}
const LIGHT: u32 = SESSION_GRAY;
