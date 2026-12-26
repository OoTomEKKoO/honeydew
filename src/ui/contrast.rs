//! What stands on a solid theme's light metal is dark, and what stands in its windows is light. The app draws everything in
//! the windows' light; once a frame this looks at what lies under every text and sign and turns those dark that would not
//! be readable there. A theme of dark metal needs none of it.

use eframe::egui::{Color32, Context, Pos2, Rect, Shape, TextureId, layers::ShapeIdx};

use crate::theme::{Theme, look::luma};

/// How far up from a shape its ground is looked for.
const DEEP: usize = 3000;

/// The least two tones lie apart, in luma, to be read one on the other.
const APART: f32 = 0.27;

/// What `shape` covers `at` with, if it does and hides what is under it.
fn ground(shape: &Shape, at: Pos2) -> Option<Color32> {
    let solid = |c: Color32| (c.a() > 200).then_some(c);
    match shape {
        Shape::Rect(r) if r.blur_width == 0.0 && r.rect.contains(at) => solid(r.fill),
        Shape::Circle(c) if c.center.distance(at) <= c.radius => solid(c.fill),
        Shape::Mesh(mesh) if mesh.texture_id == TextureId::default() => {
            if !mesh.calc_bounds().contains(at) {
                return None;
            }
            // The corner of it that is nearest has its tone.
            let near = |p: &eframe::egui::epaint::Vertex| p.pos.distance_sq(at);
            let vertex = (mesh.vertices.iter()).min_by(|a, b| near(a).total_cmp(&near(b)))?;
            solid(vertex.color)
        }
        Shape::Path(p) if p.closed && p.fill != Color32::TRANSPARENT => {
            (p.visual_bounding_rect().contains(at))
                .then(|| solid(p.fill))
                .flatten()
        }
        Shape::Vec(all) => all.iter().rev().find_map(|s| ground(s, at)),
        _ => None,
    }
}

/// `color` as it is readable on `under`: a plain light turns to the metal's `ink`, a coloured one to a darker tone of it.
fn readable(color: Color32, under: Color32, ink: Color32) -> Option<Color32> {
    let [r, g, b, a] = color.to_srgba_unmultiplied();
    let full = Color32::from_rgb(r, g, b);
    let (on, of) = (luma(under.into()), luma(full.into()));
    if on < 0.42 || on - of > APART {
        return None;
    }
    let plain = r.max(g).max(b) - r.min(g).min(b) < 60 && of > 0.6;
    let to = match plain {
        true => ink,
        false => crate::ui::widgets::gear::mix(full, Color32::BLACK, 0.45),
    };
    Some(to.gamma_multiply(f32::from(a) / 255.0))
}

/// Where a sign or a text stands and in what colour; `None` for what is neither.
fn sign(shape: &Shape) -> Option<(Pos2, Color32)> {
    match shape {
        Shape::Text(t) => {
            let rect: Rect = t.visual_bounding_rect();
            let written = t.override_text_color.unwrap_or_else(|| {
                let first = t.galley.job.sections.first().map(|s| s.format.color);
                match first {
                    Some(c) if c != Color32::PLACEHOLDER => c,
                    _ => t.fallback_color,
                }
            });
            rect.is_positive().then_some((rect.center(), written))
        }
        // A line drawn as strongly as a sign is; the fine lights and shadows of edges are left alone.
        Shape::LineSegment { points, stroke } if stroke.color.a() >= 90 => {
            Some((points[0].lerp(points[1], 0.5), stroke.color))
        }
        Shape::Path(p) => match p.stroke.color {
            eframe::egui::epaint::ColorMode::Solid(c) if c.a() >= 90 && p.stroke.width > 0.0 => {
                Some((p.visual_bounding_rect().center(), c))
            }
            _ if p.closed && p.fill.a() >= 90 => Some((p.visual_bounding_rect().center(), p.fill)),
            _ => None,
        },
        _ => None,
    }
}

fn paint(shape: &mut Shape, color: Color32) {
    match shape {
        Shape::Text(t) => t.override_text_color = Some(color),
        Shape::LineSegment { stroke, .. } => stroke.color = color,
        Shape::Path(p) => {
            if p.fill.a() >= 90 {
                p.fill = color;
            }
            p.stroke.color = eframe::egui::epaint::ColorMode::Solid(color);
        }
        _ => {}
    }
}

/// Goes over everything drawn in this frame.
pub(crate) fn pass(ctx: &Context, theme: &Theme) {
    let light = |t: &Theme| t.skin.filter(|s| s.is_light());
    let Some(skin) = light(theme).or_else(|| light(theme.bars())) else {
        return;
    };
    let ink = skin.ink.to_color32();
    let layers: Vec<_> = ctx.memory(|m| m.layer_ids().collect());
    ctx.graphics_mut(|g| {
        for layer in layers {
            let Some(list) = g.get_mut(layer) else {
                continue;
            };
            let n = list.next_idx().0;
            for i in 0..n {
                let mut found = None;
                list.mutate_shape(ShapeIdx(i), |s| {
                    found = sign(&s.shape).filter(|(at, _)| s.clip_rect.contains(*at));
                });
                let Some((at, color)) = found else {
                    continue;
                };
                // Dark already: nothing to do.
                let [r, g, b, _] = color.to_srgba_unmultiplied();
                if luma(Color32::from_rgb(r, g, b).into()) < 0.3 {
                    continue;
                }
                let mut under = None;
                for k in (i.saturating_sub(DEEP)..i).rev() {
                    list.mutate_shape(ShapeIdx(k), |s| {
                        if s.clip_rect.contains(at) {
                            under = ground(&s.shape, at);
                        }
                    });
                    if under.is_some() {
                        break;
                    }
                }
                if let Some(to) = under.and_then(|under| readable(color, under, ink)) {
                    list.mutate_shape(ShapeIdx(i), |s| paint(&mut s.shape, to));
                }
            }
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn light_signs_turn_dark_on_light_metal_only() {
        let ink = Color32::from_rgb(0x24, 0x26, 0x2a);
        let light = Color32::from_rgb(0xe6, 0xe8, 0xec);
        let (glass, metal) = (Color32::from_gray(0x20), Color32::from_gray(0xb4));
        assert_eq!(readable(light, glass, ink), None);
        assert_eq!(readable(light, metal, ink), Some(ink));
        assert_eq!(readable(ink, metal, ink), None);
        // A coloured one keeps its hue.
        let green = readable(Color32::from_rgb(0x4f, 0xbf, 0x95), metal, ink).unwrap();
        assert!(green.g() > green.r() && green.g() > green.b(), "{green:?}");
    }
}
