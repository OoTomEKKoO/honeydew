//! The field that opens a list, the same wherever a card has one: a trough with the name of what is chosen here over the
//! value, and at its right the sign of a list in the track's colour. No metal: that is what a tap switches.

use eframe::egui::{Align2, Color32, Id, Painter, Rect, Sense, Ui, pos2, vec2};

use super::picture::Picture;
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
    pick_pictured(ui, cx, (id, rect), cap, items, current, ink, None)
}

/// What a field with pictures shows of what is chosen, and of each item in its list.
pub(crate) struct Pictures<'a> {
    pub now: &'a Picture,
    pub of: &'a dyn Fn(usize) -> Picture,
    /// A few words under each name of the list; none where they are empty.
    pub says: &'a dyn Fn(usize) -> &'static str,
}

/// [`pick`] with a small picture in the trough beside the name, and one beside every name of the list.
#[expect(clippy::too_many_arguments)]
pub(crate) fn pick_pictured(
    ui: &mut Ui,
    cx: &UiCtx,
    (id, rect): (Id, Rect),
    cap: &str,
    items: &[&str],
    current: usize,
    ink: Color32,
    pictures: Option<Pictures>,
) -> Option<usize> {
    let c = Control::new(id, rect, cap, ink, 0.0);
    let response = focus::interact(ui, rect, id, Sense::click());
    if response.clicked() {
        open_popup(ui, id, rect.center());
        crate::haptics::fine(ui.ctx());
    }
    let picked = match &pictures {
        Some(p) => super::spinner::pictured_popup(ui, cx, &c, items, p, current, ink),
        None => item_popup(ui, cx, &c, items, current),
    }
    .filter(|&k| k != current);
    if picked.is_some() {
        crate::haptics::fine(ui.ctx());
    }
    let value = items.get(picked.unwrap_or(current)).copied();
    let value = value.unwrap_or_default();
    response.widget_info(|| combo_info(&c, value));
    let down = response.is_pointer_button_down_on();
    paint(ui.painter(), cx, rect, (cap, value), Some(ink), down);
    if let Some(p) = pictures {
        let m = cx.m;
        // From the longest name to the sign of the list: as much picture as there is room for, and never a name behind it.
        let names = items.iter().map(|n| gear::width(ui.painter(), cx, n, 9.0));
        let left = rect.left() + m.u(0.48) + names.fold(0.0, f32::max);
        let hole = Rect::from_x_y_ranges(
            left..=rect.right() - m.u(1.05),
            rect.top() + m.u(0.2)..=rect.bottom() - m.u(0.2),
        );
        // A field hardly wider than its name has pictures only in its list.
        if hole.width() > m.u(1.0) {
            super::picture::paint(ui.painter(), cx, hole, p.now, ink);
        }
    }
    picked
}

/// Only what a tap on `rect` does: the list of `items` with `current` marked, and the one that is picked. Its face is the
/// caller's; the second says whether a finger is on it.
pub(crate) fn choose(
    ui: &mut Ui,
    cx: &UiCtx,
    (id, rect): (Id, Rect),
    cap: &str,
    items: &[&str],
    current: usize,
    ink: Color32,
) -> (Option<usize>, bool) {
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
    response.widget_info(|| combo_info(&c, value.unwrap_or_default()));
    (picked, response.is_pointer_button_down_on())
}
