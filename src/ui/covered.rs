//! What lies under a closed plate is not drawn (owner, 29.12.: the battery).
//!
//! The screens stand over each other as plates: an editor's housing over the song, the rack over that, the modulators'
//! window over the rack. All of them used to be painted in full, up to fourteen layers on every pixel, for one to be
//! seen. At the end of a frame [`cull`] goes through what was painted from front to back: a shape that lies wholly under
//! a plate is dropped, and a large one that is covered from an edge on (a plate's own soft shadow, the song beside a
//! sheet) is cut there. What shows stays the same to the pixel.

use eframe::egui::epaint::{ClippedShape, Shape, TextureId};
use eframe::egui::layers::ShapeIdx;
use eframe::egui::{Context, LayerId, Order, Rangef, Rect, emath::GuiRounding};

/// A plate has to cover this share of the screen to count, and a cut has to save as much: every cut is one more piece
/// for the graphics chip to be told of.
const WORTH: f32 = 0.02;

/// The rect in which `s` hides whatever is behind it: a plain opaque box of the metal, or a filled round one without its
/// corners. `None` for everything else.
fn plate(s: &ClippedShape) -> Option<Rect> {
    let rect = match &s.shape {
        Shape::Mesh(mesh) => {
            // A box of two triangles, or a convex plate ([`gear::slab`](crate::ui::widgets::gear::slab)) all round its
            // middle. Asked first: most meshes are neither.
            let (n, corners) = (mesh.vertices.len(), mesh.indices.len());
            let like = n >= 4 && ((n == 4 && corners == 6) || corners == 3 * (n - 1));
            if !like
                || mesh.texture_id != TextureId::default()
                || !mesh.vertices.iter().all(|v| v.color.is_opaque())
            {
                return None;
            }
            let bounds = mesh.calc_bounds();
            // What it covers from side to side: between the corners, or their curves, at its left and at its right.
            let side = |x: f32| {
                (mesh.vertices.iter())
                    .filter(|v| (v.pos.x - x).abs() < 1e-3)
                    .fold(Rangef::NOTHING, |y, v| {
                        Rangef::new(y.min.min(v.pos.y), y.max.max(v.pos.y))
                    })
            };
            let y = side(bounds.left()).intersection(side(bounds.right()));
            let boxed = n == 4 && corners == 6 && y == bounds.y_range();
            let middle = (mesh.vertices[0].pos - bounds.center()).length() < 0.01;
            let round = middle && corners == 3 * (n - 1);
            (boxed || round).then(|| Rect::from_x_y_ranges(bounds.x_range(), y))?
        }
        Shape::Rect(r) if r.fill.is_opaque() && r.blur_width == 0.0 => {
            let c = r.corner_radius;
            // Past the curve of its corners and their smooth edge.
            let past = |a: u8, b: u8| match a.max(b) {
                0 => 0.0,
                r => f32::from(r) + 1.0,
            };
            let y = r.rect.top() + past(c.nw, c.ne)..=r.rect.bottom() - past(c.sw, c.se);
            Rect::from_x_y_ranges(r.rect.x_range(), y)
        }
        _ => return None,
    };
    Some(rect.intersect(s.clip_rect)).filter(|r| r.is_positive())
}

/// Leaves out of `s` what the plates in `over` cover, and adds it to them if it is one. Called from the front to the
/// back. `ppp`: device pixels a point.
fn cull_shape(s: &mut ClippedShape, over: &mut Vec<Rect>, (screen, ppp): (Rect, f32)) {
    let worth = WORTH * screen.area();
    // The smooth edge of a shape is so wide.
    let edge = 0.6 / ppp;
    if matches!(s.shape, Shape::Noop | Shape::Callback(_)) {
        return;
    }
    let clip = s.clip_rect.intersect(screen);
    // Taken before the shape is cut itself.
    let mine = plate(s).filter(|r| r.area() > worth);
    if over.iter().any(|c| c.intersect(clip).is_positive()) {
        let mut seen = s.shape.visual_bounding_rect().intersect(clip);
        // Twice: a plate in the middle can only cut once those at the edge have.
        for c in over.iter().chain(over.iter()) {
            if !seen.is_positive() || !c.intersect(seen).is_positive() {
                continue;
            }
            let wide = c.left() <= seen.left() + edge && c.right() >= seen.right() - edge;
            let tall = c.top() <= seen.top() + edge && c.bottom() >= seen.bottom() - edge;
            let mut rest = seen;
            match (wide, tall) {
                (true, true) => rest = Rect::NOTHING,
                (true, false) if c.bottom() >= seen.bottom() - edge => rest.max.y = c.top(),
                (true, false) if c.top() <= seen.top() + edge => rest.min.y = c.bottom(),
                (false, true) if c.right() >= seen.right() - edge => rest.max.x = c.left(),
                (false, true) if c.left() <= seen.left() + edge => rest.min.x = c.right(),
                _ => continue,
            }
            if !rest.is_positive() {
                s.shape = Shape::Noop;
                break;
            }
            if seen.area() - rest.area() < worth {
                continue;
            }
            // Only the side that was cut moves: the others keep the room for the shape's smooth edge.
            let cut = &mut s.clip_rect;
            if rest.max.y < seen.max.y {
                cut.max.y = rest.max.y;
            }
            if rest.min.y > seen.min.y {
                cut.min.y = rest.min.y;
            }
            if rest.max.x < seen.max.x {
                cut.max.x = rest.max.x;
            }
            if rest.min.x > seen.min.x {
                cut.min.x = rest.min.x;
            }
            seen = rest;
        }
    }
    if let Some(r) = mine {
        // On whole pixels, as they are filled.
        let r = r.round_to_pixels(ppp);
        if r.is_positive() && !over.iter().any(|c| c.contains_rect(r)) {
            over.push(r);
        }
    }
}

/// The end of a frame, after everything is painted ([the module](self)).
pub(crate) fn cull(ctx: &Context) {
    let mut layers: Vec<LayerId> = ctx.memory(|m| m.layer_ids().collect());
    // The screen itself is no area: it comes last of its order.
    layers.retain(|l| *l != LayerId::background());
    let after = layers
        .iter()
        .filter(|l| l.order == Order::Background)
        .count();
    layers.sort_by_key(|l| l.order);
    layers.insert(after, LayerId::background());
    let at = (ctx.content_rect(), ctx.pixels_per_point());
    let mut over = Vec::new();
    ctx.graphics_mut(|g| {
        for layer in layers.into_iter().rev() {
            if let Some(list) = g.get_mut(layer) {
                for i in (0..list.next_idx().0).rev() {
                    list.mutate_shape(ShapeIdx(i), |s| cull_shape(s, &mut over, at));
                }
            }
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui::epaint::Mesh;
    use eframe::egui::{Color32, pos2, vec2};

    const SCREEN: Rect = Rect {
        min: pos2(0.0, 0.0),
        max: pos2(400.0, 800.0),
    };

    fn metal(rect: Rect) -> Shape {
        let mut mesh = Mesh::default();
        for (k, p) in [
            rect.left_top(),
            rect.right_top(),
            rect.right_bottom(),
            rect.left_bottom(),
        ]
        .into_iter()
        .enumerate()
        {
            mesh.colored_vertex(p, Color32::from_gray(60 + 5 * k as u8));
        }
        mesh.add_triangle(0, 1, 2);
        mesh.add_triangle(0, 2, 3);
        Shape::mesh(mesh)
    }

    /// `shapes` from the back to the front, after what is covered is left out.
    fn culled(shapes: Vec<Shape>) -> Vec<ClippedShape> {
        let mut shapes: Vec<_> = (shapes.into_iter())
            .map(|shape| ClippedShape {
                clip_rect: SCREEN,
                shape,
            })
            .collect();
        let mut over = Vec::new();
        for s in shapes.iter_mut().rev() {
            cull_shape(s, &mut over, (SCREEN, 1.0));
        }
        shapes
    }

    fn below(y: f32) -> Rect {
        SCREEN.with_min_y(y)
    }

    #[test]
    fn what_lies_wholly_under_a_plate_is_dropped_and_what_is_over_it_stays() {
        let hit = |y: f32| {
            let r = Rect::from_min_size(pos2(50.0, y), vec2(20.0, 10.0));
            Shape::rect_filled(r, 2.0, Color32::RED)
        };
        let left = culled(vec![
            hit(500.0),
            hit(100.0),
            metal(below(300.0)),
            hit(500.0),
        ]);
        let gone: Vec<bool> = (left.iter())
            .map(|s| matches!(s.shape, Shape::Noop))
            .collect();
        assert_eq!(gone, [true, false, false, false]);
    }

    #[test]
    fn a_plates_shadow_is_cut_where_the_plate_begins() {
        let shadow = Shape::rect_filled(below(280.0), 20.0, Color32::from_black_alpha(26));
        let left = culled(vec![shadow, metal(below(300.0))]);
        assert_eq!(left[0].clip_rect.y_range(), Rangef::new(0.0, 300.0));
        assert_eq!(left[1].clip_rect, SCREEN);
    }

    #[test]
    fn a_plate_that_lets_light_through_or_is_small_covers_nothing() {
        let glass = Shape::rect_filled(below(0.0), 0.0, Color32::from_black_alpha(200));
        let small = metal(Rect::from_min_size(pos2(0.0, 0.0), vec2(60.0, 60.0)));
        for over in [glass, small] {
            let dot = Shape::circle_filled(pos2(30.0, 30.0), 5.0, Color32::RED);
            let left = culled(vec![dot, over]);
            assert!(!matches!(left[0].shape, Shape::Noop));
        }
    }

    #[test]
    fn a_round_plate_shows_what_is_behind_its_corners() {
        let round = eframe::egui::CornerRadius {
            nw: 20,
            ne: 20,
            ..Default::default()
        };
        let plate = Shape::rect_filled(below(300.0), round, Color32::GRAY);
        let left = culled(vec![metal(below(100.0)), plate]);
        assert_eq!(left[0].clip_rect.bottom(), 321.0);
    }
}
