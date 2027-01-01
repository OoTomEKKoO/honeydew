//! The rack's strip: the modules' names side by side over the cards, the ones on screen as raised keys with a light in the
//! channel's colour. A tap goes to that module, a double tap folds or unfolds it, and `+` at the end adds one. In a
//! portrait window the strip is the sheet's handle as well: pulled up or down it moves the sheet, along it slides the
//! names when there are more of them than fit. On a phone on its side it stands beside the cards, higher than wide, with the
//! modules' signs alone.

use eframe::egui::{Align2, Color32, Id, Rect, Sense, Stroke, StrokeKind, Ui, pos2, vec2};

use crate::metrics::Metrics;
use crate::ui::UiCtx;
use crate::ui::widgets::gear;

/// The narrowest and the widest a name gets, and the `+` after the last one, in U.
const MIN_TAB: f32 = 3.3;
const MAX_TAB: f32 = 5.0;
const PLUS: f32 = 1.5;
/// The height of a sign on a standing strip, in its widths.
const STAND: f32 = 0.92;
/// A name's font, in points.
const FONT: u8 = 9;

/// One module on the strip.
#[derive(Clone, Debug)]
pub(super) struct Tab {
    pub id: i32,
    pub name: String,
    pub sign: super::glyph::Sign,
    pub enabled: bool,
    /// Its card is on screen.
    pub shown: bool,
}

/// What a tap on the strip asks for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Tap {
    Go(usize),
    Fold(usize),
    Add,
}

/// Where a hand left the names: how far they are slid (points), and the module that was the active one then. Another one
/// becoming active ends it, and the strip follows by itself again.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(super) struct Slid {
    offset: Option<(f32, usize)>,
    /// Let go, the names glide on to where one of them starts at the strip's edge.
    glide: Option<f32>,
    /// The running drag goes along the strip, not up or down.
    pub along: bool,
}

impl Slid {
    /// The hand moved the names by `dx` points on a strip of `n` modules in `area`.
    /// Whether another name came to the edge, and whether the strip came to its end.
    pub fn slide(
        &mut self,
        area: Rect,
        m: &Metrics,
        n: usize,
        active: usize,
        dx: f32,
    ) -> (bool, bool) {
        let (rects, at, max) = places(area, m, n, active, self.offset_for(active));
        let to = (at - dx).clamp(0.0, max);
        self.offset = Some((to, active));
        self.glide = None;
        let wide = long(area, rects[0]);
        let name = |x: f32| (x / wide).round();
        let end = |x: f32| x <= 0.0 || x >= max;
        (name(at) != name(to), !end(at) && end(to))
    }

    /// The hand let go: the names go on to the nearest place where one starts at the edge, a flick of `speed` points a
    /// second to one farther on.
    pub fn let_go(&mut self, area: Rect, m: &Metrics, n: usize, active: usize, speed: f32) {
        let (rects, at, max) = places(area, m, n, active, self.offset_for(active));
        let wide = long(area, rects[0]);
        let aim = at - 0.12 * speed;
        let to = (aim / wide).round() * wide;
        // The end is a place of its own: the last names and the `+` show whole there.
        let to = if (max - aim).abs() < (to - aim).abs() || to > max {
            max
        } else {
            to
        };
        self.glide = Some(to.clamp(0.0, max));
    }

    /// A frame of the glide, the share `k` of the way: whether it goes on, and whether it arrived just now.
    pub fn glide(&mut self, k: f32) -> (bool, bool) {
        let (Some(to), Some((at, _))) = (self.glide, self.offset.as_mut()) else {
            return (false, false);
        };
        *at += (to - *at) * k;
        if (to - *at).abs() > 0.5 {
            return (true, false);
        }
        *at = to;
        self.glide = None;
        (false, true)
    }

    fn offset_for(&self, active: usize) -> Option<f32> {
        self.offset.filter(|o| o.1 == active).map(|o| o.0)
    }
}

/// Whether the strip in `area` stands ([`places`]).
fn stands(area: Rect) -> bool {
    area.height() > area.width()
}

/// How long the key `r` is along the strip in `area`.
fn long(area: Rect, r: Rect) -> f32 {
    if stands(area) { r.height() } else { r.width() }
}

/// `r` with its two axes changed for each other.
fn turned(r: Rect) -> Rect {
    Rect::from_min_max(pos2(r.top(), r.left()), pos2(r.bottom(), r.right()))
}

/// The rects of `n` names and the `+` after them in `area`, how far they are slid and how far they can be (points).
/// Without a hand's `offset` the `active` one is kept in the middle.
fn places(
    area: Rect,
    m: &Metrics,
    n: usize,
    active: usize,
    offset: Option<f32>,
) -> (Vec<Rect>, f32, f32) {
    // A standing strip is a lying one of square keys, turned.
    let down = stands(area);
    let area = if down { turned(area) } else { area };
    let plus = if down {
        STAND * area.height()
    } else {
        m.u(PLUS)
    };
    let least = if down { plus } else { m.u(MIN_TAB) };
    let most = if down { plus } else { m.u(MAX_TAB) };
    let width = ((area.width() - plus) / n.max(1) as f32).clamp(least, most);
    let max = (n as f32 * width + plus - area.width()).max(0.0);
    let middle = (active as f32 + 0.5) * width - area.width() / 2.0;
    let at = offset.unwrap_or(middle).clamp(0.0, max);
    let rects = (0..=n)
        .map(|i| {
            let left = area.left() + i as f32 * width - at;
            let w = if i == n { plus } else { width };
            let r = Rect::from_min_size(pos2(left, area.top()), vec2(w, area.height()));
            if down { turned(r) } else { r }
        })
        .collect();
    (rects, at, max)
}

/// The housing's trough for `n` names in `room`, and the `plus` after them: as wide as they need.
pub(super) fn seat(m: &Metrics, room: Rect, n: usize, plus: bool) -> Rect {
    let more = f32::from(u8::from(plus));
    if stands(room) {
        let high = STAND * room.width() * (n as f32 + more) + m.u(0.12);
        return room.with_max_y(room.bottom().min(room.top() + high));
    }
    let wide = m.u(MAX_TAB * n as f32 + more * PLUS + 0.16);
    room.with_max_x(room.right().min(room.left() + wide))
}

/// Draws [`seat`]'s trough: the area the names lie in.
pub(super) fn trough(ui: &Ui, cx: &UiCtx, room: Rect, n: usize, plus: bool) -> Rect {
    let m = cx.m;
    let seat = seat(m, room, n, plus);
    gear::glass(ui.painter(), cx, seat, m.u(0.24));
    match stands(room) {
        true => seat.shrink2(vec2(0.0, m.u(0.06))),
        false => seat.shrink2(vec2(m.u(0.06), 0.0)),
    }
}

/// Draws the strip in `area`, in `light`, and returns what was tapped; `plain` in the housing, whose keys are smaller.
pub(super) fn show(
    ui: &mut Ui,
    cx: &UiCtx,
    area: Rect,
    tabs: &[Tab],
    active: usize,
    slid: &Slid,
    (light, plain, plus): (Color32, bool, bool),
) -> Option<Tap> {
    let m = cx.m;
    let (rects, ..) = places(area, m, tabs.len(), active, slid.offset_for(active));
    let mut tapped = None;
    let painter = ui.painter_at(area);
    let id = |k: i32| -> Id { ui.id().with(("rack strip", k)) };
    for (i, (tab, rect)) in tabs.iter().zip(&rects).enumerate() {
        let seen = rect.intersect(area);
        if !seen.is_positive() {
            continue;
        }
        let response = ui.interact(seen, id(tab.id), Sense::click());
        if response.double_clicked() {
            tapped = Some(Tap::Fold(i));
        } else if response.clicked() {
            tapped = Some(Tap::Go(i));
        }
        let key = rect.shrink2(vec2(m.u(0.04), m.u(if plain { 0.06 } else { 0.14 })));
        let down = response.is_pointer_button_down_on();
        gear::key_cap(&painter, cx, key, tab.shown.then_some(light), down);
        let strength = match (tab.shown, tab.enabled) {
            (_, false) => 0.3,
            (true, true) => 1.0,
            (false, true) => 0.62,
        };
        let color = gear::key_ink(cx, (tab.shown && tab.enabled).then_some(light), strength);
        if stands(area) {
            let half = 0.36 * key.width();
            let icon = Rect::from_center_size(key.center(), vec2(2.0 * half, 2.0 * half));
            super::glyph::paint(&painter, cx, (icon, 1.8 * half), tab.sign, tab.enabled);
            continue;
        }
        let half = m.u(if plain { 0.42 } else { 0.45 });
        let icon = Rect::from_center_size(
            pos2(key.left() + half + m.u(0.16), key.center().y),
            vec2(2.0 * half, 2.0 * half),
        );
        super::glyph::paint(&painter, cx, (icon, 1.8 * half), tab.sign, tab.enabled);
        let room = Rect::from_x_y_ranges(
            icon.right() + m.u(0.08)..=key.right() - m.u(0.12),
            key.y_range(),
        );
        gear::label(
            &painter,
            cx,
            room,
            Align2::LEFT_CENTER,
            &tab.name,
            FONT,
            color,
        );
    }
    if let Some(rect) = rects.last().filter(|_| plus) {
        let seen = rect.intersect(area);
        if seen.is_positive() {
            let response = ui.interact(seen, id(i32::MIN), Sense::click());
            if response.clicked() {
                tapped = Some(Tap::Add);
            }
            let key = rect.shrink2(vec2(m.u(0.04), m.u(if plain { 0.06 } else { 0.14 })));
            gear::key_cap(
                &painter,
                cx,
                key,
                None,
                response.is_pointer_button_down_on(),
            );
            let (c, arm) = (rect.center(), m.u(0.26));
            let stroke = Stroke::new(m.t() * 0.8, gear::ink(cx, 0.75));
            painter.line_segment([c - vec2(arm, 0.0), c + vec2(arm, 0.0)], stroke);
            painter.line_segment([c - vec2(0.0, arm), c + vec2(0.0, arm)], stroke);
        }
    }
    tapped
}

/// The strip's bed: a dark band over the cards, with a line in the channel's colour along its top.
pub(super) fn bed(painter: &eframe::egui::Painter, cx: &UiCtx, bar: Rect, light: Color32) {
    painter.rect_filled(bar, 0.0, gear::floor(cx));
    let line = bar.with_max_y(bar.top() + cx.m.t() * 0.8);
    painter.rect_filled(line, 0.0, light);
    let edge = Stroke::new(cx.m.t() * 0.3, Color32::from_black_alpha(90));
    painter.rect_stroke(
        bar.with_min_y(bar.bottom() - cx.m.t() * 0.3),
        0.0,
        edge,
        StrokeKind::Inside,
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::metrics::DEFAULT_UI_SCALE;

    #[test]
    fn few_names_stand_still_and_many_slide_with_the_active_one_in_the_middle() {
        let m = Metrics::from_pixels_per_point(1.0, DEFAULT_UI_SCALE);
        let area = Rect::from_min_size(pos2(40.0, 0.0), vec2(m.u(13.0), m.u(1.75)));
        let (rects, at, max) = places(area, &m, 3, 2, None);
        assert_eq!((rects.len(), at, max), (4, 0.0, 0.0));
        assert!(rects.iter().all(|r| area.expand(0.01).contains_rect(*r)));
        let (rects, at, max) = places(area, &m, 12, 6, None);
        assert!(at > 0.0 && at < max);
        assert!((rects[6].center().x - area.center().x).abs() < 0.01);
        // The last one leaves room for the `+`.
        let (rects, at, max) = places(area, &m, 12, 11, None);
        assert_eq!(at, max);
        assert!((rects[12].right() - area.right()).abs() < 0.01);
        // A hand's slide stays until another module is the active one.
        let mut slid = Slid::default();
        assert_eq!(slid.slide(area, &m, 12, 0, -m.u(4.0)), (true, false));
        assert_eq!(slid.offset_for(0), Some(m.u(4.0)));
        assert_eq!(slid.offset_for(3), None);
        // Let go, it glides on to where a name starts, and to the end when that is near.
        slid.let_go(area, &m, 12, 0, 0.0);
        while slid.glide(0.4).0 {}
        assert!((slid.offset_for(0).unwrap() - m.u(MIN_TAB)).abs() < 0.01);
        assert_eq!(slid.slide(area, &m, 12, 0, -m.u(90.0)), (true, true));
        slid.slide(area, &m, 12, 0, m.u(0.4));
        slid.let_go(area, &m, 12, 0, 0.0);
        while slid.glide(0.4).0 {}
        let (.., max) = places(area, &m, 12, 0, None);
        assert!((slid.offset_for(0).unwrap() - max).abs() < 0.01);
    }
}
