//! The narrow row under the ruler, at the same place on every page (owner, `prototypes/midi/60_fades.png` to `68`):
//! `FADE` with the clip's fades or the slices', `HITS` with the warp's pegs. Its handles are small metal grips as the
//! loop's; a fade is the ramp it is, and the sound's bars under it shrink with it.

use eframe::egui::{
    Align2, Color32, Mesh, Painter, Pos2, Rect, Shape, Stroke, StrokeKind, pos2, vec2,
};

use crate::metrics::Metrics;
use crate::ui::UiCtx;
use crate::ui::automation::geom::Frame;
use crate::ui::widgets::gear;

/// The row's height, a grip's width, and how far from a grip's middle a touch takes it, in U.
pub(super) const ROW: f32 = 0.95;
pub(super) const GRIP: f32 = 0.52;
pub(super) const REACH: f32 = 0.95;
/// How far under the row a touch still counts for it.
pub(super) const UNDER: f32 = 0.35;

/// The row of `f` that starts `under` points below its grid's top (the fades', where the cuts have one over it).
pub(super) fn rect(f: &Frame, under: f32, m: &Metrics) -> Rect {
    let top = f.grid.top() + under;
    Rect::from_x_y_ranges(f.grid.x_range(), top..=top + m.u(ROW))
}

/// The row's trough and its `name` at the left. Lines of the grid end under it.
pub(super) fn paint(painter: &Painter, cx: &UiCtx, f: &Frame, under: f32, name: &str) {
    let m = cx.m;
    let row = rect(f, under, m);
    let whole = row.with_min_x(f.column.left());
    painter.rect_filled(whole, 0.0, gear::shade(cx, -0.55));
    let line = Stroke::new(m.t() * 0.5, gear::shade(cx, -0.95));
    painter.hline(whole.x_range(), whole.bottom(), line);
    painter.hline(whole.x_range(), whole.top(), line);
    let room = row.with_min_x(f.column.left()).with_max_x(f.column.right());
    let ink = gear::ink(cx, 0.55);
    gear::label(painter, cx, room, Align2::CENTER_CENTER, name, 6, ink);
}

/// A grip of metal with two grooves, its middle at `x` in `row`; `lit` in a colour while it is chosen or held.
pub(super) fn grip(painter: &Painter, cx: &UiCtx, row: Rect, x: f32, lit: Option<Color32>) {
    let m = cx.m;
    let r = Rect::from_center_size(
        pos2(x, row.center().y),
        vec2(m.u(GRIP), row.height() - m.u(0.16)),
    );
    let (top, low) = match lit {
        Some(ink) => (gear::mix(ink, Color32::WHITE, 0.3), ink),
        None => (gear::shade(cx, 0.62), gear::shade(cx, 0.34)),
    };
    gear::slab(painter, r, m.u(0.09), top, low);
    let rim = Stroke::new(1.0 / m.ppp(), Color32::from_black_alpha(130));
    painter.rect_stroke(r, m.u(0.09), rim, StrokeKind::Outside);
    for d in [-0.09, 0.09] {
        let y = r.shrink(m.u(0.17)).y_range();
        let groove = Stroke::new(m.u(0.05), Color32::from_black_alpha(140));
        painter.vline(r.center().x + m.u(d), y, groove);
    }
}

/// A hit nothing holds yet: a small bead in the row.
pub(super) fn bead(painter: &Painter, cx: &UiCtx, row: Rect, x: f32) {
    let m = cx.m;
    let r = Rect::from_center_size(pos2(x, row.center().y), vec2(m.u(0.16), m.u(0.34)));
    painter.rect_filled(r, m.u(0.07), gear::ink(cx, 0.5));
}

/// A fade's ramp in `row` from `x0` to `x1`, as high as the sound is loud there: `level` over its way.
pub(super) fn ramp(
    painter: &Painter,
    row: Rect,
    (x0, x1): (f32, f32),
    level: impl Fn(f32) -> f32,
    ink: Color32,
) {
    const STEPS: u32 = 24;
    if (x1 - x0).abs() < 0.5 {
        return;
    }
    let mut mesh = Mesh::default();
    let h = row.height() - 2.0;
    for k in 0..=STEPS {
        let t = k as f32 / STEPS as f32;
        let x = x0 + (x1 - x0) * t;
        let y = row.bottom() - 1.0 - h * level(t).clamp(0.0, 1.0);
        mesh.colored_vertex(pos2(x, y), ink);
        mesh.colored_vertex(pos2(x, row.bottom() - 1.0), ink);
        if k > 0 {
            let i = 2 * k;
            mesh.add_triangle(i - 2, i - 1, i);
            mesh.add_triangle(i - 1, i, i + 1);
        }
    }
    painter.add(Shape::mesh(mesh));
}

/// Where the display of a handle at `x` stands: under the row, inside the grid.
pub(super) fn display_rect(f: &Frame, under: f32, x: f32, text: &str, m: &Metrics) -> Rect {
    let size = vec2(m.u(0.23 * text.chars().count() as f32 + 0.7), m.u(1.0));
    let g = f.grid;
    let half = size.x / 2.0 + m.u(0.1);
    let x = x.clamp(g.left() + half, (g.right() - half).max(g.left() + half));
    let y = g.top() + under + m.u(ROW + 0.35) + size.y / 2.0;
    Rect::from_center_size(Pos2::new(x, y), size)
}

/// What a handle is worth, on a small dark display.
pub(super) fn display(painter: &Painter, cx: &UiCtx, r: Rect, text: &str) {
    let m = cx.m;
    painter.rect_filled(r.expand(m.u(0.05)), m.u(0.2), gear::shade(cx, 0.1));
    gear::glass(painter, cx, r, m.u(0.16));
    let ink = gear::ink(cx, 0.95);
    gear::label(painter, cx, r, Align2::CENTER_CENTER, text, 8, ink);
}
