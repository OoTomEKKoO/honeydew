//! Steps in a line of points, in an automation clip and in an MSEG: what a finger takes hold of there is the step and not
//! one of its two points (owner, 1.1.), so that stairs stay stairs. A level goes up and down with both its ends, and the
//! edge between two levels goes sideways.

use eframe::egui::{Painter, Pos2, Rect, pos2};

use super::UiCtx;
use super::widgets::gear;

/// What is held: the level from point `k` to the next, or the edge there.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Step {
    Level(usize),
    Edge(usize),
}

impl Step {
    /// The first of its two points.
    pub(crate) fn first(self) -> usize {
        match self {
            Self::Level(k) | Self::Edge(k) => k,
        }
    }
}

/// Which ways between the points are levels, and which the edges between two of them.
#[derive(Clone, Debug, Default)]
pub(crate) struct Stairs {
    level: Vec<bool>,
    edge: Vec<bool>,
}

impl Stairs {
    /// Of the points `at` (time and value), rising in time; what takes no longer than `gap` is an edge. A flat way that no
    /// edge begins or ends is no step: its points are pulled one by one as ever.
    pub(crate) fn new(at: &[[f32; 2]], gap: f32) -> Self {
        let steep: Vec<bool> = at.windows(2).map(|w| w[1][0] - w[0][0] <= gap).collect();
        let is = |all: &[bool], k: Option<usize>| k.and_then(|k| all.get(k)) == Some(&true);
        let level: Vec<bool> = (at.windows(2).enumerate())
            .map(|(k, w)| {
                let beside = is(&steep, k.checked_sub(1)) || is(&steep, Some(k + 1));
                !steep[k] && (w[1][1] - w[0][1]).abs() < 1e-4 && beside
            })
            .collect();
        let edge = (0..steep.len())
            .map(|k| steep[k] && is(&level, k.checked_sub(1)) && is(&level, Some(k + 1)))
            .collect();
        Self { level, edge }
    }

    /// Whether point `k` is an end of a level.
    pub(crate) fn holds(&self, k: usize) -> bool {
        self.levels().any(|l| k == l || k == l + 1)
    }

    /// The levels' first points.
    pub(crate) fn levels(&self) -> impl Iterator<Item = usize> {
        (self.level.iter().enumerate())
            .filter(|(_, l)| **l)
            .map(|(k, _)| k)
    }

    /// Whether an edge between two levels begins at point `k`.
    fn edge(&self, k: Option<usize>) -> bool {
        k.and_then(|k| self.edge.get(k)) == Some(&true)
    }

    /// Steps that go whole (`gone`: the points that go) leave no slope: the level before them, or where there is none the one
    /// after, lasts as long as they did. Each is (the point that moves, the one whose time it takes).
    pub(crate) fn closing(&self, gone: &[bool]) -> Vec<(usize, usize)> {
        let whole = |k: usize| self.level.get(k) == Some(&true) && gone[k] && gone[k + 1];
        let mut out = Vec::new();
        let mut k = 0;
        while k < self.level.len() {
            let from = k;
            k += 1;
            if !whole(from) {
                continue;
            }
            let mut last = from;
            while self.edge(Some(last + 1)) && whole(last + 2) {
                last += 2;
            }
            k = last + 2;
            if from > 0 && self.edge(Some(from - 1)) && !gone[from - 1] {
                out.push((from - 1, last + 1));
            } else if self.edge(Some(last + 1)) && !gone[last + 2] {
                out.push((last + 2, from));
            }
        }
        out
    }

    /// What lies under a finger at `p`, no farther away than `reach`; `at` is where a point is drawn. The edge only where
    /// the finger is clearly on it: a level is what one mostly means.
    pub(crate) fn under(&self, p: Pos2, reach: f32, at: impl Fn(usize) -> Pos2) -> Option<Step> {
        let far = |k: usize| {
            let r = Rect::from_two_pos(at(k), at(k + 1));
            r.distance_to_pos(p)
        };
        let levels = self.levels().map(|k| (far(k), Step::Level(k)));
        let edges = (self.edge.iter().enumerate())
            .filter(|(_, e)| **e)
            .map(|(k, _)| (far(k) + 0.35 * reach, Step::Edge(k)));
        (levels.chain(edges))
            .filter(|s| s.0 <= reach)
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .map(|s| s.1)
    }
}

/// A level as it is seen: a bar one takes hold of, in the line's own colour.
pub(crate) fn bar(
    painter: &Painter,
    cx: &UiCtx,
    (a, z): (Pos2, Pos2),
    held: bool,
    ink: eframe::egui::Color32,
) {
    let m = cx.m;
    let half = m.u(if held { 0.09 } else { 0.06 });
    let r = Rect::from_min_max(
        pos2(a.x, a.y - half),
        pos2(z.x.max(a.x + 2.0 * half), a.y + half),
    );
    let dark = gear::shade(cx, -0.5);
    painter.rect_filled(r.expand(0.5 * m.t()), half, dark.gamma_multiply(0.7));
    painter.rect_filled(r, half, ink);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_finger_finds_the_step_and_never_one_of_its_points() {
        let at = [
            [0.0, 0.2],
            [31.0, 0.2],
            [32.0, 0.8],
            [63.0, 0.8],
            [90.0, 0.1],
        ];
        let stairs = Stairs::new(&at, 2.0);
        assert_eq!(stairs.levels().collect::<Vec<_>>(), [0, 2]);
        assert!((0..4).all(|k| stairs.holds(k)) && !stairs.holds(4));
        let place = |k: usize| pos2(at[k][0] * 4.0, 100.0 * (1.0 - at[k][1]));
        let under = |x, y| stairs.under(pos2(x, y), 20.0, place);
        assert_eq!(under(60.0, 85.0), Some(Step::Level(0)));
        // At its very end too.
        assert_eq!(under(122.0, 82.0), Some(Step::Level(0)));
        assert_eq!(under(126.0, 50.0), Some(Step::Edge(1)));
        assert_eq!(under(60.0, 20.0), None);
        // One that goes leaves its time to the one beside it.
        let gone = |a: usize| (0..5).map(|k| k == a || k == a + 1).collect::<Vec<_>>();
        assert_eq!(stairs.closing(&gone(2)), [(1, 3)]);
        assert_eq!(stairs.closing(&gone(0)), [(2, 0)]);
        assert_eq!(stairs.closing(&gone(1)), []);
        assert_eq!(stairs.closing(&[true; 5]), []);
        // A flat way between two slopes is none.
        let plain = Stairs::new(&[[0.0, 0.0], [20.0, 0.5], [60.0, 0.5], [90.0, 0.0]], 2.0);
        assert_eq!(plain.levels().count(), 0);
    }
}
