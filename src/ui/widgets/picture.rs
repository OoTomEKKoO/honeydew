//! The small pictures beside a name: what a filter lets through, and what a distortion makes of a wave. Each in its own
//! little window, in the language of the module's big one.

use std::sync::Arc;

use eframe::egui::{Color32, Mesh, Painter, Rect, Shape, pos2, vec2};

use super::gear;
use crate::ui::UiCtx;

/// What a small picture shows.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Picture {
    /// A form, 0 … 1 from left to right, in lamps.
    Form(Arc<[f32]>),
    /// One turn of a wave before and after, −1 … 1 each, in bars.
    Turn(Arc<[[f32; 2]]>),
}

/// The quiet tone of what was taken away.
pub(crate) fn slate(cx: &UiCtx) -> Color32 {
    let blue = Color32::from_rgb(116, 134, 152);
    gear::mix(gear::shade(cx, -0.6), blue, 0.6)
}

/// The bright tone of what was added.
pub(crate) fn bright(ink: Color32) -> Color32 {
    gear::mix(ink, Color32::WHITE, 0.55)
}

/// Bars and lamps, all in one mesh.
#[derive(Default)]
pub(crate) struct Bars(Mesh);

impl Bars {
    /// A bar that goes from `up` at its top to `low` at its foot.
    pub(crate) fn add(&mut self, r: Rect, up: Color32, low: Color32) {
        if r.height() <= 0.0 {
            return;
        }
        let k = self.0.vertices.len() as u32;
        for (p, c) in [
            (r.left_top(), up),
            (r.right_top(), up),
            (r.right_bottom(), low),
            (r.left_bottom(), low),
        ] {
            self.0.colored_vertex(p, c);
        }
        self.0.add_triangle(k, k + 1, k + 2);
        self.0.add_triangle(k, k + 2, k + 3);
    }

    pub(crate) fn paint(self, painter: &Painter) {
        painter.add(Shape::mesh(self.0));
    }
}

/// A recess milled into a black ground: darker still, with the light on its lower edge.
pub(crate) fn recess(painter: &Painter, cx: &UiCtx, r: Rect, round: f32) {
    let (up, low) = (gear::shade(cx, -0.84), gear::shade(cx, -0.7));
    gear::slab(painter, r, round, up, low);
    gear::well(painter, cx, r, round, cx.m.u(0.075));
}

/// `picture` in a window of its own on `hole`, filled from edge to edge.
pub(crate) fn paint(painter: &Painter, cx: &UiCtx, hole: Rect, picture: &Picture, ink: Color32) {
    let m = cx.m;
    if hole.width() < m.u(0.8) {
        return;
    }
    recess(painter, cx, hole, m.u(0.12));
    let r = hole.shrink(m.u(0.1));
    match picture {
        Picture::Form(values) => form(painter, cx, r, values, ink),
        Picture::Turn(values) => turn(painter, cx, r, values, ink),
    }
}

/// Square lamps, few of them; the uppermost lit one of a column is the brightest.
fn form(painter: &Painter, cx: &UiCtx, r: Rect, values: &[f32], ink: Color32) {
    const UP: usize = 9;
    let Some(last) = values.len().checked_sub(1).filter(|n| *n > 0) else {
        return;
    };
    let cell = r.height() / UP as f32;
    let across = ((r.width() / cell) as usize).max(2);
    let left = r.center().x - 0.5 * cell * across as f32;
    let off = gear::mix(gear::shade(cx, -0.7), Color32::WHITE, 0.03);
    let mut lamps = Bars::default();
    for x in 0..across {
        // Between two points: a round form has no steps but the lamps' own.
        let t = x as f32 / (across - 1) as f32 * last as f32;
        let i = (t as usize).min(last - 1);
        let v = values[i] + (t - i as f32) * (values[i + 1] - values[i]);
        let v = v.clamp(0.0, 1.0) * UP as f32;
        for y in 0..UP {
            let over = v - y as f32;
            let lit = over.clamp(0.0, 1.0);
            let c = if lit > 0.0 && over < 1.6 {
                gear::mix(off, gear::mix(ink, Color32::WHITE, 0.25), lit)
            } else {
                gear::mix(off, ink, 0.72 * lit)
            };
            let at = pos2(left + cell * x as f32, r.bottom() - cell * (y + 1) as f32);
            let lamp = Rect::from_min_size(at, vec2(cell, cell)).shrink(0.1 * cell);
            lamps.add(lamp, c, c);
        }
    }
    lamps.paint(painter);
}

/// The wave in the track's colour, bright what came to it, quiet what is gone.
fn turn(painter: &Painter, cx: &UiCtx, r: Rect, values: &[[f32; 2]], ink: Color32) {
    if values.is_empty() {
        return;
    }
    let step = r.width() / values.len() as f32;
    let glass = gear::shade(cx, -0.6);
    let body = gear::mix(glass, ink, 0.85);
    let gone = gear::mix(glass, slate(cx), 0.6);
    let mut bars = Bars::default();
    for (k, &[x, y]) in values.iter().enumerate() {
        let left = r.left() + step * k as f32;
        let mut bar = |a: f32, b: f32, c: Color32| {
            let at = |v: f32| r.center().y - 0.5 * v * r.height();
            let up_down = at(a.max(b))..=at(a.min(b));
            bars.add(
                Rect::from_x_y_ranges(left..=left + 0.7 * step, up_down),
                c,
                c,
            );
        };
        if x * y > 0.0 {
            let both = x.abs().min(y.abs()).copysign(x);
            bar(0.0, both, body);
            let (end, c) = if y.abs() > x.abs() {
                (y, bright(ink))
            } else {
                (x, gone)
            };
            bar(both, end, c);
        } else {
            bar(0.0, x, gone);
            bar(0.0, y, bright(ink));
        }
    }
    bars.paint(painter);
}
