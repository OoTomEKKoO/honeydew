//! The theme editor's picture: a small panel of the app's own parts that has everything the editor can change
//! ([`crate::theme::look::Look`]) in one place (owner, 27.12.). It takes no touch.

use eframe::egui::{Align2, Color32, Id, Painter, Rect, Shape, Stroke, Ui, UiBuilder, pos2, vec2};

use crate::theme::Tint;
use crate::ui::UiCtx;
use crate::ui::housing;
use crate::ui::settings_tab::rail_of;
use crate::ui::widgets::{self, Control, ParamMenu, gear};

/// The strips of the mixer: their names and colours, how loud they are, their faders.
const STRIPS: [(&str, Tint, f32, f32); 3] = [
    ("Drums", Tint::Red, 0.94, 0.8),
    ("Bass", Tint::Orange, 0.6, 0.62),
    ("Pad", Tint::Sky, 0.42, 0.7),
];
/// The knobs of the module, their values and whether they turn both ways from the middle.
const KNOBS: [(&str, f32, bool); 4] = [
    ("CUTOFF", 0.68, false),
    ("RESO", 0.35, false),
    ("PAN", 0.7, true),
    ("DRIVE", 0.0, false),
];

/// Draws it in `rect`.
pub(super) fn show(ui: &mut Ui, cx: &UiCtx, rect: Rect) {
    let m = cx.m;
    gear::glass(ui.painter(), cx, rect, m.u(0.28));
    let inner = rect.shrink(m.u(0.09));
    let mut ui = ui.new_child(UiBuilder::new().max_rect(inner).id_salt("theme picture"));
    ui.set_clip_rect(inner.intersect(ui.clip_rect()));
    ui.disable();
    ui.set_opacity(1.0);
    let painter = ui.painter().clone();
    let back = cx.theme.colors.background.to_color32();
    painter.rect_filled(inner, m.u(0.2), back);
    // The song over the housing, and the keyboard at its foot.
    let song = inner.with_max_y(inner.top() + (0.24 * inner.height()).max(m.u(1.6)));
    clips(&painter, cx, song);
    let outer = inner.with_min_y(song.bottom());
    housing::body(&painter, cx, outer);
    let room = outer.shrink2(vec2(m.u(0.3), m.u(0.4)));
    let foot = (0.17 * room.height()).max(m.u(1.1));
    let (up, board) = room.split_top_bottom_at_y(room.bottom() - foot);
    keyboard(&painter, cx, board);
    let up = up.with_max_y(up.bottom() - m.u(0.3));
    let (mixer, module) = up.split_left_right_at_fraction(0.38);
    strips(&mut ui, cx, mixer);
    controls(&mut ui, cx, module.with_min_x(module.left() + m.u(0.45)));
}

/// Two clips on the grid, one of notes and one of a sound, and the playhead.
fn clips(painter: &Painter, cx: &UiCtx, rect: Rect) {
    let m = cx.m;
    let x = |bar: f32| rect.left() + rect.width() * bar / 16.0;
    for k in 1..16 {
        let strong = if k % 4 == 0 { 0.16 } else { 0.07 };
        let line = Stroke::new(m.t() * 0.6, gear::grid(cx, gear::ink(cx, 1.0), strong));
        painter.vline(x(k as f32), rect.y_range(), line);
    }
    let body = cx.theme.options.playlist_track_background_transparency;
    let lane = rect.shrink2(vec2(0.0, m.u(0.18)));
    let clip = |from: f32, to: f32, tint: Tint, name: &str| {
        let color = gear::tint(cx, tint);
        let r = Rect::from_x_y_ranges(x(from)..=x(to), lane.y_range());
        let head = r.with_max_y(r.top() + m.u(0.72));
        painter.rect_filled(r, m.u(0.1), color.gamma_multiply(body));
        let edge = Stroke::new(m.t() * 0.6, color.gamma_multiply(0.75));
        painter.rect_stroke(r, m.u(0.1), edge, eframe::egui::StrokeKind::Inside);
        painter.rect_filled(head, m.u(0.1), color);
        let word = head.with_min_x(head.left() + m.u(0.15));
        let ink = Color32::from_rgb(0x17, 0x18, 0x1b);
        gear::label(painter, cx, word, Align2::LEFT_CENTER, name, 8, ink);
        let room = r.with_min_y(head.bottom()).shrink(m.u(0.14));
        (room, gear::mix(color, Color32::WHITE, 0.25))
    };
    let (room, ink) = clip(0.5, 7.5, Tint::Green, "Wavetable");
    for (k, row) in [2, 0, 1, 3, 1, 0, 2].into_iter().enumerate() {
        let (w, h) = (room.width() / 7.0, room.height() / 4.0);
        let at = room.min + vec2(k as f32 * w, row as f32 * h);
        let note = Rect::from_min_size(at, vec2(0.8 * w, 0.62 * h));
        painter.rect_filled(note, 0.0, ink);
    }
    let (room, ink) = clip(8.0, 15.5, Tint::Violet, "Break 120");
    let step = m.u(gear::WAVE_STEP);
    for k in 0..(room.width() / step) as usize {
        let f = k as f32 * step / room.width();
        let beat = (1.0 - (f * 8.0).fract()).powi(3);
        let v = beat * (0.62 + 0.38 * (k as f32 * 1.7).sin());
        let at = (room.left() + (k as f32 + 0.5) * step, step);
        let span = (room.center().y, room.height() / 2.0);
        gear::wave_bar(painter, at, span, (-v, v), ink);
    }
    let line = Stroke::new(m.t(), gear::ink(cx, 1.0));
    painter.vline(x(5.2), rect.y_range(), line);
}

/// A control of the picture: no menu, nothing written by itself.
fn control(id: &'static str, k: usize, rect: Rect, light: Color32) -> Control<'static> {
    Control {
        gear: true,
        value_text: false,
        menu: ParamMenu::Unbound,
        ..Control::new(
            Id::new(("theme picture", id, k)),
            rect,
            "",
            light,
            widgets::UNITY,
        )
    }
}

/// Two or three strips of the mixer: a name, the fader on its scale and the level.
fn strips(ui: &mut Ui, cx: &UiCtx, rect: Rect) {
    let m = cx.m;
    // As many as have room for their scales' names.
    let n = if rect.width() < m.u(6.75) { 2 } else { 3 };
    let wide = rect.width() / n as f32;
    for (k, (name, tint, level, fader)) in STRIPS.into_iter().take(n).enumerate() {
        let color = gear::tint(cx, tint);
        let at = pos2(rect.left() + k as f32 * wide, rect.top());
        let strip = Rect::from_min_size(at, vec2(wide, rect.height()));
        let strip = strip.shrink2(vec2(m.u(0.14), 0.0));
        let head = strip.with_max_y(strip.top() + m.u(0.85));
        gear::glass(ui.painter(), cx, head, m.u(0.12));
        let plate = head.shrink(m.u(0.08));
        ui.painter().rect_filled(plate, m.u(0.06), color);
        let ink = Color32::from_rgb(0x17, 0x18, 0x1b);
        gear::label(ui.painter(), cx, plate, Align2::CENTER_CENTER, name, 7, ink);
        let body = strip.with_min_y(head.bottom() + m.u(0.2));
        let bars = body.with_min_x(body.right() - m.u(0.48));
        let c = control("fader", k, body.with_max_x(bars.left() - m.u(0.16)), color);
        let scale = &crate::ui::mixer::housed::DBS;
        let parts = (bars, [level, 0.92 * level], &scale[..]);
        gear::mix_fader(ui, cx, &c, &mut fader.clone(), |_| String::new(), parts);
    }
}

/// A module's plate: knobs, a slider and a row of keys.
fn controls(ui: &mut Ui, cx: &UiCtx, rect: Rect) {
    let m = cx.m;
    let light = cx.theme.colors.accent.to_color32();
    let keys = rect.with_min_y(rect.bottom() - m.u(1.35).min(0.27 * rect.height()));
    let row = keys.translate(vec2(0.0, -keys.height() - m.u(0.12)));
    let dials = rect.with_max_y(row.top() - m.u(0.05));
    let wide = dials.width() / KNOBS.len() as f32;
    for (k, (name, v, both)) in KNOBS.into_iter().enumerate() {
        let at = pos2(dials.left() + k as f32 * wide, dials.top());
        let cell = Rect::from_min_size(at, vec2(wide, dials.height()));
        let (word, dial) = cell.split_top_bottom_at_y(cell.top() + m.u(0.7));
        let ink = gear::engraved(cx, 0.8);
        gear::label(ui.painter(), cx, word, Align2::CENTER_CENTER, name, 7, ink);
        let c = Control {
            bipolar: both,
            ..control("knob", k, dial, light)
        };
        let d = (0.98 * dial.height())
            .min(0.96 * dial.width())
            .min(m.u(4.2));
        gear::knob_face(ui.painter(), cx, dial.center(), d, v, &c, false);
    }
    let word = row.with_max_x(row.left() + m.u(2.2));
    let ink = gear::engraved(cx, 0.8);
    gear::label(ui.painter(), cx, word, Align2::LEFT_CENTER, "MIX", 7, ink);
    let c = control("slider", 0, row.with_min_x(word.right()), light);
    widgets::h_slider(ui, cx, &c, &mut 0.62, |_| String::new());
    let items = [(0, "SAW"), (1, "SQUARE"), (2, "SINE")];
    // Room at its right end for Play.
    let play = keys.with_min_x(keys.right() - m.u(2.4));
    let rail = keys.with_max_x(play.left() - m.u(0.25));
    rail_of(ui, cx, Id::new("theme picture rail"), rail, &items, 0);
    gear::glass(ui.painter(), cx, play, m.u(0.2));
    gear::raised(ui.painter(), cx, play.shrink(m.u(0.07)), None);
    let (c, r) = (play.center(), 0.24 * play.height());
    let tip = [vec2(-0.8, -1.0), vec2(1.0, 0.0), vec2(-0.8, 1.0)].map(|p| c + r * p);
    let ink = cx.theme.play().to_color32();
    (ui.painter()).add(Shape::convex_polygon(tip.to_vec(), ink, Stroke::NONE));
}

/// Two octaves of the keyboard.
fn keyboard(painter: &Painter, cx: &UiCtx, rect: Rect) {
    gear::glass(painter, cx, rect, cx.m.u(0.14));
    keys(painter, cx, rect.shrink(cx.m.u(0.08)), 15, cx.theme);
}

/// `n` white keys in `r` and the black ones between them, in the colours of `theme`.
pub(super) fn keys(painter: &Painter, cx: &UiCtx, r: Rect, n: usize, theme: &crate::theme::Theme) {
    let (m, c) = (cx.m, &theme.colors);
    let w = r.width() / n as f32;
    for k in 0..n {
        let at = pos2(r.left() + k as f32 * w, r.top());
        let key = Rect::from_min_size(at, vec2(w, r.height()));
        let key = key.shrink2(vec2(0.3 * m.t(), 0.0));
        painter.rect_filled(key, m.u(0.05), c.white_key.to_color32());
    }
    for k in (1..n).filter(|k| ![0, 3].contains(&(k % 7))) {
        let x = r.left() + k as f32 * w;
        let y = r.top()..=r.top() + 0.6 * r.height();
        let key = Rect::from_x_y_ranges(x - 0.3 * w..=x + 0.3 * w, y);
        painter.rect_filled(key, 0.0, c.black_key.to_color32());
    }
}
