//! Draws egui's meshes on the CPU for the picture tests (`src/ui/snapshot.rs` in the app, test-only).
//!
//! A crate of its own only so that the dev profile can optimise it (`[profile.dev.package.honeydew-preview]`): a screen
//! is millions of pixels, and unoptimised they were most of the time the whole test suite took. The checks of a dev
//! build (overflow, debug assertions) stay on.

use egui::epaint::{Mesh, Vertex};
use egui::{ColorImage, Pos2, Rect, pos2};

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

fn sample(tex: &ColorImage, uv: Pos2) -> [f32; 4] {
    let (w, h) = (tex.size[0] as f32, tex.size[1] as f32);
    let (x, y) = (uv.x * w - 0.5, uv.y * h - 0.5);
    let (x0, y0) = (x.floor(), y.floor());
    let (fx, fy) = (x - x0, y - y0);
    // A tile repeats (the metal's grain); the font atlas is never read past its edge.
    let tiled = tex.size == [128, 128] || tex.size[0] <= 32;
    let at = |xi: f32, yi: f32| {
        let (xi, yi) = match tiled {
            true => (xi.rem_euclid(w), yi.rem_euclid(h)),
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
    for y in (min.y.floor() as usize)..(max.y.ceil() as usize).min(height) {
        for x in (min.x.floor() as usize)..(max.x.ceil() as usize).min(width) {
            // A hair off the middle, so that a pixel on the seam of two triangles is in one of them, as on a GPU.
            let c = pos2(x as f32 + 0.5013, y as f32 + 0.5007);
            if c.x < clip.min.x || c.x >= clip.max.x || c.y < clip.min.y || c.y >= clip.max.y {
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
                *dst = (src + f32::from(*dst) * keep).round().clamp(0.0, 255.0) as u8;
            }
        }
    }
}
