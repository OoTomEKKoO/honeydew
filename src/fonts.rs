//! The app's fonts: Open Sans SemiCondensed SemiBold, and three more to choose from ([`NAMES`]). They are committed and embedded at build
//! time; if the first is removed, egui's built-in fonts are used. See `assets/fonts/README.md`.
//!
//! Line height H = ascent − descent at the pixel size, which equals the pixel size exactly (scale = px/(2189 + 600)),
//! and the baseline is T + 0.7849·px. epaint scales a font so that its em (2048 units) is the `FontId` size, which
//! made every text 2789/2048 ≈ 1.36× too big. `FontTweak` maps the em back so that a `FontId` of `px` has
//! ascent − descent = `px`; ascent, descent, row height, glyphs and advances all follow it.

use eframe::egui;

/// What the user can have the app written in, by the number the setting keeps. All are of about the same width, so that
/// every label fits as it does in the first.
pub const NAMES: [&str; 4] = ["Standard", "Studio", "Digital", "Tech"];

/// A font's file and its measures in font units: the em, ascent, descent and the height of its capitals.
#[cfg(has_app_font)]
struct Face {
    file: &'static [u8],
    em: f32,
    ascent: f32,
    descent: f32,
    cap: f32,
    /// How high its capitals are written beside the first font's: a wide one smaller, so that labels fit.
    size: f32,
}

#[cfg(has_app_font)]
const FACES: [Face; 4] = [
    Face {
        file: include_bytes!("../assets/fonts/OpenSans_SemiCondensed-SemiBold.ttf"),
        em: 2048.0,
        ascent: 2189.0,
        descent: 600.0,
        cap: 1462.0,
        size: 1.0,
    },
    Face {
        file: include_bytes!("../assets/fonts/BarlowSemiCondensed-SemiBold.ttf"),
        em: 1000.0,
        ascent: 1000.0,
        descent: 200.0,
        cap: 700.0,
        size: 1.0,
    },
    Face {
        file: include_bytes!("../assets/fonts/ChakraPetch-SemiBold.ttf"),
        em: 1000.0,
        ascent: 992.0,
        descent: 308.0,
        cap: 700.0,
        size: 0.88,
    },
    Face {
        file: include_bytes!("../assets/fonts/Rajdhani-Bold.ttf"),
        em: 1000.0,
        ascent: 930.0,
        descent: 346.0,
        cap: 643.0,
        size: 0.96,
    },
];

#[cfg(has_app_font)]
impl Face {
    /// The capitals as tall as the first font's times `size`, and their middle as far from the line's middle.
    fn tweak(&self) -> egui::FontTweak {
        let first = &FACES[0];
        let line = first.ascent + first.descent;
        let scale = self.size * first.cap / line * self.em / self.cap;
        // Where the capitals' middle lies under the line's middle, in lines: as the first has it, and as this one would.
        let middle = |f: &Face, k: f32| k / f.em * (0.5 * (f.ascent - f.descent - f.cap));
        let off = middle(first, first.em / line) - middle(self, scale);
        egui::FontTweak {
            scale,
            y_offset_factor: off / scale,
            ..Default::default()
        }
    }
}

/// The family that writes in the `n`th of [`NAMES`], whatever the app is written in: the picker's own words.
pub fn family(ctx: &egui::Context, n: usize) -> egui::FontFamily {
    let family = egui::FontFamily::Name(NAMES[n.min(NAMES.len() - 1)].into());
    let there = ctx.fonts(|f| f.families().contains(&family));
    match there {
        true => family,
        false => egui::FontFamily::Proportional,
    }
}

/// Has the app written in the `n`th of [`NAMES`] from the next frame on; nothing where it is already.
pub fn apply(ctx: &egui::Context, n: u8) {
    let key = egui::Id::new("app font");
    if ctx.data(|d| d.get_temp::<u8>(key)).unwrap_or(0) != n {
        install_as(ctx, n);
        ctx.data_mut(|d| d.insert_temp(key, n));
        ctx.request_repaint();
    }
}

/// Makes the app font the first `Proportional` font, and draws every `Proportional` font at the app font's em.
pub fn install(ctx: &egui::Context) {
    install_as(ctx, 0);
}

#[cfg(has_app_font)]
fn install_as(ctx: &egui::Context, first: u8) {
    use std::sync::Arc;

    /// The em is 2048 units, ascent − descent (hhea 2189, −600) is 2789.
    const SCALE: f32 = 2048.0 / 2789.0;

    let mut fonts = egui::FontDefinitions::default();
    // egui's fallbacks (Ubuntu-Light for √ and arrows, the emoji fonts) at the same em, keeping their own tweaks.
    let fallbacks = fonts.families[&egui::FontFamily::Proportional].clone();
    for name in &fallbacks {
        if let Some(data) = fonts.font_data.get_mut(name) {
            Arc::make_mut(data).tweak.scale *= SCALE;
        }
    }
    for (n, face) in FACES.iter().enumerate() {
        let tweak = match n {
            0 => egui::FontTweak {
                scale: SCALE,
                ..Default::default()
            },
            _ => face.tweak(),
        };
        let data = egui::FontData::from_static(face.file).tweak(tweak);
        fonts.font_data.insert(NAMES[n].to_owned(), Arc::new(data));
    }
    // What a font does not have, the first one has; then egui's.
    let chain = |n: usize| -> Vec<String> {
        let mut names = vec![NAMES[n].to_owned()];
        if n != 0 {
            names.push(NAMES[0].to_owned());
        }
        names.extend(fallbacks.iter().cloned());
        names
    };
    for (n, name) in NAMES.into_iter().enumerate() {
        let family = egui::FontFamily::Name(name.into());
        fonts.families.insert(family, chain(n));
    }
    let first = usize::from(first).min(NAMES.len() - 1);
    (fonts.families).insert(egui::FontFamily::Proportional, chain(first));
    ctx.set_fonts(fonts);
}

/// No app font available: keep egui's defaults.
#[cfg(not(has_app_font))]
fn install_as(_ctx: &egui::Context, _first: u8) {}

#[cfg(all(test, has_app_font))]
mod tests {
    use eframe::egui::{
        self, Align2, Color32, Context, FontId, Rect, TextureId, epaint::Primitive, pos2, vec2,
    };

    /// A context with the app font at `ppp`; `f` runs inside a frame (the second: the first loads the fonts).
    fn with_fonts<R>(ppp: f32, mut f: impl FnMut(&Context) -> R) -> (Context, egui::FullOutput, R) {
        let ctx = Context::default();
        super::install(&ctx);
        let mut raw = egui::RawInput {
            screen_rect: Some(Rect::from_min_size(pos2(0.0, 0.0), vec2(200.0, 100.0))),
            ..Default::default()
        };
        raw.viewports
            .entry(egui::ViewportId::ROOT)
            .or_default()
            .native_pixels_per_point = Some(ppp);
        let _ = ctx.run(raw.clone(), |_| {});
        let mut r = None;
        let out = ctx.run(raw, |ctx| r = Some(f(ctx)));
        (ctx, out, r.unwrap())
    }

    #[test]
    fn every_font_is_written_as_wide_and_as_high_as_the_first() {
        let ctx = Context::default();
        super::install(&ctx);
        let texts = ["SAVE AS", "Wavetable Osc", "120.0 BPM", "-12.4 dB"];
        let sizes: Vec<_> = (0..super::NAMES.len() as u8)
            .map(|n| {
                super::apply(&ctx, n);
                let _ = ctx.run(egui::RawInput::default(), |_| {});
                let _ = ctx.run(egui::RawInput::default(), |_| {});
                let font = FontId::proportional(50.0);
                ctx.fonts_mut(|f| {
                    texts.map(|t| {
                        let g = f.layout_no_wrap(t.into(), font.clone(), Color32::WHITE);
                        let glyph = g.rows[0].glyphs[0];
                        // Its first capital: how high it is, and where its middle lies under the line's.
                        let ink = glyph.uv_rect;
                        let top = glyph.pos.y + ink.offset.y;
                        (
                            g.size().x,
                            ink.size.y,
                            top + 0.5 * ink.size.y - 0.5 * g.size().y,
                        )
                    })
                })
            })
            .collect();
        for (n, font) in sizes.iter().enumerate() {
            for (i, (now, first)) in font.iter().zip(&sizes[0]).enumerate() {
                let (name, high) = (super::NAMES[n], super::FACES[n].size);
                assert!(
                    now.0 < 1.08 * first.0,
                    "{name}: {} is {} wide",
                    texts[i],
                    now.0
                );
                if i != 3 {
                    assert!(
                        (now.1 - high * first.1).abs() <= 2.0,
                        "{name}: {now:?} {first:?}"
                    );
                    assert!((now.2 - first.2).abs() <= 1.5, "{name}: {now:?} {first:?}");
                }
            }
        }
    }

    #[test]
    fn a_font_size_is_its_line_height() {
        // H = ascent − descent at the pixel size equals the pixel size.
        for ppp in [1.0f32, 2.0] {
            for px in [8.0f32, 13.0, 21.0, 50.0, 85.0] {
                let font = FontId::proportional(px / ppp);
                let (_, _, (h, row)) = with_fonts(ppp, |ctx| {
                    ctx.fonts_mut(|f| {
                        let g = f.layout_no_wrap("Hg".into(), font.clone(), Color32::WHITE);
                        (g.size().y, f.row_height(&font))
                    })
                });
                assert_eq!(h * ppp, px, "galley at {px} px, ppp {ppp}");
                assert!(
                    (row * ppp - px).abs() <= 1.0 / 16.0,
                    "row height {row} at {px} px"
                );
            }
        }
    }

    /// The width and first glyph's ink box size of `text` at `size` points, in a context with the app font or not.
    fn glyph_box(app_font: bool, text: &str, size: f32) -> (f32, egui::Vec2) {
        let ctx = Context::default();
        if app_font {
            super::install(&ctx);
        }
        let _ = ctx.run(egui::RawInput::default(), |_| {});
        let mut out = None;
        let _ = ctx.run(egui::RawInput::default(), |ctx| {
            let g = ctx.fonts_mut(|f| {
                f.layout_no_wrap(text.into(), FontId::proportional(size), Color32::WHITE)
            });
            out = Some((g.size().x, g.rows[0].glyphs[0].uv_rect.size));
        });
        out.unwrap()
    }

    #[test]
    fn fallback_glyphs_are_drawn_at_the_app_fonts_em() {
        // `→` and `😀` are not in the app font: egui's fallbacks (Ubuntu-Light, NotoEmoji) draw them at the same
        // em as the app font, 2048/2789 of the size, with their own tweaks kept.
        let scale = 2048.0 / 2789.0;
        for c in ["→", "😀"] {
            assert_eq!(
                glyph_box(true, c, 50.0),
                glyph_box(false, c, 50.0 * scale),
                "{c}"
            );
        }
    }

    /// The device-pixel rows holding ink of `text` at `px` pixels, drawn centred in an `row_px` tall row (the
    /// glyph quads rasterised from the font atlas, nearest texel: glyphs sit on whole pixels).
    fn ink_rows(ppp: f32, text: &str, px: f32, row_px: f32) -> (usize, usize) {
        let row = Rect::from_min_size(pos2(0.0, 0.0), vec2(200.0, row_px / ppp));
        let (ctx, out, ()) = with_fonts(ppp, |ctx| {
            let painter = ctx.layer_painter(egui::LayerId::background());
            let font = FontId::proportional(px / ppp);
            painter.text(
                row.center(),
                Align2::CENTER_CENTER,
                text,
                font,
                Color32::WHITE,
            );
        });
        let atlas = ctx.fonts(|f| f.image());
        let mut rows = Vec::new();
        for prim in ctx.tessellate(out.shapes, ppp) {
            let Primitive::Mesh(mesh) = prim.primitive else {
                continue;
            };
            assert_eq!(mesh.texture_id, TextureId::default());
            for q in mesh.vertices.as_chunks::<4>().0 {
                let (a, b) = ((q[0].pos * ppp).round(), (q[3].pos * ppp).round());
                let (ua, ub) = (q[0].uv, q[3].uv);
                for y in a.y as usize..b.y as usize {
                    for x in a.x as usize..b.x as usize {
                        let fx = (x as f32 + 0.5 - a.x) / (b.x - a.x);
                        let fy = (y as f32 + 0.5 - a.y) / (b.y - a.y);
                        let tx = ((ua.x + fx * (ub.x - ua.x)) * atlas.size[0] as f32) as usize;
                        let ty = ((ua.y + fy * (ub.y - ua.y)) * atlas.size[1] as f32) as usize;
                        if atlas.pixels[ty * atlas.size[0] + tx].a() > 0 {
                            rows.push(y);
                        }
                    }
                }
            }
        }
        (*rows.iter().min().unwrap(), *rows.iter().max().unwrap())
    }

    #[test]
    fn the_worked_example_puts_h_on_rows_27_to_53() {
        // U = 80, 10 pt = 50 px centred in an 80 px row: T = 15, baseline 54.243,
        // "H" ink rows 27–53.
        for ppp in [1.0f32, 2.0] {
            assert_eq!(ink_rows(ppp, "H", 50.0, 80.0), (27, 53), "ppp {ppp}");
        }
    }
}
