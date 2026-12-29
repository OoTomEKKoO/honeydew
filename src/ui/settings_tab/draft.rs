//! Draft of the PERFORMANCE page (a picture only).
use super::*;
use crate::theme::Tint;
use crate::ui::widgets::gear;
use eframe::egui::{Align2, Color32, Rect, Ui, pos2, vec2};

thread_local!(pub(crate) static ON: std::cell::Cell<bool> = const { std::cell::Cell::new(false) });

fn bar(ui: &Ui, cx: &UiCtx, r: Rect, v: f32, ink: Color32) {
    let m = cx.m;
    let p = ui.painter();
    gear::glass(p, cx, r, m.u(0.08));
    let hole = r.shrink2(vec2(m.u(0.1), m.u(0.1)));
    let n = (hole.width() / m.u(0.16)).floor();
    let step = hole.width() / n;
    for k in 0..n as usize {
        let on = (k as f32) < v * n;
        let x = hole.left() + k as f32 * step;
        let l = Rect::from_min_size(pos2(x, hole.top()), vec2(0.68 * step, hole.height()));
        p.rect_filled(l, 0.0, if on { ink } else { gear::shade(cx, -0.2) });
    }
}

pub(crate) fn show(ui: &mut Ui, cx: &UiCtx, column: Rect) {
    let m = cx.m;
    let u = |v: f32| m.u(v);
    let mut y = column.top();
    let p = ui.painter().clone();
    let put =
        |r: Rect, a: Align2, t: &str, pts: u8, ink: Color32| gear::label(&p, cx, r, a, t, pts, ink);
    let (hi, mid, low) = (gear::ink(cx, 0.95), gear::ink(cx, 0.72), gear::ink(cx, 0.5));
    let green = gear::hue(Tint::Green);
    let head = |y: &mut f32, t: &str| {
        let r = Rect::from_x_y_ranges(
            column.left() + u(0.1)..=column.right(),
            *y + u(0.2)..=*y + u(0.95),
        );
        put(r, Align2::LEFT_CENTER, t, 8, gear::ink(cx, 0.55));
        *y += u(0.95);
    };
    let plate = |y: f32, h: f32| {
        let r = Rect::from_x_y_ranges(column.x_range(), y..=y + u(h));
        gear::front(&p, cx, r, u(0.2));
        r
    };

    head(&mut y, "NOW");
    let r = plate(y, 7.3);
    let w = r.shrink(u(0.26));
    gear::glass(&p, cx, w, u(0.2));
    let cells = [
        ("SOUND", "23", "%"),
        ("PICTURE", "60", "FPS"),
        ("DRAWING", "3.1", "ms"),
        ("DROPOUTS", "0", ""),
    ];
    let cw = w.width() / 4.0;
    for (i, (name, v, unit)) in cells.into_iter().enumerate() {
        let c = Rect::from_min_size(
            pos2(w.left() + i as f32 * cw + u(0.4), w.top() + u(0.3)),
            vec2(cw - u(0.5), u(1.9)),
        );
        put(
            c.with_max_y(c.top() + u(0.6)),
            Align2::LEFT_CENTER,
            name,
            7,
            low,
        );
        let line = c.with_min_y(c.top() + u(0.65));
        put(line, Align2::LEFT_CENTER, v, 17, hi);
        let x = line.left() + gear::width(&p, cx, v, 17.0) + u(0.15);
        put(
            line.with_min_x(x)
                .with_max_y(line.bottom() - u(0.02))
                .with_min_y(line.top() + u(0.2)),
            Align2::LEFT_CENTER,
            unit,
            8,
            mid,
        );
    }
    let g = Rect::from_min_max(
        pos2(w.left() + u(0.4), w.top() + u(2.7)),
        pos2(w.right() - u(0.4), w.bottom() - u(0.8)),
    );
    for k in 0..=2 {
        let y = g.bottom() - g.height() * k as f32 / 2.0;
        p.hline(g.x_range(), y, (1.0 / m.ppp(), gear::ink(cx, 0.1)));
    }
    let n = 120;
    for k in 0..n {
        let t = k as f32;
        let playing = k > 34;
        let v = if playing {
            0.22 + 0.05 * (t * 0.5).sin()
                + 0.04 * (t * 1.7).sin()
                + if (76..92).contains(&k) { 0.27 } else { 0.0 }
        } else {
            0.03
        };
        let x = g.left() + g.width() * (t + 0.5) / n as f32;
        let b = Rect::from_x_y_ranges(
            x - u(0.05)..=x + u(0.05),
            g.bottom() - g.height() * v..=g.bottom(),
        );
        p.rect_filled(b, 0.0, green);
    }
    let foot = Rect::from_min_max(
        pos2(g.left(), g.bottom()),
        pos2(g.right(), w.bottom() - u(0.05)),
    );
    put(foot, Align2::LEFT_CENTER, "1 MINUTE AGO", 7, low);
    put(foot, Align2::RIGHT_CENTER, "NOW", 7, low);
    y = r.bottom() + u(0.3);

    head(&mut y, "TRACKS");
    let tracks: [(&str, Tint, f32, bool); 5] = [
        ("Bass", Tint::Green, 0.42, true),
        ("Pads", Tint::Ochre, 0.27, false),
        ("Vocal chop", Tint::Violet, 0.16, false),
        ("Drums", Tint::Red, 0.09, false),
        ("Master", Tint::Sky, 0.06, false),
    ];
    let mods = [
        ("Wavetable Osc", 0.62),
        ("FM", 0.21),
        ("Filter One", 0.12),
        ("Reverb", 0.05),
    ];
    let (rh, sh) = (1.5, 1.05);
    let r = plate(y, rh * 5.0 + sh * 4.0 + 0.45);
    let mut ty = r.top();
    for (i, (name, tint, share, open)) in tracks.into_iter().enumerate() {
        let l = Rect::from_x_y_ranges(r.x_range(), ty..=ty + u(rh));
        if i > 0 {
            gear::joint(&p, cx, l.x_range(), l.top());
        }
        let ink = gear::hue(tint);
        let mark =
            Rect::from_center_size(pos2(l.left() + u(0.45), l.center().y), vec2(u(0.1), u(0.8)));
        p.rect_filled(mark, u(0.04), ink);
        put(
            l.with_min_x(l.left() + u(0.8))
                .with_max_x(l.left() + u(6.6)),
            Align2::LEFT_CENTER,
            name,
            10,
            hi,
        );
        let b = Rect::from_x_y_ranges(
            l.left() + u(6.9)..=l.right() - u(2.3),
            l.center().y - u(0.28)..=l.center().y + u(0.28),
        );
        bar(ui, cx, b, share / 0.5, ink);
        let pct = format!("{} %", (share * 23.0_f32).round());
        put(
            l.with_max_x(l.right() - u(0.45)),
            Align2::RIGHT_CENTER,
            &pct,
            10,
            hi,
        );
        ty = l.bottom();
        if open {
            let hole = Rect::from_x_y_ranges(
                r.left() + u(0.26)..=r.right() - u(0.26),
                ty..=ty + u(sh * 4.0 + 0.2),
            );
            gear::glass(&p, cx, hole, u(0.18));
            for (k, (name, v)) in mods.into_iter().enumerate() {
                let l = Rect::from_x_y_ranges(
                    hole.x_range(),
                    hole.top() + u(0.1 + sh * k as f32)..=hole.top() + u(0.1 + sh * (k + 1) as f32),
                );
                put(
                    l.with_min_x(r.left() + u(0.8))
                        .with_max_x(r.left() + u(6.6)),
                    Align2::LEFT_CENTER,
                    name,
                    9,
                    mid,
                );
                let whole = Rect::from_x_y_ranges(
                    r.left() + u(7.0)..=r.right() - u(2.4),
                    l.center().y - u(0.09)..=l.center().y + u(0.09),
                );
                p.rect_filled(whole, u(0.05), gear::ink(cx, 0.08));
                p.rect_filled(
                    whole.with_max_x(whole.left() + whole.width() * v),
                    u(0.05),
                    ink.gamma_multiply(0.85),
                );
                let pct = format!("{:.1} %", v * share * 23.0);
                put(
                    l.with_max_x(r.right() - u(0.45)),
                    Align2::RIGHT_CENTER,
                    &pct,
                    9,
                    mid,
                );
            }
            ty = hole.bottom() + u(0.25);
        }
    }
    y = r.bottom() + u(0.3);

    head(&mut y, "WHAT KEEPS THE PICTURE MOVING");
    let movers = [
        ("Playhead", "60 a second"),
        ("Compressor on Pads", "60 a second"),
        ("Picked clip", "8 a second"),
    ];
    let r = plate(y, 1.3 * 3.0);
    for (i, (name, v)) in movers.into_iter().enumerate() {
        let l = Rect::from_x_y_ranges(
            r.x_range(),
            r.top() + u(1.3 * i as f32)..=r.top() + u(1.3 * (i + 1) as f32),
        );
        if i > 0 {
            gear::joint(&p, cx, l.x_range(), l.top());
        }
        put(
            l.with_min_x(l.left() + u(0.45)),
            Align2::LEFT_CENTER,
            name,
            10,
            hi,
        );
        put(
            l.with_max_x(l.right() - u(0.45)),
            Align2::RIGHT_CENTER,
            v,
            10,
            mid,
        );
    }
    y = r.bottom() + u(0.3);

    head(&mut y, "SAVE POWER");
    let r = plate(y, 3.35);
    let l = r.shrink2(vec2(u(0.45), 0.0));
    put(
        l.with_max_y(r.top() + u(1.05)),
        Align2::LEFT_CENTER,
        "Sound sleeps when nothing plays",
        10,
        hi,
    );
    put(
        l.with_min_y(r.top() + u(0.9)).with_max_y(r.top() + u(1.55)),
        Align2::LEFT_CENTER,
        "The first note wakes it",
        7,
        low,
    );
    let rail = Rect::from_x_y_ranges(l.x_range(), r.top() + u(1.75)..=r.top() + u(3.05));
    gear::trough(&p, cx, rail);
    let kw = rail.width() / 3.0;
    for (i, name) in ["NEVER", "IN BACKGROUND", "ALSO AFTER 30 S"]
        .into_iter()
        .enumerate()
    {
        let k = Rect::from_min_size(rail.min + vec2(kw * i as f32, 0.0), vec2(kw, rail.height()))
            .shrink(u(0.06));
        let on = i == 1;
        if !on {
            gear::key_cap(&p, cx, k, None, false);
        }
        put(
            k,
            Align2::CENTER_CENTER,
            name,
            9,
            if on { green } else { gear::engraved(cx, 0.8) },
        );
    }
}
