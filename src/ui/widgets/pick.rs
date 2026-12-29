//! The field that opens a list, the same wherever a card has one: a trough with the name of what is chosen here over the
//! value, and at its right the sign of a list in the track's colour. No metal: that is what a tap switches.

use eframe::egui::{Align2, Color32, Id, Painter, Rect, Sense, Ui, pos2, vec2};

use super::spinner::{combo_info, item_popup, open_popup};
use super::{Control, gear};
use crate::ui::{UiCtx, focus};

/// The field's face: `cap` over `value`, and the sign of a list when it opens one.
pub(crate) fn paint(
    painter: &Painter,
    cx: &UiCtx,
    rect: Rect,
    (cap, value): (&str, &str),
    list: Option<Color32>,
    down: bool,
) {
    let m = cx.m;
    gear::trough(painter, cx, rect);
    if down {
        painter.rect_filled(rect, m.u(0.24), Color32::from_white_alpha(12));
    }
    let inner = rect.shrink2(vec2(m.u(0.28), m.u(0.14)));
    let room = match list {
        Some(ink) => {
            let at = pos2(inner.right() - m.u(0.3), inner.center().y);
            gear::list_sign(painter, cx, at, ink);
            inner.with_max_x(inner.right() - m.u(0.65))
        }
        None => inner,
    };
    let (up, low) = room.split_top_bottom_at_fraction(0.42);
    let left = Align2::LEFT_CENTER;
    gear::label(painter, cx, up, left, cap, 6, gear::ink(cx, 0.5));
    gear::label(painter, cx, low, left, value, 9, gear::ink(cx, 1.0));
}

/// The field under `id`: a tap opens the list of `items` with `current` marked; the one that is picked.
pub(crate) fn pick(
    ui: &mut Ui,
    cx: &UiCtx,
    (id, rect): (Id, Rect),
    cap: &str,
    items: &[&str],
    current: usize,
    ink: Color32,
) -> Option<usize> {
    let c = Control::new(id, rect, cap, ink, 0.0);
    let response = focus::interact(ui, rect, id, Sense::click());
    if response.clicked() {
        open_popup(ui, id, rect.center());
        crate::haptics::fine(ui.ctx());
    }
    let picked = item_popup(ui, cx, &c, items, current).filter(|&k| k != current);
    if picked.is_some() {
        crate::haptics::fine(ui.ctx());
    }
    let value = items.get(picked.unwrap_or(current)).copied();
    let value = value.unwrap_or_default();
    response.widget_info(|| combo_info(&c, value));
    let down = response.is_pointer_button_down_on();
    paint(ui.painter(), cx, rect, (cap, value), Some(ink), down);
    picked
}
