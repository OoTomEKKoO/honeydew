//! A field: a big value tile whose whole face is the slider (the audio clip's panel, `ui::sample_row`). Its name stands
//! over its value; the part up to the value (from the middle on a bipolar one) is tinted in the channel colour, with a
//! bright mark at the value itself. A drag anywhere on it moves the value by the travel, without a jump to the finger;
//! a double tap resets it, a long press opens the parameter menu.

use eframe::egui::{Align2, Color32, Pos2, Rect, Response, Ui, pos2, vec2};

use super::{Control, Law, drag_control};
use crate::ui::UiCtx;

/// The least travel over a field's whole range, U: a narrow field stays fine to set.
const TRAVEL: f32 = 9.0;
/// How much of the channel colour is in the tint.
const TINT: f32 = 0.42;

/// Text over a tile in `rect`: `name` small over `value`, both shrunk to fit. A tile under 2 U puts them closer.
pub fn name_and_value(ui: &Ui, cx: &UiCtx, rect: Rect, name: &str, value: &str, ink: Color32) {
    let m = cx.m;
    let u = m.u(1.0);
    let (h, w) = (rect.height(), rect.width() - 0.3 * u);
    let text = cx.theme.colors.text.to_color32();
    let line = |at: Pos2, s: &str, size: f32, color: Color32| {
        let fit = |size: f32| {
            let font = m.font_id_pt(size);
            ui.painter().layout_no_wrap(s.to_owned(), font, color)
        };
        let mut galley = fit(size);
        if galley.size().x > w && w > 0.0 {
            galley = fit((size * w / galley.size().x).max(5.0));
        }
        let at = Align2::CENTER_CENTER.anchor_size(at, galley.size()).min;
        ui.painter().galley(at, galley, color);
    };
    let c = rect.center().x;
    // The sizes in points of a 16 pt U.
    let scale = (h / (3.0 * u)).clamp(0.55, 1.0);
    line(
        pos2(c, rect.top() + h * 0.25),
        name,
        (8.0 * scale).max(6.5),
        text.gamma_multiply(0.7),
    );
    line(
        pos2(c, rect.top() + h * 0.6),
        value,
        (14.0 * scale).max(9.0),
        ink,
    );
}

/// The field of `c` (its label is the name) with `value`, shown as `text` reads it. `c.bipolar` fills from the middle.
pub fn field(
    ui: &mut Ui,
    cx: &UiCtx,
    c: &Control,
    value: &mut f32,
    text: impl Fn(f32) -> String,
) -> Response {
    let (m, colors) = (cx.m, &cx.theme.colors);
    let law = Law::Track {
        len: c.rect.width().max(m.u(TRAVEL)),
        horizontal: true,
    };
    // It writes its value itself.
    let written = Control {
        value_text: true,
        ..*c
    };
    let (response, v) = drag_control(ui, cx, &written, value, law, &text);
    let (r, corner) = (c.rect, m.u(0.35));
    let tile = colors.menu_fill.to_color32();
    let ink = colors.text.to_color32();
    let painter = ui.painter();
    painter.rect_filled(r, corner, tile);
    let x = |v: f32| r.left() + r.width() * v;
    let from = if c.bipolar { 0.5 } else { 0.0 };
    let fill = Rect::from_x_y_ranges(x(v.min(from))..=x(v.max(from)), r.y_range());
    let tint = c.channel.gamma_multiply(TINT);
    (painter.with_clip_rect(fill.intersect(painter.clip_rect()))).rect_filled(r, corner, tint);
    // The mark at the value, along the tile's foot.
    let half = m.u(0.07).max(1.0);
    let at = x(v).clamp(r.left() + corner, r.right() - corner);
    let foot = r.height() * 0.2;
    let mark = Rect::from_center_size(pos2(at, r.bottom() - foot * 0.75), vec2(2.0 * half, foot));
    painter.rect_filled(mark, half, c.channel);
    name_and_value(ui, cx, r, c.label, &text(v), ink);
    response
}
