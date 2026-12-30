//! The small pictures beside a name: what a filter lets through, and what a distortion makes of a wave. Each in its own
//! little window, in the language of the module's big one.

use std::sync::Arc;

use eframe::egui::{Color32, Mesh, Painter, Rect, Shape, Stroke, pos2, vec2};

use super::gear;
use crate::ui::UiCtx;

/// What a small picture shows.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Picture {
    /// A form, 0 … 1 from left to right, in lamps.
    Form(Arc<[f32]>),
    /// One turn of a wave before and after, −1 … 1 each, as lines.
    Turn(Arc<[[f32; 2]]>),
    /// Strips side by side, as many across as the number says.
    Strips(Arc<[Strip]>, usize),
}

/// A strip of a [`Picture::Strips`]: the how manieth across, and from where to where up, 0 … 1.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Strip {
    pub x: usize,
    pub from: f32,
    pub to: f32,
    pub tone: Tone,
}

/// What a strip stands for: what was there, the sound, what was added to it, and the hit it all comes from.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Tone {
    Gone,
    Body,
    Tip,
    Hit,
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
        Picture::Strips(values, across) => strips(painter, cx, r, (values, *across), ink),
    }
}

fn strips(painter: &Painter, cx: &UiCtx, r: Rect, (of, across): (&[Strip], usize), ink: Color32) {
    let glass = gear::shade(cx, -0.6);
    let step = r.width() / across.max(1) as f32;
    let mut bars = Bars::default();
    for s in of {
        let c = match s.tone {
            Tone::Gone => gear::mix(glass, slate(cx), 0.95),
            Tone::Body => gear::mix(glass, ink, 0.92),
            Tone::Tip => bright(ink),
            Tone::Hit => gear::ink(cx, 0.85),
        };
        let x = r.left() + step * s.x as f32;
        let y = |v: f32| r.bottom() - v * r.height();
        let at = Rect::from_x_y_ranges(x..=x + 0.72 * step, y(s.to)..=y(s.from));
        bars.add(at, c, c);
    }
    bars.paint(painter);
}

/// Square lamps; the uppermost lit one of a column is the brightest.
fn form(painter: &Painter, cx: &UiCtx, r: Rect, values: &[f32], ink: Color32) {
    // Twice as many as at first (owner, 30.12.: more of them, easier to read).
    const UP: usize = 18;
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
            let c = if lit > 0.0 && over < 2.2 {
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

/// The wave as a wave (owner, 30.12.: in bars one could hardly tell the kinds apart): a clear line over its own breath of
/// colour, and behind it, thin and quiet, the wave as it came.
fn turn(painter: &Painter, cx: &UiCtx, r: Rect, values: &[[f32; 2]], ink: Color32) {
    let Some(last) = values.len().checked_sub(1).filter(|n| *n > 0) else {
        return;
    };
    let m = cx.m;
    let glass = gear::shade(cx, -0.7);
    let mid = r.center().y;
    // Room for the line's own thickness.
    let half = 0.5 * r.height() - m.u(0.04);
    let at = |k: usize, v: f32| {
        let x = r.left() + r.width() * k as f32 / last as f32;
        pos2(x, mid - half * v.clamp(-1.0, 1.0))
    };
    let mut fill = Mesh::default();
    let (deep, none) = (gear::mix(glass, ink, 0.42), gear::mix(glass, ink, 0.1));
    for (k, [_, y]) in values.iter().enumerate() {
        fill.colored_vertex(at(k, *y), deep);
        fill.colored_vertex(at(k, 0.0), none);
        if k > 0 {
            let i = 2 * k as u32;
            fill.add_triangle(i - 2, i - 1, i);
            fill.add_triangle(i - 1, i, i + 1);
        }
    }
    // One that changes nothing shows only the wave as it came.
    let same = values.iter().all(|[x, y]| (x - y).abs() < 1e-4);
    if !same {
        painter.add(Shape::mesh(fill));
    }
    let line = |side: usize| -> Vec<_> {
        (values.iter().enumerate())
            .map(|(k, v)| at(k, v[side]))
            .collect()
    };
    let was = Stroke::new(0.8 * m.t(), gear::mix(glass, slate(cx), 0.9));
    painter.add(Shape::line(line(0), was));
    if same {
        return;
    }
    let now = Stroke::new(1.15 * m.t(), gear::mix(ink, Color32::WHITE, 0.12));
    painter.add(Shape::line(line(1), now));
}
