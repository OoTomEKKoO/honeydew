//! Draws egui's meshes on the CPU for the picture tests (`src/ui/snapshot.rs` in the app, test-only).
//!
//! A crate of its own only so that the dev profile can optimise it (`[profile.dev.package.honeydew-preview]`): a screen
//! is millions of pixels, and unoptimised they were most of the time the whole test suite took. The checks of a dev
//! build (overflow, debug assertions) stay on.

use egui::epaint::{Mesh, Vertex};
use egui::{ColorImage, Pos2, Rect, pos2};

/// The pixels of `row` the triangle `p` can reach, a pixel more on each side: where its edges cross the row. The test of
/// each pixel still decides; this only saves asking the far ones (a long thin triangle's box is nearly all misses).
fn span(p: &[Pos2; 3], row: f32, min: f32, max: f32, width: usize) -> std::ops::Range<usize> {
    let (mut lo, mut hi) = (f32::MAX, f32::MIN);
    for (a, b) in [(p[0], p[1]), (p[1], p[2]), (p[2], p[0])] {
        let (top, bottom) = (a.y.min(b.y), a.y.max(b.y));
        if bottom < row - 1.0 || top > row + 1.0 {
            continue;
        }
        if bottom - top < 2.0 {
            // Nearly level: the whole edge.
            lo = lo.min(a.x.min(b.x));
            hi = hi.max(a.x.max(b.x));
            continue;
        }
        let x = a.x + (row - a.y) / (b.y - a.y) * (b.x - a.x);
        // How far the edge moves in a hundredth of a pixel covers what rounding can do.
        let slack = ((b.x - a.x) / (b.y - a.y)).abs() * 0.01;
        lo = lo.min(x - slack);
        hi = hi.max(x + slack);
    }
    let from = (lo - 2.0).max(min.floor()).max(0.0) as usize;
    let to = (hi + 2.0).min(max.ceil()).max(0.0) as usize;
    from..to.min(width)
}

/// Draws `mesh` on `px`, straight RGBA bytes of a `size` picture (premultiplied alpha, blended in gamma space like egui's
/// own backends).
pub fn mesh(px: &mut [u8], size: [usize; 2], mesh: &Mesh, clip: Rect, ppp: f32, tex: &ColorImage) {
    for tri in mesh.indices.chunks_exact(3) {
        let v = [
            mesh.vertices[tri[0] as usize],
            mesh.vertices[tri[1] as usize],
            mesh.vertices[tri[2] as usize],
        ];
        triangle(px, size, &v, clip, ppp, tex);
    }
}

/// `v.floor()`, `v.rem_euclid(size)` and `v.round().clamp(0.0, 255.0) as u8`, the same results for every value a picture
/// has, without the calls into the maths library that a build for any processor makes of them.
fn floor(v: f32) -> f32 {
    let whole = v as i32 as f32;
    if whole > v { whole - 1.0 } else { whole }
}

fn wrap(v: f32, size: f32) -> f32 {
    if (0.0..size).contains(&v) {
        v
    } else {
        v.rem_euclid(size)
    }
}

fn byte(v: f32) -> u8 {
    let v = v.clamp(0.0, 255.0);
    let whole = v as i32;
    (whole + i32::from(v - whole as f32 >= 0.5)) as u8
}

fn sample(tex: &ColorImage, uv: Pos2) -> [f32; 4] {
    let (w, h) = (tex.size[0] as f32, tex.size[1] as f32);
    let (x, y) = (uv.x * w - 0.5, uv.y * h - 0.5);
    let (x0, y0) = (floor(x), floor(y));
    let (fx, fy) = (x - x0, y - y0);
    // A tile repeats (the metal's grain); the font atlas is never read past its edge.
    let tiled = tex.size == [128, 128] || tex.size[0] <= 32;
    let at = |xi: f32, yi: f32| {
        let (xi, yi) = match tiled {
            true => (wrap(xi, w), wrap(yi, h)),
            false => (xi, yi),
        };
        let xi = (xi.max(0.0) as usize).min(tex.size[0] - 1);
        let yi = (yi.max(0.0) as usize).min(tex.size[1] - 1);
        tex.pixels[yi * tex.size[0] + xi].to_array().map(f32::from)
    };
    let (a, b, c, d) = (
        at(x0, y0),
        at(x0 + 1.0, y0),
        at(x0, y0 + 1.0),
        at(x0 + 1.0, y0 + 1.0),
    );
    std::array::from_fn(|i| {
        let top = a[i] * (1.0 - fx) + b[i] * fx;
        let bottom = c[i] * (1.0 - fx) + d[i] * fx;
        top * (1.0 - fy) + bottom * fy
    })
}

fn triangle(
    px: &mut [u8],
    [width, height]: [usize; 2],
    v: &[Vertex; 3],
    clip: Rect,
    ppp: f32,
    tex: &ColorImage,
) {
    let p = v.map(|v| v.pos * ppp);
    let clip = Rect::from_min_max(clip.min * ppp, clip.max * ppp);
    let area = (p[1].x - p[0].x) * (p[2].y - p[0].y) - (p[1].y - p[0].y) * (p[2].x - p[0].x);
    if area.abs() < 1e-6 {
        return;
    }
    let min = pos2(
        p.iter()
            .map(|p| p.x)
            .fold(f32::MAX, f32::min)
            .max(clip.min.x)
            .max(0.0),
        p.iter()
            .map(|p| p.y)
            .fold(f32::MAX, f32::min)
            .max(clip.min.y)
            .max(0.0),
    );
    let max = pos2(
        p.iter()
            .map(|p| p.x)
            .fold(f32::MIN, f32::max)
            .min(clip.max.x)
            .min(width as f32),
        p.iter()
            .map(|p| p.y)
            .fold(f32::MIN, f32::max)
            .min(clip.max.y)
            .min(height as f32),
    );
    // Nothing to see: a colour of all zeros leaves every pixel as it is.
    if v.iter().all(|v| v.color.to_array() == [0; 4]) {
        return;
    }
    for y in (min.y.floor() as usize)..(max.y.ceil() as usize).min(height) {
        let row = y as f32 + 0.5007;
        if row < clip.min.y || row >= clip.max.y {
            continue;
        }
        for x in span(&p, row, min.x, max.x, width) {
            // A hair off the middle, so that a pixel on the seam of two triangles is in one of them, as on a GPU.
            let c = pos2(x as f32 + 0.5013, row);
            if c.x < clip.min.x || c.x >= clip.max.x {
                continue;
            }
            let edge =
                |a: Pos2, b: Pos2| ((b.x - a.x) * (c.y - a.y) - (b.y - a.y) * (c.x - a.x)) / area;
            let w = [edge(p[1], p[2]), edge(p[2], p[0]), edge(p[0], p[1])];
            if w.iter().any(|w| *w < 0.0) {
                continue;
            }
            let uv = pos2(
                w[0] * v[0].uv.x + w[1] * v[1].uv.x + w[2] * v[2].uv.x,
                w[0] * v[0].uv.y + w[1] * v[1].uv.y + w[2] * v[2].uv.y,
            );
            let t = sample(tex, uv);
            let col: [f32; 4] = std::array::from_fn(|i| {
                (0..3)
                    .map(|k| w[k] * f32::from(v[k].color.to_array()[i]))
                    .sum()
            });
            let src: [f32; 4] = std::array::from_fn(|i| t[i] * col[i] / 255.0);
            let o = (y * width + x) * 4;
            let keep = 1.0 - src[3] / 255.0;
            for (dst, src) in px[o..o + 3].iter_mut().zip(src) {
                *dst = byte(src + f32::from(*dst) * keep);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui::{Color32, vec2};

    /// Every pixel a triangle covers is within the span of its row, for triangles of all sizes and slants.
    #[test]
    fn a_rows_span_holds_every_pixel_of_the_triangle() {
        let mut seed = 7u32;
        let mut next = |n: f32| {
            seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            (seed >> 8) as f32 / 16_777_216.0 * n
        };
        for i in 0..20_000 {
            let base = pos2(next(60.0), next(60.0));
            let size = [2.0, 12.0, 60.0][i % 3];
            let p = [(); 3]
                .map(|()| base + vec2(next(size), next(if i % 5 == 0 { 0.8 } else { size })));
            let area =
                (p[1].x - p[0].x) * (p[2].y - p[0].y) - (p[1].y - p[0].y) * (p[2].x - p[0].x);
            if area.abs() < 1e-6 {
                continue;
            }
            let min = p.iter().map(|p| p.x).fold(f32::MAX, f32::min);
            let max = p.iter().map(|p| p.x).fold(f32::MIN, f32::max);
            for y in 0..128 {
                let row = y as f32 + 0.5007;
                let span = span(&p, row, min, max, 128);
                for x in 0..128 {
                    let c = pos2(x as f32 + 0.5013, row);
                    let edge = |a: Pos2, b: Pos2| {
                        ((b.x - a.x) * (c.y - a.y) - (b.y - a.y) * (c.x - a.x)) / area
                    };
                    let inside = [edge(p[1], p[2]), edge(p[2], p[0]), edge(p[0], p[1])]
                        .iter()
                        .all(|w| *w >= 0.0);
                    assert!(!inside || span.contains(&x), "{p:?} at {x}, {y}: {span:?}");
                }
            }
        }
    }

    #[test]
    fn the_quick_maths_is_the_librarys() {
        for i in -40_000..80_000 {
            let near = i as f32 / 128.0;
            for v in [near, near.next_up(), near.next_down()] {
                assert_eq!(floor(v), v.floor(), "{v}");
                assert_eq!(wrap(v, 128.0), v.rem_euclid(128.0), "{v}");
                assert_eq!(byte(v), v.round().clamp(0.0, 255.0) as u8, "{v}");
            }
        }
    }

    /// A white square lands on its pixels and nowhere else, and one without any colour changes nothing.
    #[test]
    fn a_square_covers_its_pixels() {
        let tex = ColorImage::filled([1, 1], Color32::WHITE);
        let rect = Rect::from_min_max(pos2(2.0, 3.0), pos2(6.0, 5.0));
        for (color, white) in [(Color32::WHITE, 8), (Color32::TRANSPARENT, 0)] {
            let mut square = Mesh::default();
            square.add_colored_rect(rect, color);
            let mut px = vec![0; 10 * 10 * 4];
            mesh(&mut px, [10, 10], &square, Rect::EVERYTHING, 1.0, &tex);
            assert_eq!(px.chunks(4).filter(|p| p[..3] == [255; 3]).count(), white);
            assert_eq!(px.chunks(4).filter(|p| p[..3] != [0; 3]).count(), white);
        }
    }
}
