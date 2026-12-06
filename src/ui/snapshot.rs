//! Picture previews of real panels (test-only): runs a module card through the offscreen rig, rasterises what egui
//! painted on the CPU and writes a PNG, so the layout and look of a card can be judged without building an APK.
//!
//! The pictures show the real panel code (`panels::show`), not a copy with dummy values; only the card's frame and
//! header are drawn here (the rack draws those in `ui::rack`). Run with
//! `cargo test --lib snapshot -- --nocapture`; the PNGs go to `target/preview/` (or `$HONEYDEW_PREVIEW_DIR`).
//!
//! The look values of a card (size, colours) are the constants below, apart from the panel's own code.

use std::collections::HashMap;
use std::path::PathBuf;

use eframe::egui::{
    self, Color32, FullOutput, Rect, TextureId, epaint::Primitive, epaint::Vertex, pos2, vec2,
};

use crate::metrics::Metrics;
use crate::panels::{self, PanelState};
use crate::song::ModuleInstance;
use crate::ui::offscreen::Offscreen;

/// The size of the picture's background in U and the card's width in U (a phone is about 17 U wide).
const CARD_WIDTH_U: f32 = 17.0;
const MARGIN: f32 = 24.0;
/// Percent UI scale; 160 gives about the U of the owner's phone (about 50 px).
const UI_SCALE_PERCENT: u32 = 160;
/// The theme of the owner's phone (the arc knobs, "Graphite").
const THEME_ID: u32 = 9;
const BACKGROUND: Color32 = Color32::from_rgb(18, 19, 24);
const CARD: Color32 = Color32::from_rgb(38, 41, 50);
const HEADER: Color32 = Color32::from_rgb(236, 90, 40);
const CARD_RADIUS: f32 = 14.0;

/// A rasterised frame, straight RGBA bytes.
struct Canvas {
    w: usize,
    h: usize,
    px: Vec<u8>,
    textures: HashMap<TextureId, egui::ColorImage>,
}

impl Canvas {
    fn new(w: usize, h: usize) -> Self {
        let mut px = vec![255; w * h * 4];
        for p in px.chunks_exact_mut(4) {
            p[..3].copy_from_slice(&BACKGROUND.to_array()[..3]);
        }
        Self {
            w,
            h,
            px,
            textures: HashMap::new(),
        }
    }

    /// Applies the font atlas (and any other texture) updates of a frame.
    fn textures(&mut self, out: &FullOutput) {
        for (id, delta) in &out.textures_delta.set {
            let egui::ImageData::Color(img) = &delta.image;
            match delta.pos {
                None => {
                    self.textures.insert(*id, (**img).clone());
                }
                Some([x0, y0]) => {
                    if let Some(tex) = self.textures.get_mut(id) {
                        for y in 0..img.size[1] {
                            for x in 0..img.size[0] {
                                tex.pixels[(y0 + y) * tex.size[0] + x0 + x] =
                                    img.pixels[y * img.size[0] + x];
                            }
                        }
                    }
                }
            }
        }
    }

    fn sample(tex: &egui::ColorImage, uv: egui::Pos2) -> [f32; 4] {
        let (w, h) = (tex.size[0] as f32, tex.size[1] as f32);
        let (x, y) = (uv.x * w - 0.5, uv.y * h - 0.5);
        let (x0, y0) = (x.floor(), y.floor());
        let (fx, fy) = (x - x0, y - y0);
        let at = |xi: f32, yi: f32| {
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

    /// Draws every mesh of `shapes` (premultiplied alpha, blended in gamma space like egui's own backends).
    fn paint(&mut self, ctx: &egui::Context, out: FullOutput) {
        let ppp = out.pixels_per_point;
        for clipped in ctx.tessellate(out.shapes, ppp) {
            let Primitive::Mesh(mesh) = &clipped.primitive else {
                continue;
            };
            let Some(tex) = self.textures.get(&mesh.texture_id).cloned() else {
                continue;
            };
            let clip = clipped.clip_rect;
            for tri in mesh.indices.chunks_exact(3) {
                let v = [
                    mesh.vertices[tri[0] as usize],
                    mesh.vertices[tri[1] as usize],
                    mesh.vertices[tri[2] as usize],
                ];
                self.triangle(&v, clip, ppp, &tex);
            }
        }
    }

    fn triangle(&mut self, v: &[Vertex; 3], clip: Rect, ppp: f32, tex: &egui::ColorImage) {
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
                .min(self.w as f32),
            p.iter()
                .map(|p| p.y)
                .fold(f32::MIN, f32::max)
                .min(clip.max.y)
                .min(self.h as f32),
        );
        for y in (min.y.floor() as usize)..(max.y.ceil() as usize).min(self.h) {
            for x in (min.x.floor() as usize)..(max.x.ceil() as usize).min(self.w) {
                let c = pos2(x as f32 + 0.5, y as f32 + 0.5);
                if c.x < clip.min.x || c.x >= clip.max.x || c.y < clip.min.y || c.y >= clip.max.y {
                    continue;
                }
                let edge = |a: egui::Pos2, b: egui::Pos2| {
                    ((b.x - a.x) * (c.y - a.y) - (b.y - a.y) * (c.x - a.x)) / area
                };
                let w = [edge(p[1], p[2]), edge(p[2], p[0]), edge(p[0], p[1])];
                if w.iter().any(|w| *w < -1e-4) {
                    continue;
                }
                let uv = pos2(
                    w[0] * v[0].uv.x + w[1] * v[1].uv.x + w[2] * v[2].uv.x,
                    w[0] * v[0].uv.y + w[1] * v[1].uv.y + w[2] * v[2].uv.y,
                );
                let t = Self::sample(tex, uv);
                let col: [f32; 4] = std::array::from_fn(|i| {
                    (0..3)
                        .map(|k| w[k] * f32::from(v[k].color.to_array()[i]))
                        .sum()
                });
                let src: [f32; 4] = std::array::from_fn(|i| t[i] * col[i] / 255.0);
                let o = (y * self.w + x) * 4;
                let keep = 1.0 - src[3] / 255.0;
                for (dst, src) in self.px[o..o + 3].iter_mut().zip(src) {
                    *dst = (src + f32::from(*dst) * keep).round().clamp(0.0, 255.0) as u8;
                }
            }
        }
    }

    fn save(&self, name: &str) -> PathBuf {
        let dir = std::env::var_os("HONEYDEW_PREVIEW_DIR")
            .map_or_else(|| PathBuf::from("target/preview"), PathBuf::from);
        std::fs::create_dir_all(&dir).expect("create the preview folder");
        let path = dir.join(format!("{name}.png"));
        let file = std::io::BufWriter::new(std::fs::File::create(&path).expect("create the png"));
        let mut enc = png::Encoder::new(file, self.w as u32, self.h as u32);
        enc.set_color(png::ColorType::Rgba);
        enc.set_depth(png::BitDepth::Eight);
        enc.write_header()
            .and_then(|mut w| w.write_image_data(&self.px))
            .expect("write the png");
        path
    }
}

/// Renders the card of `module` (its real panel) on a card-coloured plate with an orange header, and writes it.
fn render_card(
    name: &str,
    module: &mut ModuleInstance,
    title: &str,
    ui_height_u: f32,
    touched: Option<usize>,
    panel: Option<&panels::Panel>,
) -> Canvas {
    let m = Metrics::from_pixels_per_point(1.0, UI_SCALE_PERCENT);
    let u = m.u_px();
    let card = Rect::from_min_size(
        pos2(MARGIN, MARGIN),
        vec2(CARD_WIDTH_U * u, ui_height_u * u),
    );
    let content = crate::ui::rack::content_rect(card, ui_height_u, u);
    let (w, h) = (
        (card.width() + 2.0 * MARGIN) as usize,
        (card.height() + 2.0 * MARGIN) as usize,
    );
    let panel =
        panel.unwrap_or_else(|| panels::panel_for(module.type_id).expect("the module has a panel"));
    let mut state = PanelState::new(panel);
    let mut rig = Offscreen::with_app_font();
    rig.ctx.set_pixels_per_point(1.0);
    rig.scale_percent = UI_SCALE_PERCENT;
    rig.theme_id = THEME_ID;
    rig.screen = Rect::from_min_size(pos2(0.0, 0.0), vec2(w as f32, h as f32));
    let mut canvas = Canvas::new(w, h);
    // Two frames: the first lays the fonts out, the second paints with the atlas in place.
    for _ in 0..3 {
        // A knob held down in every pass: the card shows what it does.
        state.held = touched;
        let out = rig.full_frame(Vec::new(), &mut |ui, cx| {
            let painter = ui.painter().clone();
            painter.rect_filled(card, CARD_RADIUS, CARD);
            let header = Rect::from_min_size(card.min, vec2(card.width(), 1.5 * u));
            painter.rect_filled(header, CARD_RADIUS, HEADER);
            painter.text(
                header.center(),
                egui::Align2::CENTER_CENTER,
                title,
                egui::FontId::proportional(u * 0.6),
                Color32::BLACK,
            );
            let _ = panels::show(ui, cx, panel, module, &mut state, content, HEADER);
        });
        canvas.textures(&out);
        canvas = {
            let mut next = Canvas {
                px: Canvas::new(w, h).px,
                ..canvas
            };
            next.paint(&rig.ctx, out);
            next
        };
    }
    let path = canvas.save(name);
    println!("preview written: {}", path.display());
    canvas
}

#[test]
fn the_wavetable_osc_card_is_written_as_a_picture() {
    use honeydew_audio::wavetable_osc as w;
    // "Vowels" at 40 percent: the table with the most change from frame to frame, to judge the picture on.
    let mut module = ModuleInstance::new(w::WAVETABLE_OSC, 1);
    module.params[w::TABLE] = 3.0 / (w::TABLE_ITEMS - 1) as f32;
    module.params[w::POSITION] = 0.4;
    let canvas = render_card(
        "wavetable_osc",
        &mut module,
        "Grand Piano",
        panels::fx_wavetable_osc_height(),
        None,
        None,
    );
    // Not blank: the card, its text and the 3D picture give many different colours.
    let mut colors: Vec<[u8; 3]> = canvas
        .px
        .chunks_exact(4)
        .map(|p| [p[0], p[1], p[2]])
        .collect();
    colors.sort_unstable();
    colors.dedup();
    assert!(colors.len() > 200, "{} colours", colors.len());
}

/// The envelope in the picture, as it shows while a knob of it turns: slow attack, a decay to a sustain of 60 %.
#[test]
fn the_wavetable_osc_envelope_shows_while_its_knob_turns() {
    use honeydew_audio::wavetable_osc as w;
    let mut module = ModuleInstance::new(w::WAVETABLE_OSC, 1);
    module.params[w::ATTACK] = 0.55;
    module.params[w::DECAY] = 0.6;
    module.params[w::SUSTAIN] = 0.6;
    module.params[w::RELEASE] = 0.65;
    module.params[w::ATTACK_SKEW] = 0.8;
    module.params[w::DECAY_SKEW] = 0.3;
    module.params[w::RELEASE_SKEW] = 0.7;
    render_card(
        "wavetable_osc_envelope",
        &mut module,
        "Grand Piano",
        panels::fx_wavetable_osc_height(),
        Some(w::DECAY),
        None,
    );
}

/// The unison voices in the picture, as they show while Detune is held: five voices, spread wide.
#[test]
fn the_wavetable_osc_unison_shows_while_its_knob_is_held() {
    use honeydew_audio::wavetable_osc as w;
    let mut module = ModuleInstance::new(w::WAVETABLE_OSC, 1);
    module.params[w::UNISON] = 4.0 / 7.0;
    module.params[w::DETUNE] = 0.5;
    module.params[w::BLEND] = 0.6;
    module.params[w::SPREAD] = 0.8;
    render_card(
        "wavetable_osc_unison",
        &mut module,
        "Grand Piano",
        panels::fx_wavetable_osc_height(),
        Some(w::DETUNE),
        None,
    );
}

/// The whole table warped: Sync and Bend+ on "Vowels".
#[test]
fn the_wavetable_osc_picture_is_warped_with_the_warp_slots() {
    use honeydew_audio::wavetable_osc as w;
    let mut module = ModuleInstance::new(w::WAVETABLE_OSC, 1);
    module.params[w::TABLE] = 3.0 / (w::TABLE_ITEMS - 1) as f32;
    module.params[w::POSITION] = 0.4;
    module.params[w::WARP1_MODE] = 1.0 / 4.0;
    module.params[w::WARP1_AMOUNT] = 0.5;
    render_card(
        "wavetable_osc_warp",
        &mut module,
        "Grand Piano",
        panels::fx_wavetable_osc_height(),
        None,
        None,
    );
}

/// The start phase and its random range in the picture, as they show while Rand is held.
#[test]
fn the_wavetable_osc_phase_and_rand_show_while_their_field_is_held() {
    use honeydew_audio::wavetable_osc as w;
    let mut module = ModuleInstance::new(w::WAVETABLE_OSC, 1);
    module.params[w::PHASE] = 0.25;
    module.params[w::RAND] = 0.4;
    render_card(
        "wavetable_osc_phase",
        &mut module,
        "Grand Piano",
        panels::fx_wavetable_osc_height(),
        Some(w::RAND),
        None,
    );
}

/// The real FM Mod card, as the owner judges it from the picture.
#[test]
fn the_mod_card_is_written_as_a_picture() {
    use honeydew_audio::fm_mod as f;
    let mut module = ModuleInstance::new(f::FM_MOD, 1);
    module.params[f::AMOUNT] = 0.55;
    module.params[f::MOD_LEVEL] = 0.4;
    module.params[f::VELOCITY] = 0.3;
    module.params[f::KEY_TRACK] = 0.2;
    module.params[f::MULTIPLIER] = 2.0 / 3.0;
    render_card(
        "mod_card",
        &mut module,
        "FM Mod",
        panels::fx_fm_mod_height(),
        None,
        None,
    );
}

/// The Dual Filter card, as the owner judges it from the picture.
#[test]
fn the_dual_filter_card_is_written_as_a_picture() {
    use honeydew_audio::dual_filter as d;
    let mut module = ModuleInstance::new(d::DUAL_FILTER, 1);
    module.params[d::CUTOFF] = 0.55;
    module.params[d::RES] = 0.55;
    module.params[d::TYPE2] = 2.0 / 13.0;
    module.params[d::LINK] = 0.5;
    module.params[d::OFFSET] = 0.7;
    module.params[d::P_BAL] = 0.45;
    module.params[d::ENV_AMOUNT] = 0.7;
    module.params[d::KEY] = 0.3;
    module.params[d::DRIFT] = 0.1;
    render_card(
        "dual_filter_card",
        &mut module,
        "Dual Filter",
        panels::fx_dual_filter_height(),
        None,
        None,
    );
}

/// A band pass in filter 1 with the balance fully on it: filter 2 is left out of the picture.
#[test]
fn the_dual_filter_band_pass_is_written_as_a_picture() {
    use honeydew_audio::dual_filter as d;
    let mut module = ModuleInstance::new(d::DUAL_FILTER, 1);
    module.params[d::TYPE1] = 3.0 / 13.0;
    module.params[d::CUTOFF] = 0.55;
    module.params[d::RES] = 0.6;
    module.params[d::P_BAL] = 0.0;
    render_card(
        "dual_filter_bandpass",
        &mut module,
        "Dual Filter",
        panels::fx_dual_filter_height(),
        None,
        None,
    );
}

/// A resonant low pass in filter 1: its peak rises above the 0 dB line, where the shade stops.
#[test]
fn the_dual_filter_resonant_peak_is_written_as_a_picture() {
    use honeydew_audio::dual_filter as d;
    let mut module = ModuleInstance::new(d::DUAL_FILTER, 1);
    module.params[d::CUTOFF] = 0.55;
    module.params[d::RES] = 0.85;
    module.params[d::P_BAL] = 0.0;
    render_card(
        "dual_filter_peak",
        &mut module,
        "Dual Filter",
        panels::fx_dual_filter_height(),
        None,
        None,
    );
}

/// A ladder in filter 1 and a comb in filter 2, both in the mix.
#[test]
fn the_dual_filter_models_are_written_as_a_picture() {
    use honeydew_audio::dual_filter as d;
    let mut module = ModuleInstance::new(d::DUAL_FILTER, 1);
    module.params[d::TYPE1] = 7.0 / 13.0;
    module.params[d::RES] = 0.7;
    module.params[d::TYPE2] = 11.0 / 13.0;
    module.params[d::LINK] = 1.0;
    module.params[d::CUTOFF2] = 0.4;
    module.params[d::RES2] = 0.6;
    module.params[d::P_BAL] = 0.5;
    render_card(
        "dual_filter_models",
        &mut module,
        "Dual Filter",
        panels::fx_dual_filter_height(),
        None,
        None,
    );
}

/// Every Dual Filter control that shows something while held, each over the same song-like setting.
#[test]
fn the_dual_filter_overlays_are_written_as_pictures() {
    use honeydew_audio::dual_filter as d;
    let held = [
        ("offset", d::OFFSET),
        ("drive", d::DRIVE),
        ("pan", d::PAN),
        ("drywet", d::DRY_WET),
        ("drift", d::DRIFT),
        ("key", d::KEY),
        ("balance", d::P_BAL),
        ("env", d::ENV_AMOUNT),
        ("attack", d::ATTACK),
        ("decay", d::DECAY),
        ("release", d::RELEASE),
        ("sustain", d::SUSTAIN),
    ];
    for (name, param) in held {
        let mut module = ModuleInstance::new(d::DUAL_FILTER, 1);
        module.params[d::TYPE1] = 3.0 / 13.0;
        module.params[d::TYPE2] = 1.0 / 13.0;
        module.params[d::CUTOFF] = 0.55;
        module.params[d::CUTOFF2] = 0.7;
        module.params[d::RES] = 0.5;
        module.params[d::VAR1] = 0.4;
        module.params[d::DRIVE] = 0.5;
        module.params[d::FAT] = 0.5;
        module.params[d::PAN] = 0.65;
        module.params[d::LINK] = 1.0;
        module.params[d::P_BAL] = 0.4;
        module.params[d::ENV_AMOUNT] = 0.8;
        module.params[d::KEY] = 0.4;
        module.params[d::DRIFT] = 0.5;
        module.params[d::DRY_WET] = 0.7;
        module.params[d::LEVEL] = 0.8;
        module.params[d::ATTACK_SKEW] = 0.8;
        module.params[d::DECAY_SKEW] = 0.25;
        module.params[d::RELEASE_SKEW] = 0.65;
        render_card(
            &format!("dual_filter_overlay_{name}"),
            &mut module,
            "Dual Filter",
            panels::fx_dual_filter_height(),
            Some(param),
            None,
        );
    }
}

/// The rack's navigator bar (design stage) over a stylised rack: cards as plain frames, a transport strip under it with the
/// navigator button lit. `current` is the pill of the card the rack is on; folded modules are outlines.
fn render_rack_navigator(name: &str, modules: &[u16], anchor: usize, off: &[usize]) {
    use crate::ui::rack_navigator::{self as nav, Pill};
    let m = Metrics::from_pixels_per_point(1.0, UI_SCALE_PERCENT);
    let u = m.u_px();
    let (w, h) = (
        (CARD_WIDTH_U * u + 2.0 * MARGIN) as usize,
        (21.6 * u + 2.0 * MARGIN) as usize,
    );
    let area = Rect::from_min_size(pos2(MARGIN, MARGIN), vec2(CARD_WIDTH_U * u, 18.0 * u));
    let transport = Rect::from_min_size(area.left_bottom(), vec2(area.width(), 3.5 * u));
    let codes = modules;
    let pills: Vec<Pill> = codes
        .iter()
        .enumerate()
        .map(|(i, &id)| Pill {
            code: nav::code(id),
            enabled: !off.contains(&i),
            anchor: i == anchor,
        })
        .collect();
    let mut rig = Offscreen::with_app_font();
    rig.ctx.set_pixels_per_point(1.0);
    rig.scale_percent = UI_SCALE_PERCENT;
    rig.theme_id = THEME_ID;
    rig.screen = Rect::from_min_size(pos2(0.0, 0.0), vec2(w as f32, h as f32));
    let mut canvas = Canvas::new(w, h);
    for _ in 0..3 {
        let out = rig.full_frame(Vec::new(), &mut |ui, cx| {
            let painter = ui.painter().clone();
            // Three cards of the rack, the middle one cut by the transport.
            let mut top = area.top() + 0.4 * u;
            for (k, title) in ["Wavetable Osc", "Dual Filter", "Reverb"]
                .iter()
                .enumerate()
            {
                let card = Rect::from_min_size(
                    pos2(area.left() + 0.4 * u, top),
                    vec2(
                        area.width() - 0.8 * u,
                        if k == 1 { 9.0 * u } else { 6.5 * u },
                    ),
                );
                painter.rect_filled(card, CARD_RADIUS, CARD);
                let head = Rect::from_min_size(card.min, vec2(card.width(), 1.5 * u));
                painter.rect_filled(head, CARD_RADIUS, HEADER);
                painter.text(
                    head.center(),
                    egui::Align2::CENTER_CENTER,
                    *title,
                    egui::FontId::proportional(u * 0.6),
                    Color32::BLACK,
                );
                top = card.bottom() + 0.4 * u;
            }
            crate::ui::main_screen::preview_transport(ui, cx, transport, true);
            let bar = nav::bar_rect(area, cx.m);
            nav::draw(ui, cx, bar, &pills, HEADER, None);
        });
        canvas.textures(&out);
        canvas = {
            let mut next = Canvas {
                px: Canvas::new(w, h).px,
                ..canvas
            };
            next.paint(&rig.ctx, out);
            next
        };
    }
    println!("preview written: {}", canvas.save(name).display());
}

#[test]
fn the_rack_navigator_is_written_as_pictures() {
    let few = [29, 3, 6, 9, 1011, 1013, 12, 11, 5, 1010];
    let many = [
        29, 3, 6, 9, 1011, 1013, 12, 11, 5, 1010, 4, 8, 14, 13, 41, 46, 36, 33, 24, 26,
    ];
    render_rack_navigator("rack_navigator_top", &few, 0, &[]);
    render_rack_navigator("rack_navigator_scrolled", &few, 4, &[2, 8]);
    render_rack_navigator("rack_navigator_many", &many, 9, &[2, 12]);
}

/// The transport's steppers in the timeline (design stage): the playlist's view jumps one view-width to the left or right,
/// zoom and rows unchanged. A stylised playlist with the current view, and the view a tap on ▶ goes to.
#[test]
fn the_timeline_steppers_are_written_as_a_picture() {
    let m = Metrics::from_pixels_per_point(1.0, UI_SCALE_PERCENT);
    let u = m.u_px();
    let (w, h) = (
        (CARD_WIDTH_U * u + 2.0 * MARGIN) as usize,
        (21.6 * u + 2.0 * MARGIN) as usize,
    );
    let area = Rect::from_min_size(pos2(MARGIN, MARGIN), vec2(CARD_WIDTH_U * u, 18.0 * u));
    let transport = Rect::from_min_size(area.left_bottom(), vec2(area.width(), 3.5 * u));
    let mut rig = Offscreen::with_app_font();
    rig.ctx.set_pixels_per_point(1.0);
    rig.scale_percent = UI_SCALE_PERCENT;
    rig.theme_id = THEME_ID;
    rig.screen = Rect::from_min_size(pos2(0.0, 0.0), vec2(w as f32, h as f32));
    let mut canvas = Canvas::new(w, h);
    for _ in 0..3 {
        let out = rig.full_frame(Vec::new(), &mut |ui, cx| {
            let painter = ui.painter().clone();
            // The whole song as a strip of bars (four lanes of clips), twice the view's width and a bit more.
            let lanes = 4;
            let lane_h = 3.2 * u;
            let colors = [
                Color32::from_rgb(236, 90, 40),
                Color32::from_rgb(46, 120, 160),
                Color32::from_rgb(120, 170, 60),
                Color32::from_rgb(190, 70, 130),
            ];
            let view_w = area.width() * 0.5;
            let left = area.left() + 0.4 * u;
            for (lane, color) in colors.iter().enumerate().take(lanes) {
                let y = area.top() + 1.0 * u + lane as f32 * (lane_h + 0.3 * u);
                painter.rect_filled(
                    Rect::from_min_size(pos2(area.left(), y), vec2(area.width(), lane_h)),
                    0.0,
                    Color32::from_rgb(28, 30, 38),
                );
                for k in 0..6 {
                    let x = left + (k as f32 * 0.17 + lane as f32 * 0.03) * area.width();
                    painter.rect_filled(
                        Rect::from_min_size(
                            pos2(x, y + 0.3 * u),
                            vec2(0.13 * area.width(), lane_h - 0.6 * u),
                        ),
                        6.0,
                        color.gamma_multiply(0.7),
                    );
                }
            }
            // The current view and the one a tap on the right arrow reaches: the same size, side by side.
            let band = Rect::from_min_size(
                pos2(area.left() + 0.2 * u, area.top() + 0.5 * u),
                vec2(view_w - 0.4 * u, 4.0 * (lane_h + 0.3 * u) + 0.6 * u),
            );
            painter.rect_stroke(
                band,
                8.0,
                egui::Stroke::new(3.0_f32, Color32::WHITE),
                egui::StrokeKind::Inside,
            );
            painter.text(
                band.left_top() + vec2(0.5 * u, 0.2 * u),
                egui::Align2::LEFT_TOP,
                "view now",
                egui::FontId::proportional(u * 0.5),
                Color32::WHITE,
            );
            let next = band.translate(vec2(view_w, 0.0));
            painter.rect_stroke(
                next,
                8.0,
                egui::Stroke::new(2.0_f32, Color32::from_gray(150)),
                egui::StrokeKind::Inside,
            );
            painter.text(
                next.left_top() + vec2(0.5 * u, 0.2 * u),
                egui::Align2::LEFT_TOP,
                "after a tap on >",
                egui::FontId::proportional(u * 0.5),
                Color32::from_gray(170),
            );
            crate::ui::main_screen::preview_transport(ui, cx, transport, false);
        });
        canvas.textures(&out);
        canvas = {
            let mut next = Canvas {
                px: Canvas::new(w, h).px,
                ..canvas
            };
            next.paint(&rig.ctx, out);
            next
        };
    }
    println!(
        "preview written: {}",
        canvas.save("timeline_steppers").display()
    );
}

/// DRAFT of the Random modulator (derived from the MSEG's card): the same layout, but the curve window is a live
/// picture of the running random wave, and the dropdowns and knobs have the random wave's meanings. Only a picture to
/// agree on with the owner; nothing of it sounds yet. `shape` 0 Random glide, 1 Sample & hold, 2 Smooth sine,
/// 3 Note random.
fn draft_random(name: &str, shape: usize) {
    use crate::panels::build::*;
    use honeydew_audio::mseg as ms;
    const SHAPES: [&[&str]; 4] = [
        &["Glide"],
        &["Sample & Hold"],
        &["Smooth Sine"],
        &["Note Random"],
    ];
    fn pic0(
        ui: &mut egui::Ui,
        cx: &crate::ui::UiCtx,
        _: egui::Id,
        rect: Rect,
        _: &mut ModuleInstance,
        _: &mut PanelState,
        ink: Color32,
    ) -> Vec<usize> {
        draw_random(ui, cx, rect, ink, 0);
        Vec::new()
    }
    fn pic1(
        ui: &mut egui::Ui,
        cx: &crate::ui::UiCtx,
        _: egui::Id,
        rect: Rect,
        _: &mut ModuleInstance,
        _: &mut PanelState,
        ink: Color32,
    ) -> Vec<usize> {
        draw_random(ui, cx, rect, ink, 1);
        Vec::new()
    }
    fn pic2(
        ui: &mut egui::Ui,
        cx: &crate::ui::UiCtx,
        _: egui::Id,
        rect: Rect,
        _: &mut ModuleInstance,
        _: &mut PanelState,
        ink: Color32,
    ) -> Vec<usize> {
        draw_random(ui, cx, rect, ink, 2);
        Vec::new()
    }
    fn pic3(
        ui: &mut egui::Ui,
        cx: &crate::ui::UiCtx,
        _: egui::Id,
        rect: Rect,
        _: &mut ModuleInstance,
        _: &mut PanelState,
        ink: Color32,
    ) -> Vec<usize> {
        draw_random(ui, cx, rect, ink, 3);
        Vec::new()
    }
    let draw = [pic0, pic1, pic2, pic3][shape];
    let cell = |part: Part| part.margins(0.1, 0.1, 0.1, 0.1);
    let drop = |id: u32, label: &'static str, items: &'static [&'static str]| {
        cell(spinner(id, label).items(items).compact())
    };
    let panel = panels::Panel::new(vstack([
        hstack([display(2).draw(draw).margins(0.1, 0.1, 0.1, 0.1)]).h(Size::U(3.7)),
        hstack([
            drop(3, "Dest", &["Cutoff"]),
            drop(4, "Shape", SHAPES[shape]),
            drop(5, "Trigger", &["Free"]),
            cell(text_toggle(6, "Map").font(crate::metrics::FontSize::Pt12)),
        ])
        .h(Size::U(1.65)),
        hstack([
            drop(7, "Rate", &["1/4"]),
            drop(8, "Grid", &["Straight"]),
            drop(9, "Polarity", &["Bipolar"]),
            drop(10, "Color", &["Orange"]),
        ])
        .h(Size::U(1.65)),
        hstack([
            knob(11, "Amount"),
            knob(12, "Smooth"),
            knob(13, "Chaos"),
            knob(14, "Steps"),
            knob(15, "Seed"),
        ])
        .h(Size::U(2.85)),
    ]));
    let mut module = ModuleInstance::new(ms::MSEG, 1);
    render_card(
        name,
        &mut module,
        "Random",
        3.7 + 2.0 * 1.65 + 2.85 + 2.1,
        None,
        Some(&panel),
    );
}

/// The random wave's window for the draft: the wave of `shape` over a few seconds, the "now" cursor near the right
/// with a dot on the running value, a trail fading behind it (the real card draws it moving).
fn draw_random(ui: &egui::Ui, cx: &crate::ui::UiCtx, rect: Rect, ink: Color32, shape: usize) {
    let painter = ui.painter();
    let colors = &cx.theme.colors;
    painter.rect_filled(rect, 6.0, colors.control_fill.to_color32());
    let mid = rect.center().y;
    let amp = rect.height() * 0.38;
    // Faint grid: the middle line and the four beats.
    let grid = colors.text.to_color32().gamma_multiply(0.12);
    painter.line_segment(
        [pos2(rect.left(), mid), pos2(rect.right(), mid)],
        egui::Stroke::new(1.0_f32, grid),
    );
    for i in 1..8 {
        let x = rect.left() + rect.width() * i as f32 / 8.0;
        painter.line_segment(
            [pos2(x, rect.top()), pos2(x, rect.bottom())],
            egui::Stroke::new(1.0_f32, grid.gamma_multiply(0.6)),
        );
    }
    // A fixed pseudo random row of values for the picture.
    let steps = [
        0.55_f32, -0.7, 0.2, 0.85, -0.35, -0.9, 0.4, 0.1, -0.6, 0.75, -0.2, 0.5,
    ];
    let n = 240;
    let now = 0.82;
    let value = |t: f32| -> f32 {
        let k = (t * 12.0).floor() as usize % 12;
        match shape {
            // Glide: eased between the random targets.
            0 => {
                let (a, b) = (steps[k], steps[(k + 1) % 12]);
                let f = (t * 12.0).fract();
                a + (b - a) * (f * f * (3.0 - 2.0 * f))
            }
            // Sample & hold: steps.
            1 => steps[k],
            // Smooth sine: a sine whose speed and height wander.
            2 => (t * 17.0).sin() * (0.55 + 0.35 * (t * 5.0).sin()) * 0.95,
            // Note random: a new value at each note on (irregular), held.
            _ => steps[[0usize, 0, 0, 3, 3, 5, 5, 5, 8, 8, 10, 10][k]],
        }
    };
    let pts: Vec<egui::Pos2> = (0..=n)
        .map(|i| {
            let t = i as f32 / n as f32;
            pos2(rect.left() + rect.width() * t, mid - value(t) * amp)
        })
        .collect();
    // The part right of "now" is not drawn yet; the wave before it is the trail, stronger towards now.
    let upto = (now * n as f32) as usize;
    let parts = 6;
    for p in 0..parts {
        let (a, b) = (upto * p / parts, upto * (p + 1) / parts + 1);
        let strength = 0.25 + 0.75 * (p + 1) as f32 / parts as f32;
        painter.add(egui::Shape::line(
            pts[a..=b.min(upto)].to_vec(),
            egui::Stroke::new(4.0_f32, ink.gamma_multiply(strength)),
        ));
    }
    painter.circle_filled(pts[upto], 7.0, ink);
    painter.circle_stroke(
        pts[upto],
        9.0,
        egui::Stroke::new(1.0_f32, ink.gamma_multiply(0.5)),
    );
    painter.text(
        pos2(rect.right() - 8.0, rect.top() + 8.0),
        egui::Align2::RIGHT_TOP,
        format!("{:+.0} %", value(now) * 100.0),
        egui::FontId::proportional(14.0),
        ink,
    );
}

#[test]
fn the_random_modulator_draft_is_written_as_pictures() {
    for (name, shape) in [
        ("random_glide", 0),
        ("random_hold", 1),
        ("random_sine", 2),
        ("random_note", 3),
    ] {
        draft_random(name, shape);
    }
}

#[test]
fn the_mseg_card_is_written_as_a_picture() {
    use honeydew_audio::mseg as ms;
    let mut module = ModuleInstance::new(ms::MSEG, 1);
    render_card(
        "mseg_card",
        &mut module,
        "MSEG",
        panels::fx_mseg_height(),
        None,
        None,
    );
}

/// Every card with a panel and a height, written as `card_<type id>.png` (to look for cards the card style missed).
#[test]
fn every_card_is_written_as_a_picture() {
    for id in (0..60u16).chain(1000..1020) {
        let Some(h) = crate::ui::rack::ui_height(id) else {
            continue;
        };
        if panels::panel_for(id).is_none() {
            continue;
        }
        let mut module = ModuleInstance::new(id, 1);
        render_card(&format!("card_{id}"), &mut module, "Card", h, None, None);
    }
}

#[test]
fn the_random_card_is_written_as_a_picture() {
    let mut module = ModuleInstance::new(honeydew_audio::mseg::RANDOM, 1);
    render_card(
        "random_card",
        &mut module,
        "Random",
        panels::fx_random_height(),
        None,
        None,
    );
}
