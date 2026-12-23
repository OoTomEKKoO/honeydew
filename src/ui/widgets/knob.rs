//! The ring knob and the graph knob.

use std::f32::consts::TAU;

use eframe::egui::epaint::PathShape;
use eframe::egui::{Align2, Color32, Painter, Pos2, Rect, Response, Stroke, Ui, Vec2, vec2};

use super::arc::{FOCUS_GROWTH, pulse};
use super::curve::{curve_plot, env};
use super::text::{fit_both, fit_only};
use super::{Control, Law, Modulation, drag_control, growth, hovered, primary_down_on};
use crate::ui::UiCtx;

/// Alpha of the channel wash inside the ring while the knob is touched or hovered.
pub(super) const WASH: f32 = 0.05;
/// Line width of the graph knob's curve, in device pixels.
const GRAPH_LINE_PX: f32 = 4.0;

/// The drawn parts of a ring knob of diameter `d` (the body's shorter side). The arc slider has the same radii.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Ring {
    /// Radius of the channel disc, 0.48 D − s.
    pub(super) outer: f32,
    /// Radius of the `moduleFill` disc on top of it, 0.48 D − 3 s. The ring left between them is 2 s wide.
    pub(super) inner: f32,
    /// The indicator dot's centre, on the ring's centre line.
    pub(super) dot: Pos2,
    /// Radius of the channel dot, 1.5 s′.
    pub(super) dot_r: f32,
    /// Radius of the `moduleFill` halo under the dot, 1.5 s′ + 2 t.
    pub(super) halo_r: f32,
}

/// Ring geometry at value `v`. The stroke s grows from `t` at rest to s′ = min(0.05 D, 2 t) at the far end.
pub(super) fn ring(center: Pos2, d: f32, v: f32, bipolar: bool, t: f32) -> Ring {
    let s_max = (0.05 * d).min(2.0 * t);
    let s = t + (s_max - t) * growth(v, bipolar);
    let (sin, cos) = dot_angle(v).sin_cos();
    Ring {
        outer: 0.48 * d - s,
        inner: 0.48 * d - 3.0 * s,
        // Clockwise from down, on screen (y down): down is +y, a quarter turn on is -x.
        dot: center + (0.48 * d - 2.0 * s) * vec2(-sin, cos),
        dot_r: 1.5 * s_max,
        halo_r: 1.5 * s_max + 2.0 * t,
    }
}

/// The indicator's angle in radians, clockwise from straight down: (0.05 + 0.9 v) turns.
fn dot_angle(v: f32) -> f32 {
    (0.05 + 0.9 * v) * TAU
}

/// The width the value text is fitted to: the inner-disc diameter less 4 hairlines.
pub(super) fn value_width(inner: f32, t: f32) -> f32 {
    2.0 * inner - 4.0 * t
}

/// Draws the ring and indicator dot of a ring knob at value `v` in `c`'s body. While `response` is pressed with the
/// primary button the knob swells, and wobbles back on release (the arc slider's pulse); pressed or hovered, the face
/// is washed and the dot grows × 1.05. Returns the ring's centre and geometry.
fn dial(ui: &Ui, cx: &UiCtx, c: &Control, response: &Response, v: f32) -> (Pos2, Ring) {
    let m = cx.m;
    let module_fill = cx.theme.colors.module_fill.to_color32();
    let painter = ui.painter();
    let (_, body, _) = c.strips(m);
    let touched = primary_down_on(ui, response);
    let lit = touched || hovered(ui, response);
    let swell = pulse(ui, c.id, touched, c.rect.height() * m.ppp());
    let center = body.center();
    if cx.theme.options.knob_arc {
        let d = diameter(body) * swell;
        let r = paint_arc_knob(ui, cx, c, center, d, v, (lit, touched));
        // The modulation ring lies outside the arc knob's track too.
        if let Some(m) = c.modulation {
            paint_modulation(painter, center, d, v, m, cx.m.t());
        }
        return (center, r);
    }
    let r = ring(center, diameter(body) * swell, v, c.bipolar, m.t());
    painter.circle_filled(center, r.outer, c.channel);
    painter.circle_filled(center, r.inner, module_fill);
    let grow = if lit {
        painter.circle_filled(center, r.inner, c.channel.gamma_multiply(WASH));
        FOCUS_GROWTH
    } else {
        1.0
    };
    painter.circle_filled(r.dot, grow * r.halo_r, module_fill);
    painter.circle_filled(r.dot, grow * r.dot_r, c.channel);
    if let Some(m) = c.modulation {
        let d = diameter(body) * swell;
        paint_modulation(painter, center, d, v, m, cx.m.t());
    }
    (center, r)
}

/// How far the modulation arc's end dot reaches past the arc's own width.
const MOD_DOT: f32 = 1.4;

/// The modulation arc: a ring band just outside the knob's own ring, in the source's colour, from the knob's value `v`
/// to `v + amount` (clamped to the knob's travel), with a dot at the far end. Its sweep is [`mod_arc`]'s points.
fn paint_modulation(
    painter: &Painter,
    center: Pos2,
    d: f32,
    v: f32,
    modulation: Modulation,
    t: f32,
) {
    let (amount, color) = (modulation.amount, modulation.color);
    let width = (0.035 * d).max(t * 0.6);
    // A little outside the knob's own ring, so that the two do not run into each other (owner, day 15).
    let radius = 0.5 * d - width / 2.0 + 0.8 * t;
    // The knob rests at its base: the ring anchors at its value, and a bipolar source spans both ways round it.
    let anchor = v;
    let points = if modulation.bipolar {
        let a = amount.abs();
        match a.is_finite() && a > 0.0 {
            true => arc_between(center, radius, anchor - a, anchor + a),
            false => Vec::new(),
        }
    } else {
        mod_arc(center, radius, anchor, amount)
    };
    if points.len() >= 2 {
        painter.add(PathShape::line(points.clone(), Stroke::new(width, color)));
    }
    // The far end has a dot; a bipolar arc has one at the start too.
    if let Some(&end) = points.last() {
        painter.circle_filled(end, MOD_DOT * width / 2.0, color);
    }
    if let Some(&start) = points.first().filter(|_| modulation.bipolar) {
        painter.circle_filled(start, MOD_DOT * width / 2.0, color);
    }
    // Where the source has the knob right now: a bright dot with a dark rim, running along the arc.
    if let Some(now) = modulation.now.filter(|n| n.is_finite()) {
        let (sin, cos) = dot_angle(now.clamp(0.0, 1.0)).sin_cos();
        let at = center + radius * vec2(-sin, cos);
        painter.circle_filled(at, 2.2 * width, Color32::from_black_alpha(160));
        painter.circle_filled(at, 1.7 * width, color);
        painter.circle_filled(at, 0.7 * width, Color32::WHITE);
    }
}

/// The polyline of the modulation arc, one point per 4 degrees at most, from `v` to the clamped `v + amount` along
/// the knob's clockwise travel; empty when the amount is 0 or not a number.
fn mod_arc(center: Pos2, radius: f32, v: f32, amount: f32) -> Vec<Pos2> {
    if !amount.is_finite() || amount == 0.0 {
        return Vec::new();
    }
    arc_between(center, radius, v, v + amount)
}

/// The arc knob's radii as fractions of its diameter `d`: the value arc's centre line, and the solid body it surrounds.
const ARC_RADIUS: f32 = 0.44;
const ARC_BODY: f32 = 0.35;
/// The arc's stroke, and the pointer's start and end on the body, as fractions of `d`.
const ARC_STROKE: f32 = 0.05;
const POINTER: (f32, f32) = (0.12, 0.30);
// The pointer lies on the body, and the body inside the value arc.
const _: () = assert!(POINTER.0 < POINTER.1 && POINTER.1 < ARC_BODY && ARC_BODY < ARC_RADIUS);

/// Draws a knob in the arc style (a theme's `knobArc`, the Graphite look) and returns its geometry as a [`Ring`]: a dim
/// track over the knob's travel, the value in the channel colour over it from the knob's rest (the end for a unipolar
/// knob, the middle for a bipolar one) to the value with a round cap, a dark body inside with a faint rim, and a light
/// pointer from the body's middle towards the value. Touched or hovered, the body is lightly washed in the channel colour.
fn paint_arc_knob(
    ui: &Ui,
    cx: &UiCtx,
    c: &Control,
    center: Pos2,
    d: f32,
    v: f32,
    state: (bool, bool),
) -> Ring {
    dial_ring(ui, cx, center, d, v, (c.channel, c.bipolar), state)
}

/// [`paint_arc_knob`] without a [`Control`]: the knob of diameter `d` at `center` for a value `v`, in `channel` colour
/// (`bipolar`: the value runs from the middle), and its [`Ring`].
fn dial_ring(
    ui: &Ui,
    cx: &UiCtx,
    center: Pos2,
    d: f32,
    v: f32,
    (channel, bipolar): (Color32, bool),
    (lit, touched): (bool, bool),
) -> Ring {
    let (colors, painter) = (&cx.theme.colors, ui.painter());
    let text = colors.text.to_color32();
    let stroke = (ARC_STROKE * d).max(cx.m.t());
    let radius = ARC_RADIUS * d;
    // The travel: eleven fine marks, the ends and the middle a little longer; the value's arc runs over them.
    for i in 0..=10 {
        let (sin, cos) = dot_angle(i as f32 / 10.0).sin_cos();
        let long = if i % 5 == 0 { 0.034 } else { 0.022 };
        let mark = |f: f32| center + f * d * vec2(-sin, cos);
        let ends = [mark(ARC_RADIUS - long), mark(ARC_RADIUS + long)];
        let line = Stroke::new((0.018 * d).max(cx.m.t()), text.gamma_multiply(0.3));
        painter.line_segment(ends, line);
    }
    // The value, from the rest to where the knob stands.
    let rest = if bipolar { 0.5 } else { 0.0 };
    if (v - rest).abs() > 1e-4 {
        let value = arc_between(center, radius, rest, v);
        painter.add(PathShape::line(value.clone(), Stroke::new(stroke, channel)));
        if let Some(&end) = value.last() {
            painter.circle_filled(end, stroke * 0.5, channel);
        }
    }
    // The body: a fluted ring and a domed cap (`ui::deck::skin`), the same in every card and on the DECK.
    let body = ARC_BODY * d;
    let shown = match (lit, touched) {
        (_, true) => 1.0,
        (true, false) => 0.4,
        _ => 0.0,
    };
    let skin = &crate::ui::deck::skin::ANTHRACITE;
    crate::ui::deck::skin::knob_body(painter, center, body, skin, channel, shown);
    // A knob that is being turned shines a little.
    if touched && (v - rest).abs() > 1e-4 {
        let glow = arc_between(center, radius, rest, v);
        let halo = Stroke::new(stroke * 2.6, channel.gamma_multiply(0.22));
        painter.add(PathShape::line(glow, halo));
    }
    // The pointer.
    let (sin, cos) = dot_angle(v).sin_cos();
    let at = |f: f32| center + f * d * vec2(-sin, cos);
    let (from, to) = (at(POINTER.0), at(POINTER.1));
    // The pointer: short, from near the middle to near the rim, rounded at both ends. The value is not drawn on the knob but in
    // the drag bubble (#171), which follows the finger, so nothing runs over digits.
    let width = (stroke * 0.7).max(cx.m.t());
    painter.line_segment([from, to], Stroke::new(width, text));
    for end in [from, to] {
        painter.circle_filled(end, width * 0.5, text);
    }
    Ring {
        outer: radius + stroke * 0.5,
        inner: body,
        dot: to,
        dot_r: stroke * 0.5,
        halo_r: stroke,
    }
}

/// The arc knob for a panel that draws knobs of its own, such as Snake's step grid: [`paint_arc_knob`] without a
/// [`Control`]. The drawing, its radii and the pointer are the arc knob's, so such knobs look like every other.
pub fn paint_arc_dial(
    ui: &Ui,
    cx: &UiCtx,
    center: Pos2,
    d: f32,
    v: f32,
    (channel, bipolar): (Color32, bool),
    state: (bool, bool),
) {
    dial_ring(ui, cx, center, d, v, (channel, bipolar), state);
}

/// The polyline from knob value `from` to value `to` on the circle of `radius`: a point every 4 degrees at most, along
/// the knob's clockwise travel (`from` may be above `to`). One point for a sweep of nothing.
fn arc_between(center: Pos2, radius: f32, from: f32, to: f32) -> Vec<Pos2> {
    let (from, to) = (from.clamp(0.0, 1.0), to.clamp(0.0, 1.0));
    let sweep = (to - from).abs() * 0.9 * 360.0;
    let steps = ((sweep / 4.0).ceil() as usize).max(1);
    (0..=steps)
        .map(|i| {
            let at = from + (to - from) * i as f32 / steps as f32;
            let (sin, cos) = dot_angle(at).sin_cos();
            center + radius * vec2(-sin, cos)
        })
        .collect()
}

/// The ring's diameter at rest in `body`.
fn diameter(body: Rect) -> f32 {
    body.width().min(body.height()).max(0.0)
}

/// A ring knob in `c.rect`: label strip on top, the ring centred in the rest with the value text inside.
pub fn knob(
    ui: &mut Ui,
    cx: &UiCtx,
    c: &Control,
    value: &mut f32,
    display: impl Fn(f32) -> String,
) -> Response {
    let (response, v) = drag_control(ui, cx, c, value, Law::Knob(1.0), &display);
    let m = cx.m;
    c.strip_texts(ui.painter(), m, v, &display);
    let (center, _) = dial(ui, cx, c, &response, v);
    // An arc knob shows its value in the drag bubble only.
    if !c.ring_text || cx.theme.options.knob_arc {
        return response;
    }
    // Fit-only sizing: 12 pt down to 6 pt, and at 6 pt it is drawn whatever its width. Fitted to the resting ring,
    // so that the press swell never steps the size mid-press.
    let (_, body, _) = c.strips(m);
    let rest = ring(center, diameter(body), v, c.bipolar, m.t());
    let max_w = value_width(rest.inner, m.t());
    let galley = fit_only(ui.painter(), m, &display(v), max_w, c.channel);
    ui.painter()
        .galley(center - galley.size() / 2.0, galley, c.channel);
    response
}

/// A knob of the DECK in `c.rect`, all of which takes the touch: the dial `d` across at `center` (always the arc knob), the
/// label and the value the caller's. Returns whether it is touched, by whichever finger, besides the response.
pub fn deck_knob(
    ui: &mut Ui,
    cx: &UiCtx,
    c: &Control,
    value: &mut f32,
    (center, d): (Pos2, f32),
    display: impl Fn(f32) -> String,
) -> (Response, bool) {
    let (response, v) = drag_control(ui, cx, c, value, Law::Knob(1.0), &display);
    let other = super::other_finger_on(ui, c.id);
    let touched = primary_down_on(ui, &response) || other;
    dial_ring(
        ui,
        cx,
        center,
        d,
        v,
        (c.channel, c.bipolar),
        (touched, touched),
    );
    (response, touched)
}

/// The caption column of a drum-strip knob, in U.
const STRIP_CAPTION_W: f32 = 1.25;

/// A drum-strip knob: `c.label` in a column 1.25 U wide on the left, full height, centred, in `c.label_font` (8 pt);
/// the ring in the rest of the rect; and `display`'s text centred on the ring at that same fixed size, never fitted (an
/// empty text is none). Drags move it `s` times the knob law (`Start`: 0.5).
pub fn strip_knob(
    ui: &mut Ui,
    cx: &UiCtx,
    c: &Control,
    value: &mut f32,
    s: f32,
    display: impl Fn(f32) -> String,
) -> Response {
    let (response, v) = drag_control(ui, cx, c, value, Law::Knob(s), &display);
    let m = cx.m;
    let split = (c.rect.left() + m.u(STRIP_CAPTION_W)).min(c.rect.right());
    let (caption, disc) = c.rect.split_left_right_at_x(split);
    let font = m.font_id(c.label_font);
    let at = Align2::CENTER_CENTER;
    (ui.painter()).text(caption.center(), at, c.label, font.clone(), c.channel);
    let face = Control {
        rect: disc,
        label: "",
        ..*c
    };
    let (center, _) = dial(ui, cx, &face, &response, v);
    let text = display(v);
    if c.ring_text && !cx.theme.options.knob_arc && !text.is_empty() {
        ui.painter().text(center, at, text, font, c.channel);
    }
    response
}

/// A graph knob (the Gate's `A. Curve` and `R. Curve`): a ring knob without value text, its label auto-sized
/// to the label strip, with the envelope curve Env(x, 2v − 1) ([`env`]) plotted on top in a 4 px channel line.
/// `falling` plots Env(1 − x, 2v − 1). The plot is a square centred on the ring, its side the inner disc's radius.
/// `display` is the value text of its drag bubble.
pub fn graph_knob(
    ui: &mut Ui,
    cx: &UiCtx,
    c: &Control,
    value: &mut f32,
    falling: bool,
    display: impl Fn(f32) -> String,
) -> Response {
    let (response, v) = drag_control(ui, cx, c, value, Law::Knob(1.0), &display);
    let m = cx.m;
    if let (Some(strip), ..) = c.strips(m) {
        let galley = fit_both(ui.painter(), m, c.label, strip.size(), c.channel);
        ui.painter()
            .galley(strip.center() - galley.size() / 2.0, galley, c.channel);
    }
    let (center, r) = dial(ui, cx, c, &response, v);
    let plot = Rect::from_center_size(center, Vec2::splat(r.inner.max(0.0)));
    let shape = 2.0 * v - 1.0;
    let lw = GRAPH_LINE_PX / m.ppp();
    curve_plot(ui.painter(), plot, lw, m.ppp(), c.channel, |x| {
        env(if falling { 1.0 - x } else { x }, shape)
    });
    response
}

#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui::pos2;

    fn near(a: f32, b: f32) -> bool {
        (a - b).abs() < 1e-3
    }

    const C: Pos2 = pos2(100.0, 100.0);

    #[test]
    fn instrument_spec_check_at_u_85() {
        // U = 85 px (t = 6), D = 180 px, value 0.5 with origin 0.5: s = 6, ring radii
        // 80.4 / 68.4 px, dot 13.5 px with a 25.5 px halo.
        let r = ring(C, 180.0, 0.5, true, 6.0);
        assert!(near(r.outer, 80.4) && near(r.inner, 68.4), "{r:?}");
        assert!(near(r.dot_r, 13.5) && near(r.halo_r, 25.5), "{r:?}");
    }

    #[test]
    fn stroke_grows_from_t_at_rest_to_s_prime_at_the_far_end() {
        let t = 6.0;
        // Rest: s = t. Unipolar rest is 0, bipolar rest is 0.5.
        for (v, bipolar) in [(0.0, false), (0.5, true)] {
            let r = ring(C, 180.0, v, bipolar, t);
            assert!(
                near(r.outer, 86.4 - t) && near(r.inner, 86.4 - 3.0 * t),
                "{v} {r:?}"
            );
        }
        // Far end: s = s′ = min(0.05 · 180, 2 t) = 9. Bipolar knobs reach it at either end.
        for (v, bipolar) in [(1.0, false), (0.0, true), (1.0, true)] {
            let r = ring(C, 180.0, v, bipolar, t);
            assert!(near(r.outer, 77.4) && near(r.inner, 59.4), "{v} {r:?}");
        }
        // Halfway: s = 7.5.
        let r = ring(C, 180.0, 0.5, false, t);
        assert!(near(r.outer, 78.9) && near(r.inner, 63.9), "{r:?}");
        // s′ is capped by 2 t on a large knob: D = 400 gives min(20, 12) = 12.
        let r = ring(C, 400.0, 1.0, false, t);
        assert!(near(r.outer, 192.0 - 12.0) && near(r.dot_r, 18.0), "{r:?}");
    }

    #[test]
    fn the_modulation_arc_runs_from_the_value_by_the_amount_and_stays_on_the_travel() {
        let on_ring = |p: &[Pos2]| p.iter().all(|q| near((*q - C).length(), 50.0));
        let up = mod_arc(C, 50.0, 0.3, 0.4);
        assert!(on_ring(&up));
        // Its two ends sit where the knob's dot would sit at 0.3 and at 0.7.
        let at = |v: f32| {
            let (sin, cos) = dot_angle(v).sin_cos();
            C + 50.0 * vec2(-sin, cos)
        };
        assert!(
            (up[0] - at(0.3)).length() < 1e-3 && (*up.last().unwrap() - at(0.7)).length() < 1e-3
        );
        // A negative amount runs the other way, and the travel clamps it.
        let down = mod_arc(C, 50.0, 0.3, -0.9);
        assert!((*down.last().unwrap() - at(0.0)).length() < 1e-3);
        assert!(
            mod_arc(C, 50.0, 0.5, 0.0).is_empty() && mod_arc(C, 50.0, 0.5, f32::NAN).is_empty()
        );
        // The longer the sweep, the more points; never more than one per 4 degrees plus one.
        assert!(
            mod_arc(C, 50.0, 0.0, 1.0).len() <= 82 && mod_arc(C, 50.0, 0.0, 1.0).len() > up.len()
        );
    }

    #[test]
    fn the_dot_uses_s_prime_whatever_the_value() {
        for v in [0.0, 0.3, 1.0] {
            let r = ring(C, 180.0, v, false, 6.0);
            assert!(near(r.dot_r, 13.5) && near(r.halo_r, 25.5), "{v} {r:?}");
        }
    }

    #[test]
    fn indicator_angle_runs_clockwise_from_seven_to_five_oclock() {
        assert!(near(dot_angle(0.0).to_degrees(), 18.0));
        assert!(near(dot_angle(0.5).to_degrees(), 180.0));
        assert!(near(dot_angle(1.0).to_degrees(), 342.0));
    }

    #[test]
    fn the_dot_rides_the_ring_centre_line() {
        // Bipolar at rest: straight up (12 o'clock), radius 0.48 D − 2 s = 86.4 − 12.
        let r = ring(C, 180.0, 0.5, true, 6.0);
        assert!(
            near(r.dot.x, 100.0) && near(r.dot.y, 100.0 - 74.4),
            "{:?}",
            r.dot
        );
        // v = 0 sits left of straight down (towards 7 o'clock), v = 1 right of it (towards 5 o'clock).
        let (lo, hi) = (
            ring(C, 180.0, 0.0, false, 6.0),
            ring(C, 180.0, 1.0, false, 6.0),
        );
        let rm = 86.4 - 12.0;
        let (sin, cos) = 18f32.to_radians().sin_cos();
        assert!(
            near(lo.dot.x, 100.0 - rm * sin) && near(lo.dot.y, 100.0 + rm * cos),
            "{:?}",
            lo.dot
        );
        let rm = 86.4 - 18.0;
        assert!(
            near(hi.dot.x, 100.0 + rm * sin) && near(hi.dot.y, 100.0 + rm * cos),
            "{:?}",
            hi.dot
        );
        // Clockwise means through 9 o'clock first: v = 0.25 sits near 9 o'clock, well left of the centre.
        let q = ring(C, 180.0, 0.25, false, 6.0);
        assert!(q.dot.x < 100.0 - 50.0, "{:?}", q.dot);
    }
}
