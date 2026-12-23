//! The DECK's surface: anthracite plates with round edges and soft shadows, small strong lights.
//!
//! Every colour is in one [`Skin`], so another skin is another list of values, not another drawing.

use eframe::egui::epaint::{CornerRadius, Mesh, PathShape, Shadow, Stroke, StrokeKind};
use eframe::egui::{Color32, Painter, Pos2, Rect, Vec2, pos2, vec2};
use std::f32::consts::TAU;

/// A plate's colours: its top and its bottom edge.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Plate(pub Color32, pub Color32);

/// The colours of the DECK's parts.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Skin {
    /// The case, top to bottom.
    pub case: Plate,
    pub key: Plate,
    pub key_on: Plate,
    pub pad: Plate,
    pub pad_off: Plate,
    /// A field that is not lit (a module, a track), and one that is chosen without a colour of its own.
    pub field: Color32,
    pub field_on: Color32,
    /// The groove a light sits in while it is off.
    pub groove: Color32,
    pub shadow: Color32,
    /// The thin light edge of every plate.
    pub edge: Color32,
    pub text: Color32,
    pub text_mid: Color32,
    pub text_low: Color32,
    pub play: Color32,
    pub record: Color32,
}

/// The skin of the first build.
pub const ANTHRACITE: Skin = Skin {
    case: Plate(Color32::from_rgb(59, 61, 65), Color32::from_rgb(47, 49, 53)),
    key: Plate(Color32::from_rgb(87, 91, 97), Color32::from_rgb(74, 77, 83)),
    key_on: Plate(
        Color32::from_rgb(112, 116, 123),
        Color32::from_rgb(97, 101, 107),
    ),
    pad: Plate(
        Color32::from_rgb(90, 94, 100),
        Color32::from_rgb(77, 80, 86),
    ),
    pad_off: Plate(Color32::from_rgb(64, 67, 72), Color32::from_rgb(57, 60, 65)),
    field: Color32::from_rgb(43, 45, 49),
    field_on: Color32::from_rgb(84, 88, 94),
    groove: Color32::from_rgb(43, 45, 49),
    shadow: Color32::from_rgb(21, 22, 26),
    edge: Color32::from_rgba_premultiplied(22, 22, 22, 22),
    text: Color32::from_rgb(236, 238, 240),
    text_mid: Color32::from_rgb(205, 208, 212),
    text_low: Color32::from_rgb(163, 168, 174),
    play: Color32::from_rgb(47, 208, 88),
    record: Color32::from_rgb(232, 52, 42),
};

/// `a` turned into `b` by `t` (0 to 1).
pub fn mix(a: Color32, b: Color32, t: f32) -> Color32 {
    a.lerp_to_gamma(b, t.clamp(0.0, 1.0))
}

/// The outline of `rect` with corners of radius `r`, clockwise.
fn outline(rect: Rect, r: f32) -> Vec<Pos2> {
    const N: usize = 7;
    let r = r.min(rect.width() / 2.0).min(rect.height() / 2.0).max(0.0);
    let inner = rect.shrink(r);
    let corners = [
        (inner.left_top(), 0.5),
        (inner.right_top(), 0.75),
        (inner.right_bottom(), 0.0),
        (inner.left_bottom(), 0.25),
    ];
    (corners.iter())
        .flat_map(|&(c, turn)| {
            (0..=N).map(move |i| {
                let (sin, cos) = ((turn + 0.25 * i as f32 / N as f32) * TAU).sin_cos();
                c + r * vec2(cos, sin)
            })
        })
        .collect()
}

/// A convex or star-shaped outline filled with a colour for each point ([`Mesh`] fan about `centre`), with a hairline of the
/// same colours round it, as a mesh has no smooth edge of its own.
fn fan(painter: &Painter, centre: Pos2, points: &[Pos2], color: impl Fn(Pos2) -> Color32) {
    let mut mesh = Mesh::default();
    mesh.colored_vertex(centre, color(centre));
    for &p in points {
        mesh.colored_vertex(p, color(p));
    }
    let n = points.len() as u32;
    for i in 0..n {
        mesh.add_triangle(0, 1 + i, 1 + (i + 1) % n);
    }
    painter.add(mesh);
}

/// A round-cornered plate, its colours running from the top edge to the bottom one.
pub fn plate(painter: &Painter, rect: Rect, r: f32, p: Plate) {
    if !rect.is_positive() {
        return;
    }
    let points = outline(rect, r);
    let at = |q: Pos2| mix(p.0, p.1, (q.y - rect.top()) / rect.height());
    fan(painter, rect.center(), &points, at);
    let middle = mix(p.0, p.1, 0.5);
    painter.add(PathShape::closed_line(
        points,
        Stroke::new(0.6_f32, middle.gamma_multiply(0.7)),
    ));
}

/// A soft shadow of `rect`, `down` points below it.
pub fn shadow(painter: &Painter, rect: Rect, r: f32, down: f32, blur: f32, color: Color32) {
    let shadow = Shadow {
        offset: [0, down.round() as i8],
        blur: blur.round().clamp(0.0, 255.0) as u8,
        spread: 0,
        color,
    };
    let r = CornerRadius::same(r.round().clamp(0.0, 255.0) as u8);
    painter.add(shadow.as_shape(rect, r));
}

/// A raised plate: its shadow, the plate and the light edge. `down` (0 to 1) is how far it is pressed: the shadow goes and
/// the plate sinks a little.
pub fn raised(painter: &Painter, rect: Rect, r: f32, p: Plate, skin: &Skin, down: f32) -> Rect {
    let depth = (rect.height() * 0.05).clamp(1.0, 3.0);
    if down < 1.0 {
        let color = skin.shadow.gamma_multiply(0.75 * (1.0 - down));
        shadow(painter, rect, r, depth, 3.0 * depth, color);
    }
    let rect = rect.translate(vec2(0.0, 0.5 * depth * down));
    plate(painter, rect, r, p);
    let edge = Stroke::new(1.0_f32, skin.edge.gamma_multiply(1.0 - 0.5 * down));
    painter.rect_stroke(rect, r, edge, StrokeKind::Inside);
    rect
}

/// A light: a bar in its groove, lit in `color` over the first `part` of its length. `glow` (0 to 1) is how far it shines.
pub fn light(
    painter: &Painter,
    rect: Rect,
    color: Option<Color32>,
    part: f32,
    glow: f32,
    skin: &Skin,
) {
    let r = rect.height() / 2.0;
    painter.rect_filled(rect, r, skin.groove);
    let Some(color) = color.filter(|_| part > 0.0) else {
        return;
    };
    let lit = rect.with_max_x(rect.left() + (rect.width() * part.min(1.0)).max(rect.height()));
    if glow > 0.0 {
        let shine = color.gamma_multiply(0.7 * glow);
        shadow(painter, lit, r, 0.0, 5.0 * rect.height(), shine);
    }
    painter.rect_filled(lit, r, color);
}

/// The light a lit bar throws on the plate below it: strong at the top's middle, gone at the bottom.
pub fn fall(painter: &Painter, rect: Rect, r: f32, color: Color32, amount: f32) {
    if amount <= 0.0 {
        return;
    }
    let points = outline(rect, r);
    let from = rect.center_top();
    let reach = rect.height() * 1.15;
    let at = |q: Pos2| {
        let d = vec2((q.x - from.x) * 0.55, q.y - from.y).length() / reach;
        color.gamma_multiply(amount * (0.8 - 0.7 * d).clamp(0.05, 0.8))
    };
    // The fan starts where the light does, which is what makes it look like light and not like paint.
    fan(painter, from + vec2(0.0, 0.5), &points, at);
}

/// The knob every card and the DECK draw: a fluted ring with a shadow and a domed cap, round `center`, `d` across, the rim
/// from `skin`; `lit` (0 to 1) is a hint of `ink` while it is touched. The pointer is the caller's.
pub fn knob_body(painter: &Painter, center: Pos2, r: f32, skin: &Skin, ink: Color32, lit: f32) {
    let around = Rect::from_center_size(center, Vec2::splat(2.0 * r));
    shadow(
        painter,
        around.shrink(0.06 * r),
        r,
        0.14 * r,
        0.4 * r,
        skin.shadow.gamma_multiply(0.85),
    );
    // The flutes: the outline swings in and out, twenty times round.
    const FLUTES: usize = 20;
    const EACH: usize = 6;
    let flutes: Vec<Pos2> = (0..FLUTES * EACH)
        .map(|i| {
            let turn = i as f32 / (FLUTES * EACH) as f32 * TAU;
            let depth = 1.0 - 0.055 * (0.5 - 0.5 * (turn * FLUTES as f32).cos());
            center + r * depth * vec2(turn.sin(), -turn.cos())
        })
        .collect();
    let (top, bottom) = (
        mix(skin.key_on.0, Color32::BLACK, 0.38),
        mix(skin.case.1, Color32::BLACK, 0.18),
    );
    let ring = |q: Pos2| mix(top, bottom, (q.y - around.top()) / around.height());
    fan(painter, center, &flutes, ring);
    painter.add(PathShape::closed_line(
        flutes,
        Stroke::new(0.7_f32, mix(top, bottom, 0.6)),
    ));
    // The cap.
    let cap = 0.76 * r;
    let hint = |c: Color32| mix(c, ink, 0.22 * lit);
    let cap_rect = Rect::from_center_size(center, Vec2::splat(2.0 * cap));
    plate(
        painter,
        cap_rect,
        cap,
        Plate(hint(skin.key_on.0), hint(skin.case.0)),
    );
    painter.circle_stroke(center, cap, Stroke::new(1.0_f32, skin.edge));
}

/// A filled triangle pointing right (`dir` 0), down, left or up (3), `s` across, round `c`.
pub fn arrow(painter: &Painter, c: Pos2, s: f32, dir: u8, color: Color32) {
    let (sin, cos) = (f32::from(dir) * TAU / 4.0).sin_cos();
    let turn = |x: f32, y: f32| pos2(c.x + s * (x * cos - y * sin), c.y + s * (x * sin + y * cos));
    let points = vec![turn(-0.4, -0.5), turn(0.5, 0.0), turn(-0.4, 0.5)];
    painter.add(PathShape::convex_polygon(points, color, Stroke::NONE));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_outline_stays_in_its_rect_and_touches_every_side() {
        let rect = Rect::from_min_max(pos2(10.0, 20.0), pos2(110.0, 60.0));
        let points = outline(rect, 8.0);
        let bounds = Rect::from_points(&points);
        assert!((bounds.min - rect.min).length() < 0.01, "{bounds:?}");
        assert!((bounds.max - rect.max).length() < 0.01, "{bounds:?}");
        // A radius over half the height is a pill, not a knot.
        let pill = Rect::from_points(&outline(rect, 500.0));
        assert!((pill.width() - rect.width()).abs() < 0.01);
    }

    #[test]
    fn nothing_on_the_surface_is_deep_black() {
        let s = ANTHRACITE;
        for c in [s.case.1, s.key.1, s.pad.1, s.pad_off.1, s.field, s.groove] {
            assert!(c.r() >= 40 && c.g() >= 40 && c.b() >= 40, "{c:?}");
        }
    }
}
