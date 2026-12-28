//! Drafts of CAPTURE for the picture rig alone (owner, 28.12.: what was just played comes back without REC, and is pulled
//! from its plate to wherever it is wanted): drawn with the app's own metal, and nothing works yet.

use std::cell::Cell;

use eframe::egui::{self, Align2, Color32, Id, Painter, Pos2, Rect, Stroke, Ui, pos2, vec2};

use crate::theme::Tint;
use crate::ui::widgets::gear;
use crate::ui::{UiCtx, sheet};

thread_local! {
    /// 0: nothing. 1: the plate with sounds. 2: the plate with notes. 3: a sound pulled over the song. 4: over the drum
    /// editor. 5: the ways to record automation at AUTO.
    pub(crate) static DRAFT: Cell<u8> = const { Cell::new(0) };
}

/// How loud the made-up song is at bar `b`.
fn loud(b: f32) -> f32 {
    let beat = b * 4.0;
    let hit = |every: f32, off: f32, fall: f32| (-((beat + off).rem_euclid(every)) * fall).exp();
    let bed = 0.16 + 0.07 * (b * 2.1).sin();
    let grain = (b * 931.7).sin() * 0.5 + 0.5;
    let v = 0.8 * hit(2.0, 0.0, 3.2) + 0.55 * hit(2.0, 1.0, 5.0) + 0.26 * hit(0.5, 0.25, 9.0);
    ((v + bed) * (0.55 + 0.45 * grain)).min(1.0)
}

/// The takes in the memory, from the oldest: their length in bars. Pauses are not in it.
const TAKES: [f32; 3] = [2.0, 3.0, 4.0];

/// What is under a finger.
fn finger(painter: &Painter, cx: &UiCtx, at: Pos2) {
    let m = cx.m;
    painter.circle_filled(at, m.u(0.62), Color32::from_white_alpha(46));
    painter.circle_stroke(
        at,
        m.u(0.62),
        Stroke::new(1.5 * m.t(), Color32::from_white_alpha(170)),
    );
}

/// The draft asked for, over everything.
pub(crate) fn show(ctx: &egui::Context, cx: &UiCtx) {
    let m = cx.m;
    let which = DRAFT.get();
    let free = crate::ui::main_screen::deck::free(ctx).unwrap_or(ctx.content_rect());
    let id = Id::new(("capture draft", which));
    let over = egui::LayerId::new(egui::Order::Tooltip, id);
    let painter = ctx.layer_painter(over);
    match which {
        1 | 2 | 6 => {
            let head = sheet::Head {
                title: "CAPTURE",
                word: match which {
                    2 => "pull notes into a track",
                    6 => "pull a curve, or set a knob back",
                    _ => "pull a sound anywhere",
                },
                color: None,
            };
            sheet::plate(ctx, id, cx, (head, free.bottom()), m.u(8.15), |ui, room| {
                body(ui, cx, room, which);
                false
            });
        }
        3 => {
            // It goes in on the bar under the finger, as a track of its own under the others.
            let bar = 206.0 / 860.0 * free.width();
            let left = 89.0 / 860.0 * free.width() + bar;
            let row = 86.0 / 860.0 * free.width();
            let top = 164.0 / 860.0 * free.width() + 4.0 * row;
            let r = Rect::from_min_size(pos2(left, top), vec2(2.0 * bar, row));
            clip(
                &painter,
                cx,
                r,
                "Wavetable Osc",
                gear::tint(cx, Tint::Green),
            );
            finger(&painter, cx, r.left_center() + vec2(m.u(1.5), m.u(0.5)));
        }
        4 => {
            let row = egui::Id::new("step_seq").with(("row", 2usize));
            let Some(row) = ctx.read_response(row).map(|r| r.rect) else {
                return;
            };
            let frame = row.shrink(m.u(0.05));
            gear::rim(&painter, cx, frame, m.u(0.14), m.u(0.08));
            let at = frame.right_center() + vec2(m.u(2.2), m.u(0.5));
            let r = Rect::from_min_size(at + vec2(-m.u(2.0), -m.u(2.3)), vec2(m.u(4.2), m.u(1.6)));
            clip(
                &painter,
                cx,
                r,
                "Wavetable Osc",
                gear::tint(cx, Tint::Green),
            );
            finger(&painter, cx, at);
        }
        10 => {
            let head = sheet::Head {
                title: "CAPTURE",
                word: "the last 30 seconds",
                color: None,
            };
            sheet::plate(ctx, id, cx, (head, free.bottom()), m.u(11.6), |ui, room| {
                sounds(ui, cx, room);
                false
            });
        }
        20 => played(&painter, cx, free),
        21..=23 => mod_key(&painter, cx, free, which),
        24 => flip(ctx, &painter, cx, free),
        8 => goals(&painter, cx, free),
        9 => shelf(&painter, cx, free),
        7 => {
            // REC pulled up: the last bars hang at the finger, no plate at all.
            let rec = ctx.read_response(Id::new(("transport", "REC")));
            let from = rec.map_or(free.center_bottom(), |r| r.rect.center());
            let at = pos2(from.x - m.u(1.2), free.bottom() - m.u(5.6));
            for k in 1..9 {
                let p = from.lerp(at, k as f32 / 9.0);
                let ink = Color32::from_white_alpha(20 + 12 * k);
                painter.circle_filled(p, m.u(0.05 + 0.02 * k as f32), ink);
            }
            let corner = at - vec2(m.u(3.4), m.u(2.7));
            let r = Rect::from_min_size(corner, vec2(m.u(6.4), m.u(1.9)));
            let ink = gear::tint(cx, Tint::Steel);
            clip(&painter, cx, r, "Song, last 4 bars", ink);
            finger(&painter, cx, at);
        }
        5 => {
            let head = sheet::Head {
                title: "AUTOMATION",
                word: "how knobs are written while recording",
                color: None,
            };
            sheet::plate(ctx, id, cx, (head, free.bottom()), m.u(3.4), |ui, room| {
                modes(ui, cx, room);
                false
            });
        }
        _ => {}
    }
}

/// While something is pulled, the transport's place holds where it can go: no waiting over a key.
fn goals(painter: &Painter, cx: &UiCtx, free: Rect) {
    let m = cx.m;
    let bar = Rect::from_min_size(free.left_bottom(), vec2(free.width(), m.u(2.1)));
    let plate = bar.with_min_y(bar.top() - m.u(1.0));
    gear::metal(painter, cx, plate, (0.1, 0.02));
    gear::joint(painter, cx, plate.x_range(), plate.top());
    let place = plate.shrink(m.u(0.16));
    gear::glass(painter, cx, place, m.u(0.24));
    let inner = place.shrink(m.u(0.08));
    let goals = ["NEW TRACK", "SLICER", "DRUMS", "SAMPLER", "EDITOR"];
    let w = inner.width() / goals.len() as f32;
    let green = gear::tint(cx, Tint::Green);
    for (k, name) in goals.into_iter().enumerate() {
        let min = inner.min + vec2(w * k as f32, 0.0);
        let slot = Rect::from_min_size(min, vec2(w, inner.height())).shrink(m.u(0.04));
        let on = k == 1;
        if on {
            gear::raised(painter, cx, slot, Some(green));
        } else {
            gear::seated(painter, cx, slot, false);
        }
        let ink = match on {
            true => gear::key_ink(cx, Some(green), 1.0),
            false => gear::engraved(cx, 0.9),
        };
        let c = pos2(slot.center().x, slot.top() + 0.4 * slot.height());
        sign(painter, cx, c, k, ink);
        let low = slot.with_min_y(slot.bottom() - m.u(0.85));
        gear::label(painter, cx, low, Align2::CENTER_CENTER, name, 8, ink);
    }
    let at = pos2(inner.left() + 1.5 * w, plate.top() + m.u(1.2));
    let r = Rect::from_min_size(at - vec2(m.u(2.2), m.u(3.0)), vec2(m.u(4.6), m.u(1.7)));
    clip(painter, cx, r, "Wavetable Osc", green);
    finger(painter, cx, at);
}

/// The sign of a place something pulled goes to.
fn sign(painter: &Painter, cx: &UiCtx, c: Pos2, k: usize, ink: Color32) {
    let m = cx.m;
    let bar = |x: f32, y: f32, w: f32, h: f32| {
        let r = Rect::from_center_size(c + vec2(m.u(x), m.u(y)), vec2(m.u(w), m.u(h)));
        painter.rect_filled(r, m.u(0.04), ink);
    };
    let wave = [0.2, 0.5, 0.34, 0.8, 0.44, 0.62, 0.24];
    match k {
        0 => {
            bar(-0.12, -0.3, 1.0, 0.16);
            bar(-0.32, 0.0, 0.6, 0.16);
            bar(0.3, 0.2, 0.5, 0.09);
            bar(0.3, 0.2, 0.09, 0.5);
        }
        1 => {
            for (n, h) in wave.into_iter().enumerate() {
                bar(-0.51 + 0.17 * n as f32, 0.0, 0.08, h);
            }
            bar(-0.085, 0.0, 0.04, 1.0);
            bar(0.255, 0.0, 0.04, 1.0);
        }
        2 => {
            for n in 0..6 {
                let at = (-0.36 + 0.36 * (n % 3) as f32, -0.18 + 0.36 * (n / 3) as f32);
                bar(at.0, at.1, 0.28, 0.28);
            }
        }
        3 => {
            for n in 0..4 {
                bar(-0.39 + 0.26 * n as f32, 0.0, 0.2, 0.8);
            }
        }
        _ => {
            bar(0.0, -0.3, 1.1, 0.12);
            bar(-0.3, 0.0, 0.4, 0.16);
            bar(0.2, 0.26, 0.5, 0.16);
        }
    }
}

/// CAPTURE for sound alone: the takes, what each track made of the chosen one, and under them the tray that keeps up to
/// four of them for later.
fn sounds(ui: &mut Ui, cx: &UiCtx, room: Rect) {
    let m = cx.m;
    let painter = ui.painter().clone();
    let painter = &painter;
    let mut top = room.top();
    let mut strip = |h: f32, gap: f32| {
        let r = Rect::from_x_y_ranges(room.x_range(), top..=top + m.u(h));
        top = r.bottom() + m.u(gap);
        r
    };
    let mid = Align2::CENTER_CENTER;
    let window = strip(3.4, 0.16);
    gear::glass(painter, cx, window, m.u(0.24));
    let field = window.shrink2(vec2(m.u(0.16), m.u(0.14)));
    let gap = m.u(0.14);
    let unit = (field.width() - 2.0 * gap) / TAKES.iter().sum::<f32>();
    let mut x = field.left();
    for (k, bars) in TAKES.into_iter().enumerate() {
        let r = Rect::from_x_y_ranges(x..=x + bars * unit, field.y_range());
        x = r.right() + gap;
        let on = k == 2;
        painter.rect_filled(
            r,
            m.u(0.12),
            Color32::from_white_alpha(if on { 18 } else { 7 }),
        );
        let word = r
            .with_max_y(r.top() + m.u(0.7))
            .shrink2(vec2(m.u(0.24), 0.0));
        let ink = gear::ink(cx, if on { 1.0 } else { 0.5 });
        let (what, when) = [("2 BARS", "0:24"), ("3 BARS", "0:15"), ("4 BARS", "NOW")][k];
        gear::label(painter, cx, word, Align2::LEFT_CENTER, what, 7, ink);
        gear::label(painter, cx, word, Align2::RIGHT_CENTER, when, 7, ink);
        let body = r
            .with_min_y(word.bottom())
            .shrink2(vec2(m.u(0.12), m.u(0.12)));
        let ink = gear::tint(cx, Tint::Steel).gamma_multiply(if on { 1.0 } else { 0.45 });
        wave(painter, cx, body, bars, ink, 1.0);
        if on {
            gear::rim(painter, cx, r, m.u(0.14), m.u(0.07));
        }
    }
    let row = strip(3.1, 0.16);
    gear::glass(painter, cx, row, m.u(0.24));
    let tints = [Tint::Steel, Tint::Coral, Tint::Green, Tint::Ochre];
    let names = ["Song", "Drums", "Wavetable Osc", "SuperSaw"];
    for (k, r) in gear::key_rects(row.shrink(m.u(0.08)), &[1.0; 4])
        .into_iter()
        .enumerate()
    {
        let slot = r.shrink(m.u(0.04));
        gear::seated(painter, cx, slot, false);
        let pic = slot.shrink(m.u(0.16)).with_max_y(slot.bottom() - m.u(0.86));
        gear::glass(painter, cx, pic, m.u(0.12));
        let tone = [1.0, 1.7, 0.6, 0.35][k];
        wave(
            painter,
            cx,
            pic.shrink(m.u(0.16)),
            4.0,
            gear::tint(cx, tints[k]),
            tone,
        );
        let low = slot
            .with_min_y(slot.bottom() - m.u(0.8))
            .shrink2(vec2(m.u(0.2), 0.0));
        gear::label(
            painter,
            cx,
            low,
            Align2::LEFT_CENTER,
            names[k],
            8,
            gear::engraved(cx, 0.95),
        );
    }
    let row = strip(1.5, 0.3);
    let light = gear::light(cx);
    let hear = row.with_max_x(row.left() + m.u(2.3));
    gear::glass(painter, cx, hear, m.u(0.22));
    gear::raised(painter, cx, hear.shrink(m.u(0.07)), None);
    let (c, r) = (hear.center(), m.u(0.27));
    let play = cx.theme.play().to_color32();
    let points = vec![
        c + vec2(-0.7 * r, -r),
        c + vec2(1.05 * r, 0.0),
        c + vec2(-0.7 * r, r),
    ];
    painter.add(egui::Shape::convex_polygon(
        points,
        play,
        Stroke::new(m.t(), play),
    ));
    let keep = row.with_min_x(row.right() - m.u(4.3));
    let bars = row
        .with_min_x(hear.right() + m.u(0.18))
        .with_max_x(keep.left() - m.u(0.18));
    let keys = ["1", "2", "4", "8", "ALL"].map(|w| gear::Key::new(w, (w == "4").then_some(light)));
    gear::rail(ui, cx, Id::new("capture bars"), bars, &keys);
    gear::glass(painter, cx, keep, m.u(0.22));
    gear::raised(painter, cx, keep.shrink(m.u(0.07)), None);
    gear::label(
        painter,
        cx,
        keep,
        mid,
        "INTO SONG",
        9,
        gear::engraved(cx, 0.95),
    );
    gear::groove(painter, cx, room.x_range(), row.bottom() + m.u(0.15));
    let row = strip(2.0, 0.0);
    tray(painter, cx, row);
}

/// What was just played on the keys, shown where notes live: pale over the clip in the note editor, a plate for each
/// round, and nothing is written until one is kept.
fn played(painter: &Painter, cx: &UiCtx, free: Rect) {
    let m = cx.m;
    let px = free.width() / 860.0;
    let base = free.bottom() - 1775.0 * px;
    let notes = [
        (0.0, 0.5, 7),
        (0.5, 0.25, 8),
        (0.75, 0.25, 7),
        (1.0, 0.75, 3),
        (1.75, 0.25, 5),
        (2.0, 0.5, 8),
        (2.5, 0.25, 5),
        (2.75, 0.5, 3),
        (3.25, 0.25, 1),
        (3.5, 0.45, 5),
    ];
    let light = gear::light(cx);
    for (at, long, row) in notes {
        let r = Rect::from_min_size(
            pos2(
                (75.0 + 195.0 * at) * px,
                base + (1339.0 - 44.2 * row as f32) * px,
            ),
            vec2((195.0 * long - 4.0) * px, 40.0 * px),
        );
        painter.rect_filled(r, m.u(0.08), light.gamma_multiply(0.2));
        let ring = Stroke::new(1.1 * m.t(), gear::mix(light, Color32::WHITE, 0.4));
        painter.rect_stroke(r, m.u(0.08), ring, egui::StrokeKind::Inside);
    }
    let at = |x: f32, y: f32, to_x: f32, to_y: f32| {
        Rect::from_min_max(
            pos2(x * px, base + y * px),
            pos2(to_x * px, base + to_y * px),
        )
    };
    // The block's own tabs with one more, and the page under them.
    let tabs = at(14.0, 1475.0, 606.0, 1537.0);
    gear::metal(painter, cx, at(4.0, 1470.0, 690.0, 1545.0), (0.0, 0.0));
    gear::glass(painter, cx, tabs, m.u(0.24));
    let names = ["NOTE", "GROOVE", "VALUES", "ROUNDS"];
    for (k, r) in gear::key_rects(tabs, &[1.0; 4]).into_iter().enumerate() {
        let on = k == 3;
        if on {
            gear::raised(painter, cx, r.shrink(m.u(0.1)), Some(light));
        }
        let ink = gear::key_ink(cx, on.then_some(light), 0.6);
        gear::label(painter, cx, r, Align2::CENTER_CENTER, names[k], 9, ink);
    }
    gear::metal(painter, cx, at(8.0, 1545.0, 852.0, 1772.0), (0.0, -0.06));
    let wells = at(18.0, 1552.0, 842.0, 1696.0);
    for (k, r) in gear::key_rects(wells, &[1.0; 4]).into_iter().enumerate() {
        let on = k == 3;
        let well = r.shrink(m.u(0.08));
        gear::glass(painter, cx, well, m.u(0.24));
        let word = well
            .with_max_y(well.top() + m.u(0.75))
            .shrink2(vec2(m.u(0.24), 0.0));
        let ink = gear::ink(cx, if on { 1.0 } else { 0.55 });
        let name = ["ROUND 1", "ROUND 2", "ROUND 3", "ROUND 4"][k];
        gear::label(painter, cx, word, Align2::LEFT_CENTER, name, 7, ink);
        if on {
            gear::label(painter, cx, word, Align2::RIGHT_CENTER, "HEARD", 7, light);
        }
        let pic = well
            .with_min_y(word.bottom())
            .shrink2(vec2(m.u(0.24), m.u(0.2)));
        for q in 1..4 {
            let x = pic.left() + pic.width() * q as f32 / 4.0;
            let line = Rect::from_x_y_ranges(x..=x + 0.4 * m.t(), pic.y_range());
            painter.rect_filled(line, 0.0, Color32::from_white_alpha(14));
        }
        for (n, (from, long, row)) in notes.into_iter().enumerate() {
            let row = if on {
                row
            } else {
                (row + k * 3 + n * (k + 1)) % 9
            };
            let y = pic.bottom() - (row as f32 + 1.0) / 9.0 * pic.height();
            let x = pic.left() + from / 4.0 * pic.width();
            let r =
                Rect::from_min_size(pos2(x, y), vec2(long / 4.0 * pic.width() * 0.92, m.u(0.17)));
            painter.rect_filled(
                r,
                m.u(0.04),
                light.gamma_multiply(if on { 1.0 } else { 0.5 }),
            );
        }
        if on {
            let x = pic.left() + 0.42 * pic.width();
            let line = Rect::from_x_y_ranges(x..=x + 0.8 * m.t(), pic.y_range());
            painter.rect_filled(line, 0.0, Color32::from_white_alpha(190));
            gear::rim(painter, cx, well.shrink(m.u(0.03)), m.u(0.22), m.u(0.07));
        }
    }
    let keys = at(18.0, 1701.0, 842.0, 1766.0);
    let words = ["LET GO", "ON TOP", "KEEP"];
    for (k, r) in gear::key_rects(keys, &[1.0; 3]).into_iter().enumerate() {
        let slot = r.shrink2(vec2(m.u(0.08), 0.0));
        gear::glass(painter, cx, slot, m.u(0.24));
        gear::raised(painter, cx, slot.shrink(m.u(0.07)), None);
        gear::label(
            painter,
            cx,
            slot,
            Align2::CENTER_CENTER,
            words[k],
            9,
            gear::engraved(cx, 0.95),
        );
    }
}

/// The rack's own head with a key for the row of sources (`on`: it stands under the rack), or the finger that holds RACK.
fn mod_key(painter: &Painter, cx: &UiCtx, free: Rect, which: u8) {
    let m = cx.m;
    let px = free.width() / 860.0;
    let base = free.bottom() - 1775.0 * px;
    let light = gear::light(cx);
    if which == 23 {
        return finger(painter, cx, pos2(343.0 * px, base + 1820.0 * px));
    }
    let on = which == 22;
    // One trough with the menu and the arrow, as the tabs beside it have one.
    let box_of = |x0: f32, x1: f32| {
        Rect::from_min_max(
            pos2(x0 * px, base + 1108.0 * px),
            pos2(x1 * px, base + 1172.0 * px),
        )
    };
    let plate = box_of(588.0, 852.0).expand2(vec2(0.0, m.u(0.1)));
    gear::metal(painter, cx, plate, (0.02, 0.0));
    let seat = box_of(590.0, 848.0);
    gear::glass(painter, cx, seat, m.u(0.24));
    let keys = gear::key_rects(seat, &[1.15, 1.0, 1.0]);
    let key = keys[0].shrink(m.u(0.08));
    if on {
        gear::raised(painter, cx, key, Some(light));
    }
    let ink = gear::key_ink(cx, on.then_some(light), 0.9);
    gear::label(painter, cx, key, Align2::CENTER_CENTER, "MOD", 9, ink);
    let sign = gear::ink(cx, 0.9);
    let pen = Stroke::new(1.5 * m.t(), sign);
    let (c, w) = (keys[1].center(), m.u(0.18));
    for d in [-0.14, 0.0, 0.14] {
        let y = c.y + m.u(d);
        painter.line_segment([pos2(c.x - w, y), pos2(c.x + w, y)], pen);
    }
    let c = keys[2].center();
    let tip = pos2(c.x, c.y + m.u(0.08));
    painter.line_segment([tip - vec2(m.u(0.16), m.u(0.16)), tip], pen);
    painter.line_segment([tip + vec2(m.u(0.16), -m.u(0.16)), tip], pen);
    finger(painter, cx, key.center() + vec2(m.u(0.9), m.u(0.9)));
}

/// FLIP, a page of its own beside SLICE: how much of what is done to the slices, a key that rolls a new take, the last
/// takes to hear and one key that keeps the heard one.
fn flip(ctx: &egui::Context, painter: &Painter, cx: &UiCtx, free: Rect) {
    let m = cx.m;
    let px = free.width() / 860.0;
    let base = free.bottom() - 1775.0 * px;
    let at = |x: f32, y: f32, to_x: f32, to_y: f32| {
        Rect::from_min_max(
            pos2(x * px, base + y * px),
            pos2(to_x * px, base + to_y * px),
        )
    };
    let ink = gear::tint(cx, Tint::Coral);
    gear::metal(painter, cx, at(4.0, 1471.0, 690.0, 1545.0), (0.0, 0.0));
    let tabs = at(14.0, 1475.0, 606.0, 1537.0);
    gear::glass(painter, cx, tabs, m.u(0.24));
    let names = ["CLIP", "WARP", "SLICE", "FLIP"];
    for (k, r) in gear::key_rects(tabs, &[1.0; 4]).into_iter().enumerate() {
        let on = k == 3;
        if on {
            gear::raised(painter, cx, r.shrink(m.u(0.1)), Some(ink));
        }
        let tone = gear::key_ink(cx, on.then_some(ink), 0.6);
        gear::label(painter, cx, r, Align2::CENTER_CENTER, names[k], 9, tone);
    }
    gear::metal(painter, cx, at(8.0, 1545.0, 852.0, 1772.0), (0.0, -0.06));
    let layer = egui::UiBuilder::new()
        .layer_id(painter.layer_id())
        .max_rect(free);
    let mut ui = Ui::new(ctx.clone(), Id::new("flip draft"), layer);
    let knobs = [
        ("ORDER", 0.7),
        ("REVERSE", 0.3),
        ("REPEAT", 0.4),
        ("PITCH", 0.15),
        ("GATE", 0.25),
        ("DROP", 0.1),
    ];
    let row = at(18.0, 1550.0, 842.0, 1694.0);
    let cells = gear::key_rects(row, &[1.0; 6]);
    for ((name, v), r) in knobs.into_iter().zip(cells) {
        let c = crate::ui::widgets::Control {
            gear: true,
            value_text: true,
            label_color: Some(gear::engraved(cx, 0.8)),
            ..crate::ui::widgets::Control::new(Id::new(("flip", name)), r, name, ink, 0.0)
        };
        let mut v = v;
        crate::ui::widgets::knob(&mut ui, cx, &c, &mut v, |v| format!("{:.0} %", v * 100.0));
    }
    let foot = at(18.0, 1700.0, 842.0, 1767.0);
    let cells = gear::key_rects(foot, &[1.45, 1.0, 1.0, 1.0, 1.0, 1.2]);
    // The takes: where each slice of the loop went, which way it runs and how often.
    let takes: [[(u8, bool, u8); 8]; 4] = [
        [
            (0, false, 1),
            (1, false, 1),
            (4, false, 1),
            (3, true, 1),
            (2, false, 2),
            (5, false, 1),
            (6, false, 1),
            (7, false, 1),
        ],
        [
            (0, false, 1),
            (3, false, 1),
            (2, false, 1),
            (1, false, 1),
            (4, true, 1),
            (7, false, 1),
            (6, false, 3),
            (5, false, 1),
        ],
        [
            (0, false, 1),
            (1, true, 1),
            (6, false, 1),
            (3, false, 1),
            (4, false, 1),
            (5, false, 2),
            (2, false, 1),
            (7, true, 1),
        ],
        [
            (0, false, 1),
            (5, false, 1),
            (2, false, 2),
            (3, false, 1),
            (1, true, 1),
            (4, false, 1),
            (6, false, 1),
            (7, false, 4),
        ],
    ];
    let high = [1.0, 0.45, 0.8, 0.4, 0.95, 0.5, 0.85, 0.6];
    for (k, take) in takes.into_iter().enumerate() {
        let well = cells[k + 1].shrink2(vec2(m.u(0.05), 0.0));
        let on = k == 3;
        gear::glass(painter, cx, well, m.u(0.2));
        let pic = well.shrink2(vec2(m.u(0.18), m.u(0.2)));
        let wide = pic.width() / 8.0;
        for (n, (which, back, times)) in take.into_iter().enumerate() {
            let tone = ink.gamma_multiply(if on { 1.0 } else { 0.45 });
            let part = wide * 0.86 / f32::from(times);
            for r in 0..times {
                let bars = if times > 1 { 2 } else { 4 };
                for b in 0..bars {
                    let t = (b as f32 + 0.5) / bars as f32;
                    let fall = if back { t } else { 1.0 - t };
                    let h = pic.height() * high[which as usize] * (0.18 + 0.82 * fall);
                    let x = pic.left() + n as f32 * wide + part * (f32::from(r) + t);
                    let bar = Rect::from_center_size(
                        pos2(x, pic.center().y),
                        vec2(0.62 * part / bars as f32, h),
                    );
                    painter.rect_filled(bar, 0.0, tone);
                }
            }
        }
        if on {
            gear::rim(painter, cx, well.shrink(m.u(0.03)), m.u(0.18), m.u(0.06));
        }
    }
    for (k, word) in [(0, "FLIP"), (5, "KEEP")] {
        let slot = cells[k].shrink2(vec2(m.u(0.04), 0.0));
        gear::glass(painter, cx, slot, m.u(0.24));
        gear::raised(painter, cx, slot.shrink(m.u(0.07)), None);
        let pts = if k == 0 { 12 } else { 9 };
        let tone = gear::engraved(cx, 0.95);
        gear::label(painter, cx, slot, Align2::CENTER_CENTER, word, pts, tone);
    }
}

/// Sounds laid down for later: a narrow tray over the transport, there as long as something lies in it.
fn shelf(painter: &Painter, cx: &UiCtx, free: Rect) {
    let m = cx.m;
    let plate = free.with_min_y(free.bottom() - m.u(2.0));
    gear::metal(painter, cx, plate, (0.1, 0.02));
    gear::joint(painter, cx, plate.x_range(), plate.top());
    tray(painter, cx, plate.shrink(m.u(0.16)));
}

/// The tray's four places in `place`.
fn tray(painter: &Painter, cx: &UiCtx, place: Rect) {
    let m = cx.m;
    gear::glass(painter, cx, place, m.u(0.24));
    let inner = place.shrink(m.u(0.08));
    let lie = [
        ("Song", Tint::Steel, 1.0),
        ("Drums", Tint::Coral, 1.7),
        ("Wavetable Osc", Tint::Green, 0.6),
    ];
    let w = inner.width() / 4.0;
    for (k, (name, tint, tone)) in lie.into_iter().enumerate() {
        let min = inner.min + vec2(w * k as f32, 0.0);
        let slot = Rect::from_min_size(min, vec2(w, inner.height())).shrink(m.u(0.04));
        gear::seated(painter, cx, slot, false);
        let ink = gear::tint(cx, tint);
        let pic = slot.shrink(m.u(0.12)).with_max_y(slot.bottom() - m.u(0.6));
        gear::glass(painter, cx, pic, m.u(0.1));
        wave(painter, cx, pic.shrink(m.u(0.1)), 4.0, ink, tone);
        let low = slot.with_min_y(pic.bottom()).shrink2(vec2(m.u(0.16), 0.0));
        gear::label(
            painter,
            cx,
            low,
            Align2::LEFT_CENTER,
            name,
            7,
            gear::engraved(cx, 0.95),
        );
    }
    let rest = inner.with_min_x(inner.left() + 3.0 * w);
    let ink = gear::ink(cx, 0.4);
    gear::label(
        painter,
        cx,
        rest,
        Align2::CENTER_CENTER,
        "drop here",
        7,
        ink,
    );
}

/// What is pulled: a clip of its sound in a frame of metal.
fn clip(painter: &Painter, cx: &UiCtx, r: Rect, name: &str, ink: Color32) {
    let m = cx.m;
    for k in 1..=4 {
        let e = m.u(0.07) * k as f32;
        painter.rect_filled(r.expand(e), e, Color32::from_black_alpha(26));
    }
    painter.rect_filled(
        r,
        m.u(0.08),
        gear::mix(ink, Color32::from_rgb(20, 21, 23), 0.72),
    );
    let head = r.with_max_y(r.top() + m.u(0.5));
    painter.rect_filled(head, m.u(0.08), ink);
    let word = head.shrink2(vec2(m.u(0.12), 0.0));
    gear::label(
        painter,
        cx,
        word,
        Align2::LEFT_CENTER,
        name,
        7,
        Color32::from_black_alpha(220),
    );
    wave(
        painter,
        cx,
        r.with_min_y(head.bottom()).shrink(m.u(0.1)),
        4.0,
        ink,
        1.0,
    );
    gear::rim(painter, cx, r, m.u(0.1), m.u(0.08));
}

/// A made-up sound of `bars` in `r`.
fn wave(painter: &Painter, cx: &UiCtx, r: Rect, bars: f32, ink: Color32, tone: f32) {
    let step = cx.m.u(gear::WAVE_STEP);
    let n = (r.width() / step) as usize;
    for k in 0..n {
        let v = loud((k as f32 + 0.5) / n as f32 * bars * tone + 9.0 * tone);
        let x = r.left() + (k as f32 + 0.5) * step;
        gear::wave_bar(
            painter,
            (x, step),
            (r.center().y, 0.5 * r.height()),
            (-0.9 * v, v),
            ink,
        );
    }
}

fn body(ui: &mut Ui, cx: &UiCtx, room: Rect, which: u8) {
    let (notes, knobs) = (which == 2, which == 6);

    let m = cx.m;
    let painter = ui.painter().clone();
    let painter = &painter;
    let mut top = room.top();
    let mut strip = |h: f32, gap: f32| {
        let r = Rect::from_x_y_ranges(room.x_range(), top..=top + m.u(h));
        top = r.bottom() + m.u(gap);
        r
    };
    let steel = gear::tint(cx, Tint::Steel);
    // The memory: every take a block of its own, the pauses are not in it; the last one is chosen.
    let window = strip(2.6, 0.22);
    gear::glass(painter, cx, window, m.u(0.24));
    let field = window.shrink2(vec2(m.u(0.16), m.u(0.14)));
    let gap = m.u(0.14);
    let unit = (field.width() - gap * (TAKES.len() - 1) as f32) / TAKES.iter().sum::<f32>();
    let mut x = field.left();
    for (k, bars) in TAKES.into_iter().enumerate() {
        let r = Rect::from_x_y_ranges(x..=x + bars * unit, field.y_range());
        x = r.right() + gap;
        let on = k + 1 == TAKES.len();
        let fill = Color32::from_white_alpha(if on { 16 } else { 7 });
        painter.rect_filled(r, m.u(0.1), fill);
        let ink = if on {
            steel
        } else {
            gear::mix(steel, Color32::BLACK, 0.5)
        };
        let head = r
            .with_max_y(r.top() + m.u(0.55))
            .shrink2(vec2(m.u(0.3), 0.0));
        for b in 1..bars as i32 {
            let at = r.left() + unit * b as f32;
            painter.vline(
                at,
                r.with_min_y(head.bottom()).y_range(),
                Stroke::new(m.t(), Color32::from_white_alpha(20)),
            );
        }
        let sound = r
            .with_min_y(head.bottom())
            .shrink2(vec2(m.u(0.1), m.u(0.08)));
        wave(painter, cx, sound, bars, ink, 1.0 + 0.3 * k as f32);
        let text = format!("{bars} BARS");
        gear::label(
            painter,
            cx,
            head,
            Align2::LEFT_CENTER,
            &text,
            7,
            gear::ink(cx, if on { 0.95 } else { 0.5 }),
        );
        let ago = ["1:10", "0:35", "NOW"][k];
        gear::label(
            painter,
            cx,
            head,
            Align2::RIGHT_CENTER,
            ago,
            7,
            gear::ink(cx, if on { 0.7 } else { 0.4 }),
        );
        if on {
            for (at, side) in [(r.left(), 1.0), (r.right(), -1.0)] {
                let post = Rect::from_center_size(
                    pos2(at + side * m.u(0.04), r.center().y),
                    vec2(m.u(0.12), r.height()),
                );
                gear::cap(painter, cx, post);
                let hold = Rect::from_center_size(
                    pos2(at + side * m.u(0.1), r.center().y + m.u(0.2)),
                    vec2(m.u(0.28), m.u(0.9)),
                );
                gear::cap(painter, cx, hold);
            }
        }
    }

    // What sounded in it, all together and every track by itself: each a cap one pulls.
    let place = strip(3.3, 0.22);
    gear::glass(painter, cx, place, m.u(0.24));
    let inner = place.shrink(m.u(0.1));
    let hues = [Tint::Coral, Tint::Green, Tint::Ochre];
    let [coral, green, ochre] = hues.map(|t| gear::tint(cx, t));
    let tiles = match knobs {
        true => [
            ("All knobs", steel, 1.0),
            ("Cutoff", green, 1.7),
            ("Reso", ochre, 0.6),
            ("Drive", coral, 0.35),
        ],
        false => [
            (if notes { "All notes" } else { "Song" }, steel, 1.0),
            ("Drums", coral, 1.7),
            ("Wavetable Osc", green, 0.6),
            ("SuperSaw", ochre, 0.35),
        ],
    };
    let w = inner.width() / tiles.len() as f32;
    for (k, (name, ink, tone)) in tiles.iter().copied().enumerate() {
        let slot =
            Rect::from_min_size(inner.min + vec2(w * k as f32, 0.0), vec2(w, inner.height()))
                .shrink(m.u(0.04));
        gear::seated(painter, cx, slot, false);
        let pic = slot.shrink(m.u(0.16)).with_max_y(slot.bottom() - m.u(0.86));
        gear::glass(painter, cx, pic, m.u(0.12));
        let pic = pic.shrink2(vec2(m.u(0.14), m.u(0.2)));
        if notes {
            for n in 0..11 {
                let at = (n as f32 / 11.0, ((n * 7 + k * 3) % 5) as f32 / 5.0);
                let long = 0.05 + 0.05 * ((n + k) % 3) as f32;
                let y = pic.top() + at.1 * pic.height();
                let left = pic.left() + 0.94 * at.0 * pic.width();
                let r = Rect::from_x_y_ranges(left..=left + long * pic.width(), y..=y + m.u(0.12));
                painter.rect_filled(r, m.u(0.02), ink);
            }
        } else if knobs {
            let lines: &[usize] = if k == 0 { &[1, 2, 3] } else { &[k] };
            for &n in lines {
                let points = (0..=60).map(|q| {
                    let f = q as f32 / 60.0;
                    let v = match n {
                        1 => 0.2 + 0.65 * ((f - 0.3) * 2.4).clamp(0.0, 1.0),
                        2 => 0.45 + 0.3 * (f * 9.0).sin() * f,
                        _ => 0.8 - 0.55 * ((f - 0.55) * 6.0).clamp(0.0, 1.0),
                    };
                    pos2(
                        pic.left() + f * pic.width(),
                        pic.bottom() - v * pic.height(),
                    )
                });
                let ink = tiles[n].1;
                painter.add(gear::wire(points.collect(), 1.4 * m.t(), ink));
            }
        } else {
            wave(painter, cx, pic, 4.0, ink, tone);
        }
        // Its name, and the ribs that say one can pull it.
        let low = slot
            .with_min_y(slot.bottom() - m.u(0.8))
            .shrink2(vec2(m.u(0.18), 0.0));
        let word = low.with_max_x(low.right() - m.u(if knobs { 1.5 } else { 0.42 }));
        gear::label(
            painter,
            cx,
            word,
            Align2::LEFT_CENTER,
            name,
            8,
            gear::engraved(cx, 0.95),
        );
        if knobs {
            let corner = slot.max - vec2(m.u(0.1), m.u(0.1));
            let key = Rect::from_min_max(corner - vec2(m.u(1.55), m.u(0.68)), corner);
            gear::glass(painter, cx, key, m.u(0.12));
            gear::raised(painter, cx, key.shrink(m.u(0.03)), None);
            let text = ["SET", "85 %", "61 %", "25 %"][k];
            let ink = gear::engraved(cx, 0.95);
            gear::label(painter, cx, key, Align2::CENTER_CENTER, text, 7, ink);
            continue;
        }
        for n in 0..3 {
            let c = pos2(
                low.right() - m.u(0.16),
                low.center().y + m.u(0.15) * (n as f32 - 1.0),
            );
            let rib = Rect::from_center_size(c, vec2(m.u(0.32), m.u(0.055)));
            painter.rect_filled(rib, 0.0, gear::shade(cx, -0.55));
        }
    }

    // Listen; sound or notes; back into the song where it was played.
    let row = strip(1.5, 0.0);
    let hear = row.with_max_x(row.left() + m.u(2.3));
    gear::glass(painter, cx, hear, m.u(0.22));
    gear::raised(painter, cx, hear.shrink(m.u(0.07)), None);
    let (c, r) = (hear.center(), m.u(0.27));
    let play = cx.theme.play().to_color32();
    let points = vec![
        c + vec2(-0.7 * r, -r),
        c + vec2(1.05 * r, 0.0),
        c + vec2(-0.7 * r, r),
    ];
    painter.add(egui::Shape::convex_polygon(
        points,
        play,
        Stroke::new(m.t(), play),
    ));
    let keep = row.with_min_x(row.right() - m.u(4.3));
    let kind = row
        .with_min_x(hear.right() + m.u(0.18))
        .with_max_x(keep.left() - m.u(0.18));
    let light = gear::light(cx);
    let on = [!notes && !knobs, knobs, notes];
    let words = ["SOUND", "KNOBS", "NOTES"];
    let keys = [0, 1, 2].map(|k| gear::Key::new(words[k], on[k].then_some(light)));
    gear::rail(ui, cx, Id::new("capture kind"), kind, &keys);
    gear::glass(painter, cx, keep, m.u(0.22));
    gear::raised(painter, cx, keep.shrink(m.u(0.07)), None);
    let at = Align2::CENTER_CENTER;
    gear::label(
        painter,
        cx,
        keep,
        at,
        "INTO SONG",
        9,
        gear::engraved(cx, 0.95),
    );

    // How long the memory is, beside the key that closes the plate.
    let time = Rect::from_min_size(
        pos2(room.right() - m.u(7.3), room.top() - m.u(1.42)),
        vec2(m.u(5.9), m.u(1.06)),
    );
    let keys = ["30 S", "1 MIN", "2 MIN"].into_iter().enumerate();
    let keys: Vec<_> = keys
        .map(|(k, t)| gear::Key::new(t, (k == 2).then_some(light)))
        .collect();
    gear::rail(ui, cx, Id::new("capture time"), time, &keys);
}

/// The ways to record automation, a key each with what it does.
fn modes(ui: &mut Ui, cx: &UiCtx, room: Rect) {
    let m = cx.m;
    let painter = ui.painter();
    let place = room.with_max_y(room.bottom() - m.u(0.1));
    gear::glass(painter, cx, place, m.u(0.24));
    let inner = place.shrink(m.u(0.1));
    let w = inner.width() / 3.0;
    let keys = [
        ("TOUCH", "only while", "you touch it"),
        ("LATCH", "keeps the last", "value"),
        ("WRITE", "over all that", "was there"),
    ];
    for (k, (name, one, two)) in keys.into_iter().enumerate() {
        let slot =
            Rect::from_min_size(inner.min + vec2(w * k as f32, 0.0), vec2(w, inner.height()))
                .shrink(m.u(0.04));
        gear::seated(painter, cx, slot, k == 0);
        let lamp = pos2(slot.left() + m.u(0.45), slot.top() + m.u(0.62));
        gear::lamp(
            painter,
            cx,
            lamp,
            k == 0,
            crate::theme::RECORD_MATTE.to_color32(),
        );
        let line = |a: f32, b: f32, left: f32| {
            Rect::from_x_y_ranges(
                slot.left() + m.u(left)..=slot.right() - m.u(0.15),
                slot.top() + m.u(a)..=slot.top() + m.u(b),
            )
        };
        let at = Align2::LEFT_CENTER;
        gear::label(
            painter,
            cx,
            line(0.2, 1.04, 0.8),
            at,
            name,
            10,
            gear::engraved(cx, 0.95),
        );
        gear::label(
            painter,
            cx,
            line(1.3, 1.9, 0.3),
            at,
            one,
            8,
            gear::engraved(cx, 0.65),
        );
        gear::label(
            painter,
            cx,
            line(1.9, 2.5, 0.3),
            at,
            two,
            8,
            gear::engraved(cx, 0.65),
        );
    }
}
