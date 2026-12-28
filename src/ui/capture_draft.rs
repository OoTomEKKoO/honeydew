//! A draft of the CAPTURE sheet for the picture rig alone (owner, 28.12.: what was just played comes back without REC):
//! it is drawn with the app's own metal, and nothing works yet.

use std::cell::Cell;

use eframe::egui::{self, Align2, Color32, Id, Painter, Rect, Ui, pos2, vec2};

use crate::theme::Tint;
use crate::ui::widgets::gear;
use crate::ui::{UiCtx, sheet};

thread_local! {
    /// 0: nothing. 1: the key in the transport. 2: the sheet with everything. 3: the sheet with one track's notes and knobs.
    pub(crate) static DRAFT: Cell<u8> = const { Cell::new(0) };
}

/// The sign of the key: a sound with a hand's bracket that takes its end.
pub(crate) fn sign(painter: &Painter, cx: &UiCtx, at: egui::Pos2, ink: Color32) {
    let m = cx.m;
    for (k, h) in [0.16, 0.34, 0.24, 0.5, 0.3].into_iter().enumerate() {
        let x = at.x + m.u(-0.44 + 0.17 * k as f32);
        let bar = Rect::from_center_size(pos2(x, at.y), vec2(m.u(0.075), m.u(h)));
        painter.rect_filled(bar, m.u(0.03), ink);
    }
    let (x, w, h) = (at.x + m.u(0.44), m.u(0.075), m.u(0.36));
    let post = Rect::from_x_y_ranges(x - w..=x, at.y - h..=at.y + h);
    painter.rect_filled(post, m.u(0.02), ink);
    for y in [post.top(), post.bottom() - w] {
        let arm = Rect::from_min_size(pos2(x - m.u(0.2), y), vec2(m.u(0.2), w));
        painter.rect_filled(arm, m.u(0.02), ink);
    }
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

/// The notes of the made-up take: the bar, the length in bars, the height 0…1.
const NOTES: [(f32, f32, f32); 17] = [
    (0.0, 0.2, 0.2),
    (0.25, 0.1, 0.45),
    (0.5, 0.3, 0.35),
    (1.0, 0.2, 0.6),
    (1.375, 0.1, 0.5),
    (1.75, 0.2, 0.2),
    (4.0, 0.12, 0.2),
    (4.25, 0.12, 0.6),
    (4.5, 0.24, 0.8),
    (4.875, 0.1, 0.6),
    (5.0, 0.3, 0.45),
    (5.5, 0.12, 0.35),
    (5.75, 0.2, 0.7),
    (6.0, 0.4, 0.9),
    (6.5, 0.12, 0.6),
    (6.75, 0.2, 0.35),
    (7.0, 0.7, 0.2),
];

/// The made-up knob at bar `b`.
fn turn(b: f32) -> f32 {
    let up = ((b - 3.6) / 2.6).clamp(0.0, 1.0);
    let up = up * up * (3.0 - 2.0 * up);
    let wobble = if b > 6.2 {
        0.16 * ((b - 6.2) * 9.0).sin()
    } else {
        0.0
    };
    0.18 + 0.6 * up + wobble
}

/// The sheet over everything, while a picture asks for it.
pub(crate) fn show(ctx: &egui::Context, cx: &UiCtx) {
    let which = DRAFT.get();
    if which < 2 {
        return;
    }
    let m = cx.m;
    let word = "the last 2 minutes, always there";
    let head = sheet::Head {
        title: "CAPTURE",
        word,
        color: None,
    };
    let id = Id::new("capture draft");
    let free = crate::ui::main_screen::deck::free(ctx);
    let bottom = free.map_or(ctx.content_rect().bottom(), |r| r.bottom());
    sheet::plate(ctx, id, cx, (head, bottom), m.u(13.3), |ui, room| {
        body(ui, cx, room, which == 3);
        false
    });
}

fn body(ui: &mut Ui, cx: &UiCtx, room: Rect, one: bool) {
    let m = cx.m;
    let painter = ui.painter().clone();
    let painter = &painter;
    let mut top = room.top();
    let mut strip = |h: f32, gap: f32| {
        let r = Rect::from_x_y_ranges(room.x_range(), top..=top + m.u(h));
        top = r.bottom() + m.u(gap);
        r
    };
    let green = gear::tint(cx, Tint::Green);
    let ochre = gear::tint(cx, Tint::Ochre);
    let steel = gear::tint(cx, Tint::Steel);

    // The whole memory, small: the last two minutes, with the part the window shows in a frame.
    let line = strip(1.45, 0.2);
    let from = line.with_max_x(line.left() + m.u(5.2));
    let light = gear::light(cx);
    let keys = [
        gear::Key::new("SONG", (!one).then_some(light)),
        gear::Key::new("TRACK", one.then_some(green)),
    ];
    gear::rail(ui, cx, Id::new("capture source"), from, &keys);
    let all = line.with_min_x(from.right() + m.u(0.2));
    gear::glass(painter, cx, all, m.u(0.2));
    let map = all.shrink2(vec2(m.u(0.25), m.u(0.2)));
    let step = m.u(0.1);
    let bars = (map.width() / step) as usize;
    for k in 0..bars {
        let f = k as f32 / bars as f32;
        // Silence, a take, silence, the take that ends now.
        let on = (0.12..0.3).contains(&f) || (0.42..0.5).contains(&f) || f > 0.66;
        let v = if on {
            0.35 + 0.6 * loud(f * 23.0)
        } else {
            0.02
        };
        let ink = if f > 0.72 {
            steel
        } else {
            gear::mix(steel, Color32::BLACK, 0.45)
        };
        let x = map.left() + (k as f32 + 0.5) * step;
        gear::wave_bar(
            painter,
            (x, step),
            (map.center().y, 0.5 * map.height()),
            (-v, v),
            ink,
        );
    }
    let seen = map
        .with_min_x(map.left() + 0.72 * map.width())
        .expand2(vec2(m.u(0.08), m.u(0.1)));
    gear::rim(painter, cx, seen, m.u(0.1), m.u(0.07));

    // The window: a ruler of bars that counts back from now, and a row for the sound, the notes and the knobs.
    let window = strip(5.7, 0.25);
    gear::glass(painter, cx, window, m.u(0.24));
    let names = m.u(2.5);
    let field = window
        .with_min_x(window.left() + names)
        .shrink2(vec2(m.u(0.12), m.u(0.1)));
    let ruler = field.with_max_y(field.top() + m.u(0.72));
    let rows = field.with_min_y(ruler.bottom());
    let x = |bar: f32| rows.left() + rows.width() * bar / 8.0;
    for b in 0..=32 {
        let bar = b % 4 == 0;
        let at = x(b as f32 / 4.0);
        let line = gear::grid(cx, gear::ink(cx, 1.0), if bar { 0.16 } else { 0.06 });
        painter.vline(at, rows.y_range(), egui::Stroke::new(m.t(), line));
        if bar && b < 32 {
            let text = format!("-{}", 8 - b / 4);
            let r = Rect::from_x_y_ranges(at + m.u(0.08)..=at + m.u(1.0), ruler.y_range());
            gear::label(
                painter,
                cx,
                r,
                Align2::LEFT_CENTER,
                &text,
                7,
                gear::ink(cx, 0.6),
            );
        }
    }
    let now = Rect::from_x_y_ranges(
        ruler.right() - m.u(1.2)..=ruler.right() - m.u(0.1),
        ruler.y_range(),
    );
    gear::label(
        painter,
        cx,
        now,
        Align2::RIGHT_CENTER,
        "NOW",
        7,
        gear::ink(cx, 0.9),
    );

    let shares: [f32; 3] = if one {
        [0.34, 0.36, 0.3]
    } else {
        [0.42, 0.33, 0.25]
    };
    let keep = if one { (4.0, 6.0) } else { (4.0, 8.0) };
    let inks = [if one { green } else { steel }, green, ochre];
    let texts: [(&str, &str); 3] = [
        ("SOUND", if one { "Wavetable" } else { "Master" }),
        ("NOTES", if one { "17 notes" } else { "2 tracks" }),
        ("KNOBS", if one { "Cutoff" } else { "3 knobs" }),
    ];
    let mut y = rows.top();
    for k in 0..3 {
        let h = rows.height() * shares[k];
        if h < 1.0 {
            continue;
        }
        let row = Rect::from_x_y_ranges(rows.x_range(), y..=y + h);
        y = row.bottom();
        // Its name with a lamp: a tap leaves the row out of what is kept.
        let head = row
            .with_min_x(window.left() + m.u(0.1))
            .with_max_x(rows.left() - m.u(0.12))
            .shrink2(vec2(0.0, m.u(0.05)));
        gear::seated(painter, cx, head, true);
        let mid = head.center().y;
        gear::lamp(
            painter,
            cx,
            pos2(head.left() + m.u(0.35), mid - m.u(0.2)),
            true,
            inks[k],
        );
        let word = head
            .with_min_x(head.left() + m.u(0.66))
            .with_max_x(head.right() - m.u(0.08));
        let up = word.with_max_y(mid);
        let low = word.with_min_y(mid + m.u(0.08));
        gear::label(
            painter,
            cx,
            up,
            Align2::LEFT_BOTTOM,
            texts[k].0,
            8,
            gear::engraved(cx, 0.95),
        );
        gear::label(
            painter,
            cx,
            low,
            Align2::LEFT_TOP,
            texts[k].1,
            7,
            gear::engraved(cx, 0.6),
        );
        if y < rows.bottom() - 1.0 {
            painter.hline(
                rows.x_range(),
                y,
                egui::Stroke::new(m.t(), Color32::from_black_alpha(150)),
            );
        }
        let inner = row.shrink2(vec2(0.0, m.u(0.16)));
        match k {
            0 => {
                let step = m.u(gear::WAVE_STEP);
                for n in 0..(inner.width() / step) as usize {
                    let at = inner.left() + (n as f32 + 0.5) * step;
                    let v = loud((at - rows.left()) / rows.width() * 8.0);
                    gear::wave_bar(
                        painter,
                        (at, step),
                        (inner.center().y, 0.5 * inner.height()),
                        (-0.92 * v, v),
                        inks[0],
                    );
                }
            }
            1 => {
                for (b, len, v) in NOTES {
                    let at = inner.bottom() - m.u(0.17) - v * (inner.height() - m.u(0.2));
                    let r = Rect::from_x_y_ranges(x(b)..=x(b + len), at..=at + m.u(0.17));
                    painter.rect_filled(r, m.u(0.03), green);
                    if !one && b > 3.0 {
                        let r = Rect::from_x_y_ranges(
                            x(b.floor())..=x(b.floor() + 0.45),
                            inner.bottom() - m.u(0.17)..=inner.bottom(),
                        );
                        painter.rect_filled(r, m.u(0.03), gear::tint(cx, Tint::Coral));
                    }
                }
            }
            _ => {
                let step = m.u(0.1);
                let mut line = Vec::new();
                for n in 0..(inner.width() / step) as usize {
                    let at = inner.left() + (n as f32 + 0.5) * step;
                    let v = turn((at - rows.left()) / rows.width() * 8.0);
                    let y = inner.bottom() - v * inner.height();
                    let bar = Rect::from_x_y_ranges(at..=at + 0.4 * step, y..=inner.bottom());
                    painter.rect_filled(bar, 0.0, ochre.gamma_multiply(0.3));
                    line.push(pos2(at, y));
                }
                painter.add(gear::wire(line, 1.4 * m.t(), ochre));
            }
        }
    }
    // What is not kept lies in the dark; the kept part stands between two metal posts one pulls, on the bars.
    let dark = Color32::from_black_alpha(140);
    painter.rect_filled(rows.with_max_x(x(keep.0)), 0.0, dark);
    painter.rect_filled(rows.with_min_x(x(keep.1)), 0.0, dark);
    let band = ruler
        .with_min_x(x(keep.0))
        .with_max_x(x(keep.1))
        .shrink2(vec2(0.0, m.u(0.1)));
    gear::seated(painter, cx, band, false);
    let text = format!("{} BARS", keep.1 as i32 - keep.0 as i32);
    gear::label(
        painter,
        cx,
        band,
        Align2::CENTER_CENTER,
        &text,
        7,
        gear::engraved(cx, 0.95),
    );
    for (at, side) in [(x(keep.0), 1.0), (x(keep.1), -1.0)] {
        let post = Rect::from_center_size(
            pos2(at + side * m.u(0.06), field.center().y),
            vec2(m.u(0.12), field.height()),
        );
        gear::cap(painter, cx, post);
        let hold = Rect::from_center_size(
            pos2(at + side * m.u(0.12), rows.center().y),
            vec2(m.u(0.3), m.u(1.1)),
        );
        gear::cap(painter, cx, hold);
        for k in -1..=1 {
            let c = hold.center() + vec2(0.0, m.u(0.16) * k as f32);
            let notch = Rect::from_center_size(c, vec2(m.u(0.16), m.u(0.04)));
            painter.rect_filled(notch, 0.0, Color32::from_black_alpha(130));
        }
    }

    // Listen, and how much: a tap takes the last bars that long.
    let row = strip(1.45, 0.25);
    let hear = row.with_max_x(row.left() + m.u(2.4));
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
        egui::Stroke::new(m.t(), play),
    ));
    let rest = row.with_min_x(hear.right() + m.u(0.2));
    let on = if one { 1 } else { 2 };
    let keys: Vec<gear::Key> = ["1 BAR", "2", "4", "8", "16", "ALL"]
        .into_iter()
        .enumerate()
        .map(|(k, t)| gear::Key::new(t, (k == on).then_some(light)))
        .collect();
    gear::rail(ui, cx, Id::new("capture length"), rest, &keys);

    // Where it goes: a tap keeps it and is there at once.
    let line = strip(0.62, 0.04);
    let quiet = gear::engraved(cx, 0.6);
    gear::label(painter, cx, line, Align2::LEFT_CENTER, "KEEP", 7, quiet);
    let hint = "or pull it up into the song";
    gear::label(painter, cx, line, Align2::RIGHT_CENTER, hint, 7, quiet);
    let place = Rect::from_x_y_ranges(
        room.x_range(),
        line.bottom() + m.u(0.04)..=room.bottom() - m.u(0.1),
    );
    gear::glass(painter, cx, place, m.u(0.24));
    let goals = [
        ("AS PLAYED", "notes, knobs"),
        ("SOUND", "new track"),
        ("SLICES", "slicer"),
        ("PADS", "drum kit"),
        ("SAMPLER", "on the keys"),
    ];
    let inner = place.shrink(m.u(0.12));
    let w = inner.width() / goals.len() as f32;
    for (k, (name, under)) in goals.iter().enumerate() {
        let slot =
            Rect::from_min_size(inner.min + vec2(w * k as f32, 0.0), vec2(w, inner.height()))
                .shrink(m.u(0.04));
        gear::seated(painter, cx, slot, false);
        let c = pos2(slot.center().x, slot.top() + 0.38 * slot.height());
        picture(painter, cx, c, [5, 6, 1, 2, 3][k]);
        let low = slot
            .with_min_y(slot.top() + 0.66 * slot.height())
            .shrink2(vec2(m.u(0.08), 0.0));
        gear::label(
            painter,
            cx,
            low,
            Align2::CENTER_TOP,
            name,
            8,
            gear::engraved(cx, 0.95),
        );
        let low = low.with_min_y(low.top() + m.u(0.42));
        gear::label(painter, cx, low, Align2::CENTER_TOP, under, 6, quiet);
    }
}

/// The sign of a place something kept goes to.
fn picture(painter: &Painter, cx: &UiCtx, c: egui::Pos2, k: usize) {
    let (m, ink) = (cx.m, gear::engraved(cx, 0.85));
    let bar = |x: f32, y: f32, w: f32, h: f32| {
        let r = Rect::from_center_size(c + vec2(m.u(x), m.u(y)), vec2(m.u(w), m.u(h)));
        painter.rect_filled(r, m.u(0.04), ink);
    };
    let wave = [0.2, 0.5, 0.34, 0.8, 0.44, 0.62, 0.24];
    match k {
        6 => {
            for (n, h) in wave.into_iter().enumerate() {
                bar(-0.51 + 0.14 * n as f32, 0.0, 0.07, h);
            }
            bar(0.62, 0.0, 0.34, 0.08);
            bar(0.62, 0.0, 0.08, 0.34);
        }
        1 => {
            for (n, h) in wave.into_iter().enumerate() {
                bar(-0.51 + 0.17 * n as f32, 0.0, 0.08, h);
            }
            bar(-0.085, 0.0, 0.04, 1.1);
            bar(0.255, 0.0, 0.04, 1.1);
        }
        2 => {
            for n in 0..6 {
                bar(
                    -0.36 + 0.36 * (n % 3) as f32,
                    -0.18 + 0.36 * (n / 3) as f32,
                    0.28,
                    0.28,
                );
            }
        }
        3 => {
            for n in 0..4 {
                bar(-0.39 + 0.26 * n as f32, 0.0, 0.2, 0.84);
            }
        }
        5 => {
            bar(-0.3, 0.22, 0.4, 0.15);
            bar(0.0, 0.0, 0.3, 0.15);
            bar(0.32, -0.22, 0.36, 0.15);
        }
        _ => {}
    }
}
