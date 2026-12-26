//! The phone's rounded screen corners: how far a key in a corner stands in, so that the glass never cuts it.
//!
//! The Activity tells the radii ([`set`]) with every change of the window; everywhere else they are 0 and nothing moves.

use std::sync::atomic::{AtomicU32, Ordering};

use eframe::egui::{Pos2, Rect, pos2};

use crate::metrics::Metrics;

/// The radii in device pixels: top left, top right, bottom right, bottom left.
static RADII: [AtomicU32; 4] = [const { AtomicU32::new(0) }; 4];

/// Takes the window's corner radii in device pixels: top left, top right, bottom right, bottom left.
#[cfg_attr(not(target_os = "android"), allow(dead_code))]
pub(crate) fn set(radii: [u32; 4]) {
    for (to, r) in RADII.iter().zip(radii) {
        to.store(r, Ordering::Relaxed);
    }
}

/// `rect` on the window `screen`, moved in from every rounded corner that would cut it.
pub(crate) fn fit(rect: Rect, screen: Rect, m: &Metrics) -> Rect {
    let radii = RADII
        .each_ref()
        .map(|r| r.load(Ordering::Relaxed) as f32 / m.ppp());
    fit_to(rect, screen, radii, m.u(0.06))
}

/// How far in from the screen's side a rounded strip (corner radius `round`) lies clear of the curve when it stands
/// `off` from the edge: `upper` for the two upper corners, else for the two lower ones. 0 where the corners are square.
pub(crate) fn side_inset(upper: bool, off: f32, round: f32, m: &Metrics) -> f32 {
    let pair = if upper { [0, 1] } else { [2, 3] };
    let radius = pair
        .map(|i| RADII[i].load(Ordering::Relaxed))
        .into_iter()
        .max()
        .unwrap_or(0);
    inset_at(radius as f32 / m.ppp(), off, round)
}

/// [`side_inset`] for a corner of `radius` points: the strip's own rounding lies inside the screen's.
fn inset_at(radius: f32, off: f32, round: f32) -> f32 {
    let (reach, dy) = (radius - round, radius - off - round);
    if reach <= 0.0 || dy <= 0.0 {
        return 0.0;
    }
    radius - round - (reach * reach - dy * dy).max(0.0).sqrt()
}

/// [`fit`] for corner radii in points, `air` clear of the curve.
fn fit_to(rect: Rect, screen: Rect, radii: [f32; 4], air: f32) -> Rect {
    let mut r = rect;
    // On the diagonal the curve lies this share of its radius in from both edges.
    let share = 1.0 - std::f32::consts::FRAC_1_SQRT_2;
    let cut = |corner: Pos2, screen_corner: Pos2, radius: f32| {
        let d = (corner - screen_corner).abs();
        let (x, y) = (radius - d.x, radius - d.y);
        x > 0.0 && y > 0.0 && x * x + y * y > radius * radius
    };
    let inset = radii.map(|radius| radius * share + air);
    if cut(rect.left_top(), screen.left_top(), radii[0]) {
        let at = screen.left_top() + eframe::egui::Vec2::splat(inset[0]);
        r.min = r.min.max(at);
    }
    if cut(rect.right_top(), screen.right_top(), radii[1]) {
        r.max.x = r.max.x.min(screen.right() - inset[1]);
        r.min.y = r.min.y.max(screen.top() + inset[1]);
    }
    if cut(rect.right_bottom(), screen.right_bottom(), radii[2]) {
        let at = screen.right_bottom() - eframe::egui::Vec2::splat(inset[2]);
        r.max = r.max.min(at);
    }
    if cut(rect.left_bottom(), screen.left_bottom(), radii[3]) {
        r.min.x = r.min.x.max(screen.left() + inset[3]);
        r.max.y = r.max.y.min(screen.bottom() - inset[3]);
    }
    // A corner larger than the key: it stays where it is rather than vanish.
    match r.width() >= 0.4 * rect.width() && r.height() >= 0.4 * rect.height() {
        true => Rect::from_min_max(pos2(r.left(), r.top()), r.max),
        false => rect,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui::vec2;

    /// A strip near the edge starts further in, one that is clear of the curve does not.
    #[test]
    fn a_strip_near_a_rounded_edge_starts_clear_of_the_curve() {
        assert_eq!(inset_at(0.0, 5.0, 10.0), 0.0);
        assert_eq!(inset_at(80.0, 90.0, 10.0), 0.0);
        let (near, far) = (inset_at(80.0, 5.0, 10.0), inset_at(80.0, 20.0, 10.0));
        assert!(near > far && far > 0.0, "{near} {far}");
        // The strip's own corner touches the screen's from inside.
        let d = eframe::egui::vec2(80.0 - 10.0 - far, 80.0 - 10.0 - 20.0).length();
        assert!((d - 70.0).abs() < 0.01, "{d}");
    }

    /// A key in a corner stands clear of the curve, one away from it stays.
    #[test]
    fn a_key_in_a_rounded_corner_stands_in_and_others_stay() {
        let screen = Rect::from_min_size(Pos2::ZERO, vec2(400.0, 800.0));
        let radii = [40.0; 4];
        let key = Rect::from_min_size(pos2(4.0, 4.0), vec2(50.0, 40.0));
        let fitted = fit_to(key, screen, radii, 0.0);
        assert!((fitted.left_top() - pos2(40.0, 40.0)).length() <= 40.01);
        assert_eq!(fitted.max, key.max);
        let right = Rect::from_min_size(pos2(346.0, 756.0), vec2(50.0, 40.0));
        let fitted = fit_to(right, screen, radii, 0.0);
        assert!((fitted.right_bottom() - pos2(360.0, 760.0)).length() <= 40.01);
        let middle = Rect::from_center_size(screen.center(), vec2(50.0, 40.0));
        assert_eq!(fit_to(middle, screen, radii, 0.0), middle);
        assert_eq!(fit_to(key, screen, [0.0; 4], 0.0), key);
    }
}
