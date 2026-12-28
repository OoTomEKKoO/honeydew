//! What stands on a solid theme's light metal is dark, and what stands in its windows is light. The app draws everything in
//! the windows' light; once a frame this looks at what lies under every text and sign and turns those dark that would not
//! be readable there. A theme of dark metal needs none of it.

use eframe::egui::epaint::Vertex;
use eframe::egui::{Color32, Context, Pos2, Rect, Shape, TextureId, layers::ShapeIdx};

use crate::theme::{Theme, look::luma};

/// The least two tones lie apart, in luma, to be read one on the other.
const APART: f32 = 0.27;

/// From this alpha on a part of an icon is of it.
const FAINT: u8 = 24;

thread_local! {
    /// Whether the theme painted now has light metal anywhere ([`on_light`]).
    static LIGHT: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// The skin of the light metal in `theme`: its own or its bars'.
fn light_skin(theme: &Theme) -> Option<crate::theme::look::Skin> {
    let light = |t: &Theme| t.skin.filter(|s| s.is_light());
    light(theme).or_else(|| light(theme.bars()))
}

/// Says once a frame which theme is painted.
pub(crate) fn begin(theme: &Theme) {
    LIGHT.with(|l| l.set(light_skin(theme).is_some()));
}

/// Whether what is drawn now may stand on light metal: a sign of several parts is then added as one [`Shape::Vec`], which
/// turns dark as a whole.
pub(crate) fn on_light() -> bool {
    LIGHT.with(|l| l.get())
}

/// Something drawn that hides what is under it: seen in `rect`, of the tones `ends` at its
/// top and its bottom.
struct Ground {
    rect: Rect,
    y: [f32; 2],
    ends: [Color32; 2],
}

impl Ground {
    /// Its tone at `y`.
    fn tone(&self, y: f32) -> Color32 {
        let [top, bottom] = self.y;
        let t = (y - top) / (bottom - top).max(1.0);
        crate::ui::widgets::gear::mix(self.ends[0], self.ends[1], t.clamp(0.0, 1.0))
    }
}

/// Adds what of `shape`, seen in `clip`, hides what is under it.
fn grounds(shape: &Shape, clip: Rect, out: &mut Vec<Ground>) {
    let solid = |c: Color32| c.a() > 200;
    let mut add = |rect: Rect, ends: [Color32; 2]| {
        let seen = rect.intersect(clip);
        if seen.is_positive() && ends.into_iter().all(solid) {
            let y = [rect.top(), rect.bottom()];
            out.push(Ground {
                rect: seen,
                y,
                ends,
            });
        }
    };
    match shape {
        Shape::Rect(r) if r.blur_width == 0.0 => add(r.rect, [r.fill; 2]),
        Shape::Circle(c) => add(c.visual_bounding_rect(), [c.fill; 2]),
        // The metal and the glass: one tone at the top, one at the bottom.
        Shape::Mesh(mesh) if mesh.texture_id == TextureId::default() => {
            let by_y = |a: &&Vertex, b: &&Vertex| a.pos.y.total_cmp(&b.pos.y);
            let all = &mesh.vertices;
            if let (Some(up), Some(low)) = (all.iter().min_by(by_y), all.iter().max_by(by_y)) {
                add(mesh.calc_bounds(), [up.color, low.color]);
            }
        }
        Shape::Path(p) if p.closed => add(p.visual_bounding_rect(), [p.fill; 2]),
        // The dots of a sign are no ground for its lines.
        Shape::Vec(all) => (all.iter())
            .filter(|s| !matches!(s, Shape::Circle(_)))
            .for_each(|s| grounds(s, clip, out)),
        _ => {}
    }
}

/// `color` as it is readable on `under`: a plain light turns to the metal's `ink`, a coloured one to a darker tone of it.
fn readable(color: Color32, under: Color32, ink: Color32) -> Option<Color32> {
    let [r, g, b, a] = color.to_srgba_unmultiplied();
    let full = Color32::from_rgb(r, g, b);
    let (on, of) = (luma(under.into()), luma(full.into()));
    let coloured = r.max(g).max(b) - r.min(g).min(b) >= 60;
    // On a really light tone a colour needs more than a grey to be read as well.
    let apart = match coloured && on > 0.7 {
        true => 1.45 * APART,
        false => APART,
    };
    if on < 0.42 || on - of > apart {
        return None;
    }
    let plain = !coloured && of > 0.6;
    let to = match plain {
        true => ink,
        false => crate::ui::widgets::gear::mix(full, Color32::BLACK, 0.45),
    };
    // On a middle tone it may well be plainer as it is.
    ((luma(to.into()) - on).abs() > (of - on).abs())
        .then(|| to.gamma_multiply(f32::from(a) / 255.0))
}

/// Nothing but white, let through in part.
fn is_shine(c: Color32) -> bool {
    c.r() == c.a() && c.g() == c.a() && c.b() == c.a()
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
        // So is the pure white of a light that lies on an edge.
        Shape::LineSegment { points, stroke }
            if stroke.color.a() >= 90 && !(stroke.color.a() < 255 && is_shine(stroke.color)) =>
        {
            Some((points[0].lerp(points[1], 0.5), stroke.color))
        }
        Shape::Path(p) => match p.stroke.color {
            eframe::egui::epaint::ColorMode::Solid(c) if c.a() >= 90 && p.stroke.width > 0.0 => {
                Some((p.visual_bounding_rect().center(), c))
            }
            _ if p.closed && p.fill.a() >= 90 => Some((p.visual_bounding_rect().center(), p.fill)),
            _ => None,
        },
        // An icon ([`on_light`]): the place of all of it, the colour of its first part. Also a faint one (a key that
        // is off): a sign is never a mere light.
        Shape::Vec(parts) => {
            let color = parts.iter().find_map(|p| match p {
                Shape::Rect(r) if r.fill.a() >= FAINT => Some(r.fill),
                Shape::Rect(r) if r.stroke.width > 0.0 => Some(r.stroke.color),
                Shape::Circle(c) if c.fill.a() >= FAINT => Some(c.fill),
                Shape::Circle(c) if c.stroke.width > 0.0 => Some(c.stroke.color),
                Shape::Path(p) if p.closed && p.fill.a() >= FAINT => Some(p.fill),
                Shape::Path(p) if p.stroke.width > 0.0 => match p.stroke.color {
                    eframe::egui::epaint::ColorMode::Solid(c) if c.a() >= FAINT => Some(c),
                    _ => None,
                },
                p => sign(p).map(|(_, c)| c),
            })?;
            let rect = parts
                .iter()
                .fold(Rect::NOTHING, |r, p| r.union(p.visual_bounding_rect()));
            Some((rect.center(), color))
        }
        _ => None,
    }
}

fn paint(shape: &mut Shape, color: Color32) {
    match shape {
        Shape::Text(t) => t.override_text_color = Some(color),
        Shape::LineSegment { stroke, .. } => stroke.color = color,
        Shape::Path(p) => {
            if p.fill.a() >= FAINT {
                p.fill = color;
            }
            p.stroke.color = eframe::egui::epaint::ColorMode::Solid(color);
        }
        Shape::Rect(r) => {
            if r.fill.a() >= FAINT {
                r.fill = color;
            }
            r.stroke.color = color;
        }
        Shape::Circle(c) => {
            if c.fill.a() >= FAINT {
                c.fill = color;
            }
            c.stroke.color = color;
        }
        Shape::Vec(parts) => parts.iter_mut().for_each(|p| paint(p, color)),
        _ => {}
    }
}

/// Goes over everything drawn in this frame.
pub(crate) fn pass(ctx: &Context, theme: &Theme) {
    let Some(skin) = light_skin(theme) else {
        return;
    };
    let ink = skin.ink.to_color32();
    let layers: Vec<_> = ctx.memory(|m| m.layer_ids().collect());
    let mut under: Vec<Ground> = Vec::new();
    ctx.graphics_mut(|g| {
        for layer in layers {
            let Some(list) = g.get_mut(layer) else {
                continue;
            };
            under.clear();
            for i in 0..list.next_idx().0 {
                list.mutate_shape(ShapeIdx(i), |s| {
                    if let Some((at, color)) = sign(&s.shape)
                        && s.clip_rect.contains(at)
                        && let Some(on) = under.iter().rev().find(|g| g.rect.contains(at))
                        && let Some(to) = readable(color, on.tone(at.y), ink)
                    {
                        paint(&mut s.shape, to);
                    }
                    grounds(&s.shape, s.clip_rect, &mut under);
                });
            }
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A curve over a sound's bars stays as it is, whatever light runs through them.
    #[test]
    fn a_wire_is_no_sign() {
        use eframe::egui::{Stroke, pos2};
        let way = vec![pos2(0.0, 0.0), pos2(9.0, 5.0)];
        let plain = Shape::line(way.clone(), Stroke::new(2.0_f32, Color32::WHITE));
        assert!(sign(&plain).is_some());
        assert!(sign(&crate::ui::widgets::gear::wire(way, 2.0, Color32::WHITE)).is_none());
    }

    /// The round corner of a sign's line does not count as what the line stands on (the MSEG's sign was near black in its
    /// dark tab).
    #[test]
    fn a_signs_own_dots_are_no_ground() {
        let mut under = Vec::new();
        let all = Rect::EVERYTHING;
        let dot = Shape::circle_filled(Pos2::ZERO, 3.0, Color32::WHITE);
        grounds(&Shape::Vec(vec![dot.clone()]), all, &mut under);
        assert!(under.is_empty());
        grounds(&dot, all, &mut under);
        assert_eq!(under.len(), 1);
    }

    /// UNDO with nothing to undo, a menu with nothing in it: their faint signs turn dark as well.
    #[test]
    fn a_faint_icon_is_a_sign() {
        let faint = Color32::WHITE.gamma_multiply(0.3);
        let line = eframe::egui::Stroke::new(2.0_f32, faint);
        let way = vec![Pos2::ZERO, Pos2::new(9.0, 5.0)];
        let dot = Shape::circle_filled(Pos2::ZERO, 3.0, faint);
        for part in [Shape::line(way, line), dot] {
            assert!(sign(&Shape::Vec(vec![part])).is_some());
        }
    }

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
