//! The studio gear look (owner, `prototypes/gear/README.md`): plates, glass, knobs, sliders and keys that are cut from one
//! piece, for the cards built as [`crate::panels::Panel::gear`]. Every colour is worked out from the theme's own panel
//! colour, so that the look follows the theme; what is lit takes the colour of its function ([`crate::theme::Accent`]).
//!
//! - A **knob** is a matt cap with a thin metal rim. The value is shown by the lit marks around it (no closed ring); the
//!   marks a modulation can reach are lit in the modulation's colour.
//! - A **slider** has its name and value over the track, marks that light up to the value and a small metal cap.
//! - A **rail** is a sunk strip of keys that belong together; only the key that is on stands out of it.
//!
//! No text ever runs into another: every label is drawn by [`label`], which shrinks and then cuts it to its own room.

use eframe::egui::{
    Align2, Color32, Id, Mesh, Painter, Pos2, Rect, Response, Sense, Shape, Stroke, StrokeKind, Ui,
    pos2, vec2,
};

use super::text::shrink;
use super::{Control, Law, Modulation, drag_control, hovered, primary_down_on};
use crate::ui::{Touch, UiCtx, touches};

/// `a` moved the share `t` of the way to `b`, opaque.
pub fn mix(a: Color32, b: Color32, t: f32) -> Color32 {
    let part = |a: u8, b: u8| (f32::from(a) + (f32::from(b) - f32::from(a)) * t).round() as u8;
    Color32::from_rgb(part(a.r(), b.r()), part(a.g(), b.g()), part(a.b(), b.b()))
}

fn base(cx: &UiCtx) -> Color32 {
    cx.theme.colors.module_fill.to_color32()
}

/// The panel colour, lighter (`t` above 0) or darker (below).
fn shade(cx: &UiCtx, t: f32) -> Color32 {
    let to = if t > 0.0 {
        Color32::WHITE
    } else {
        Color32::BLACK
    };
    mix(base(cx), to, t.abs())
}

/// The text colour at strength `t`.
pub fn ink(cx: &UiCtx, t: f32) -> Color32 {
    cx.theme.colors.text.to_color32().gamma_multiply(t)
}

/// `text` in `rect`, at most `pts` points tall, made smaller and at last cut so that it never leaves the rect.
pub fn label(
    painter: &Painter,
    cx: &UiCtx,
    rect: Rect,
    align: Align2,
    text: &str,
    pts: u8,
    color: Color32,
) {
    if rect.width() > 0.0 && rect.height() > 0.0 {
        shrink(painter, cx.m, rect, align, text, pts, color);
    }
}

/// How wide `text` is at `pts` points.
fn width(painter: &Painter, cx: &UiCtx, text: &str, pts: f32) -> f32 {
    painter
        .layout_no_wrap(text.to_owned(), cx.m.font_id_pt(pts), Color32::PLACEHOLDER)
        .size()
        .x
}

/// The outline of a rounded rect, clockwise from the top left corner's lower end.
fn outline(rect: Rect, radius: f32) -> Vec<Pos2> {
    const ARC: usize = 6;
    let r = radius.min(rect.width() / 2.0).min(rect.height() / 2.0);
    let inner = rect.shrink(r);
    let corners = [
        (inner.left_top(), 2.0),
        (inner.right_top(), 3.0),
        (inner.right_bottom(), 0.0),
        (inner.left_bottom(), 1.0),
    ];
    let mut points = Vec::with_capacity(4 * (ARC + 1));
    for (centre, quarter) in corners {
        for k in 0..=ARC {
            let a = (quarter + k as f32 / ARC as f32) * std::f32::consts::FRAC_PI_2;
            points.push(centre + r * vec2(a.cos(), a.sin()));
        }
    }
    points
}

/// A convex shape filled from `top` to `bottom` (colours) over `rect`'s height.
fn shaded(painter: &Painter, rect: Rect, points: &[Pos2], top: Color32, bottom: Color32) {
    let at = |p: Pos2| {
        let t = ((p.y - rect.top()) / rect.height().max(1e-3)).clamp(0.0, 1.0);
        mix(top, bottom, t)
    };
    let mut mesh = Mesh::default();
    mesh.colored_vertex(rect.center(), at(rect.center()));
    for p in points {
        mesh.colored_vertex(*p, at(*p));
    }
    let n = points.len() as u32;
    for i in 0..n {
        mesh.add_triangle(0, 1 + i, 1 + (i + 1) % n);
    }
    painter.add(Shape::mesh(mesh));
}

/// A rounded rect filled from `top` down to `bottom`.
pub fn slab(painter: &Painter, rect: Rect, radius: f32, top: Color32, bottom: Color32) {
    if rect.width() <= 0.0 || rect.height() <= 0.0 {
        return;
    }
    shaded(painter, rect, &outline(rect, radius), top, bottom);
    // The mesh has no soft edge of its own: a hairline in the middle colour gives it one.
    let edge = Stroke::new(
        1.0 / painter.ctx().pixels_per_point(),
        mix(top, bottom, 0.5),
    );
    painter.rect_stroke(rect, radius, edge, StrokeKind::Inside);
}

/// A plate of the card: lit from above, with a bright upper edge.
pub fn plate(painter: &Painter, cx: &UiCtx, rect: Rect, radius: f32) {
    slab(painter, rect, radius, shade(cx, 0.07), shade(cx, -0.08));
    let edge = Rect::from_min_size(
        rect.min + vec2(radius, 0.0),
        vec2(rect.width() - 2.0 * radius, cx.m.t() * 0.5),
    );
    painter.rect_filled(edge, 0.0, Color32::from_white_alpha(38));
}

/// A sunk dark window: what is shown (notes, curves, values) stands in one.
pub fn glass(painter: &Painter, cx: &UiCtx, rect: Rect, radius: f32) {
    slab(painter, rect, radius, shade(cx, -0.5), shade(cx, -0.36));
    painter.line_segment(
        [
            rect.left_bottom() + vec2(radius, 0.0),
            rect.right_bottom() - vec2(radius, 0.0),
        ],
        Stroke::new(cx.m.t() * 0.4, Color32::from_white_alpha(22)),
    );
}

/// A soft light under something lit.
fn glow(painter: &Painter, rect: Rect, radius: f32, reach: f32, color: Color32) {
    const RINGS: usize = 6;
    for k in 1..=RINGS {
        let e = reach * k as f32 / RINGS as f32;
        painter.rect_filled(rect.expand(e), radius + e, color.gamma_multiply(0.045));
    }
}

/// A lit block (a note, an accent): its light, the body and a bright upper edge.
pub fn lit_block(painter: &Painter, rect: Rect, radius: f32, reach: f32, color: Color32) {
    glow(painter, rect, radius, reach, color);
    painter.rect_filled(rect, radius, color);
    let edge = Rect::from_min_size(
        rect.min + vec2(radius * 0.6, rect.height() * 0.1),
        vec2(rect.width() - radius * 1.2, rect.height() * 0.14),
    );
    painter.rect_filled(edge, edge.height() / 2.0, Color32::from_white_alpha(60));
}

/// The point on the circle of `radius` that knob value `v` points at.
fn on_dial(center: Pos2, radius: f32, v: f32) -> Pos2 {
    let (sin, cos) = ((0.05 + 0.9 * v) * std::f32::consts::TAU).sin_cos();
    center + radius * vec2(-sin, cos)
}

/// The values a modulation can take the knob to, low to high.
fn reach(m: &Modulation, v: f32) -> (f32, f32) {
    let (a, b) = if m.bipolar {
        (v - m.amount.abs(), v + m.amount.abs())
    } else {
        (v.min(v + m.amount), v.max(v + m.amount))
    };
    (a.clamp(0.0, 1.0), b.clamp(0.0, 1.0))
}

fn circle(center: Pos2, radius: f32) -> (Rect, Vec<Pos2>) {
    let rect = Rect::from_center_size(center, vec2(2.0 * radius, 2.0 * radius));
    let points = (0..40)
        .map(|k| {
            let a = k as f32 / 40.0 * std::f32::consts::TAU;
            center + radius * vec2(a.cos(), a.sin())
        })
        .collect();
    (rect, points)
}

/// The knob of diameter `d` at `center`, standing at `v`: the marks, the cap with its metal rim and the pointer.
pub(super) fn knob_face(
    painter: &Painter,
    cx: &UiCtx,
    center: Pos2,
    d: f32,
    v: f32,
    c: &Control,
    lit: bool,
) {
    if d <= 0.0 {
        return;
    }
    // Enough marks to read the value by, few enough to tell apart on a small knob.
    let marks = if d > cx.m.u(2.4) { 34 } else { 22 };
    let (inner, outer) = (0.385 * d, 0.475 * d);
    let thick = (0.017 * d).max(cx.m.t() * 0.45);
    let rest: f32 = if c.bipolar { 0.5 } else { 0.0 };
    let (from, to) = (rest.min(v), rest.max(v));
    let span = c.modulation.as_ref().map(|m| (reach(m, v), m.color));
    for k in 0..=marks {
        let at = k as f32 / marks as f32;
        let half = 0.5 / marks as f32;
        let on = to - from > 1e-4 && at >= from - half && at <= to + half;
        let moved = span.filter(|((a, b), _)| at >= a - half && at <= b + half && !(on && at <= v));
        let line = [on_dial(center, inner, at), on_dial(center, outer, at)];
        let color = match (moved, on) {
            (Some((_, color)), _) => color,
            (None, true) => c.channel,
            (None, false) => {
                painter.line_segment(line, Stroke::new(thick, ink(cx, 0.2)));
                continue;
            }
        };
        painter.line_segment(line, Stroke::new(thick * 3.0, color.gamma_multiply(0.16)));
        painter.line_segment(line, Stroke::new(thick * 1.15, color));
    }
    if let Some(now) = c.modulation.as_ref().and_then(|m| m.now) {
        painter.circle_filled(
            on_dial(center, 0.43 * d, now.clamp(0.0, 1.0)),
            thick * 1.9,
            Color32::WHITE,
        );
    }
    let cap = 0.32 * d;
    for k in 1..=4 {
        let drop = vec2(0.0, 0.012 * d * k as f32);
        painter.circle_filled(
            center + drop,
            cap + 0.008 * d * k as f32,
            Color32::from_black_alpha(28),
        );
    }
    let (rect, points) = circle(center, cap);
    shaded(painter, rect, &points, shade(cx, 0.52), shade(cx, -0.42));
    let hair = Stroke::new(1.0 / cx.m.ppp(), shade(cx, -0.35));
    painter.circle_stroke(center, cap, hair);
    let (rect, points) = circle(center, cap - (0.016 * d).max(cx.m.t() * 0.4));
    let lift = if lit { 0.06 } else { 0.0 };
    shaded(
        painter,
        rect,
        &points,
        shade(cx, 0.15 + lift),
        shade(cx, -0.14 + lift),
    );
    let pointer = [on_dial(center, 0.15 * d, v), on_dial(center, 0.265 * d, v)];
    painter.line_segment(
        pointer,
        Stroke::new((0.028 * d).max(cx.m.t() * 0.7), ink(cx, 1.0)),
    );
}

/// The slider: name on the left and value on the right over the track, which has marks above it.
pub(super) fn slider(
    ui: &mut Ui,
    cx: &UiCtx,
    c: &Control,
    value: &mut f32,
    display: impl Fn(f32) -> String,
) -> Response {
    let m = cx.m;
    let t = m.t();
    let area = c.rect.shrink2(vec2(m.u(0.3), 0.0));
    let line = area.bottom() - (0.3 * area.height()).min(m.u(0.6));
    let track = Rect::from_x_y_ranges(area.x_range(), line - t..=line + t);
    let law = Law::Track {
        len: track.width(),
        horizontal: true,
    };
    let (response, v) = drag_control(ui, cx, c, value, law, &display);
    let painter = ui.painter();
    let rest: f32 = match (c.bipolar, c.mirrored) {
        (true, _) => 0.5,
        (false, true) => 1.0,
        (false, false) => 0.0,
    };
    let idle = (v - rest).abs() < 1e-3;
    // The words: the value has its room first, the name what is left of the row.
    let row = area.with_max_y(line - m.u(0.42));
    let text = display(v);
    let taken = width(painter, cx, &text, 9.0).min(row.width() * 0.6);
    let name = c.label_color.unwrap_or(c.channel);
    label(
        painter,
        cx,
        row.with_max_x(row.right() - taken - m.u(0.2)),
        Align2::LEFT_CENTER,
        c.label,
        8,
        name,
    );
    label(
        painter,
        cx,
        row.with_min_x(row.right() - taken - 1.0),
        Align2::RIGHT_CENTER,
        &text,
        9,
        ink(cx, if idle { 0.45 } else { 1.0 }),
    );
    let x = |f: f32| track.left() + f * track.width();
    let (from, to) = (rest.min(v), rest.max(v));
    let mark = |f: f32, color: Color32| {
        painter.line_segment(
            [pos2(x(f), line - 3.2 * t), pos2(x(f), line - 2.0 * t)],
            Stroke::new(t * 0.5, color),
        );
    };
    let span = c.modulation.as_ref().map(|m| (reach(m, v), m.color));
    for k in 0..=10 {
        let f = k as f32 / 10.0;
        let on = !idle && f >= from - 1e-3 && f <= to + 1e-3;
        mark(f, if on { c.channel } else { ink(cx, 0.22) });
    }
    painter.rect_filled(track, t, shade(cx, -0.6));
    if !idle {
        let lit = Rect::from_x_y_ranges(x(from)..=x(to), line - t * 0.7..=line + t * 0.7);
        glow(painter, lit, t * 0.7, t * 1.6, c.channel);
        painter.rect_filled(lit, t * 0.7, c.channel);
    }
    if let Some(((a, b), color)) = span {
        let y = line + 2.4 * t;
        let bar = Rect::from_x_y_ranges(x(a)..=x(b), y - t * 0.45..=y + t * 0.45);
        painter.rect_filled(bar, t * 0.45, color);
        if let Some(now) = c.modulation.as_ref().and_then(|m| m.now) {
            painter.circle_filled(pos2(x(now.clamp(0.0, 1.0)), y), t, Color32::WHITE);
        }
    }
    let held = primary_down_on(ui, &response) || hovered(ui, &response);
    let size = vec2(m.u(0.42), m.u(if held { 0.72 } else { 0.64 }));
    let cap = Rect::from_center_size(pos2(x(v), line), size);
    painter.rect_filled(
        cap.translate(vec2(0.0, t * 0.6)),
        t,
        Color32::from_black_alpha(90),
    );
    slab(painter, cap, t, shade(cx, 0.45), shade(cx, -0.2));
    painter.line_segment(
        [
            cap.center_top() + vec2(0.0, 1.4 * t),
            cap.center_bottom() - vec2(0.0, 1.4 * t),
        ],
        Stroke::new(t * 0.6, ink(cx, 1.0)),
    );
    response
}

/// One key of a [`rail`].
pub struct Key<'a> {
    pub text: &'a str,
    /// The light of a key that is on.
    pub on: Option<Color32>,
    /// Its width, as a share of the rail.
    pub weight: f32,
    /// Draws the face instead of the text (the die).
    pub face: Option<fn(&Ui, Rect, Color32)>,
}

impl<'a> Key<'a> {
    pub fn new(text: &'a str, on: Option<Color32>) -> Self {
        Self {
            text,
            on,
            weight: 1.0,
            face: None,
        }
    }
}

/// What a finger does on a [`rail`]: the key it tapped in this frame, and the key it holds down.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RailTouch {
    pub tapped: Option<usize>,
    pub held: Option<usize>,
}

/// Where the keys of a rail lie.
pub fn key_rects(rect: Rect, weights: &[f32]) -> Vec<Rect> {
    let sum: f32 = weights.iter().sum::<f32>().max(1e-3);
    let mut x = rect.left();
    weights
        .iter()
        .map(|w| {
            let next = x + rect.width() * w / sum;
            let key = Rect::from_x_y_ranges(x..=next, rect.y_range());
            x = next;
            key
        })
        .collect()
}

/// A sunk strip of keys that belong together. The keys that are on stand out of it, with a light under their name. The whole
/// key is the target; a tap may end anywhere on the key it began on.
pub fn rail(ui: &mut Ui, cx: &UiCtx, id: Id, rect: Rect, keys: &[Key]) -> RailTouch {
    let m = cx.m;
    ui.interact(rect, id, Sense::click());
    let rects = key_rects(rect, &keys.iter().map(|k| k.weight).collect::<Vec<_>>());
    let at = |p: Pos2| {
        rects
            .iter()
            .position(|r| p.x >= r.left() && p.x < r.right())
    };
    let down_id = id.with("rail key");
    let mut down: Option<usize> = ui.data(|d| d.get_temp(down_id));
    let mut out = RailTouch::default();
    for touch in touches(ui, id) {
        match touch {
            Touch::Press(p) => down = at(p),
            Touch::Release { at: p, .. } => {
                if rect.expand(m.u(0.5)).contains(p) && at(p) == down {
                    out.tapped = down;
                }
                down = None;
            }
            Touch::Drag(..) => {}
        }
    }
    // A lost focus lets every finger go without a release.
    if ui.input(crate::ui::focus_lost) || !ui.input(|i| i.pointer.any_down() || i.any_touches()) {
        down = None;
    }
    out.held = down;
    ui.data_mut(|d| match down {
        Some(k) => d.insert_temp(down_id, k),
        None => d.remove::<usize>(down_id),
    });
    let painter = ui.painter();
    glass(painter, cx, rect, m.u(0.24));
    for (k, (key, r)) in keys.iter().zip(&rects).enumerate() {
        let r = r.shrink(m.u(0.07));
        let pressed = down == Some(k);
        if key.on.is_some() || pressed {
            slab(painter, r, m.u(0.18), shade(cx, 0.17), shade(cx, 0.02));
            let edge = Stroke::new(m.t() * 0.3, Color32::from_white_alpha(34));
            painter.rect_stroke(r, m.u(0.18), edge, StrokeKind::Inside);
        }
        if let Some(light) = key.on {
            let bar = Rect::from_center_size(
                pos2(r.center().x, r.bottom() - m.u(0.17)),
                vec2((r.width() * 0.4).min(m.u(0.8)), m.u(0.09)),
            );
            glow(painter, bar, bar.height() / 2.0, m.u(0.12), light);
            painter.rect_filled(bar, bar.height() / 2.0, light);
        }
        if let Some(face) = key.face {
            face(ui, r, ink(cx, 0.95));
        } else {
            let color = ink(
                cx,
                if key.on.is_some() || pressed {
                    1.0
                } else {
                    0.68
                },
            );
            let room = r.shrink2(vec2(m.u(0.08), 0.0));
            label(painter, cx, room, Align2::CENTER_CENTER, key.text, 9, color);
        }
    }
    out
}

/// A curve in `rect` through `values` (0 at the bottom, 1 at the top), with a soft floor down (or up) to `floor`. A `dim`
/// one is of a picture that is not the chosen one.
pub fn curve(
    painter: &Painter,
    cx: &UiCtx,
    rect: Rect,
    values: &[f32],
    floor: f32,
    color: Color32,
    dim: bool,
) {
    if values.len() < 2 {
        return;
    }
    let y = |v: f32| rect.bottom() - v.clamp(0.0, 1.0) * rect.height();
    let points: Vec<Pos2> = values
        .iter()
        .enumerate()
        .map(|(i, &v)| {
            let x = rect.left() + rect.width() * i as f32 / (values.len() - 1) as f32;
            pos2(x, y(if v.is_finite() { v } else { 0.0 }))
        })
        .collect();
    let mut mesh = Mesh::default();
    let fill = color.gamma_multiply(if dim { 0.07 } else { 0.16 });
    for p in &points {
        mesh.colored_vertex(*p, fill);
        mesh.colored_vertex(pos2(p.x, y(floor)), fill);
    }
    for i in 0..points.len() as u32 - 1 {
        mesh.add_triangle(2 * i, 2 * i + 1, 2 * i + 2);
        mesh.add_triangle(2 * i + 1, 2 * i + 3, 2 * i + 2);
    }
    painter.add(Shape::mesh(mesh));
    let t = cx.m.t();
    if !dim {
        painter.add(Shape::line(
            points.clone(),
            Stroke::new(t * 2.4, color.gamma_multiply(0.2)),
        ));
    }
    let line = if dim {
        color.gamma_multiply(0.75)
    } else {
        color
    };
    painter.add(Shape::line(points, Stroke::new(t * 0.9, line)));
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The keys share the rail by their weights, without a gap a finger could fall into.
    #[test]
    fn the_keys_of_a_rail_touch_and_fill_it() {
        let rail = Rect::from_min_max(pos2(10.0, 0.0), pos2(110.0, 20.0));
        let keys = key_rects(rail, &[1.0, 2.0, 1.0]);
        assert_eq!(keys[0].left(), 10.0);
        assert_eq!(keys[1].width(), 50.0);
        assert!(keys.windows(2).all(|w| w[0].right() == w[1].left()));
        assert!((keys[2].right() - 110.0).abs() < 1e-3);
    }

    /// A one-way modulation reaches one way from the value, a two-way one both ways, and neither leaves the knob's travel.
    #[test]
    fn a_modulation_reaches_no_further_than_the_travel() {
        let m = |amount, bipolar| Modulation {
            amount,
            color: Color32::WHITE,
            now: None,
            bipolar,
        };
        assert_eq!(reach(&m(0.5, false), 0.75), (0.75, 1.0));
        assert_eq!(reach(&m(-0.5, false), 0.75), (0.25, 0.75));
        assert_eq!(reach(&m(0.5, true), 0.25), (0.0, 0.75));
    }
}
