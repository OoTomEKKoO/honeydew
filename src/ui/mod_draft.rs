//! Drafts of one modulation system for the whole app, for the picture rig alone (owner, 28.12.: the modulators out of the
//! modules, one place that folds out and moves any knob anywhere). A row of sources stands over the transport; held, a
//! source is given to a knob by turning it; tapped, it folds out. Nothing works yet.

use std::f32::consts::TAU;

use eframe::egui::{Align2, Color32, Id, Painter, Pos2, Rect, Stroke, Ui, pos2, vec2};

use crate::theme::{Accent, Tint};
use crate::ui::UiCtx;
use crate::ui::widgets::gear::{self, Key};
use crate::ui::widgets::{Control, h_slider, knob};

/// The height of the row of sources, in U.
pub(super) const ROW: f32 = 2.3;

/// The kinds of source: the name, what it does in a few words.
const KINDS: [(&str, &str); 8] = [
    ("LFO", "swings"),
    ("CURVE", "you draw it"),
    ("STEPS", "a value a step"),
    ("MOTION", "your own turning"),
    ("ENVELOPE", "on every note"),
    ("FOLLOW", "hears a track"),
    ("RANDOM", "never the same"),
    ("TOUCH", "keys and pressure"),
];

/// The signal of `kind` at `x` (0 … 1), 0 … 1.
fn form(kind: usize, x: f32) -> f32 {
    match kind {
        0 => 0.5 + 0.44 * (TAU * 2.0 * x).sin(),
        1 => match x {
            x if x < 0.25 => (x / 0.25).powf(2.2) * 0.9,
            x if x < 0.5 => 0.9 - 0.62 * ((x - 0.25) / 0.25).powf(0.5),
            x if x < 0.75 => 0.28 + 0.5 * ((x - 0.5) / 0.25),
            x => 0.78 * (1.0 - (x - 0.75) / 0.25).powf(1.8),
        },
        2 => [0.9, 0.35, 0.6, 0.15, 0.75, 0.5, 0.95, 0.25][((x * 8.0) as usize).min(7)],
        3 => {
            let v = 0.22 + 0.5 * ((x - 0.12) * 3.4).clamp(0.0, 1.0);
            let v = v - 0.36 * ((x - 0.55) * 7.0).clamp(0.0, 1.0);
            v + 0.3 * ((x - 0.78) * 6.0).clamp(0.0, 1.0) + 0.025 * (x * 47.0).sin()
        }
        4 => match x {
            x if x < 0.08 => x / 0.08 * 0.94,
            x if x < 0.66 => 0.4 + 0.54 * (-(x - 0.08) * 7.0).exp(),
            x => 0.41 * (-(x - 0.66) * 9.0).exp(),
        },
        5 => 0.08 + 0.84 * (-(x * 4.0).fract() * 3.4).exp(),
        6 => {
            let at = x * 7.0;
            let dice = |k: f32| (k * 12.9898 + 3.1).sin() * 0.42 + 0.5;
            let f = at.fract().powi(2) * (3.0 - 2.0 * at.fract());
            dice(at.floor()) * (1.0 - f) + dice(at.floor() + 1.0) * f
        }
        _ => [0.3, 0.8, 0.55, 0.95][((x * 4.0) as usize).min(3)] * (1.0 - 0.3 * (x * 4.0).fract()),
    }
}

pub(super) fn color(cx: &UiCtx, kind: usize) -> Color32 {
    let colors = &cx.theme.colors;
    match kind {
        0 => Accent::Lfo.color(colors),
        1 => gear::tint(cx, Tint::Green),
        2 => Accent::Fx.color(colors),
        3 => gear::tint(cx, Tint::Ochre),
        4 => Accent::Envelope.color(colors),
        5 => gear::mix(gear::tint(cx, Tint::Coral), Color32::WHITE, 0.1),
        6 => gear::tint(cx, Tint::Steel),
        _ => gear::tint(cx, Tint::Olive),
    }
}

/// The signal over `r`, fine bars with a lit line on them, as every curve of the app.
fn draw(painter: &Painter, cx: &UiCtx, r: Rect, kind: usize, ink: Color32, width: f32) {
    let m = cx.m;
    let floor = if matches!(kind, 0 | 6) { 0.5 } else { 0.0 };
    let y = |v: f32| r.bottom() - v.clamp(0.0, 1.0) * r.height();
    let step = m.u(gear::WAVE_STEP);
    let n = (r.width() / step) as usize;
    for q in 0..n {
        let x = (q as f32 + 0.5) / n as f32;
        let (a, b) = (y(form(kind, x)), y(floor));
        let c = r.left() + x * r.width();
        let bar = Rect::from_x_y_ranges(c - 0.3 * step..=c + 0.3 * step, a.min(b)..=a.max(b));
        painter.rect_filled(bar, 0.0, ink.gamma_multiply(0.3));
    }
    let line = (0..=400).map(|q| q as f32 / 400.0);
    let line = line.map(|x| pos2(r.left() + x * r.width(), y(form(kind, x))));
    painter.add(gear::wire(line.collect(), width * m.t(), ink));
}

fn text(painter: &Painter, cx: &UiCtx, r: Rect, align: Align2, word: &str, pt: u8, ink: Color32) {
    gear::label(painter, cx, r, align, word, pt, ink);
}

fn finger(painter: &Painter, cx: &UiCtx, at: Pos2) {
    let m = cx.m;
    painter.circle_filled(at, m.u(0.62), Color32::from_white_alpha(46));
    let ring = Stroke::new(1.5 * m.t(), Color32::from_white_alpha(170));
    painter.circle_stroke(at, m.u(0.62), ring);
}

/// The sources the pictures' track has.
const HAS: [usize; 4] = [0, 1, 2, 3];

/// The row of sources at the bottom of `free`; `open` is the one folded out, `held` the one a finger holds.
pub(super) fn row(ui: &Ui, cx: &UiCtx, free: Rect, open: Option<usize>, held: Option<usize>) {
    let m = cx.m;
    let painter = ui.painter();
    let plate = free.with_min_y(free.bottom() - m.u(ROW));
    gear::metal(painter, cx, plate, (0.08, 0.02));
    gear::joint(painter, cx, plate.x_range(), plate.top());
    let place = plate.shrink2(vec2(m.u(0.16), m.u(0.16)));
    gear::glass(painter, cx, place, m.u(0.24));
    let inner = place.shrink(m.u(0.08));
    let rects = gear::key_rects(inner, &[0.62, 1.0, 1.0, 1.0, 1.0, 0.62]);
    let (up, low) = rects[0].split_top_bottom_at_fraction(0.5);
    let up = up.with_min_y(up.top() + m.u(0.1));
    text(
        painter,
        cx,
        up,
        Align2::CENTER_CENTER,
        "MOD",
        9,
        gear::ink(cx, 0.9),
    );
    let low = low.with_max_y(low.bottom() - m.u(0.1));
    text(
        painter,
        cx,
        low,
        Align2::CENTER_CENTER,
        "TRACK",
        7,
        gear::ink(cx, 0.5),
    );
    for (k, kind) in HAS.into_iter().enumerate() {
        let slot = rects[k + 1].shrink(m.u(0.04));
        let ink = color(cx, kind);
        let on = open == Some(k) || held == Some(k);
        if on {
            gear::raised(painter, cx, slot, Some(ink));
        } else {
            gear::seated(painter, cx, slot, false);
        }
        let word = slot
            .with_max_y(slot.top() + m.u(0.62))
            .shrink2(vec2(m.u(0.16), 0.0));
        let write = gear::key_ink(cx, on.then_some(ink), 0.85);
        text(
            painter,
            cx,
            word,
            Align2::LEFT_CENTER,
            KINDS[kind].0,
            7,
            write,
        );
        let goes = ["3", "1", "2", "1"][k];
        text(
            painter,
            cx,
            word,
            Align2::RIGHT_CENTER,
            goes,
            7,
            gear::ink(cx, 0.5),
        );
        let pic = slot.with_min_y(word.bottom()).shrink(m.u(0.1));
        gear::glass(painter, cx, pic, m.u(0.1));
        let pic = pic.shrink2(vec2(m.u(0.1), m.u(0.12)));
        draw(painter, cx, pic, kind, ink, 1.0);
        let x = [0.62, 0.36, 0.44, 0.4][k];
        let at = pos2(
            pic.left() + x * pic.width(),
            pic.bottom() - form(kind, x) * pic.height(),
        );
        painter.circle_filled(at, m.u(0.1), gear::mix(ink, Color32::WHITE, 0.6));
    }
    text(
        painter,
        cx,
        rects[5],
        Align2::CENTER_CENTER,
        "+",
        14,
        gear::ink(cx, 0.8),
    );
    if let Some(k) = held {
        finger(painter, cx, rects[k + 1].center() + vec2(0.0, m.u(0.3)));
    }
}

/// A plate that stands on the row of sources, `h` U high.
fn drawer(painter: &Painter, cx: &UiCtx, free: Rect, h: f32) -> Rect {
    let m = cx.m;
    let low = free.bottom() - m.u(ROW);
    let plate = Rect::from_x_y_ranges(free.x_range(), low - m.u(h)..=low);
    let shade = plate
        .with_max_y(plate.top() + m.u(0.3))
        .translate(vec2(0.0, -m.u(0.12)));
    painter.rect_filled(shade, m.u(0.4), Color32::from_black_alpha(50));
    gear::plate(painter, cx, plate, m.u(0.4));
    let grip = Rect::from_center_size(
        pos2(plate.center().x, plate.top() + m.u(0.18)),
        vec2(m.u(1.3), m.u(0.09)),
    );
    painter.rect_filled(grip, m.u(0.04), Color32::from_black_alpha(150));
    plate
        .shrink2(vec2(m.u(0.2), 0.0))
        .with_min_y(plate.top() + m.u(0.42))
}

/// A row of small values: a caption over each.
fn cells(painter: &Painter, cx: &UiCtx, row: Rect, all: &[(&str, &str)]) {
    let m = cx.m;
    gear::glass(painter, cx, row, m.u(0.24));
    for (k, (r, (cap, value))) in gear::key_rects(row, &vec![1.0; all.len()])
        .into_iter()
        .zip(all)
        .enumerate()
    {
        if k > 0 {
            let (a, b) = (r.top() + 0.24 * r.height(), r.bottom() - 0.24 * r.height());
            let line = [pos2(r.left(), a), pos2(r.left(), b)];
            painter.line_segment(line, Stroke::new(m.t() * 0.4, gear::ink(cx, 0.16)));
        }
        let (up, low) = r
            .shrink2(vec2(0.0, 0.1 * r.height()))
            .split_top_bottom_at_fraction(0.44);
        text(
            painter,
            cx,
            up,
            Align2::CENTER_CENTER,
            cap,
            7,
            gear::ink(cx, 0.5),
        );
        text(
            painter,
            cx,
            low,
            Align2::CENTER_CENTER,
            value,
            9,
            gear::ink(cx, 1.0),
        );
    }
}

/// One thing a source moves: where it is, and how far.
fn target(
    ui: &mut Ui,
    cx: &UiCtx,
    r: Rect,
    (place, name, v, shown): (&str, &str, f32, &str),
    ink: Color32,
) {
    let m = cx.m;
    let painter = ui.painter().clone();
    // Its name in a small window of its own, and the red key that takes it off the source.
    let (left, right) = r.split_left_right_at_x(r.left() + m.u(6.6));
    let window = left.shrink2(vec2(0.0, m.u(0.06)));
    gear::glass(&painter, cx, window, m.u(0.2));
    let lamp = Rect::from_min_max(
        window.min + vec2(m.u(0.2), m.u(0.32)),
        pos2(window.left() + m.u(0.3), window.bottom() - m.u(0.32)),
    );
    painter.rect_filled(lamp, m.u(0.05), ink);
    let (up, low) = window
        .with_min_x(lamp.right() + m.u(0.26))
        .shrink2(vec2(0.0, 0.12 * r.height()))
        .split_top_bottom_at_fraction(0.42);
    let align = Align2::LEFT_CENTER;
    text(&painter, cx, up, align, place, 7, gear::ink(cx, 0.55));
    text(&painter, cx, low, align, name, 9, gear::ink(cx, 1.0));
    let shut = right.with_min_x(right.right() - m.u(1.5));
    let seat = Rect::from_center_size(shut.center(), vec2(m.u(1.24), m.u(1.24)));
    gear::glass(&painter, cx, seat, m.u(0.22));
    gear::seated(&painter, cx, seat.shrink(m.u(0.06)), false);
    let d = m.u(0.17);
    let red = Stroke::new(1.5 * m.t(), Color32::from_rgb(214, 92, 84));
    let c = seat.center();
    painter.line_segment([c - vec2(d, d), c + vec2(d, d)], red);
    painter.line_segment([c + vec2(-d, d), c + vec2(d, -d)], red);
    let right = right.with_min_x(right.left() + m.u(0.1));
    let c = Control {
        gear: true,
        bipolar: true,
        label_color: Some(gear::engraved(cx, 0.8)),
        ..Control::new(
            Id::new(("mod goes", place, name)),
            right.with_max_x(shut.left()),
            "DEPTH",
            ink,
            0.5,
        )
    };
    h_slider(ui, cx, &c, &mut { v }, |_| shown.to_owned());
}

/// The source `k` of the row folded out: its signal, its settings and all it moves.
pub(super) fn source(ui: &mut Ui, cx: &UiCtx, free: Rect, k: usize) {
    let m = cx.m;
    let kind = HAS[k];
    let ink = color(cx, kind);
    let painter = ui.painter().clone();
    let room = drawer(&painter, cx, free, 19.6);
    let mut top = room.top();
    let mut strip = |h: f32, gap: f32| {
        let r = Rect::from_x_y_ranges(room.x_range(), top..=top + m.u(h));
        top = r.bottom() + m.u(gap);
        r
    };
    let head = strip(1.4, 0.16);
    let word = head.with_min_x(head.left() + m.u(0.2));
    text(
        &painter,
        cx,
        word,
        Align2::LEFT_CENTER,
        KINDS[kind].0,
        12,
        gear::engraved(cx, 0.95),
    );
    let keys = [Key::new("TRACK", Some(ink)), Key::new("SONG", None)];
    let right = head.with_min_x(head.right() - m.u(11.8));
    let (a, b) = right.split_left_right_at_x(right.left() + m.u(5.6));
    gear::rail(ui, cx, Id::new("mod where"), a, &keys);
    let keys = [
        Key::new("EACH NOTE", (kind != 3).then_some(ink)),
        Key::new("ON", Some(ink)),
    ];
    gear::rail(
        ui,
        cx,
        Id::new("mod each"),
        b.with_min_x(b.left() + m.u(0.16)),
        &keys,
    );

    let window = strip(4.6, 0.14);
    gear::glass(&painter, cx, window, m.u(0.24));
    let field = window.shrink2(vec2(m.u(0.3), m.u(0.45)));
    for q in 1..8 {
        let x = field.left() + field.width() * q as f32 / 8.0;
        let r = Rect::from_x_y_ranges(x..=x + 0.5 * m.t(), field.y_range());
        painter.rect_filled(
            r,
            0.0,
            gear::grid(cx, Color32::WHITE, if q % 4 == 0 { 0.16 } else { 0.06 }),
        );
    }
    draw(&painter, cx, field, kind, ink, 1.8);
    let x = if kind == 3 { 0.4 } else { 0.62 };
    let at = pos2(
        field.left() + x * field.width(),
        field.bottom() - form(kind, x) * field.height(),
    );
    let now = Rect::from_x_y_ranges(at.x - 0.5 * m.t()..=at.x + 0.5 * m.t(), field.y_range());
    painter.rect_filled(now, 0.0, Color32::from_white_alpha(120));
    gear::grip(&painter, cx, at, m.u(0.24), Some(ink));

    let motion = kind == 3;
    let row = strip(1.7, 0.14);
    match motion {
        true => {
            let (a, b) = row.split_left_right_at_x(row.left() + m.u(9.0));
            cells(
                &painter,
                cx,
                a,
                &[
                    ("LENGTH", "4 BARS"),
                    ("START", "ON BAR"),
                    ("PLAYS", "ROUND"),
                ],
            );
            let keys = [Key::new("TURN AGAIN", None), Key::new("INTO SONG", None)];
            gear::rail(
                ui,
                cx,
                Id::new("mod motion"),
                b.with_min_x(b.left() + m.u(0.16)),
                &keys,
            );
        }
        false => cells(
            &painter,
            cx,
            row,
            &[
                ("SHAPE", "SINE"),
                ("SWINGS", "BOTH WAYS"),
                ("STARTS", "ON NOTE"),
                ("PLAYS", "ROUND"),
                ("SWING", "50"),
            ],
        ),
    }
    let knobs = match motion {
        true => [
            ("SPEED", 0.5, "x 1"),
            ("DEPTH", 1.0, "100"),
            ("SMOOTH", 0.3, "30"),
            ("STEPS", 0.0, "OFF"),
            ("SHIFT", 0.0, "0"),
        ],
        false => [
            ("RATE", 0.4, "1/4"),
            ("DEPTH", 0.8, "80"),
            ("SKEW", 0.5, "0"),
            ("SMOOTH", 0.2, "20"),
            ("FADE IN", 0.3, "300 ms"),
        ],
    };
    let row = strip(4.1, 0.16);
    for (k, (r, (word, v, shown))) in gear::key_rects(row, &[1.0; 5])
        .into_iter()
        .zip(knobs)
        .enumerate()
    {
        let c = Control {
            gear: true,
            value_text: true,
            label_color: Some(gear::engraved(cx, 0.9)),
            ..Control::new(Id::new(("mod knob", k)), r, word, ink, 0.0)
        };
        knob(ui, cx, &c, &mut { v }, |_| shown.to_owned());
    }
    gear::groove(&painter, cx, room.x_range(), row.bottom() + m.u(0.1));
    let goes: &[(&str, &str, f32, &str)] = match motion {
        true => &[("SAMPLER", "Cutoff", 0.9, "+80")],
        false => &[
            ("SAMPLER", "Cutoff", 0.72, "+44"),
            ("SAMPLER", "Age", 0.36, "-28"),
            ("DRUMS  /  REVERB", "Mix", 0.6, "+20"),
        ],
    };
    for t in goes {
        let r = strip(1.65, 0.08);
        target(ui, cx, r, *t, ink);
    }
    if motion {
        let r = strip(3.0, 0.0);
        let (a, b) = r.split_top_bottom_at_fraction(0.5);
        text(
            &painter,
            cx,
            a,
            Align2::CENTER_BOTTOM,
            "HOLD MOTION AND TURN A KNOB:",
            8,
            gear::ink(cx, 0.7),
        );
        text(
            &painter,
            cx,
            b,
            Align2::CENTER_TOP,
            "THE MOVE GOES ROUND FROM THERE ON",
            8,
            gear::ink(cx, 0.5),
        );
    }
}

/// The kinds of source to choose from.
pub(super) fn kinds(ui: &Ui, cx: &UiCtx, free: Rect) {
    let m = cx.m;
    let painter = ui.painter();
    let room = drawer(painter, cx, free, 9.7);
    let head = room.with_max_y(room.top() + m.u(1.3));
    let word = head.with_min_x(head.left() + m.u(0.2));
    text(
        painter,
        cx,
        word,
        Align2::LEFT_CENTER,
        "NEW SOURCE",
        12,
        gear::engraved(cx, 0.95),
    );
    let place = room
        .with_min_y(head.bottom() + m.u(0.1))
        .with_max_y(room.bottom() - m.u(0.2));
    gear::glass(painter, cx, place, m.u(0.24));
    let inner = place.shrink(m.u(0.08));
    let size = vec2(inner.width() / 4.0, inner.height() / 2.0);
    for (k, (name, what)) in KINDS.into_iter().enumerate() {
        let min = inner.min + vec2(size.x * (k % 4) as f32, size.y * (k / 4) as f32);
        let slot = Rect::from_min_size(min, size).shrink(m.u(0.05));
        gear::seated(painter, cx, slot, false);
        let pic = slot.with_max_y(slot.top() + m.u(2.1)).shrink(m.u(0.12));
        gear::glass(painter, cx, pic, m.u(0.12));
        draw(painter, cx, pic.shrink(m.u(0.2)), k, color(cx, k), 1.2);
        let low = slot
            .with_min_y(pic.bottom() + m.u(0.1))
            .shrink2(vec2(0.0, m.u(0.08)));
        let (a, b) = low.split_top_bottom_at_fraction(0.52);
        text(
            painter,
            cx,
            a,
            Align2::CENTER_CENTER,
            name,
            9,
            gear::engraved(cx, 0.95),
        );
        text(
            painter,
            cx,
            b,
            Align2::CENTER_CENTER,
            what,
            7,
            gear::ink(cx, 0.6),
        );
    }
}

/// What moves one knob, over the knob it belongs to: its value and every source with its depth.
pub(super) fn moved_by(ui: &mut Ui, cx: &UiCtx, free: Rect) {
    let m = cx.m;
    let painter = ui.painter().clone();
    let room = drawer(&painter, cx, free, 7.7);
    let head = room.with_max_y(room.top() + m.u(1.3));
    let window = head.with_max_x(head.left() + m.u(6.6));
    gear::glass(&painter, cx, window, m.u(0.2));
    let room_in = window.shrink2(vec2(m.u(0.36), 0.0));
    let (a, b) = (Align2::LEFT_CENTER, Align2::RIGHT_CENTER);
    text(&painter, cx, room_in, a, "CUTOFF", 9, gear::ink(cx, 0.7));
    text(&painter, cx, room_in, b, "1.9 k", 11, gear::ink(cx, 1.0));
    let keys = [
        Key::new("RESET", None),
        Key::new("AUTOMATE", None),
        Key::new("MIDI", None),
    ];
    gear::rail(
        ui,
        cx,
        Id::new("mod knob keys"),
        head.with_min_x(head.right() - m.u(10.2)),
        &keys,
    );
    let mut top = head.bottom() + m.u(0.16);
    for (kind, place, v, shown) in [
        (0, "SWINGS 1/4", 0.72, "+44"),
        (2, "8 STEPS", 0.38, "-24"),
        (3, "4 BARS", 0.9, "+80"),
    ] {
        let r = Rect::from_x_y_ranges(room.x_range(), top..=top + m.u(1.8));
        top = r.bottom() + m.u(0.08);
        target(ui, cx, r, (place, KINDS[kind].0, v, shown), color(cx, kind));
    }
}

/// The depth ring says so while a source is held.
pub(super) fn turning(painter: &Painter, cx: &UiCtx, knob: Rect, shown: &str) {
    let m = cx.m;
    let at = knob.center() + vec2(m.u(0.9), m.u(0.5));
    finger(painter, cx, at);
    let tag = Rect::from_center_size(
        pos2(knob.center().x, knob.top() - m.u(0.35)),
        vec2(m.u(3.6), m.u(0.95)),
    );
    gear::plate(painter, cx, tag, m.u(0.2));
    text(
        painter,
        cx,
        tag,
        Align2::CENTER_CENTER,
        shown,
        9,
        gear::engraved(cx, 1.0),
    );
}
