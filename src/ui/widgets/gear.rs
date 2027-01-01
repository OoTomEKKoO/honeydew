//! The studio gear look (owner): plates, glass, knobs, sliders and keys that are cut from one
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
    Align2, Color32, Id, Mesh, Painter, Pos2, Rangef, Rect, Response, Sense, Shape, Stroke,
    StrokeKind, Ui, Vec2, pos2, vec2,
};

#[path = "gear/kept.rs"]
mod kept;
pub use kept::next_frame;

use super::text::shrink;
use super::{Control, Law, Modulation, drag_control, hovered, primary_down_on};
use crate::theme::look::{
    CapShape, Finish, Keys, KnobLights, KnobShape, Meters, Pointer, Rim, Track,
};
use crate::ui::{Touch, UiCtx, touches};

/// `a` moved the share `t` of the way to `b`, opaque.
pub fn mix(a: Color32, b: Color32, t: f32) -> Color32 {
    let part = |a: u8, b: u8| (f32::from(a) + (f32::from(b) - f32::from(a)) * t).round() as u8;
    Color32::from_rgb(part(a.r(), b.r()), part(a.g(), b.g()), part(a.b(), b.b()))
}

fn base(cx: &UiCtx) -> Color32 {
    let metal = cx.theme.skin.map(|s| s.metal);
    metal.unwrap_or(cx.theme.colors.module_fill).to_color32()
}

/// A field in a window, where notes and hits stand: of the metal's own tone ([`shade`]), or under a light metal a tone of
/// the glass, so that what is lit on it shows.
pub fn pane(cx: &UiCtx, t: f32) -> Color32 {
    match cx.theme.skin.filter(|s| s.is_light() && t > -0.25) {
        Some(skin) => mix(skin.glass.to_color32(), Color32::WHITE, 0.09 + 0.6 * t),
        None => shade(cx, t),
    }
}

/// `ink`, the colour of a grid's line of the strength `t`, as strong as the theme has its grids.
pub fn grid(cx: &UiCtx, ink: Color32, t: f32) -> Color32 {
    ink.gamma_multiply((t * cx.theme.grid()).min(1.0))
}

/// The panel colour, lighter (`t` above 0) or darker (below). On a solid theme ([`Skin`]) the dark tones are those of its
/// windows, whatever its metal is.
pub fn shade(cx: &UiCtx, t: f32) -> Color32 {
    if let Some(skin) = &cx.theme.skin {
        if t <= -0.25 {
            let d = -t - 0.36;
            let glass = skin.glass.to_color32();
            return match d < 0.0 {
                true => mix(glass, Color32::WHITE, -0.45 * d),
                false => mix(glass, Color32::BLACK, (2.0 * d).min(0.75)),
            };
        }
        return tone(base(cx), t * skin.contrast);
    }
    // On a light theme the text is dark: its windows are only a shade darker than the plate, so that it stays readable.
    let t = if t < -0.1 && !cx.theme.colors.is_dark() {
        t * 0.3
    } else {
        t
    };
    tone(base(cx), t)
}

/// `base` lighter (`t` above 0) or darker (below).
pub fn tone(base: Color32, t: f32) -> Color32 {
    let to = if t > 0.0 {
        Color32::WHITE
    } else {
        Color32::BLACK
    };
    mix(base, to, t.abs().min(1.0))
}

fn luma(c: Color32) -> f32 {
    crate::theme::look::luma(c.into())
}

/// The text colour at strength `t`: the light of the windows. What is written on a solid theme's light metal turns dark by
/// itself ([`crate::ui::contrast`]).
pub fn ink(cx: &UiCtx, t: f32) -> Color32 {
    cx.theme.colors.text.to_color32().gamma_multiply(t)
}

/// What is engraved in the metal, at strength `t`.
pub fn engraved(cx: &UiCtx, t: f32) -> Color32 {
    let ink = cx.theme.skin.map_or(cx.theme.colors.text, |s| s.ink);
    ink.to_color32().gamma_multiply(t)
}

/// The light behind the keys that are on and in what is chosen: the theme's accent.
pub fn light(cx: &UiCtx) -> Color32 {
    cx.theme.glow().to_color32()
}

/// One of the app's sixteen colours in the theme's palette.
pub fn tint(cx: &UiCtx, tint: crate::theme::Tint) -> Color32 {
    cx.theme.tint(tint).to_color32()
}

thread_local! {
    /// The palette everything coloured is in ([`hue`]).
    static PALETTE: std::cell::Cell<crate::theme::look::Palette> =
        const { std::cell::Cell::new(crate::theme::look::Palette::Matt) };
    /// How strong the light on edges is, how the metal is finished, whether waves are smooth and how far lights glow: the theme's, for what is painted without it.
    static LOOK: std::cell::Cell<(f32, Finish, bool, f32)> =
        const { std::cell::Cell::new((1.0, Finish::Matt, false, 1.0)) };
}

/// Says once a frame which theme is painted ([`LOOK`]).
pub fn set_look(theme: &crate::theme::Theme) {
    let look = theme.skin.map_or((1.0, Finish::Matt, false, 1.0), |s| {
        let smooth = s.waves == crate::theme::look::Waves::Smooth;
        (s.edge_light, s.finish, smooth, s.glow)
    });
    LOOK.with(|l| l.set(look));
    crate::ui::contrast::begin(theme);
    PALETTE.with(|p| p.set(theme.palette()));
}

/// The matte colour `c` in the palette of the theme painted now.
pub fn in_palette(c: Color32) -> Color32 {
    PALETTE.with(|p| p.get()).of(c.into()).to_color32()
}

/// The palette painted now is the bright one.
pub fn is_neon() -> bool {
    PALETTE.with(|p| p.get()) == crate::theme::look::Palette::Neon
}

/// The app's sixteen colours to pick from in `rect`, two rows of tiles in a trough, `current` framed.
/// Returns the one tapped.
pub fn swatches(
    ui: &mut Ui,
    cx: &UiCtx,
    id: Id,
    rect: Rect,
    current: Option<crate::theme::Tint>,
) -> Option<crate::theme::Tint> {
    use crate::theme::Tint;
    let m = cx.m;
    let painter = ui.painter().clone();
    glass(&painter, cx, rect, m.u(0.28));
    let inner = rect.shrink(m.u(0.12));
    let (w, h) = (inner.width() / 8.0, inner.height() / 2.0);
    let mut picked = None;
    for (k, &one) in Tint::ALL.iter().enumerate() {
        let at = vec2((k % 8) as f32 * w, (k / 8) as f32 * h);
        let seat = Rect::from_min_size(inner.min + at, vec2(w, h));
        let response = ui.interact(seat, id.with(("swatch", k)), Sense::click());
        // A tile of coloured enamel in its place, the chosen one framed and with a light in it.
        let down = response.is_pointer_button_down_on();
        let tile = seat.shrink(m.u(if down { 0.1 } else { 0.06 }));
        let (round, color) = (m.u(0.12), tint(cx, one));
        slab(&painter, tile, round, tone(color, 0.08), tone(color, -0.1));
        sheen(
            &painter,
            tile.x_range().shrink(round),
            tile.top(),
            m.t() * 0.5,
            80,
        );
        if current == Some(one) {
            let ring = Stroke::new(m.t(), Color32::from_gray(244));
            let inside = eframe::egui::StrokeKind::Inside;
            painter.rect_stroke(tile, round, ring, inside);
            painter.circle_filled(tile.center(), m.u(0.17), Color32::from_black_alpha(90));
            painter.circle_filled(tile.center(), m.u(0.12), Color32::from_gray(244));
        }
        if response.clicked() {
            crate::haptics::fine(ui.ctx());
            picked = Some(one);
        }
    }
    picked
}

/// [`tint`] in the palette of the theme painted now ([`set_look`]), for what has no theme at hand.
pub fn hue(tint: crate::theme::Tint) -> Color32 {
    PALETTE.with(|p| p.get()).of(tint.base()).to_color32()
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
pub fn width(painter: &Painter, cx: &UiCtx, text: &str, pts: f32) -> f32 {
    painter
        .layout_no_wrap(text.to_owned(), cx.m.font_id_pt(pts), Color32::PLACEHOLDER)
        .size()
        .x
}

/// The outline of a rounded rect, clockwise from the top left corner's lower end, each corner in `arc` steps.
fn outline(rect: Rect, radius: f32, arc: usize) -> Vec<Pos2> {
    let r = radius.min(rect.width() / 2.0).min(rect.height() / 2.0);
    let r = crate::corners::round(rect, r);
    let corners = [
        (rect.left_top() + vec2(r[0], r[0]), r[0], 2.0),
        (rect.right_top() + vec2(-r[1], r[1]), r[1], 3.0),
        (rect.right_bottom() - vec2(r[2], r[2]), r[2], 0.0),
        (rect.left_bottom() + vec2(r[3], -r[3]), r[3], 1.0),
    ];
    let mut points = Vec::with_capacity(4 * (arc + 1));
    for (centre, r, quarter) in corners {
        for k in 0..=arc {
            let a = (quarter + k as f32 / arc as f32) * std::f32::consts::FRAC_PI_2;
            points.push(centre + r * vec2(a.cos(), a.sin()));
        }
    }
    points
}

/// How many steps make a corner of `radius` round on this screen.
fn arc_steps(radius: f32, ppp: f32) -> usize {
    (radius * ppp / 2.0).ceil().clamp(4.0, 14.0) as usize
}

/// A convex shape filled from `top` to `bottom` (colours) over `rect`'s height.
fn shaded(rect: Rect, points: &[Pos2], top: Color32, bottom: Color32) -> Mesh {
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
    mesh
}

/// A rounded rect filled from `top` down to `bottom`.
pub fn slab(painter: &Painter, rect: Rect, radius: f32, top: Color32, bottom: Color32) {
    if rect.width() <= 0.0 || rect.height() <= 0.0 {
        return;
    }
    // A mesh has no soft edge of its own: over the last pixel it fades out all round, its corners too (owner, 27.12.: no
    // steps anywhere).
    let ppp = painter.ctx().pixels_per_point();
    let [x0, y0, x1, y1] = kept::of(rect);
    let of = [
        x0,
        y0,
        x1,
        y1,
        radius,
        kept::ink(top),
        kept::ink(bottom),
        ppp,
    ];
    kept::paint(painter, 0, &of, |out| {
        let half = (0.5 / ppp)
            .min(0.25 * rect.width())
            .min(0.25 * rect.height());
        let radius = radius.min(rect.width() / 2.0).min(rect.height() / 2.0);
        let arc = arc_steps(radius, ppp);
        let core = outline(rect.shrink(half), (radius - half).max(0.0), arc);
        let body = shaded(rect, &core, top, bottom);
        let mut soft = Mesh::default();
        for (p, q) in core
            .iter()
            .zip(outline(rect.expand(half), radius + half, arc))
        {
            let t = ((p.y - rect.top()) / rect.height()).clamp(0.0, 1.0);
            soft.colored_vertex(q, Color32::TRANSPARENT);
            soft.colored_vertex(*p, mix(top, bottom, t));
        }
        let n = soft.vertices.len() as u32;
        for i in (0..n).step_by(2) {
            soft.add_triangle(i, i + 1, (i + 2) % n);
            soft.add_triangle((i + 2) % n, i + 1, (i + 3) % n);
        }
        out.extend([body, soft]);
    });
}

/// The rect of the [`slab`] whose body `shape` is, and the colour in its middle.
#[cfg(test)]
pub fn slab_in(shape: &Shape, ppp: f32) -> Option<(Rect, Color32)> {
    let Shape::Mesh(mesh) = shape else {
        return None;
    };
    let whole = mesh.vertices.iter().all(|v| v.color.a() == 255);
    let middle = mesh.vertices.first()?;
    let rect = mesh.calc_bounds().expand(0.5 / ppp);
    let near = (rect.center() - middle.pos).length() < 0.01;
    (whole && near).then_some((rect, middle.color))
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

/// The app's metal (`DESIGN.md`): one matte alloy for the head, the editors' housing and the transport. `rect` from the tone
/// `top` down to `bottom` ([`shade`]), with its grain.
pub fn metal(painter: &Painter, cx: &UiCtx, rect: Rect, tones: (f32, f32)) {
    if !rect.is_positive() {
        return;
    }
    alloy(painter, cx, rect, tones);
    satin(painter, cx, rect, rect);
}

/// The metal without the light that lies across it.
fn alloy(painter: &Painter, cx: &UiCtx, rect: Rect, (top, bottom): (f32, f32)) {
    let (a, b) = (shade(cx, top), shade(cx, bottom));
    let mut mesh = Mesh::default();
    for (p, c) in [
        (rect.left_top(), a),
        (rect.right_top(), a),
        (rect.right_bottom(), b),
        (rect.left_bottom(), b),
    ] {
        mesh.colored_vertex(p, c);
    }
    mesh.add_triangle(0, 1, 2);
    mesh.add_triangle(0, 2, 3);
    painter.add(Shape::mesh(mesh));
    grain(painter, rect);
}

/// On satin and brushed metal a wide soft light lies across a large `plate`; what of it lies on its part `on`.
fn satin(painter: &Painter, cx: &UiCtx, plate: Rect, on: Rect) {
    let finish = LOOK.with(|l| l.get().1);
    if finish == Finish::Matt || plate.width() < cx.m.u(14.0) || plate.height() < cx.m.u(1.4) {
        return;
    }
    let q = if finish == Finish::Satin { 15.0 } else { 12.0 };
    let mut mesh = Mesh::default();
    let slant = 0.18 * plate.height().min(cx.m.u(12.0));
    for (k, (at, light)) in [(0.0, -0.5), (0.34, 1.0), (0.62, 0.0), (1.0, -0.6)]
        .into_iter()
        .enumerate()
    {
        let alpha = (q * f32::abs(light)) as u8;
        let ink = match light > 0.0 {
            true => Color32::from_white_alpha(alpha),
            false => Color32::from_black_alpha(alpha),
        };
        let x = plate.left() + at * plate.width();
        let lean = if at > 0.0 && at < 1.0 { slant } else { 0.0 };
        for y in [on.top(), on.bottom()] {
            let down = (y - plate.top()) / plate.height();
            let x = x + lean * (1.0 - 2.0 * down);
            mesh.colored_vertex(pos2(x.clamp(on.left(), on.right()), y), ink);
        }
        if k > 0 {
            let i = 2 * k as u32;
            mesh.add_triangle(i - 2, i - 1, i);
            mesh.add_triangle(i - 1, i, i + 1);
        }
    }
    painter.add(Shape::mesh(mesh));
}

/// The metal's grain over `rect`: a small tile of fine noise, one texel a device pixel, that holds still on the screen.
pub fn grain(painter: &Painter, rect: Rect) {
    let ctx = painter.ctx();
    let brushed = LOOK.with(|l| l.get().1) == Finish::Brushed;
    // Hairs are long: their tile is too, so that it does not show that it comes again.
    let size: usize = if brushed { 512 } else { 128 };
    let id = Id::new(("metal grain", brushed));
    let tile = ctx.data(|d| d.get_temp::<eframe::egui::TextureHandle>(id));
    let tile = tile.unwrap_or_else(|| {
        let mut seed = 0x2545_F491_u32;
        let mut noise = || {
            seed ^= seed << 13;
            seed ^= seed >> 17;
            seed ^= seed << 5;
            (seed >> 24) as u8
        };
        let mut pixels = Vec::with_capacity(size * size);
        for _ in 0..size {
            let row: Vec<f32> = (0..size).map(|_| f32::from(noise()) - 128.0).collect();
            if !brushed {
                pixels.extend(row);
                continue;
            }
            // Brushed, the grain runs along the row in long hairs, some rows a little lighter than others. The first
            // round only sets it going, so that a row ends as it begins and no seam shows.
            let base = 0.1 * (f32::from(noise()) - 128.0);
            let mut last = 0.0;
            for n in &row {
                last += (n - last) / 14.0;
            }
            pixels.extend(row.iter().map(|n| {
                last += (n - last) / 14.0;
                2.0 * (last + base)
            }));
        }
        let pixels = (pixels.into_iter())
            .map(|n| match n < 0.0 {
                true => Color32::from_black_alpha((-n / 13.0) as u8),
                false => Color32::from_white_alpha((n / 16.0) as u8),
            })
            .collect();
        let image = eframe::egui::ColorImage::new([size, size], pixels);
        let look = eframe::egui::TextureOptions {
            wrap_mode: eframe::egui::TextureWrapMode::Repeat,
            ..eframe::egui::TextureOptions::NEAREST
        };
        let tile = ctx.load_texture("metal grain", image, look);
        ctx.data_mut(|d| d.insert_temp(id, tile.clone()));
        tile
    });
    let scale = ctx.pixels_per_point() / size as f32;
    let uv = Rect::from_min_max(
        (rect.min.to_vec2() * scale).to_pos2(),
        (rect.max.to_vec2() * scale).to_pos2(),
    );
    painter.image(tile.id(), rect, uv, Color32::WHITE);
}

/// [`metal`] with round upper corners: the alloy, its grain and its light run up to the very edge, row by row inside the
/// corners' curve (`round`), so that a sheet's upper rim is the same material as the rest of it.
pub fn metal_round(
    painter: &Painter,
    cx: &UiCtx,
    rect: Rect,
    round: f32,
    (top, bottom): (f32, f32),
) {
    let round = round.min(rect.height()).min(rect.width() / 2.0);
    let step = 2.0 / cx.m.ppp();
    if round <= step {
        return metal(painter, cx, rect, (top, bottom));
    }
    let at = |y: f32| top + (bottom - top) * (y - rect.top()) / rect.height();
    let rows = (round / step).ceil() as usize;
    let low = rect.top() + round;
    let tones = (at(low), bottom);
    // Every row is a cut through the plate that lies below, its light and its grain in the same places.
    for i in 0..rows {
        let y0 = rect.top() + round * i as f32 / rows as f32;
        let y1 = rect.top() + round * (i + 1) as f32 / rows as f32;
        let up = low - y0;
        // The upper end of the row, a hair inside: the smooth edge under it is the plate's own.
        let inset = round - (round * round - up * up).max(0.0).sqrt() + 0.5 * step;
        let row = Rect::from_x_y_ranges(rect.left() + inset..=rect.right() - inset, y0..=y1);
        if row.is_positive() {
            alloy(painter, cx, row, (at(y0), at(y1)));
            satin(painter, cx, rect, row);
        }
    }
    let low = rect.with_min_y(low);
    if low.is_positive() {
        alloy(painter, cx, low, tones);
        satin(painter, cx, rect, low);
    }
}

/// How strong the light from above lies on an edge at the share `t` of its length: brightest left of its middle, fading to
/// the sides, as on a real plate.
pub fn sheen_at(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    let d = if t < 0.34 {
        (0.34 - t) / 0.34
    } else {
        (t - 0.34) / 0.66
    };
    0.16 + 0.84 * (1.0 - d * d * (3.0 - 2.0 * d))
}

/// The light on an edge from `x.min` to `x.max`, `h` tall under `y`, `alpha` at its brightest ([`sheen_at`]).
pub fn sheen(painter: &Painter, x: Rangef, y: f32, h: f32, alpha: u8) {
    const PARTS: u32 = 12;
    let strong = LOOK.with(|l| l.get().0);
    let mut mesh = Mesh::default();
    for k in 0..=PARTS {
        let t = k as f32 / PARTS as f32;
        let light =
            Color32::from_white_alpha((f32::from(alpha) * strong * sheen_at(t)).min(255.0) as u8);
        let at = x.min + x.span() * t;
        mesh.colored_vertex(pos2(at, y), light);
        mesh.colored_vertex(pos2(at, y + h), light);
        if k > 0 {
            let i = 2 * k;
            mesh.add_triangle(i - 2, i - 1, i);
            mesh.add_triangle(i - 1, i, i + 1);
        }
    }
    painter.add(Shape::mesh(mesh));
}

/// The joint of two plates at `y`: the dark gap between them, and the light the lower one's edge catches.
pub fn joint(painter: &Painter, cx: &UiCtx, x: Rangef, y: f32) {
    let t = cx.m.t() * 0.6;
    painter.rect_filled(Rect::from_x_y_ranges(x, y..=y + t), 0.0, shade(cx, -0.72));
    sheen(painter, x, y + t, t * 0.7, 92);
}

/// The edge of a plate at `y` over what goes under it: a lip that catches the light and turns down, twice in steps where
/// the theme has double rims, and the dark under it. It takes [`shelf_h`] above `y`.
pub fn shelf(painter: &Painter, cx: &UiCtx, x: Rangef, y: f32) {
    let h = shelf_h(cx);
    let row = |from: f32, to: f32| Rect::from_x_y_ranges(x, y - h * from..=y - h * to);
    slab(
        painter,
        row(1.0, 0.0),
        0.0,
        shade(cx, 0.02),
        shade(cx, -0.34),
    );
    sheen(painter, x, y - h, 0.5 * cx.m.t(), 84);
    if rim_of(cx) == Rim::Double {
        slab(
            painter,
            row(0.5, 0.0),
            0.0,
            shade(cx, 0.06),
            shade(cx, -0.4),
        );
        sheen(painter, x, y - 0.5 * h, 0.4 * cx.m.t(), 60);
    }
    for k in 0..4 {
        let fall = cx.m.u(0.03) * (k + 1) as f32;
        let under = Rect::from_x_y_ranges(x, y..=y + fall);
        painter.rect_filled(under, 0.0, Color32::from_black_alpha(58));
    }
}

/// How high the lip of [`shelf`] is.
pub fn shelf_h(cx: &UiCtx) -> f32 {
    cx.m.u(0.16)
}

/// The front of a cabinet that stands on the metal (`DESIGN.md`): a plate of the same alloy with its own light edge above and
/// the shadow it throws below. What belongs together stands in one, its rows parted by [`joint`]s.
pub fn front(painter: &Painter, cx: &UiCtx, rect: Rect, radius: f32) {
    if !rect.is_positive() {
        return;
    }
    let t = cx.m.t();
    let round = |e: f32| rect.expand(e).translate(vec2(0.0, 0.8 * t));
    let soft = |r: Rect| crate::corners::soft(r, radius);
    let (low, edge) = (round(0.5 * t), rect.expand(0.5 * t));
    for (r, ink) in [
        (low, Color32::from_black_alpha(70)),
        (edge, shade(cx, -0.6)),
    ] {
        // egui rounds no corner by more than half a rect's height, a corner of the screen is larger: its own would stand out
        // black beside the plate (owner, 29.12.: at the menu key).
        let round = crate::corners::round(r, radius).into_iter();
        match round.fold(0.0, f32::max) > 0.5 * r.width().min(r.height()) {
            true => slab(painter, r, radius, ink, ink),
            false => _ = painter.rect_filled(r, soft(r), ink),
        }
    }
    slab(painter, rect, radius, shade(cx, 0.12), shade(cx, 0.04));
    let most = crate::corners::round(rect, radius).into_iter();
    grain(painter, rect.shrink(most.fold(radius, f32::max) * 0.3));
    let [nw, ne, ..] = crate::corners::round(rect, radius);
    let x = Rangef::new(rect.left() + nw, rect.right() - ne);
    sheen(painter, x, rect.top(), t * 0.6, 84);
}

/// A dark window or trough let into the plate: what is shown (notes, curves, values) and the keys of a row stand in one.
/// The plate falls away to it all round ([`sunk`]).
pub fn glass(painter: &Painter, cx: &UiCtx, rect: Rect, radius: f32) {
    let fill = (shade(cx, -0.5), shade(cx, -0.36));
    // A strip of lamps or a slot is too narrow for a ledge: it is let in softly under either rim.
    if rect.width().min(rect.height()) < cx.m.u(0.6) {
        slab(painter, rect, radius, fill.0, fill.1);
        let (w, depth) = (cx.m.u(0.08), cx.m.u(0.09));
        sunk_to(painter, cx, (rect, radius), (w, depth), Rim::Soft);
        return;
    }
    let w = sunk_width(cx, rect.height());
    match rim_of(cx) {
        Rim::Soft => {
            slab(painter, rect, radius, fill.0, fill.1);
            sunk(painter, cx, rect, radius, 0.8 * w);
        }
        // Half of its steps lies inside a small one, so that the ledges of neighbours never meet (owner, 27.12.) and the
        // keys of a row stand clear of them.
        Rim::Double => {
            let into = if small(cx, rect) { 0.5 * w } else { 0.35 * w };
            let hole = rect.shrink(into);
            if !hole.is_positive() {
                slab(painter, rect, radius, fill.0, fill.1);
                return;
            }
            let round = (radius - 0.6 * into).max(0.0);
            slab(painter, rect, radius, shade(cx, 0.08), shade(cx, 0.05));
            slab(painter, hole, round, fill.0, fill.1);
            sunk(painter, cx, hole, round, w);
        }
    }
}

/// The tone of the plate the rows over a timeline are milled into.
pub const HEAD_TONE: f32 = 0.02;

/// One row over a timeline (the parts, the loop) on `strip`: a trough milled into the plate, open to the right where the
/// song goes on, a narrow ridge of the plate between it and the next one. Returns the trough.
pub fn milled_row(painter: &Painter, cx: &UiCtx, strip: Rect) -> Rect {
    let m = cx.m;
    metal(painter, cx, strip, (HEAD_TONE, HEAD_TONE));
    let trough = Rect::from_min_max(
        strip.min + vec2(m.u(0.03), m.u(0.05)),
        strip.max + vec2(m.u(1.0), -m.u(0.05)),
    );
    glass(painter, cx, trough, m.u(0.14));
    trough.with_max_x(strip.right())
}

/// The trough of a field that opens a list, on `rect`: the darkest hole of all, sunk like every window ([`sunk`]; owner,
/// 27.12.: round, with a depth one sees).
pub fn trough(painter: &Painter, cx: &UiCtx, rect: Rect) {
    let hole = sunk_hole(cx, rect);
    if !hole.is_positive() {
        return;
    }
    let round = cx.m.u(0.24).min(0.25 * rect.height());
    slab(painter, hole, round, shade(cx, -0.7), shade(cx, -0.5));
    sunk(painter, cx, hole, round, sunk_width(cx, rect.height()));
}

/// How the theme painted now sinks its windows and raises its keys.
fn rim_of(cx: &UiCtx) -> Rim {
    cx.theme.skin.map_or(Rim::Soft, |s| s.rim)
}

/// A field or a row of keys, where a window is a picture.
fn small(cx: &UiCtx, rect: Rect) -> bool {
    rect.height() < cx.m.u(2.4)
}

/// How wide the way down into a window `h` high is: less for a small one, which else would be all rim.
fn sunk_width(cx: &UiCtx, h: f32) -> f32 {
    let size = (0.2 + 0.18 * h / cx.m.u(1.0)).clamp(0.3, 1.0);
    cx.m.u(match rim_of(cx) {
        Rim::Soft => 0.3 * size,
        Rim::Double => 0.05 + 0.11 * size,
    })
}

/// The window itself where it has `rect` with its rim.
pub fn sunk_hole(cx: &UiCtx, rect: Rect) -> Rect {
    let w = sunk_width(cx, rect.height());
    match rim_of(cx) {
        // What is left of it is hardly more than a breath on the plate.
        Rim::Soft => rect.shrink(0.6 * w),
        Rim::Double => rect.shrink(w),
    }
}

/// The rim of the window `hole` with corners `round`, for one that paints its own ground: [`sunk`] as wide as `rect` has it.
pub fn sunk_rim(painter: &Painter, cx: &UiCtx, rect: Rect, round: f32) {
    sunk(
        painter,
        cx,
        sunk_hole(cx, rect),
        round,
        sunk_width(cx, rect.height()),
    );
}

/// The plate falls away to `hole`, over a width of `w` round it: dark where the slope looks down, a breath of light on the
/// lower lip, which looks up, and the shadow of the upper edge in the window. Soft it is pressed, double it has a ledge
/// halfway (owner, 27.12.: let in, not put on).
fn sunk(painter: &Painter, cx: &UiCtx, hole: Rect, round: f32, w: f32) {
    sunk_to(painter, cx, (hole, round), (w, 1.15 * w), rim_of(cx));
}

/// The well in the housing's frame that a view and its cards stand in, over everything in it: [`sunk`] as wide as the
/// frame's sides leave room for, with the shadow of a deep one.
pub fn well(painter: &Painter, cx: &UiCtx, hole: Rect, round: f32, w: f32) {
    sunk_to(painter, cx, (hole, round), (w, cx.m.u(0.24)), rim_of(cx));
}

/// [`sunk`] over a width of `w` with a shadow `depth` long.
fn sunk_to(
    painter: &Painter,
    cx: &UiCtx,
    (hole, round): (Rect, f32),
    (w, depth): (f32, f32),
    rim: Rim,
) {
    if !hole.is_positive() || w <= 0.0 {
        return;
    }
    let shine = LOOK.with(|l| l.get().0).min(1.5);
    let double = f32::from(u8::from(rim == Rim::Double));
    let [x0, y0, x1, y1] = kept::of(hole);
    let of = [x0, y0, x1, y1, round, w, depth, double, shine, cx.m.ppp()];
    kept::paint(painter, 2, &of, |out| {
        let slope = |way: Vec2, deep: f32| {
            let up = 0.5 + 0.5 * way.y;
            if up < 0.5 {
                return Color32::from_black_alpha(
                    (235.0 * deep * (0.62 + 0.38 * (1.0 - 2.0 * up))) as u8,
                );
            }
            let t = (2.0 * up - 1.0).powf(1.3);
            let light = (62.0 * deep * t * shine) as u8;
            let dark = (235.0 * deep * 0.62 * (1.0 - t)) as u8;
            Color32::from_rgba_premultiplied(light, light, light, light.saturating_add(dark))
        };
        let stops: &[(f32, f32)] = match rim {
            Rim::Soft => &[
                (0.0, 0.0),
                (0.25, 0.08),
                (0.5, 0.3),
                (0.75, 0.62),
                (1.0, 1.0),
            ],
            Rim::Double => &LEDGE,
        };
        let outer = (hole.expand(w), round + w);
        banded(out, cx, outer, (hole, round), stops, slope);
        // The shadow the upper edge throws into the window, and a narrow one at its sides.
        let depth = depth.min(0.4 * hole.height());
        let side = (0.4 * depth).min(0.4 * hole.width());
        let inner = Rect::from_min_max(
            hole.min + vec2(side, depth),
            hole.max - vec2(side, 0.05 * depth),
        );
        let shadow = |way: Vec2, deep: f32| {
            let t = if way.y < 0.0 {
                0.38 - 0.27 * way.y
            } else {
                0.38 * (1.0 - way.y)
            };
            Color32::from_black_alpha((255.0 * t * deep) as u8)
        };
        let fades = [(0.0, 1.0), (0.3, 0.6), (0.65, 0.22), (1.0, 0.0)];
        let bend = (round - side).max(0.0);
        banded(out, cx, (hole, round), (inner, bend), &fades, shadow);
    });
}

/// The two steps of a double rim, from outside to inside: how steep it is at each part of its way.
const LEDGE: [(f32, f32); 7] = [
    (0.0, 0.0),
    (0.1, 0.8),
    (0.26, 0.8),
    (0.36, 0.1),
    (0.66, 0.1),
    (0.76, 0.95),
    (1.0, 1.0),
];

/// The edge turned outwards, on the cap `r` of a key that is on: light on its upper shoulder, shade at its foot; soft it is
/// rounded, with a double rim a chamfer.
fn risen(painter: &Painter, cx: &UiCtx, r: Rect, round: f32) {
    let shine = LOOK.with(|l| l.get().0).min(1.5);
    let double = f32::from(u8::from(rim_of(cx) == Rim::Double));
    let [x0, y0, x1, y1] = kept::of(r);
    let of = [
        x0,
        y0,
        x1,
        y1,
        round,
        cx.m.u(1.0),
        double,
        shine,
        cx.m.ppp(),
    ];
    kept::paint(painter, 3, &of, |out| {
        let slope = |way: Vec2, deep: f32| {
            if way.y < 0.0 {
                Color32::from_white_alpha((46.0 * deep * -way.y * shine) as u8)
            } else {
                Color32::from_black_alpha((84.0 * deep * (0.25 + 0.75 * way.y)) as u8)
            }
        };
        let (w, stops): (f32, &[(f32, f32)]) = match rim_of(cx) {
            Rim::Soft => (0.16, &[(0.0, 1.0), (0.3, 0.55), (0.65, 0.18), (1.0, 0.0)]),
            // Beside sharp steps a cap with one milled chamfer: a ledge on it too looked odd (owner, 27.12.).
            Rim::Double => (0.1, &[(0.0, 1.0), (0.82, 0.8), (1.0, 0.0)]),
        };
        let w = cx.m.u(w).min(0.3 * r.height()).min(0.3 * r.width());
        let inner = (r.shrink(w), (round - 0.6 * w).max(0.0));
        banded(out, cx, (r, round), inner, stops, slope);
        // It sits in its trough, a little below the plate: the trough's upper edge throws its shadow on it too.
        let (side, depth) = (cx.m.u(0.06), cx.m.u(0.3).min(0.4 * r.height()));
        let low = Rect::from_min_max(r.min + vec2(side, depth), r.max - vec2(side, 0.0));
        let shadow = |way: Vec2, deep: f32| {
            Color32::from_black_alpha((95.0 * deep * (0.35 - 0.65 * way.y).max(0.0)) as u8)
        };
        let fades = [(0.0, 1.0), (0.35, 0.5), (0.7, 0.15), (1.0, 0.0)];
        let bend = (round - side).max(0.0);
        banded(out, cx, (r, round), (low, bend), &fades, shadow);
    });
}

/// The ring between two rounded rects, coloured by `color` of the way it faces and of the second part of the `stops` on
/// its way in. In pieces: one shape round it all would count as the ground of what stands inside (`ui::contrast`).
fn banded(
    out: &mut Vec<Mesh>,
    cx: &UiCtx,
    outer: (Rect, f32),
    inner: (Rect, f32),
    stops: &[(f32, f32)],
    color: impl Fn(Vec2, f32) -> Color32,
) {
    let steps = arc_steps(outer.1, cx.m.ppp());
    // Where it begins or ends at once, it does so over a pixel.
    let half = 0.5 / cx.m.ppp();
    let begins = stops.first().is_some_and(|s| s.1 > 0.0);
    let ends = stops.last().is_some_and(|s| s.1 > 0.0);
    let at = |(r, round): (Rect, f32), i: usize, way: Vec2| {
        let round = round.min(0.5 * r.width()).min(0.5 * r.height());
        // Its corners as they come here: bottom right, bottom left, top left, top right.
        let round = crate::corners::round(r, round)[[2, 3, 0, 1][i]];
        let core = r.shrink(round);
        let corner = [
            core.right_bottom(),
            core.left_bottom(),
            core.left_top(),
            core.right_top(),
        ][i];
        corner + round * way
    };
    let across = |i: usize, k: usize| {
        let turn = 0.25 * (i as f32 + k as f32 / steps as f32);
        let (y, x) = (std::f32::consts::TAU * turn).sin_cos();
        let way = vec2(x, y);
        let (a, b) = (at(outer, i, way), at(inner, i, way));
        let last = stops.len() - 1;
        let mut line = Vec::with_capacity(stops.len() + 2);
        if begins {
            line.push((a + half * way, Color32::TRANSPARENT));
        }
        for (k, &(t, deep)) in stops.iter().enumerate() {
            let soft = match k {
                0 if begins => -half,
                _ if k == last && ends => half,
                _ => 0.0,
            };
            line.push((a + (b - a) * t + soft * way, color(way, deep)));
        }
        if ends {
            line.push((b - half * way, Color32::TRANSPARENT));
        }
        line
    };
    let n = stops.len() as u32 + u32::from(begins) + u32::from(ends);
    let piece = |lines: &mut dyn Iterator<Item = (usize, usize)>| {
        let mut mesh = Mesh::default();
        for (j, (i, k)) in lines.enumerate() {
            for (p, c) in across(i, k) {
                mesh.colored_vertex(p, c);
            }
            if j > 0 {
                let base = (j as u32 - 1) * n;
                for k in base..base + n - 1 {
                    mesh.add_triangle(k, k + 1, k + n);
                    mesh.add_triangle(k + n, k + 1, k + n + 1);
                }
            }
        }
        mesh
    };
    for i in 0..4 {
        out.push(piece(&mut (0..=steps).map(|k| (i, k))));
        out.push(piece(&mut [(i, steps), ((i + 1) % 4, 0)].into_iter()));
    }
}

/// The sign of a field that opens a list, three short lines about `at`.
pub fn list_sign(painter: &Painter, cx: &UiCtx, at: Pos2, color: Color32) {
    let m = cx.m;
    for k in -1..=1 {
        let mid = at + vec2(0.0, m.u(0.19) * k as f32);
        let line = Rect::from_center_size(mid, vec2(m.u(0.46), m.u(0.07)));
        painter.rect_filled(line, m.u(0.03), color);
    }
}

/// What the plates lie on: the darkest tone of the look, well short of black.
pub fn floor(cx: &UiCtx) -> Color32 {
    shade(cx, -0.42)
}

/// How far apart the bars of a sound stand, in U: some 170 of them across a phone (`DESIGN.md`).
pub const WAVE_STEP: f32 = 0.116;

/// One bar of a sound in `step` of room at `x`, from the lowest to the highest it goes there, about `cy` with `half` for
/// full scale: all of one tone, and a thin line where it is silent.
pub fn wave_bar(
    painter: &Painter,
    (x, step): (f32, f32),
    (cy, half): (f32, f32),
    (low, high): (f32, f32),
    ink: Color32,
) {
    let smooth = LOOK.with(|l| l.get().2);
    // Smooth, the bars close up to one shape.
    let (w, least) = (if smooth { 1.04 } else { 0.64 } * step, 0.2 * step);
    let (up, down) = (high.clamp(0.0, 1.0) * half, (-low).clamp(0.0, 1.0) * half);
    let y = cy - up.max(least)..=cy + down.max(least);
    let bar = Rect::from_x_y_ranges(x - 0.5 * w..=x + 0.5 * w, y);
    painter.rect_filled(bar, if smooth { 0.0 } else { 0.25 * w }, ink);
}

/// A line in a window over something bright (a curve over a sound): it keeps its `color` on every theme. A plain stroke
/// would turn dark on a light theme wherever [`crate::ui::contrast`] finds a bright bar under its middle, and flicker as
/// the light of the playing sound runs through there.
pub fn wire(points: Vec<Pos2>, width: f32, color: Color32) -> Shape {
    let stroke = eframe::egui::epaint::PathStroke::new_uv(width, move |_, _| color);
    Shape::line(points, stroke)
}

/// A small metal cap to take hold of.
pub fn cap(painter: &Painter, cx: &UiCtx, rect: Rect) {
    let t = cx.m.t();
    let shadow = rect.translate(vec2(0.0, t * 0.5));
    painter.rect_filled(shadow, t, Color32::from_black_alpha(80));
    let (up, low) = cap_tones(cx);
    slab(painter, rect, t, up, low);
}

/// The metal of a small cap: its upper and its lower edge.
fn cap_tones(cx: &UiCtx) -> (Color32, Color32) {
    match cx.theme.skin.map(|s| s.cap.to_color32()) {
        // In a window even a dark cap stands out.
        Some(own) => {
            let own = mix(own, Color32::WHITE, 0.45 * (0.5 - luma(own)).max(0.0) * 2.0);
            (tone(own, 0.3), tone(own, -0.1))
        }
        None => (shade(cx, 0.72), shade(cx, 0.4)),
    }
}

/// A frame of the housing's metal, `w` wide, laid right round `rect` with corners `round`, as the editors have it: a flat
/// face that darkens to its foot, a fine edge of light where it breaks and a dark joint to what it holds. Its outer
/// corners are nearly as tight as its inner ones, so that it is a frame and no ring (owner, 27.12.).
pub fn rim(painter: &Painter, cx: &UiCtx, rect: Rect, round: f32, w: f32) {
    let (up, low) = cap_tones(cx);
    frame(painter, cx, rect, (round, w), (up, low, 0.6));
}

/// The frame of [`rim`]: from `up` to `low`, its upper edge lighter by `shine`.
fn frame(
    painter: &Painter,
    cx: &UiCtx,
    rect: Rect,
    (round, w): (f32, f32),
    (up, low, shine): (Color32, Color32, f32),
) {
    const STEPS: usize = 6;
    let px = 1.0 / cx.m.ppp();
    let outer = rect.expand(w);
    let bend = round + 0.25 * w;
    for (d, alpha) in [(1.6, 40), (0.8, 90)] {
        let shadow = Stroke::new(d * cx.m.t(), Color32::from_black_alpha(alpha));
        painter.rect_stroke(outer, bend, shadow, StrokeKind::Outside);
    }
    let corner = |r: Rect, round: f32, i: usize| {
        let core = r.shrink(round);
        let at = [
            core.right_bottom(),
            core.left_bottom(),
            core.left_top(),
            core.right_top(),
        ][i];
        move |k: usize| {
            let turn = 0.25 * (i as f32 + k as f32 / STEPS as f32);
            let (y, x) = (std::f32::consts::TAU * turn).sin_cos();
            (at + round * vec2(x, y), vec2(x, y))
        }
    };
    let face = |p: Pos2| {
        let k = ((p.y - outer.top()) / outer.height()).clamp(0.0, 1.0);
        mix(up, low, k)
    };
    // The face, and over it the edges: light where the frame breaks to the outside at the top, dark at its foot.
    let mut across = Vec::with_capacity(4 * (STEPS + 1));
    for i in 0..4 {
        let (inside, outside) = (corner(rect, round, i), corner(outer, bend, i));
        for k in 0..=STEPS {
            let ((a, _), (b, way)) = (inside(k), outside(k));
            let lit = 0.5 - 0.5 * way.y;
            let edge = mix(
                tone(face(b), -0.35),
                mix(face(b), Color32::WHITE, shine),
                lit,
            );
            let fine = (0.35 * cx.m.t()).max(px).min(0.3 * w);
            across.push([
                (a, face(a)),
                (b - fine * way, face(b)),
                (b - 0.8 * fine * way, edge),
                (b, edge),
            ]);
        }
    }
    // Piece by piece: one shape round it all would count as the ground of what stands inside (`ui::contrast`).
    let pieces = (0..across.len()).map(|i| {
        let mut mesh = Mesh::default();
        for (at, tone) in [across[i], across[(i + 1) % across.len()]].concat() {
            mesh.colored_vertex(at, tone);
        }
        for k in 0..3 {
            mesh.add_triangle(k, k + 1, k + 4);
            mesh.add_triangle(k + 4, k + 1, k + 5);
        }
        Shape::mesh(mesh)
    });
    painter.extend(pieces);
    let joint = Stroke::new(px.max(0.3 * cx.m.t()), Color32::from_black_alpha(170));
    painter.rect_stroke(rect, round, joint, StrokeKind::Middle);
}

/// The groove between two blocks of one plate: engraved, a dark line with a light one under it.
pub fn groove(painter: &Painter, cx: &UiCtx, x: Rangef, y: f32) {
    let t = cx.m.t() * 0.5;
    let line = |y: f32, color: Color32| {
        painter.rect_filled(Rect::from_x_y_ranges(x, y - t..=y), 0.0, color);
    };
    line(y, Color32::from_black_alpha(110));
    line(y + t, Color32::from_white_alpha(20));
}

/// [`floor`] at `edge`, fading out over `reach` points (to the left when negative).
pub fn fade(painter: &Painter, cx: &UiCtx, edge: f32, reach: f32, y: Rangef) {
    fade_of(painter, floor(cx), edge, reach, y);
}

/// [`fade`], but only a breath of it: what goes on past the edge stays readable up to it.
pub fn fade_soft(painter: &Painter, cx: &UiCtx, edge: f32, reach: f32, y: Rangef) {
    fade_of(painter, floor(cx).gamma_multiply(0.55), edge, reach, y);
}

/// [`fade`] over `reach`, `share` (0 … 1) as strong.
pub fn fade_by(painter: &Painter, cx: &UiCtx, edge: f32, (reach, share): (f32, f32), y: Rangef) {
    if share > 0.0 {
        fade_of(painter, floor(cx).gamma_multiply(share), edge, reach, y);
    }
}

fn fade_of(painter: &Painter, color: Color32, edge: f32, reach: f32, y: Rangef) {
    let mut mesh = Mesh::default();
    for (x, c) in [(edge, color), (edge + reach, color.gamma_multiply(0.0))] {
        mesh.colored_vertex(pos2(x, y.min), c);
        mesh.colored_vertex(pos2(x, y.max), c);
    }
    mesh.add_triangle(0, 1, 2);
    mesh.add_triangle(1, 3, 2);
    painter.add(Shape::mesh(mesh));
}

/// A lamp that says on or off.
pub(super) fn paint_lamp(painter: &Painter, cx: &UiCtx, at: Pos2, light: Option<Color32>) {
    lens(painter, cx, at, 2.7 * cx.m.t(), light);
}

/// A real lamp, `r` its glass: a metal ring let into the plate and a domed lens in it. Lit, the lens itself is bright and
/// nothing around it (owner, 28.12.: a glow round a switch looks fake); dark, it keeps a breath of its glass.
pub fn lens(painter: &Painter, cx: &UiCtx, at: Pos2, r: f32, light: Option<Color32>) {
    let round = |d: f32| Rect::from_center_size(at, Vec2::splat(2.0 * d));
    let (hole, ring) = (r * 1.62, r * 1.44);
    slab(painter, round(hole), hole, shade(cx, -0.75), shade(cx, 0.1));
    slab(
        painter,
        round(ring),
        ring,
        shade(cx, 0.42),
        shade(cx, -0.12),
    );
    painter.circle_filled(at, r * 1.14, shade(cx, -0.85));
    let glass = light.unwrap_or(shade(cx, 0.02));
    let (up, low) = match light {
        Some(_) => (
            mix(glass, Color32::BLACK, 0.34),
            mix(glass, Color32::WHITE, 0.16),
        ),
        None => (
            mix(glass, Color32::BLACK, 0.55),
            mix(glass, Color32::BLACK, 0.2),
        ),
    };
    // Its dome: darker at the upper rim, the light gathered low in it, one small reflection on top.
    slab(painter, round(r), r, up, low);
    if light.is_some() {
        let core = Rect::from_center_size(at + vec2(0.0, 0.16 * r), Vec2::splat(1.1 * r));
        slab(
            painter,
            core,
            0.55 * r,
            glass,
            mix(glass, Color32::WHITE, 0.42),
        );
    }
    let shine = Rect::from_center_size(at - vec2(0.0, 0.52 * r), vec2(0.92 * r, 0.42 * r));
    let white = Color32::from_white_alpha(if light.is_some() { 105 } else { 46 });
    slab(
        painter,
        shine,
        0.21 * r,
        white,
        Color32::from_white_alpha(12),
    );
}

/// A soft light under something lit.
pub fn glow(painter: &Painter, rect: Rect, radius: f32, reach: f32, color: Color32) {
    const RINGS: usize = 6;
    let strong = LOOK.with(|l| l.get().3);
    for k in (1..=RINGS).filter(|_| strong > 0.02) {
        let e = reach * k as f32 / RINGS as f32;
        let ring = color.gamma_multiply(0.045 * strong);
        painter.rect_filled(rect.expand(e), radius + e, ring);
    }
}

/// A note or a hit on a field of the housing: a plate of its colour, its upper edge lit, its shadow on the metal under it.
pub fn hit(painter: &Painter, cx: &UiCtx, r: Rect, round: f32, fill: Color32) {
    let t = cx.m.t();
    let shadow = r.translate(vec2(0.0, 0.35 * t));
    painter.rect_filled(shadow, round, Color32::from_black_alpha(90));
    let bg = cx.theme.colors.background.to_color32();
    slab(
        painter,
        r,
        round,
        mix(fill, Color32::WHITE, 0.05),
        mix(fill, bg, 0.24),
    );
    let w = (r.width() - 2.0 * round).max(0.0);
    let edge = Rect::from_min_size(r.min + vec2(round, 0.0), vec2(w, 0.35 * t));
    painter.rect_filled(edge, 0.0, Color32::from_white_alpha(70));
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

/// A round disc, lit from `top` down to `bottom`, with a soft edge.
fn disc(painter: &Painter, c: Pos2, r: f32, top: Color32, bottom: Color32) {
    slab(painter, around(c, r), r, top, bottom);
}

fn around(c: Pos2, r: f32) -> Rect {
    Rect::from_center_size(c, vec2(2.0 * r, 2.0 * r))
}

/// A milled edge on something that stands up, `w` wide at the edge of `r`: light on its upper side, shade on its lower.
fn milled(painter: &Painter, cx: &UiCtx, (r, round): (Rect, f32), w: f32) {
    let [x0, y0, x1, y1] = kept::of(r);
    let of = [x0, y0, x1, y1, round, w, cx.m.ppp()];
    kept::paint(painter, 4, &of, |out| {
        let slope = |way: Vec2, deep: f32| match way.y < 0.0 {
            true => Color32::from_white_alpha((88.0 * deep * -way.y) as u8),
            false => Color32::from_black_alpha((120.0 * deep * (0.15 + 0.85 * way.y)) as u8),
        };
        let inner = (r.shrink(w), (round - w).max(0.0));
        let stops = [(0.0, 1.0), (0.8, 0.8), (1.0, 0.0)];
        banded(out, cx, (r, round), inner, &stops, slope);
    });
}

/// The arc round a knob between two of its values.
fn arc(c: Pos2, r: f32, from: f32, to: f32) -> Vec<Pos2> {
    let n = ((to - from).abs() * 72.0).ceil().max(2.0) as usize;
    let at = |k: usize| from + (to - from) * k as f32 / n as f32;
    (0..=n).map(|k| on_dial(c, r, at(k))).collect()
}

/// The upper edge of what is cut into the metal, seen under it as a fine light.
fn lip(cx: &UiCtx) -> Color32 {
    let light = cx.theme.skin.is_some_and(|s| s.is_light());
    Color32::from_white_alpha(if light { 120 } else { 34 })
}

/// How plain the marks of a scale are that are not lit.
const MARK: f32 = 0.32;

/// The lights round a knob, up to its value; those a modulation takes it to are in its colour. All within the marks' old
/// room, 0.385…0.5 of `d`, whichever is chosen.
fn knob_lights(painter: &Painter, cx: &UiCtx, center: Pos2, d: f32, v: f32, c: &Control) {
    let scale = cx.theme.skin.map_or(0.6, |s| s.knob_scale);
    if scale <= 0.04 {
        return;
    }
    // Stronger than ever before they get wider rather than longer, to stay in the knob's own room.
    let long = 0.15 * scale.min(0.6) + 0.06 * (scale - 0.6).max(0.0);
    let t = cx.m.t();
    let rest: f32 = if c.bipolar { 0.5 } else { 0.0 };
    let (from, to) = (rest.min(v), rest.max(v));
    let idle = to - from < 1e-4;
    let span = c.modulation.as_ref().map(|m| (reach(m, v), m.color));
    let kind = cx.theme.skin.map_or(KnobLights::Lines, |s| s.knob_lights);
    // Which light is on at the value `at`, `half` of its own width to both sides.
    let lit = |at: f32, half: f32| {
        let on = !idle && at >= from - half && at <= to + half;
        match span {
            // The whole way of it, under the value too: else what goes both ways looks as if it went up only.
            Some(((a, b), color)) if b > a && at >= a - half && at <= b + half => Some(color),
            _ => on.then_some(c.channel),
        }
    };
    if kind == KnobLights::Lines {
        // Enough marks to read the value by, few enough to tell apart on a small knob.
        let marks = if d > cx.m.u(2.4) { 34 } else { 22 };
        let (inner, outer) = (0.385 * d, (0.385 + long) * d);
        let thick = (0.0205 * d).max(t * 0.54) * (0.7 + 0.5 * scale);
        for k in 0..=marks {
            let at = k as f32 / marks as f32;
            let line = [on_dial(center, inner, at), on_dial(center, outer, at)];
            let Some(color) = lit(at, 0.5 / marks as f32) else {
                painter.line_segment(line, Stroke::new(0.85 * thick, engraved(cx, MARK)));
                continue;
            };
            if crate::ui::contrast::on_light() {
                // On light metal it shines out of a fine slot.
                let slot = Stroke::new(thick * 1.3 + 0.4 * t, shade(cx, -0.75));
                painter.line_segment(line, slot);
            } else {
                painter.add(wire(line.to_vec(), thick * 3.0, color.gamma_multiply(0.18)));
            }
            painter.add(wire(line.to_vec(), thick * 1.3, color));
        }
        return;
    }
    let dark = shade(cx, -0.75);
    let share = match kind {
        KnobLights::Ring => 0.05,
        _ => 0.066,
    };
    // Not `clamp`: round a small knob the least width is over the most, which it panics on.
    let w = (share * d * (scale / 0.6)).max(1.5 * t).min(0.09 * d);
    let r = 0.432 * d;
    // The groove, round at both ends.
    let groove = |by: f32, ink: Color32| {
        let c = center + vec2(0.0, by);
        painter.add(wire(arc(c, r, 0.0, 1.0), w, ink));
    };
    groove(0.4 * t, lip(cx));
    groove(0.0, dark);
    for at in [0.0, 1.0] {
        painter.circle_filled(on_dial(center, r, at), 0.5 * w, dark);
    }
    if kind == KnobLights::Ring {
        let light = |(from, to): (f32, f32), color: Color32| {
            if to - from < 1e-3 {
                return;
            }
            let way = arc(center, r, from, to);
            painter.add(wire(way.clone(), 1.25 * w, color.gamma_multiply(0.16)));
            for end in [way[0], way[way.len() - 1]] {
                painter.circle_filled(end, 0.24 * w, color);
            }
            painter.add(wire(way, 0.48 * w, color));
        };
        light((from, to), c.channel);
        if let Some((moved, color)) = span {
            light(moved, color);
        }
        return;
    }
    let n = if d > cx.m.u(2.4) { 30 } else { 22 };
    let quiet = mix(dark, engraved(cx, 1.0).to_opaque(), 0.1);
    let quiet = if cx.theme.skin.is_some_and(|s| s.is_light()) {
        mix(dark, Color32::WHITE, 0.12)
    } else {
        quiet
    };
    for k in 0..n {
        let (a, b) = (k as f32 / n as f32, (k + 1) as f32 / n as f32);
        let gap = 0.17 / n as f32;
        let way = arc(center, r, a + gap, b - gap);
        // One is on as soon as the value has reached into it.
        let color = lit(0.5 * (a + b), 0.49 / n as f32);
        painter.add(wire(way, 0.56 * w, color.unwrap_or(quiet)));
    }
}

/// The soft shadow of a cap of radius `r` (a share of the knob's `d`) on the plate, `long` times as long as it is below:
/// what six faint discs over each other would show, each a little lower and larger than the last. Only the bands between
/// their edges are drawn, in one piece: a rack is full of knobs, and the discs were most of its corners (owner, 29.12.:
/// the battery).
fn knob_shadow(painter: &Painter, center: Pos2, d: f32, r: f32, long: f32) {
    const DISCS: f32 = 6.0;
    const ROUND: u32 = 40;
    let px = 1.0 / painter.ctx().pixels_per_point();
    let of = [center.x, center.y, d, r, long, px];
    kept::paint(painter, 1, &of, |out| {
        let mut mesh = Mesh::default();
        // From just under the cap's edge out past the last disc's.
        let rings = [-1.0, 0.0, 1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 6.5];
        for (i, k) in (0u32..).zip(rings) {
            let f = f32::max(k, 0.0) / DISCS;
            let at = center + vec2(0.0, 0.055 * long * d * f);
            let less = if k < 0.0 { 1.5 * px } else { 0.0 };
            let out = (r + 0.014 * long * f) * d - less;
            // Between two edges as many discs lie over each other as are still to come.
            let over = if k > DISCS {
                0.0
            } else {
                DISCS + 0.5 - k.max(0.0)
            };
            let alpha = 255.0 * (1.0 - (1.0 - 22.0 / 255.0_f32).powf(over));
            let ink = Color32::from_black_alpha(alpha.round() as u8);
            for n in 0..ROUND {
                let a = n as f32 / ROUND as f32 * std::f32::consts::TAU;
                mesh.colored_vertex(at + out * vec2(a.cos(), a.sin()), ink);
                if i > 0 {
                    let (here, next) = (i * ROUND + n, i * ROUND + (n + 1) % ROUND);
                    mesh.add_triangle(here - ROUND, here, next - ROUND);
                    mesh.add_triangle(next - ROUND, here, next);
                }
            }
        }
        out.push(mesh);
    });
}

/// The knob of diameter `d` at `center`, standing at `v`: the lights round it, the turned cap and its pointer.
pub fn knob_face(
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
    let t = cx.m.t();
    knob_lights(painter, cx, center, d, v, c);
    if let Some(now) = c.modulation.as_ref().and_then(|m| m.now) {
        let at = on_dial(center, 0.43 * d, now.clamp(0.0, 1.0));
        let r = 1.9 * (0.017 * d).max(t * 0.45);
        // In its modulator's colour (owner, 29.12.), light enough to be found among the marks.
        let ink = c.modulation.map_or(Color32::WHITE, |m| m.color);
        painter.circle_filled(at, 1.35 * r, Color32::from_black_alpha(130));
        painter.circle_filled(at, r, mix(ink, Color32::WHITE, 0.3));
    }
    let body = cx.theme.skin.map(|s| s.knob.to_color32());
    let lift = if lit { 0.06 } else { 0.0 };
    // Of the theme's own material, or of the panel's metal.
    let of = |k: f32| match body {
        Some(body) => tone(body, k + lift),
        None => shade(cx, k + lift),
    };
    // The shadow it throws on the plate, longer below.
    let shadow = |r: f32, long: f32| knob_shadow(painter, center, d, r, long);
    // The radius of its flat top, which has the pointer.
    let face = match cx.theme.skin.map_or(KnobShape::Smooth, |s| s.knob_shape) {
        KnobShape::Smooth => {
            shadow(0.32, 1.0);
            disc(painter, center, 0.32 * d, of(0.14), of(-0.3));
            milled(painter, cx, (around(center, 0.32 * d), 0.32 * d), 0.026 * d);
            0.285
        }
        KnobShape::Seated => {
            let hole = 0.35 * d;
            disc(painter, center, hole, shade(cx, -0.74), shade(cx, -0.55));
            let well = (around(center, hole), hole);
            sunk_to(painter, cx, well, (0.022 * d, 0.09 * d), Rim::Soft);
            shadow(0.285, 0.6);
            disc(painter, center, 0.302 * d, of(0.14), of(-0.22));
            let cap = (around(center, 0.302 * d), 0.302 * d);
            milled(painter, cx, cap, 0.034 * d);
            0.26
        }
        KnobShape::Knurled => {
            shadow(0.325, 1.0);
            disc(painter, center, 0.328 * d, of(-0.28), of(-0.46));
            // As many grooves as stay apart on this screen.
            let round = std::f32::consts::TAU * 0.328 * d * cx.m.ppp();
            let n = (round / 5.0).clamp(20.0, 60.0) as usize;
            let wide = 0.42 * std::f32::consts::TAU * 0.3 * d / n as f32;
            for k in 0..n {
                let turn = k as f32 / n as f32 * std::f32::consts::TAU;
                let way = vec2(turn.cos(), turn.sin());
                let ink = mix(of(-0.24), of(0.3), 0.5 - 0.5 * way.y);
                let rib = [center + 0.27 * d * way, center + 0.32 * d * way];
                painter.add(wire(rib.to_vec(), wide, ink));
            }
            disc(painter, center, 0.276 * d, of(-0.5), of(-0.5));
            disc(painter, center, 0.266 * d, of(0.14), of(-0.16));
            let cap = (around(center, 0.266 * d), 0.266 * d);
            milled(painter, cx, cap, 0.022 * d);
            0.238
        }
    };
    disc(painter, center, face * d, of(0.1), of(-0.08));
    let mark = match body {
        Some(body) if luma(body) > 0.5 => Color32::from_rgb(0x26, 0x28, 0x2c),
        Some(_) => Color32::from_rgb(0xec, 0xee, 0xf1),
        None => ink(cx, 1.0),
    };
    let wide = (0.03 * d).max(t * 0.7);
    let line = |a: f32, b: f32, w: f32| {
        let at = |r: f32| on_dial(center, r * face * d, v);
        painter.line_segment([at(a), at(b)], Stroke::new(w, mark));
    };
    match cx.theme.skin.map_or(Pointer::Line, |s| s.pointer) {
        Pointer::Line => line(0.5, 0.93, wide),
        Pointer::Dot => {
            let at = on_dial(center, 0.72 * face * d, v);
            painter.circle_filled(at, 1.45 * wide, mark);
        }
        Pointer::Notch => line(0.74, 1.0, 1.9 * wide),
    }
}

/// A slider's `track` with the lights of its value between `from` and `to` (0…1 of it), as the theme has them ([`Track`]):
/// fine marks on the `sides` of a slot, a wide slot with a bar of light, or a slot of small lamps. All of it lies within
/// 3.6 T of the track's middle on a marked side, else within 1.7 T.
fn travel(
    painter: &Painter,
    cx: &UiCtx,
    track: Rect,
    (from, to): (f32, f32),
    light: Color32,
    sides: &[f32],
) {
    let t = cx.m.t();
    let lying = track.width() > track.height();
    let (len, mid) = match lying {
        true => (track.width(), track.center().y),
        false => (track.height(), track.center().x),
    };
    let at = |f: f32| match lying {
        true => track.left() + f * len,
        false => track.bottom() - f * len,
    };
    // The piece from `a` to `b` of it, `half` as wide to both sides.
    let piece = |a: f32, b: f32, half: f32| match lying {
        true => Rect::from_x_y_ranges(at(a)..=at(b), mid - half..=mid + half),
        false => Rect::from_x_y_ranges(mid - half..=mid + half, at(b)..=at(a)),
    };
    let idle = to - from < 1e-3;
    let dark = shade(cx, -0.72);
    let slot = |half: f32| {
        let r = piece(0.0, 1.0, half);
        slab(
            painter,
            r.translate(vec2(0.0, 0.4 * t)),
            half,
            lip(cx),
            lip(cx),
        );
        slab(painter, r, half, shade(cx, -0.8), dark);
    };
    let bar = |half: f32, wide: f32| {
        if !idle {
            let lit = piece(from, to, half);
            glow(painter, lit, half, wide, light);
            painter.rect_filled(lit, half, light);
        }
    };
    // What lies in the slot lies deep: its near wall throws a shadow on it (owner, 28.12.).
    let shaded = |half: f32| {
        let r = piece(0.0, 1.0, half);
        let mut mesh = Mesh::default();
        let (dark, none) = (Color32::from_black_alpha(150), Color32::TRANSPARENT);
        let r = match lying {
            true => r
                .shrink2(vec2(half * 0.6, 0.0))
                .with_max_y(r.center().y + 0.2 * half),
            false => r.shrink2(vec2(0.0, half * 0.6)).with_max_x(r.center().x),
        };
        let far = if lying { [dark, none] } else { [none, dark] };
        mesh.colored_vertex(r.left_top(), dark);
        mesh.colored_vertex(r.right_top(), far[0]);
        mesh.colored_vertex(r.left_bottom(), far[1]);
        mesh.colored_vertex(r.right_bottom(), none);
        mesh.add_triangle(0, 1, 2);
        mesh.add_triangle(1, 3, 2);
        painter.add(Shape::mesh(mesh));
    };
    match cx.theme.skin.map_or(Track::Lines, |s| s.track) {
        Track::Lines => {
            for k in 0..=10 {
                let f = k as f32 / 10.0;
                let on = !idle && f >= from - 1e-3 && f <= to + 1e-3;
                for side in sides {
                    let (a, b) = (mid + side * 2.1 * t, mid + side * 3.5 * t);
                    let ends = match lying {
                        true => [pos2(at(f), a), pos2(at(f), b)],
                        false => [pos2(a, at(f)), pos2(b, at(f))],
                    };
                    match on {
                        true => lit_line(painter, cx, ends, Stroke::new(0.55 * t, light)),
                        false => {
                            let quiet = Stroke::new(0.5 * t, engraved(cx, MARK));
                            painter.line_segment(ends, quiet);
                        }
                    }
                }
            }
            slot(1.25 * t);
            shaded(1.25 * t);
            bar(0.62 * t, 1.4 * t);
        }
        Track::Bar => {
            slot(1.7 * t);
            bar(0.95 * t, 0.5 * t);
            shaded(1.7 * t);
        }
        Track::Segments => {
            slot(1.7 * t);
            let n = (len / cx.m.u(0.26)).floor().max(4.0);
            for k in 0..n as usize {
                let (a, b) = (k as f32 / n, (k as f32 + 1.0) / n);
                let on = !idle && 0.5 * (a + b) > from && 0.5 * (a + b) < to;
                let ink = if on {
                    light
                } else {
                    mix(dark, Color32::WHITE, 0.07)
                };
                let gap = 0.16 / n;
                // The first and the last keep off the slot's round ends.
                let (a, b) = (a.max(0.6 * t / len) + gap, b.min(1.0 - 0.6 * t / len) - gap);
                let lamp = piece(a, b, 1.1 * t);
                slab(
                    painter,
                    lamp,
                    0.3 * t,
                    mix(ink, Color32::BLACK, 0.12),
                    mix(ink, Color32::WHITE, 0.08),
                );
            }
            shaded(1.7 * t);
        }
    }
}

/// A slider's look lying in the middle of `rect`, standing at `v`, for a sample of it.
pub fn track_face(painter: &Painter, cx: &UiCtx, rect: Rect, v: f32, light: Color32) {
    let (t, y) = (cx.m.t(), rect.center().y + 0.12 * rect.height());
    let track = Rect::from_x_y_ranges(rect.x_range(), y - t..=y + t);
    travel(painter, cx, track, (0.0, v), light, &[-1.0]);
    let at = pos2(track.left() + v * track.width(), y);
    let cap = Rect::from_center_size(at, vec2(cx.m.u(0.5), cx.m.u(0.74)));
    cap_face(painter, cx, cap, light, false);
}

/// Whether the theme's sliders have marks beside their slots.
pub fn marked(cx: &UiCtx) -> bool {
    cx.theme.skin.is_none_or(|s| s.track == Track::Lines)
}

/// Whether a slider's row has no room for words over the track: the name stands before it then. A row of the limit's own
/// height has it, wherever it is on the screen: the edges of a plate that rises are rounded anew in every frame, and its
/// faders jumped between the two (owner, 28.12.).
fn is_low(row: Rect, m: &crate::metrics::Metrics) -> bool {
    row.height() < m.u(1.44)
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
    // A low row has no room for words over the track: the name stands before it and the value after it.
    let low = is_low(area, m);
    let line = if c.own_scale {
        c.strips(m).1.center().y
    } else if low {
        area.center().y
    } else {
        area.bottom() - (0.3 * area.height()).min(m.u(0.6))
    };
    let (before, after) = match (low && !c.own_scale, c.label.is_empty()) {
        (false, _) => (0.0, 0.0),
        (true, true) => (0.0, m.u(1.9)),
        (true, false) => ((area.width() * 0.34).min(m.u(4.0)), m.u(1.9)),
    };
    let after = after.min(area.width() * 0.3);
    let track = Rect::from_x_y_ranges(
        area.left() + before..=area.right() - after,
        line - t..=line + t,
    );
    let law = Law::Track {
        len: track.width(),
        horizontal: true,
    };
    // It writes its value itself, but for the one with a scale.
    let written = Control {
        value_text: !c.own_scale,
        ..*c
    };
    let (response, v) = drag_control(ui, cx, &written, value, law, &display);
    let painter = ui.painter();
    let rest: f32 = match (c.bipolar, c.mirrored) {
        (true, _) => 0.5,
        (false, true) => 1.0,
        (false, false) => 0.0,
    };
    let idle = (v - rest).abs() < 1e-3;
    // The words: the value has its room first, the name what is left of the row.
    let row = if low {
        area
    } else {
        area.with_max_y(line - m.u(0.42))
    };
    let text = display(v);
    let taken = if c.own_scale {
        0.0
    } else if low {
        after - m.u(0.4)
    } else {
        width(painter, cx, &text, 9.0).min(row.width() * 0.6)
    };
    let name_end = if low {
        track.left() - m.u(0.35)
    } else {
        row.right() - taken - m.u(0.2)
    };
    let name = c.label_color.unwrap_or(c.channel);
    if c.own_scale {
        if let Some(strip) = c.strips(m).0 {
            label(painter, cx, strip, Align2::CENTER_CENTER, c.label, 8, name);
        }
    } else {
        label(
            painter,
            cx,
            row.with_max_x(name_end),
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
    }
    let x = |f: f32| track.left() + f * track.width();
    let (from, to) = (rest.min(v), rest.max(v));
    let span = c.modulation.as_ref().map(|m| (reach(m, v), m.color));
    let sides: &[f32] = if c.own_scale { &[] } else { &[-1.0] };
    travel(painter, cx, track, (from, to), c.channel, sides);
    if let Some(((a, b), color)) = span {
        let y = line + 2.6 * t;
        let bar = Rect::from_x_y_ranges(x(a)..=x(b), y - t * 0.45..=y + t * 0.45);
        painter.rect_filled(bar, t * 0.45, color);
        if let Some(now) = c.modulation.as_ref().and_then(|m| m.now) {
            let at = pos2(x(now.clamp(0.0, 1.0)), y);
            painter.circle_filled(at, 1.35 * t, Color32::from_black_alpha(130));
            painter.circle_filled(at, t, mix(color, Color32::WHITE, 0.3));
        }
    }
    let held = primary_down_on(ui, &response) || hovered(ui, &response);
    let size = vec2(m.u(0.5), m.u(0.74));
    let cap = Rect::from_center_size(pos2(x(v), line), size);
    cap_face(painter, cx, cap, c.channel, held);
    response
}

/// The fader's look on `track` (upright): the lit travel, marks beside it and a wide metal cap.
pub(super) fn paint_fader(
    ui: &Ui,
    cx: &UiCtx,
    c: &Control,
    track: Rect,
    v: f32,
    response: &Response,
) {
    let (m, t, painter) = (cx.m, cx.m.t(), ui.painter());
    let rest: f32 = if c.bipolar { 0.5 } else { 0.0 };
    let y = |f: f32| track.bottom() - f * track.height();
    let x = track.center().x;
    let live = if c.disabled { 0.3 } else { 1.0 };
    let (from, to) = (rest.min(v), rest.max(v));
    let color = c.channel.gamma_multiply(live);
    travel(painter, cx, track, (from, to), color, &[-1.0, 1.0]);
    if let Some(mo) = &c.modulation {
        let (a, b) = reach(mo, v);
        let bar = Rect::from_x_y_ranges(x + 4.4 * t..=x + 5.3 * t, y(b)..=y(a));
        painter.rect_filled(bar, t * 0.45, mo.color);
        if let Some(now) = mo.now {
            painter.circle_filled(
                pos2(x + 4.85 * t, y(now.clamp(0.0, 1.0))),
                t,
                Color32::WHITE,
            );
        }
    }
    let held = primary_down_on(ui, response) || hovered(ui, response);
    let size = vec2(m.u(0.82), m.u(0.5));
    let cap = Rect::from_center_size(pos2(x, y(v)), size);
    cap_face(painter, cx, cap, c.channel.gamma_multiply(live), held);
}

/// A key on its own: raised and lit from behind while it is on, else flat in its dark seat.
pub fn paint_key(
    painter: &Painter,
    cx: &UiCtx,
    rect: Rect,
    text: &str,
    pts: u8,
    light: Color32,
    on: bool,
) {
    let m = cx.m;
    let inset = vec2(m.u(0.08), (rect.height() - m.u(1.7)).max(m.u(0.1)) / 2.0);
    let seat = rect.shrink2(inset);
    glass(painter, cx, seat, m.u(0.22));
    let cap = seat.shrink(m.u(0.06));
    key_cap(painter, cx, cap, on.then_some(light), false);
    let color = key_ink(cx, on.then_some(light), 0.62);
    let room = seat.shrink2(vec2(m.u(0.1), 0.0));
    label(painter, cx, room, Align2::CENTER_CENTER, text, pts, color);
}

/// How a key shows that it is on in the theme of now; the classic themes keep the bright cap.
fn keys(cx: &UiCtx) -> Keys {
    cx.theme.skin.map_or(Keys::Raised, |s| s.keys)
}

/// A key at rest in its trough: flat, or a cap of metal where on is pressed in ([`Keys::Inverted`]).
pub fn rest(painter: &Painter, cx: &UiCtx, r: Rect) {
    if keys(cx) == Keys::Inverted {
        raised(painter, cx, r, None);
    }
}

/// A key in its trough: `on` in its light, under a finger (`down`), or at [`rest`].
pub fn key_cap(painter: &Painter, cx: &UiCtx, r: Rect, on: Option<Color32>, down: bool) {
    match (on, down) {
        (Some(_), _) => raised(painter, cx, r, on),
        // What stands out already is pushed in, what lies flat comes up to the finger.
        (None, true) if keys(cx) == Keys::Inverted => seated(painter, cx, r, true),
        (None, true) => raised(painter, cx, r, None),
        (None, false) => rest(painter, cx, r),
    }
}

/// The raised face of a key. One that is on is a cap of lighter metal lit from behind in `light`: what is written on it
/// shines ([`key_ink`]), and there is no lamp or stripe besides (owner, 26.12.).
pub fn raised(painter: &Painter, cx: &UiCtx, r: Rect, light: Option<Color32>) {
    let m = cx.m;
    // A dark gap all round it, even in a trough with a ledge.
    let (r, round) = (r.shrink(m.u(0.025)), m.u(0.17));
    let Some(light) = light else {
        // The same cap as every other: its own metal, the dark gap around it and the light on its upper edge only.
        front(painter, cx, r, round);
        risen(painter, cx, r, round);
        return;
    };
    match keys(cx) {
        Keys::Raised => {}
        // Pressed in: the dark of a trough.
        Keys::Inverted => {
            slab(painter, r, round, shade(cx, -0.5), shade(cx, -0.36));
            return;
        }
        Keys::Dark => {
            front(painter, cx, r, round);
            risen(painter, cx, r, round);
            return;
        }
        Keys::Color => {
            let dark = Color32::from_black_alpha(150);
            painter.rect_filled(r.expand(0.5 * m.t()), round + 0.5 * m.t(), dark);
            let (up, low) = (
                mix(light, Color32::BLACK, 0.08),
                mix(light, Color32::BLACK, 0.3),
            );
            slab(painter, r, round, up, low);
            risen(painter, cx, r, round);
            return;
        }
        // Flat glass: the word alone is lit, or a line under it.
        Keys::LitText => {
            painter.rect_filled(r, round, light.gamma_multiply(0.07));
            return;
        }
        Keys::LitEdge => {
            let w = (0.42 * r.width()).min(m.u(1.1));
            let at = pos2(r.center().x, r.bottom() - m.u(0.13));
            let line = Rect::from_center_size(at, vec2(w, m.u(0.075)));
            painter.rect_filled(line.expand(0.5 * m.t()), m.u(0.05), shade(cx, -0.9));
            painter.rect_filled(line, m.u(0.04), light);
            return;
        }
    }
    // The dark gap it stands over, the cap, and the light on its upper edge.
    painter.rect_filled(
        r.expand(0.5 * m.t()),
        round + 0.5 * m.t(),
        Color32::from_black_alpha(150),
    );
    slab(painter, r, round, shade(cx, 0.33), shade(cx, 0.17));
    risen(painter, cx, r, round);
    // What shines through the metal around the word: hardly more than a breath.
    let core = Rect::from_center_size(r.center(), vec2(r.width() * 0.3, r.height() * 0.12));
    for k in 0..5 {
        let e = core.expand(r.height() * 0.07 * k as f32).intersect(r);
        painter.rect_filled(
            e,
            e.height() / 2.0,
            light.gamma_multiply(0.022 * LOOK.with(|l| l.get().3)),
        );
    }
}

/// A cap of the housing's metal in its place `slot` of a trough (the sound browser's drawers, a menu's keys): it stands out,
/// and `down` it is sunk under the trough's edge.
pub fn seated(painter: &Painter, cx: &UiCtx, slot: Rect, down: bool) {
    let (m, round) = (cx.m, cx.m.u(0.14));
    if !down {
        front(painter, cx, slot, round);
        return;
    }
    let face = slot.shrink(m.u(0.03));
    slab(painter, face, round, shade(cx, -0.16), shade(cx, -0.02));
    for k in 1..=3 {
        let edge = face.with_max_y(face.top() + m.u(0.05) * k as f32);
        painter.rect_filled(
            edge,
            round.min(edge.height()),
            Color32::from_black_alpha(34),
        );
    }
}

/// A small lamp at `at`, `on` or dark, let into the metal.
pub fn lamp(painter: &Painter, cx: &UiCtx, at: Pos2, on: bool, color: Color32) {
    let m = cx.m;
    lens(painter, cx, at, m.u(0.11), on.then_some(color));
}

/// A small plate of the housing's metal that stands over the song with keys side by side in its trough: the menus at a
/// clip or a note. Its frame lies round `rect`, which the keys share evenly.
pub fn pod(painter: &Painter, cx: &UiCtx, rect: Rect) {
    let m = cx.m;
    let hole = rect.expand(m.u(0.05));
    let (round, w) = (m.u(0.12), m.u(0.13));
    for k in 1..=4 {
        let e = m.u(0.05) * k as f32;
        let drop = hole.expand(w + e).translate(vec2(0.0, 0.8 * e));
        painter.rect_filled(drop, round + e, Color32::from_black_alpha(24));
    }
    slab(painter, hole, round, shade(cx, -0.5), shade(cx, -0.36));
    let tones = (shade(cx, 0.34), shade(cx, 0.06), 0.45);
    frame(painter, cx, hole, (round, w), tones);
}

/// A small grip of metal on a curve at `at`: a flat disc of radius `r`, as a knob's top; `on` it has the colour of its
/// curve.
pub fn grip(painter: &Painter, cx: &UiCtx, at: Pos2, r: f32, on: Option<Color32>) {
    let t = cx.m.t();
    let (up, low) = match on {
        Some(ink) => (
            mix(ink, Color32::WHITE, 0.3),
            mix(ink, Color32::BLACK, 0.12),
        ),
        None => cap_tones(cx),
    };
    let place = around(at, r);
    let edge = Color32::from_black_alpha(130);
    painter.rect_filled(place.expand(0.5 * t), r + 0.5 * t, edge);
    slab(painter, place, r, up, low);
    let top = place.shrink(0.3 * r);
    slab(painter, top, 0.7 * r, mix(up, low, 0.6), mix(up, low, 0.2));
}

/// A key that latches: a lit cap that stands out, and sinks into its seat while it is `down`.
pub fn push_key(painter: &Painter, cx: &UiCtx, r: Rect, down: bool, light: Color32) {
    let (m, round) = (cx.m, cx.m.u(0.18));
    if !down {
        raised(painter, cx, r, Some(light));
        return;
    }
    painter.rect_filled(r, round, shade(cx, -0.6));
    let face = r.shrink(m.t() * 0.9);
    slab(painter, face, round, shade(cx, -0.2), shade(cx, -0.04));
    // The shadow of the edge it went under.
    for k in 0..3 {
        let edge = face.with_max_y(face.top() + m.u(0.05) * (k + 1) as f32);
        painter.rect_filled(
            edge,
            round.min(edge.height()),
            Color32::from_black_alpha(38),
        );
    }
}

/// What is written on a key: `strength` of the plain ink, or the light behind it while it is on.
pub fn key_ink(cx: &UiCtx, light: Option<Color32>, strength: f32) -> Color32 {
    let Some(light) = light else {
        return ink(cx, strength);
    };
    if keys(cx) == Keys::Color {
        return Color32::from_gray(18);
    }
    // On a cap of light metal the word is darker than its light.
    let solid = cx
        .theme
        .skin
        .filter(|s| s.is_light() && s.keys == Keys::Raised);
    match solid {
        Some(_) => mix(light, Color32::BLACK, 0.42),
        None => mix(light, Color32::WHITE, 0.38),
    }
}

/// The face of a key in its trough `slot`: nothing at rest, a raised key under a finger or while it is `on`, then lit from
/// behind ([`raised`]); it comes and goes softly.
pub fn key_face(
    ui: &Ui,
    cx: &UiCtx,
    response: &Response,
    slot: Rect,
    (on, light): (bool, Color32),
) {
    let m = cx.m;
    let id = response.id.with("lit");
    let lit = ui.ctx().animate_bool_with_time(id, on, 0.12);
    let down = response.is_pointer_button_down_on();
    if keys(cx) == Keys::Inverted {
        let face = slot.shrink(m.u(0.05));
        return key_cap(ui.painter(), cx, face, on.then_some(light), down);
    }
    let up = if down { 1.0 } else { lit };
    if up <= 0.0 {
        return;
    }
    let mut painter = ui.painter().clone();
    painter.multiply_opacity(up);
    let face = slot.shrink(m.u(if down { 0.09 } else { 0.05 }));
    raised(&painter, cx, face, (lit > 0.0).then_some(light));
}

/// `rect` from `left` to `right`, one smooth wash of colour.
pub fn wash(painter: &Painter, rect: Rect, left: Color32, right: Color32) {
    painter.add(wash_shape(rect, left, right));
}

/// The shape of [`wash`], for a paint slot kept under others.
pub fn wash_shape(rect: Rect, left: Color32, right: Color32) -> Shape {
    let mut mesh = Mesh::default();
    for (at, color) in [
        (rect.left_top(), left),
        (rect.right_top(), right),
        (rect.right_bottom(), right),
        (rect.left_bottom(), left),
    ] {
        mesh.colored_vertex(at, color);
    }
    mesh.add_triangle(0, 1, 2);
    mesh.add_triangle(0, 2, 3);
    Shape::mesh(mesh)
}

/// A small key with one letter on it that switches `value` (a track head's M and S): flat in its seat, raised under a
/// finger, and lit in `light` while it is on. Its touch is all of the control's rect, the key itself `face`.
pub fn switch_key(
    ui: &mut Ui,
    cx: &UiCtx,
    c: &Control,
    face: Rect,
    (text, light): (&str, Color32),
    value: &mut f32,
) -> Response {
    let m = cx.m;
    let (response, v) = super::toggle::flip(ui, cx, c, value);
    if response.changed() {
        crate::haptics::fine(ui.ctx());
    }
    let on = super::toggle_on(v);
    let painter = ui.painter();
    glass(painter, cx, face, m.u(0.18));
    let key = face.shrink(m.u(0.05));
    let light = on.then_some(light);
    key_cap(painter, cx, key, light, primary_down_on(ui, &response));
    let color = key_ink(cx, light, 0.62);
    label(painter, cx, key, Align2::CENTER_CENTER, text, 8, color);
    response
}

/// A track's level: the mixer's fader lying on its side in `c.rect`, a metal cap in a slot, and over it the running level
/// of both sides in small lights (`peaks`, each 0…1 of the slot; `None`: a value without one). A drag anywhere on it moves
/// the value, finer than the finger ([`LEVEL_TRAVEL`]).
pub fn level(
    ui: &mut Ui,
    cx: &UiCtx,
    c: &Control,
    value: &mut f32,
    display: impl Fn(f32) -> String,
    peaks: Option<[f32; 2]>,
) -> Response {
    let (m, t) = (cx.m, cx.m.t());
    let (lights, slot, cap_h) = level_parts(c.rect, peaks.is_some(), m);
    let law = Law::Track {
        len: slot.width() * LEVEL_TRAVEL,
        horizontal: true,
    };
    let (response, v) = drag_control(ui, cx, c, value, law, &display);
    let painter = ui.painter();
    if let Some(peaks) = peaks {
        lamps(painter, cx, lights, peaks, c.channel);
    }
    // The slot every slider has (owner, 29.12.); beside running lights it has none of its own.
    let lit = if peaks.is_some() { 0.0 } else { v };
    let track = Rect::from_x_y_ranges(slot.x_range(), slot.center().y - t..=slot.center().y + t);
    travel(painter, cx, track, (0.0, lit), c.channel, &[]);
    let held = primary_down_on(ui, &response) || hovered(ui, &response);
    let x = slot.left() + v * slot.width();
    let cap = Rect::from_center_size(pos2(x, slot.center().y), vec2(m.u(0.46), cap_h));
    cap_face(painter, cx, cap, c.channel, held);
    response
}

/// A mixer strip's fader: a metal cap with a line in the track's colour in a narrow slot, on a scale of `marks` (their
/// names and values), and beside it in `bars` the running level of both sides (`peaks`, each 0…1 of the same scale) in
/// small lights, the topmost ones red. The cap goes with the finger, as every fader's; a double tap resets it.
pub fn mix_fader(
    ui: &mut Ui,
    cx: &UiCtx,
    c: &Control,
    value: &mut f32,
    display: impl Fn(f32) -> String,
    (bars, peaks, marks): (Rect, [f32; 2], &[(&str, f32)]),
) -> Response {
    let (m, t) = (cx.m, cx.m.t());
    let half = MIX_CAP[1] / 2.0;
    let y = Rangef::new(c.rect.top() + m.u(half), c.rect.bottom() - m.u(half));
    let law = Law::Track {
        len: y.span().max(1.0),
        horizontal: false,
    };
    let (response, v) = drag_control(ui, cx, c, value, law, &display);
    let painter = ui.painter();
    let at = |v: f32| y.max - v * y.span();
    // The slot stands right of the scale's names.
    let x = c.rect.right() - m.u(MIX_CAP[0] / 2.0 + 0.02);
    let room = m.u(0.75);
    let mut free = f32::INFINITY;
    for &(name, v) in marks {
        let y = at(v);
        // A low fader leaves out names that would stand in each other.
        if y - free < room && free.is_finite() {
            continue;
        }
        free = y;
        let unity = name == "0";
        let line = Stroke::new(t * 0.4, engraved(cx, if unity { 0.8 } else { 0.42 }));
        painter.hline(x - m.u(0.42)..=x - m.u(0.16), y, line);
        let text = Rect::from_x_y_ranges(
            c.rect.left() - m.u(0.06)..=x - m.u(0.58),
            y - m.u(0.3)..=y + m.u(0.3),
        );
        let ink = engraved(cx, if unity { 0.92 } else { 0.58 });
        label(painter, cx, text, Align2::RIGHT_CENTER, name, 5, ink);
    }
    let slot = Rect::from_x_y_ranges(
        x - m.u(0.07)..=x + m.u(0.07),
        y.min - m.u(0.25)..=y.max + m.u(0.25),
    );
    travel(painter, cx, slot, (0.0, 0.0), c.channel, &[]);

    // The level.
    lamps(
        painter,
        cx,
        bars.with_min_y(y.min).with_max_y(y.max),
        peaks,
        c.channel,
    );

    let held = primary_down_on(ui, &response) || hovered(ui, &response);
    let size = vec2(m.u(MIX_CAP[0]), m.u(MIX_CAP[1]));
    let cap = Rect::from_center_size(pos2(x, at(v)), size);
    cap_face(painter, cx, cap, c.channel, held);
    response
}
/// A running level in the trough `rect`: small lights, as many as stand clear of each other, in a row for each side
/// (`peaks`, each 0…1 of the trough), upwards in a tall one and to the right in a long one. Those over 0 dB are red.
pub fn lamps(painter: &Painter, cx: &UiCtx, rect: Rect, peaks: [f32; 2], track: Color32) {
    let (m, t) = (cx.m, cx.m.t());
    if !rect.is_positive() {
        return;
    }
    let long = rect.width() > rect.height();
    let (len, wide) = match long {
        true => (rect.width(), rect.height()),
        false => (rect.height(), rect.width()),
    };
    let n = (len / m.u(0.17)).floor().max(1.0) as usize;
    let step = len / n as f32;
    let w = (wide - t * 0.5) / 2.0;
    glass(painter, cx, rect.expand(m.u(0.04)), m.u(0.05));
    let quiet = shade(cx, -0.25);
    let kind = cx.theme.skin.map_or(Meters::Track, |s| s.meters);
    for (side, peak) in peaks.into_iter().enumerate() {
        let across = side as f32 * (w + t * 0.5);
        let lit = (peak.min(1.0) * n as f32).round() as usize;
        for k in 0..n {
            let from = k as f32 * step + step * 0.14;
            let light = match long {
                true => Rect::from_min_size(
                    pos2(rect.left() + from, rect.top() + across),
                    vec2(step * 0.72, w),
                ),
                false => Rect::from_min_size(
                    pos2(rect.left() + across, rect.bottom() - from - step * 0.72),
                    vec2(w, step * 0.72),
                ),
            };
            let at = (k as f32 + 0.5) / n as f32;
            let color = match k < lit {
                false => quiet,
                // Over 0 dB.
                true if at > super::UNITY => crate::theme::RECORD_MATTE.to_color32(),
                true => match kind {
                    Meters::Track => track,
                    Meters::One => self::light(cx),
                    Meters::GreenRed if at > 0.62 => tint(cx, crate::theme::Tint::Ochre),
                    Meters::GreenRed => tint(cx, crate::theme::Tint::Green),
                },
            };
            painter.rect_filled(light, 0.0, color);
        }
    }
}

/// The cap of a fader in `cap`, `held` or not, milled as the theme has it ([`CapShape`]) with a line in the track's colour
/// across its middle. A cap much taller than wide belongs to a fader that lies on its side.
pub fn cap_face(painter: &Painter, cx: &UiCtx, cap: Rect, line: Color32, held: bool) {
    let (m, t) = (cx.m, cx.m.t());
    let lying = cap.height() > 1.4 * cap.width();
    let r = m.u(if lying { 0.06 } else { 0.09 });
    let own = cx.theme.skin.map(|s| s.cap.to_color32());
    let lift = if held { 0.08 } else { 0.0 };
    let of = |k: f32| match own {
        Some(own) => tone(own, k + lift),
        None => shade(cx, 0.34 + k + lift),
    };
    // It stands over its slot: a soft shadow, longer below.
    for k in 1..=5 {
        let f = k as f32 / 5.0;
        let low = cap.expand(m.u(0.03) * f).translate(vec2(0.0, m.u(0.1) * f));
        painter.rect_filled(low, r + m.u(0.03) * f, Color32::from_black_alpha(26));
    }
    slab(
        painter,
        cap.expand(0.3 * t),
        r + 0.3 * t,
        of(-0.7),
        of(-0.75),
    );
    slab(painter, cap, r, of(0.1), of(-0.08));
    let along = if lying { cap.width() } else { cap.height() };
    let rim = m.u(0.05).min(0.12 * along);
    let body = cap.shrink(rim);
    // Its middle parts from `a` to `b` of the way it is moved, washed from one tone to another.
    let part = |a: f32, b: f32, from: Color32, to: Color32| {
        let (a, b) = (a * along, b * along);
        if lying {
            let x = cap.left() + a..=cap.left() + b;
            let rect = Rect::from_x_y_ranges(x, body.y_range());
            wash(painter, rect, from, to);
        } else {
            let y = cap.top() + a..=cap.top() + b;
            let rect = Rect::from_x_y_ranges(body.x_range(), y);
            slab(painter, rect, 0.0, from, to);
        }
    };
    let across = |f: f32, inset: f32| match lying {
        true => {
            let (x, y) = (cap.left() + f * along, cap.y_range().shrink(inset));
            [pos2(x, y.min), pos2(x, y.max)]
        }
        false => {
            let (y, x) = (cap.top() + f * along, cap.x_range().shrink(inset));
            [pos2(x.min, y), pos2(x.max, y)]
        }
    };
    match cx.theme.skin.map_or(CapShape::Scooped, |s| s.cap_shape) {
        // Hollowed towards its middle for the fingertip.
        CapShape::Scooped => {
            part(0.12, 0.5, of(-0.26), of(-0.02));
            part(0.5, 0.88, of(0.0), of(0.24));
        }
        // Grooves on both sides of its light.
        CapShape::Ribbed => {
            let ribs: &[f32] = match along * m.ppp() < 26.0 {
                true => &[0.27, 0.73],
                false => &[0.17, 0.32, 0.68, 0.83],
            };
            let w = (0.055 * along).max(1.0 / m.ppp());
            for f in ribs {
                let by = if lying { vec2(w, 0.0) } else { vec2(0.0, w) };
                let groove = across(*f, m.u(0.1));
                painter.add(wire(groove.to_vec(), w, of(-0.5)));
                let edge = groove.map(|p| p + by);
                painter.add(wire(edge.to_vec(), 0.6 * w, of(0.3)));
            }
        }
        // A flat middle, and both ends falling away from it.
        CapShape::Bevelled => {
            part(0.12, 0.3, of(0.12), of(0.28));
            part(0.3, 0.7, of(0.08), of(0.02));
            part(0.7, 0.88, of(-0.16), of(-0.34));
        }
    }
    milled(painter, cx, (cap, r), rim);
    let w = 0.8 * t;
    let inset = m.u(0.11);
    painter.add(wire(
        across(0.5, inset - 0.25 * t).to_vec(),
        w + 0.6 * t,
        of(-0.72),
    ));
    painter.add(wire(across(0.5, inset).to_vec(), w, line));
}

/// A line of light in the metal. On light metal it shines out of a slot as dark as a fader's track, or it would turn dark
/// itself ([`crate::ui::contrast`]).
fn lit_line(painter: &Painter, cx: &UiCtx, ends: [Pos2; 2], light: Stroke) {
    if crate::ui::contrast::on_light() {
        let slot = light.width + 0.5 * cx.m.t();
        painter.line_segment(ends, Stroke::new(slot, shade(cx, -0.75)));
    }
    painter.add(wire(ends.to_vec(), light.width, light.color));
}

/// A mixer fader's cap in U, wide and high.
const MIX_CAP: [f32; 2] = [1.05, 1.3];

/// How far the finger goes for a level's whole range, in its slot's lengths.
const LEVEL_TRAVEL: f32 = 1.5;

/// Where [`level`] has its lights and its slot in `rect`, and how tall its cap is; without `lights` the slot is in the
/// middle.
pub fn level_parts(rect: Rect, lights: bool, m: &crate::metrics::Metrics) -> (Rect, Rect, f32) {
    let k = (rect.height() / m.u(1.35)).min(1.0);
    let x = rect.x_range().shrink(m.u(0.28));
    let h = if lights { 1.24 } else { 0.74 } * k;
    let top = rect.center().y - m.u(h) / 2.0;
    let lamps = Rect::from_x_y_ranges(x, top..=top + m.u(0.34 * k));
    let at = top + m.u(h - 0.37 * k);
    let slot = Rect::from_x_y_ranges(x, at - m.u(0.06)..=at + m.u(0.06));
    (lamps, slot, m.u(0.74 * k))
}

/// The face of a button: raised, sunk while it is pressed, and lit from behind while it is on ([`raised`]).
pub(super) fn paint_button(
    painter: &Painter,
    cx: &UiCtx,
    rect: Rect,
    round: bool,
    light: Option<Color32>,
    down: bool,
) {
    let m = cx.m;
    let (top, bottom, edge) = match (down, light.is_some()) {
        (true, _) => (-0.38, -0.2, 14),
        (false, true) => (0.36, 0.15, 60),
        (false, false) => (0.15, -0.02, 34),
    };
    let (top, bottom) = (shade(cx, top), shade(cx, bottom));
    let face = if round { rect } else { rect.shrink(m.u(0.05)) };
    let radius = if round { face.width() / 2.0 } else { m.u(0.2) };
    if !down {
        let drop = face.translate(vec2(0.0, m.t() * 0.7));
        painter.rect_filled(drop, radius, Color32::from_black_alpha(80));
    }
    if round {
        let (r, points) = circle(face.center(), radius);
        painter.add(Shape::mesh(shaded(r, &points, top, bottom)));
        let ring = Stroke::new(m.t() * 0.4, shade(cx, 0.24));
        painter.circle_stroke(face.center(), radius, ring);
    } else {
        slab(painter, face, radius, top, bottom);
        let edge = Stroke::new(m.t() * 0.3, Color32::from_white_alpha(edge));
        painter.rect_stroke(face, radius, edge, StrokeKind::Inside);
    }
}

/// The switch: a sunk slot with a small lamp in it, lit while it is on.
pub(super) fn paint_switch(
    painter: &Painter,
    cx: &UiCtx,
    slot: Rect,
    dot: Pos2,
    light: Option<Color32>,
) {
    let t = cx.m.t();
    glass(painter, cx, slot, slot.width().min(slot.height()) / 2.0);
    if let Some(light) = light {
        for k in 1..=4 {
            painter.circle_filled(dot, t * (2.6 + 0.7 * k as f32), light.gamma_multiply(0.09));
        }
        painter.circle_filled(dot, 2.6 * t, light);
        painter.circle_filled(
            dot - vec2(0.0, 0.8 * t),
            1.1 * t,
            Color32::from_white_alpha(70),
        );
    } else {
        let (r, points) = circle(dot, 2.6 * t);
        painter.add(Shape::mesh(shaded(
            r,
            &points,
            shade(cx, 0.3),
            shade(cx, -0.1),
        )));
    }
}

/// What a picker shows: its item in a dark window, with quiet arrows over and under it for the steps.
pub(super) fn paint_picker(painter: &Painter, cx: &UiCtx, body: Rect, item: &str, color: Color32) {
    let m = cx.m;
    let height = body.height().min(m.u(2.5));
    let seat = Rect::from_center_size(body.center(), vec2(body.width() - m.u(0.12), height));
    trough(painter, cx, seat);
    let way = m.u(0.9).min(0.3 * seat.width());
    let x = Rangef::new(seat.left() + m.u(0.2), seat.right() - way);
    let room = Rect::from_x_y_ranges(x, Rangef::point(seat.center().y).expand(m.u(0.45)));
    label(painter, cx, room, Align2::CENTER_CENTER, item, 11, color);
    let sign = pos2(seat.right() - 0.55 * way, seat.center().y);
    list_sign(painter, cx, sign, color.gamma_multiply(0.85));
    if height < m.u(1.9) {
        return;
    }
    for side in [-1.0, 1.0] {
        let tip = seat.center() + vec2(0.0, side * (height / 2.0 - m.u(0.24)));
        let arm = vec2(m.u(0.2), -side * m.u(0.17));
        let points = vec![tip + vec2(-arm.x, arm.y), tip, tip + arm];
        painter.add(Shape::line(points, Stroke::new(m.t() * 0.7, ink(cx, 0.45))));
    }
}

/// The items of a list as the keys of a rail: `cells` side by side or one over the other, the one that is on raised and
/// lit. A header is only a word.
#[allow(clippy::too_many_arguments)]
pub(super) fn paint_list(
    painter: &Painter,
    cx: &UiCtx,
    rect: Rect,
    cells: &[Rect],
    items: &[&str],
    (selected, light): (usize, Color32),
    pressed: Option<usize>,
    headers: &[usize],
) {
    let m = cx.m;
    glass(painter, cx, rect.shrink(m.u(0.04)), m.u(0.24));
    for (i, (cell, text)) in cells.iter().zip(items).enumerate() {
        let on = i == selected && !headers.contains(&i);
        let r = cell.shrink2(vec2(
            (cell.width() * 0.04).min(m.u(0.11)),
            (cell.height() * 0.08).min(m.u(0.11)),
        ));
        if !headers.contains(&i) {
            let lit = on.then_some(light);
            key_cap(painter, cx, r, lit, pressed == Some(i));
        }
        let room = r.shrink2(vec2(m.u(0.08), 0.0));
        let strength = if headers.contains(&i) { 1.0 } else { 0.6 };
        let color = key_ink(cx, on.then_some(light), strength);
        label(painter, cx, room, Align2::CENTER_CENTER, text, 10, color);
    }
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

/// A sunk strip of keys that belong together. The keys that are on stand out of it, lit from behind. The whole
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
        key_cap(painter, cx, r, key.on, pressed);
        if let Some(face) = key.face {
            face(ui, r, key_ink(cx, key.on, 0.95));
        } else {
            // What deletes is written in red, here as everywhere.
            let color = match crate::ui::sheet::deletes(key.text) {
                true => crate::ui::sheet::DANGER,
                false => key_ink(cx, key.on, if pressed { 1.0 } else { 0.68 }),
            };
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

    /// The rows of the module menu, as high as the limit, look the same all the way up, at every size of the screen.
    #[test]
    fn a_row_on_a_rising_plate_stays_as_it_is() {
        for scale in 0..12 {
            let m = crate::metrics::Metrics::from_pixels_per_point(1.0 + scale as f32 * 0.037, 100);
            for step in 0..700 {
                let top = 400.0 + step as f32 * 1.013;
                let row = Rect::from_x_y_ranges(0.0..=100.0, top..=top + m.u(1.45));
                assert!(!is_low(row, &m), "{scale} at {top}");
            }
        }
    }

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
