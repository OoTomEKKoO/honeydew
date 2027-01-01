//! The metal's parts are worked out once and kept while they stand (owner, 1.1.: the processor while the Wavetable Osc is
//! seen). The rims, shades and plates of an open rack were most of what a frame costs, and hardly one of them changes from
//! one frame to the next: only what a knob shows does.

use std::cell::RefCell;
use std::collections::HashMap;
use std::sync::Arc;

use eframe::egui::{Mesh, Painter, Rect, Shape};

/// What a part is made of: which one it is, and all the numbers that go into it.
type Key = [u32; 15];

/// A part's meshes, one over the other.
type Part = Arc<[Arc<Mesh>]>;

#[derive(Default)]
struct Kept {
    /// What the last frame painted and what this one has so far: a part that one frame leaves out is dropped.
    last: HashMap<Key, Part>,
    now: HashMap<Key, Part>,
    /// The screen's corners they were made for ([`crate::corners`]).
    corners: Option<(Rect, [f32; 4])>,
}

thread_local! {
    static KEPT: RefCell<Kept> = RefCell::default();
}

/// More parts than this in one frame (a screen has some hundreds) begin anew: who paints without [`next_frame`] must not
/// fill the memory.
const MOST: usize = 4096;

/// A frame begins: what the last one did not paint goes.
pub fn next_frame() {
    KEPT.with_borrow_mut(|k| {
        k.last = std::mem::take(&mut k.now);
    });
}

/// Paints the part `what` of the numbers `of`, which are all that `make` goes by; made only if the last frame had none.
pub fn paint(painter: &Painter, what: u32, of: &[f32], make: impl FnOnce(&mut Vec<Mesh>)) {
    let mut key: Key = [0; 15];
    key[0] = what;
    debug_assert!(of.len() < key.len());
    for (to, v) in key[1..].iter_mut().zip(of) {
        *to = v.to_bits();
    }
    let found = KEPT.with_borrow_mut(|k| {
        let corners = crate::corners::rounded();
        if k.corners != corners || k.now.len() > MOST {
            *k = Kept {
                corners,
                ..Default::default()
            };
        }
        if let Some(part) = k.now.get(&key) {
            return Some(part.clone());
        }
        let part = k.last.remove(&key)?;
        k.now.insert(key, part.clone());
        Some(part)
    });
    let part = found.unwrap_or_else(|| {
        let mut made = Vec::new();
        make(&mut made);
        let part: Part = made.into_iter().map(Arc::new).collect();
        KEPT.with_borrow_mut(|k| k.now.insert(key, part.clone()));
        part
    });
    painter.extend(part.iter().map(|mesh| Shape::Mesh(mesh.clone())));
}

/// A rect's numbers.
pub fn of(r: Rect) -> [f32; 4] {
    [r.left(), r.top(), r.right(), r.bottom()]
}

/// A colour as a number, each its own.
pub fn ink(c: eframe::egui::Color32) -> f32 {
    f32::from_bits(u32::from_le_bytes(c.to_array()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui::offscreen::Offscreen;
    use crate::ui::widgets::gear;
    use eframe::egui::{Color32, pos2, vec2};

    /// Kept or made anew, the same is painted; another place, colour or theme is another part.
    #[test]
    fn what_is_kept_is_what_would_be_made() {
        let shot = |theme: u32, move_by: f32| {
            let mut rig = Offscreen::new();
            rig.theme_id = theme;
            let shapes = rig.frame(Vec::new(), &mut |ui, cx| {
                gear::set_look(cx.theme);
                let u = cx.m.u(1.0);
                let r = Rect::from_min_size(pos2(10.0 + move_by, 20.0), vec2(6.0 * u, 3.0 * u));
                let p = ui.painter();
                gear::slab(
                    p,
                    r,
                    0.3 * u,
                    Color32::from_gray(90),
                    Color32::from_gray(40),
                );
                gear::well(p, cx, r, 0.3 * u, 0.2 * u);
                gear::risen(p, cx, r, 0.3 * u);
                gear::milled(p, cx, (r, 0.3 * u), 0.1 * u);
                gear::knob_shadow(p, r.center(), 2.0 * u, 0.36, 1.0);
            });
            (shapes.into_iter())
                .filter_map(|s| match s.shape {
                    Shape::Mesh(m) => Some((m.vertices.clone(), m.indices.clone())),
                    _ => None,
                })
                .collect::<Vec<_>>()
        };
        let themes: Vec<u32> = crate::theme::builtin_themes()
            .iter()
            .map(|t| t.id)
            .collect();
        for theme in themes {
            KEPT.set(Kept::default());
            let new = shot(theme, 0.0);
            assert!(new.len() > 20);
            assert!(new == shot(theme, 0.0), "in the same frame");
            next_frame();
            assert!(new == shot(theme, 0.0), "in the next one");
            assert!(new != shot(theme, 1.0), "elsewhere");
            next_frame();
            next_frame();
            assert_eq!(KEPT.with_borrow(|k| k.last.len() + k.now.len()), 0);
        }
    }
}
