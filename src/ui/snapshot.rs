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
    render_card_w(
        name,
        module,
        title,
        ui_height_u,
        touched,
        panel,
        CARD_WIDTH_U,
    )
}

/// [`render_card`] on a card `width_u` U wide (the step sequencer's bottom strip is as wide as the screen); no header
/// band without a title.
fn render_card_w(
    name: &str,
    module: &mut ModuleInstance,
    title: &str,
    ui_height_u: f32,
    touched: Option<usize>,
    panel: Option<&panels::Panel>,
    width_u: f32,
) -> Canvas {
    let m = Metrics::from_pixels_per_point(1.0, UI_SCALE_PERCENT);
    let u = m.u_px();
    let card = Rect::from_min_size(pos2(MARGIN, MARGIN), vec2(width_u * u, ui_height_u * u));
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
            if !title.is_empty() {
                let header = Rect::from_min_size(card.min, vec2(card.width(), 1.5 * u));
                painter.rect_filled(header, CARD_RADIUS, HEADER);
                painter.text(
                    header.center(),
                    egui::Align2::CENTER_CENTER,
                    title,
                    egui::FontId::proportional(u * 0.6),
                    Color32::BLACK,
                );
            }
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

// ---------------------------------------------------------------------------------------------------------------------
// DRAFTS of the Advanced Step Sequencer (design stage, owner's brief of day 6). Pictures only: nothing of it exists in
// the app yet. They are drawn with plain shapes so that the layout, the spacing and the colours can be agreed on first.
// ---------------------------------------------------------------------------------------------------------------------

/// Draws `draw(painter, u, rect)` on a `w_u` × `h_u` U board and writes `<name>.png` (the steppers picture's rig).
fn render_drawing(name: &str, w_u: f32, h_u: f32, draw: &dyn Fn(&egui::Painter, f32, Rect)) {
    let m = Metrics::from_pixels_per_point(1.0, UI_SCALE_PERCENT);
    let u = m.u_px();
    let (w, h) = (
        (w_u * u + 2.0 * MARGIN) as usize,
        (h_u * u + 2.0 * MARGIN) as usize,
    );
    let area = Rect::from_min_size(pos2(MARGIN, MARGIN), vec2(w_u * u, h_u * u));
    let mut rig = Offscreen::with_app_font();
    rig.ctx.set_pixels_per_point(1.0);
    rig.scale_percent = UI_SCALE_PERCENT;
    rig.theme_id = THEME_ID;
    rig.screen = Rect::from_min_size(pos2(0.0, 0.0), vec2(w as f32, h as f32));
    let mut canvas = Canvas::new(w, h);
    for _ in 0..3 {
        let out = rig.full_frame(Vec::new(), &mut |ui, _cx| {
            draw(ui.painter(), u, area);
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

/// Text helper of the drafts: `size` in U, anchored at `at`.
fn t(p: &egui::Painter, u: f32, at: egui::Pos2, a: egui::Align2, s: &str, size: f32, c: Color32) {
    p.text(at, a, s, egui::FontId::proportional(u * size), c);
}

/// A rounded chip (button) with a centred label; `on` fills it with `ink`.
fn chip(p: &egui::Painter, u: f32, r: Rect, label: &str, on: bool, ink: Color32) {
    let fill = if on {
        ink
    } else {
        Color32::from_rgb(52, 56, 68)
    };
    let text = if on {
        Color32::from_rgb(20, 20, 24)
    } else {
        Color32::from_gray(225)
    };
    p.rect_filled(r, 0.3 * u, fill);
    t(
        p,
        u,
        r.center(),
        egui::Align2::CENTER_CENTER,
        label,
        0.5,
        text,
    );
}

/// The compact top bar under the ruler: lane name, Len, Euclid, Random/Mutate, Shift, Clear. `h` is its height.
fn draft_top_bar(p: &egui::Painter, u: f32, bar: Rect, ink: Color32, lane: &str, len: &str) {
    p.rect_filled(bar, 0.0, Color32::from_rgb(30, 32, 40));
    let h = bar.height();
    let y = bar.top() + 0.18 * h;
    let ch = 0.64 * h;
    let xc = std::cell::Cell::new(bar.left() + 0.5 * u);
    let put = |w: f32, label: &str, on: bool| {
        let r = Rect::from_min_size(pos2(xc.get(), y), vec2(w * u, ch));
        chip(p, u, r, label, on, ink);
        xc.set(xc.get() + (w + 0.25) * u);
    };
    let tag = |label: &str| {
        let at = pos2(xc.get(), bar.center().y);
        t(
            p,
            u,
            at,
            egui::Align2::LEFT_CENTER,
            label,
            0.42,
            Color32::from_gray(140),
        );
        xc.set(xc.get() + (0.28 * label.len() as f32 + 0.5) * u);
    };
    let gap = |w: f32| xc.set(xc.get() + w * u);
    // The lane the bar is for, in its colour.
    let lane_rect = Rect::from_min_size(pos2(xc.get(), y), vec2(4.2 * u, ch));
    p.rect_filled(lane_rect, 0.3 * u, ink.gamma_multiply(0.25));
    p.rect_stroke(
        lane_rect,
        0.3 * u,
        egui::Stroke::new(2.0_f32, ink),
        egui::StrokeKind::Inside,
    );
    t(
        p,
        u,
        lane_rect.center(),
        egui::Align2::CENTER_CENTER,
        lane,
        0.55,
        ink,
    );
    gap(4.7);
    // LEN: stepper.
    tag("LEN");
    put(1.1, "\u{25C0}", false);
    put(1.5, len, false);
    put(1.1, "\u{25B6}", false);
    gap(0.5);
    // EUCLID.
    tag("EUCLID");
    put(1.0, "5", false);
    put(1.0, "ROT 2", false);
    put(1.5, "APPLY", true);
    gap(0.5);
    // RANDOM and MUTATE.
    tag("RANDOM");
    put(1.7, "ROLL", false);
    put(2.2, "MUTATE", false);
    gap(0.5);
    // SHIFT and CLEAR.
    tag("SHIFT");
    put(1.1, "\u{25C0}", false);
    put(1.1, "\u{25B6}", false);
    gap(0.5);
    put(1.8, "CLEAR", false);
}

/// The step grid of the drafts: `rows` of (name, lane length, hits, fx on, lane playhead step, locks, velocity levels).
struct DraftRow {
    name: &'static str,
    len: usize,
    hits: &'static [usize],
    fx: bool,
    head: usize,
    locks: &'static [usize],
}

fn draft_grid(
    p: &egui::Painter,
    u: f32,
    area: Rect,
    rows: &[DraftRow],
    sel: usize,
    ink: Color32,
    steps: usize,
) {
    let header_w = 5.0 * u;
    let row_h = area.height() / rows.len() as f32;
    let cell_w = (area.width() - header_w) / steps as f32;
    for (i, row) in rows.iter().enumerate() {
        let top = area.top() + i as f32 * row_h;
        let hdr = Rect::from_min_size(
            pos2(area.left(), top),
            vec2(header_w - 0.1 * u, row_h - 0.1 * u),
        );
        if i == sel {
            p.rect_filled(hdr, 0.0, ink);
            t(
                p,
                u,
                hdr.left_center() + vec2(0.4 * u, -0.45 * u),
                egui::Align2::LEFT_CENTER,
                row.name,
                0.62,
                Color32::from_rgb(20, 20, 24),
            );
        } else {
            p.rect_filled(hdr, 0.0, Color32::from_rgb(34, 36, 45));
            t(
                p,
                u,
                hdr.left_center() + vec2(0.4 * u, -0.45 * u),
                egui::Align2::LEFT_CENTER,
                row.name,
                0.62,
                ink,
            );
        }
        let sub = if i == sel {
            Color32::from_rgb(40, 40, 46)
        } else {
            Color32::from_gray(150)
        };
        // The lane's own length, and a Lane FX chip.
        t(
            p,
            u,
            hdr.left_center() + vec2(0.4 * u, 0.5 * u),
            egui::Align2::LEFT_CENTER,
            &format!("{} steps", row.len),
            0.42,
            sub,
        );
        if row.fx {
            let r = Rect::from_center_size(
                hdr.right_center() - vec2(0.9 * u, 0.0),
                vec2(1.3 * u, 0.7 * u),
            );
            p.rect_stroke(
                r,
                0.2 * u,
                egui::Stroke::new(1.5_f32, sub),
                egui::StrokeKind::Inside,
            );
            t(
                p,
                u,
                r.center(),
                egui::Align2::CENTER_CENTER,
                "FX",
                0.4,
                sub,
            );
        }
        for s in 0..steps {
            let x = area.left() + header_w + s as f32 * cell_w;
            let cell = Rect::from_min_size(pos2(x, top), vec2(cell_w - 0.08 * u, row_h - 0.1 * u));
            let beat_odd = (s / 4) % 2 == 1;
            let base = if beat_odd {
                Color32::from_rgb(40, 43, 54)
            } else {
                Color32::from_rgb(50, 54, 66)
            };
            let beyond = s >= row.len;
            if beyond {
                // Past the lane's length: dark, with a thin hatch, no touch.
                p.rect_filled(cell, 0.0, Color32::from_rgb(24, 25, 31));
                p.line_segment(
                    [cell.left_bottom(), cell.right_top()],
                    egui::Stroke::new(1.0_f32, Color32::from_rgb(40, 42, 52)),
                );
            } else {
                p.rect_filled(cell, 0.0, base);
            }
            if !beyond && row.hits.contains(&(s % row.len)) && s < row.len {
                p.rect_filled(cell, 0.0, ink);
                if row.locks.contains(&s) {
                    p.circle_filled(
                        cell.right_top() + vec2(-0.3 * u, 0.3 * u),
                        0.17 * u,
                        Color32::from_rgb(255, 224, 80),
                    );
                }
            }
        }
        // Each lane has its own playhead (a bright bar on the step it stands on).
        let hx = area.left() + header_w + row.head as f32 * cell_w;
        p.rect_filled(
            Rect::from_min_size(pos2(hx, top), vec2(0.14 * u, row_h - 0.1 * u)),
            0.0,
            Color32::WHITE,
        );
    }
}

fn draft_rows() -> Vec<DraftRow> {
    vec![
        DraftRow {
            name: "Kick",
            len: 16,
            hits: &[0, 4, 8, 10, 12],
            fx: false,
            head: 9,
            locks: &[8],
        },
        DraftRow {
            name: "Snare",
            len: 16,
            hits: &[4, 12, 15],
            fx: true,
            head: 9,
            locks: &[12, 15],
        },
        DraftRow {
            name: "Hat",
            len: 12,
            hits: &[0, 2, 4, 6, 8, 10],
            fx: true,
            head: 9,
            locks: &[2, 6, 10],
        },
        DraftRow {
            name: "Clap",
            len: 16,
            hits: &[4, 12],
            fx: false,
            head: 9,
            locks: &[],
        },
        DraftRow {
            name: "Perc",
            len: 5,
            hits: &[0, 2, 3],
            fx: false,
            head: 4,
            locks: &[2],
        },
        DraftRow {
            name: "Tom",
            len: 7,
            hits: &[1, 4, 6],
            fx: false,
            head: 2,
            locks: &[],
        },
    ]
}

/// The ruler under the title: step numbers with the beat marks.
fn draft_ruler(p: &egui::Painter, u: f32, r: Rect, steps: usize) {
    p.rect_filled(r, 0.0, Color32::from_rgb(26, 28, 35));
    let header_w = 5.0 * u;
    t(
        p,
        u,
        r.left_center() + vec2(0.5 * u, 0.0),
        egui::Align2::LEFT_CENTER,
        "SWING",
        0.5,
        Color32::from_gray(180),
    );
    let cell_w = (r.width() - header_w) / steps as f32;
    for s in (0..steps).step_by(4) {
        let x = r.left() + header_w + s as f32 * cell_w;
        t(
            p,
            u,
            pos2(x + 0.15 * u, r.center().y),
            egui::Align2::LEFT_CENTER,
            &format!("{}", s / 4 + 1),
            0.5,
            Color32::from_gray(190),
        );
    }
}

/// Picture 1: the whole editor in landscape: ruler, the new top bar, the grid with per-lane lengths and playheads, and
/// the slim lock strip at the bottom.
#[test]
fn the_advanced_step_sequencer_layout_is_written_as_a_picture() {
    let ink = HEADER;
    render_drawing("stepseq_layout", 40.0, 18.0, &|p, u, a| {
        p.rect_filled(a, 0.0, Color32::from_rgb(22, 23, 29));
        let ruler = Rect::from_min_size(a.left_top(), vec2(a.width(), 1.5 * u));
        draft_ruler(p, u, ruler, 32);
        let bar = Rect::from_min_size(ruler.left_bottom(), vec2(a.width(), 1.7 * u));
        draft_top_bar(p, u, bar, ink, "Snare", "16");
        let strip_h = 3.0 * u;
        let grid = Rect::from_min_max(
            bar.left_bottom() + vec2(0.0, 0.15 * u),
            pos2(a.right(), a.bottom() - strip_h - 0.15 * u),
        );
        draft_grid(p, u, grid, &draft_rows(), 1, ink, 32);
        // The lock strip: the old graph lane's place, now with a parameter picker.
        let strip = Rect::from_min_max(pos2(a.left(), a.bottom() - strip_h), a.right_bottom());
        p.rect_filled(strip, 0.0, Color32::from_rgb(30, 32, 40));
        let pick = Rect::from_min_size(
            strip.left_top() + vec2(0.4 * u, 0.4 * u),
            vec2(4.2 * u, 1.0 * u),
        );
        chip(p, u, pick, "VELOCITY \u{25BE}", true, ink);
        let pick2 = Rect::from_min_size(
            strip.left_top() + vec2(0.4 * u, 1.6 * u),
            vec2(4.2 * u, 1.0 * u),
        );
        chip(p, u, pick2, "+ LOCK PARAM", false, ink);
        let header_w = 5.0 * u;
        let cell_w = (a.width() - header_w) / 32.0;
        for (s, v) in [(4usize, 0.9f32), (12, 0.8), (15, 0.5)] {
            let x = a.left() + header_w + s as f32 * cell_w;
            let hh = (strip_h - 0.6 * u) * v;
            p.rect_filled(
                Rect::from_min_max(
                    pos2(x + 0.1 * u, strip.bottom() - 0.3 * u - hh),
                    pos2(x + cell_w - 0.2 * u, strip.bottom() - 0.3 * u),
                ),
                0.1 * u,
                ink,
            );
        }
        t(
            p,
            u,
            pos2(a.right() - 0.5 * u, strip.top() + 0.4 * u),
            egui::Align2::RIGHT_TOP,
            "SNARE \u{2022} step 4 \u{2022} 80 %",
            0.45,
            Color32::from_gray(160),
        );
    });
}

/// Picture 2: the popovers of the top bar (Len, Euclid with its ring, Random with probability) over a dimmed grid.
#[test]
fn the_advanced_step_sequencer_popovers_are_written_as_a_picture() {
    let ink = HEADER;
    render_drawing("stepseq_popovers", 40.0, 18.0, &|p, u, a| {
        p.rect_filled(a, 0.0, Color32::from_rgb(22, 23, 29));
        let ruler = Rect::from_min_size(a.left_top(), vec2(a.width(), 1.5 * u));
        draft_ruler(p, u, ruler, 32);
        let bar = Rect::from_min_size(ruler.left_bottom(), vec2(a.width(), 1.7 * u));
        draft_top_bar(p, u, bar, ink, "Snare", "16");
        let grid = Rect::from_min_max(bar.left_bottom() + vec2(0.0, 0.15 * u), a.right_bottom());
        draft_grid(p, u, grid, &draft_rows(), 1, ink, 32);
        p.rect_filled(grid, 0.0, Color32::from_black_alpha(150));
        // Euclid popover: a ring of 16 steps with the hits spread over it, Hits and Rotation as big steppers.
        let pop = Rect::from_min_size(
            pos2(a.left() + 14.0 * u, bar.bottom() + 0.4 * u),
            vec2(13.0 * u, 11.0 * u),
        );
        p.rect_filled(pop, 0.6 * u, Color32::from_rgb(40, 43, 54));
        p.rect_stroke(
            pop,
            0.6 * u,
            egui::Stroke::new(2.0_f32, ink),
            egui::StrokeKind::Inside,
        );
        t(
            p,
            u,
            pop.left_top() + vec2(0.7 * u, 0.5 * u),
            egui::Align2::LEFT_TOP,
            "EUCLID \u{2022} SNARE",
            0.6,
            ink,
        );
        let c = pos2(pop.left() + 3.8 * u, pop.center().y + 0.6 * u);
        let rad = 3.2 * u;
        let hits = [0usize, 3, 6, 9, 12];
        for k in 0..16 {
            let ang = (k as f32 / 16.0) * std::f32::consts::TAU - std::f32::consts::FRAC_PI_2;
            let pt = c + vec2(ang.cos(), ang.sin()) * rad;
            let on = hits.contains(&k);
            p.circle_filled(
                pt,
                if on { 0.45 * u } else { 0.22 * u },
                if on { ink } else { Color32::from_gray(110) },
            );
        }
        t(
            p,
            u,
            c,
            egui::Align2::CENTER_CENTER,
            "5 / 16",
            0.8,
            Color32::WHITE,
        );
        let big = |y: f32, label: &str, val: &str| {
            t(
                p,
                u,
                pos2(pop.left() + 8.2 * u, y),
                egui::Align2::LEFT_CENTER,
                label,
                0.45,
                Color32::from_gray(150),
            );
            chip(
                p,
                u,
                Rect::from_min_size(
                    pos2(pop.left() + 8.2 * u, y + 0.5 * u),
                    vec2(1.3 * u, 1.3 * u),
                ),
                "\u{2212}",
                false,
                ink,
            );
            chip(
                p,
                u,
                Rect::from_min_size(
                    pos2(pop.left() + 9.7 * u, y + 0.5 * u),
                    vec2(1.6 * u, 1.3 * u),
                ),
                val,
                false,
                ink,
            );
            chip(
                p,
                u,
                Rect::from_min_size(
                    pos2(pop.left() + 11.4 * u, y + 0.5 * u),
                    vec2(1.3 * u, 1.3 * u),
                ),
                "+",
                false,
                ink,
            );
        };
        big(pop.top() + 2.4 * u, "HITS", "5");
        big(pop.top() + 5.0 * u, "ROTATION", "2");
        chip(
            p,
            u,
            Rect::from_min_size(
                pop.left_bottom() + vec2(8.2 * u, -2.2 * u),
                vec2(4.5 * u, 1.5 * u),
            ),
            "APPLY TO SNARE",
            true,
            ink,
        );
        // Random popover: density and a probability toggle.
        let rp = Rect::from_min_size(
            pos2(a.left() + 28.0 * u, bar.bottom() + 0.4 * u),
            vec2(11.0 * u, 7.5 * u),
        );
        p.rect_filled(rp, 0.6 * u, Color32::from_rgb(40, 43, 54));
        p.rect_stroke(
            rp,
            0.6 * u,
            egui::Stroke::new(2.0_f32, ink),
            egui::StrokeKind::Inside,
        );
        t(
            p,
            u,
            rp.left_top() + vec2(0.7 * u, 0.5 * u),
            egui::Align2::LEFT_TOP,
            "RANDOM \u{2022} SNARE",
            0.6,
            ink,
        );
        let sl = |y: f32, label: &str, v: f32| {
            t(
                p,
                u,
                pos2(rp.left() + 0.7 * u, y),
                egui::Align2::LEFT_CENTER,
                label,
                0.45,
                Color32::from_gray(150),
            );
            let tr = Rect::from_min_size(
                pos2(rp.left() + 0.7 * u, y + 0.6 * u),
                vec2(9.6 * u, 0.5 * u),
            );
            p.rect_filled(tr, 0.25 * u, Color32::from_rgb(70, 74, 88));
            p.rect_filled(
                Rect::from_min_size(tr.left_top(), vec2(tr.width() * v, tr.height())),
                0.25 * u,
                ink,
            );
            p.circle_filled(
                pos2(tr.left() + tr.width() * v, tr.center().y),
                0.55 * u,
                Color32::WHITE,
            );
        };
        sl(rp.top() + 2.4 * u, "DENSITY 40 %", 0.4);
        sl(rp.top() + 4.1 * u, "MUTATE AMOUNT 20 %", 0.2);
        chip(
            p,
            u,
            Rect::from_min_size(
                rp.left_bottom() + vec2(0.7 * u, -1.9 * u),
                vec2(4.6 * u, 1.4 * u),
            ),
            "ROLL NEW",
            true,
            ink,
        );
        chip(
            p,
            u,
            Rect::from_min_size(
                rp.left_bottom() + vec2(5.6 * u, -1.9 * u),
                vec2(4.6 * u, 1.4 * u),
            ),
            "MUTATE",
            false,
            ink,
        );
        // Len popover: quick values.
        let lp = Rect::from_min_size(
            pos2(a.left() + 6.0 * u, bar.bottom() + 0.4 * u),
            vec2(7.0 * u, 6.2 * u),
        );
        p.rect_filled(lp, 0.6 * u, Color32::from_rgb(40, 43, 54));
        p.rect_stroke(
            lp,
            0.6 * u,
            egui::Stroke::new(2.0_f32, ink),
            egui::StrokeKind::Inside,
        );
        t(
            p,
            u,
            lp.left_top() + vec2(0.7 * u, 0.5 * u),
            egui::Align2::LEFT_TOP,
            "LANE LENGTH",
            0.6,
            ink,
        );
        for (i, v) in ["3", "5", "7", "8", "12", "16", "24", "32"]
            .iter()
            .enumerate()
        {
            let r = Rect::from_min_size(
                lp.left_top()
                    + vec2(
                        0.7 * u + (i % 4) as f32 * 1.5 * u,
                        2.0 * u + (i / 4) as f32 * 1.5 * u,
                    ),
                vec2(1.35 * u, 1.3 * u),
            );
            chip(p, u, r, v, *v == "16", ink);
        }
        t(
            p,
            u,
            lp.left_bottom() + vec2(0.7 * u, -1.3 * u),
            egui::Align2::LEFT_CENTER,
            "1\u{2013}64 \u{2022} drag to set",
            0.42,
            Color32::from_gray(150),
        );
    });
}

/// Picture 3: P-locks of rack effects (a lock strip with a mapped parameter) and the Lane-FX mini chain of a row.
#[test]
fn the_advanced_step_sequencer_locks_and_lane_fx_are_written_as_a_picture() {
    let ink = HEADER;
    render_drawing("stepseq_locks_fx", 40.0, 18.0, &|p, u, a| {
        p.rect_filled(a, 0.0, Color32::from_rgb(22, 23, 29));
        let ruler = Rect::from_min_size(a.left_top(), vec2(a.width(), 1.5 * u));
        draft_ruler(p, u, ruler, 32);
        let bar = Rect::from_min_size(ruler.left_bottom(), vec2(a.width(), 1.7 * u));
        draft_top_bar(p, u, bar, ink, "Hat", "12");
        let strip_h = 5.2 * u;
        let grid = Rect::from_min_max(
            bar.left_bottom() + vec2(0.0, 0.15 * u),
            pos2(a.right(), a.bottom() - strip_h - 0.15 * u),
        );
        draft_grid(p, u, grid, &draft_rows(), 2, ink, 32);
        // A tall lock strip: the mapped parameter (Reverb > Size, a rack effect) as bars per step, a sweep tool.
        let strip = Rect::from_min_max(pos2(a.left(), a.bottom() - strip_h), a.right_bottom());
        p.rect_filled(strip, 0.0, Color32::from_rgb(30, 32, 40));
        chip(
            p,
            u,
            Rect::from_min_size(
                strip.left_top() + vec2(0.4 * u, 0.4 * u),
                vec2(4.2 * u, 1.0 * u),
            ),
            "REVERB \u{203A} SIZE \u{25BE}",
            true,
            Color32::from_rgb(255, 224, 80),
        );
        chip(
            p,
            u,
            Rect::from_min_size(
                strip.left_top() + vec2(0.4 * u, 1.6 * u),
                vec2(4.2 * u, 1.0 * u),
            ),
            "SWEEP \u{2197}",
            false,
            ink,
        );
        chip(
            p,
            u,
            Rect::from_min_size(
                strip.left_top() + vec2(0.4 * u, 2.8 * u),
                vec2(4.2 * u, 1.0 * u),
            ),
            "CLEAR LOCKS",
            false,
            ink,
        );
        let header_w = 5.0 * u;
        let cell_w = (a.width() - header_w) / 32.0;
        let vals = [
            (0usize, 0.2f32),
            (2, 0.35),
            (4, 0.5),
            (6, 0.65),
            (8, 0.8),
            (10, 0.95),
        ];
        for (s, v) in vals {
            let x = a.left() + header_w + s as f32 * cell_w;
            let hh = (strip_h - 1.0 * u) * v;
            p.rect_filled(
                Rect::from_min_max(
                    pos2(x + 0.1 * u, strip.bottom() - 0.4 * u - hh),
                    pos2(x + cell_w - 0.2 * u, strip.bottom() - 0.4 * u),
                ),
                0.1 * u,
                Color32::from_rgb(255, 224, 80),
            );
        }
        t(
            p,
            u,
            pos2(a.right() - 0.5 * u, strip.top() + 0.4 * u),
            egui::Align2::RIGHT_TOP,
            "yellow = parameter locks \u{2022} step 8 \u{2022} 80 %",
            0.45,
            Color32::from_gray(160),
        );
        // Lane FX sheet: three slots on the row, with a mini knob row.
        let sheet = Rect::from_min_size(
            pos2(a.left() + 6.0 * u, bar.bottom() + 1.0 * u),
            vec2(19.0 * u, 7.0 * u),
        );
        p.rect_filled(sheet, 0.6 * u, Color32::from_rgb(40, 43, 54));
        p.rect_stroke(
            sheet,
            0.6 * u,
            egui::Stroke::new(2.0_f32, ink),
            egui::StrokeKind::Inside,
        );
        t(
            p,
            u,
            sheet.left_top() + vec2(0.7 * u, 0.5 * u),
            egui::Align2::LEFT_TOP,
            "LANE FX \u{2022} HAT (before the mixer, no aux send)",
            0.55,
            ink,
        );
        for (i, (name, on)) in [("FILTER", true), ("BITCRUSH", true), ("DELAY", false)]
            .iter()
            .enumerate()
        {
            let r = Rect::from_min_size(
                sheet.left_top() + vec2(0.7 * u + i as f32 * 6.1 * u, 1.9 * u),
                vec2(5.8 * u, 4.6 * u),
            );
            p.rect_filled(r, 0.4 * u, Color32::from_rgb(34, 36, 45));
            chip(
                p,
                u,
                Rect::from_min_size(
                    r.left_top() + vec2(0.3 * u, 0.3 * u),
                    vec2(2.9 * u, 1.0 * u),
                ),
                name,
                *on,
                ink,
            );
            t(
                p,
                u,
                r.right_top() + vec2(-0.4 * u, 0.8 * u),
                egui::Align2::RIGHT_CENTER,
                if *on { "ON" } else { "OFF" },
                0.42,
                Color32::from_gray(150),
            );
            for k in 0..2 {
                let kc = r.left_top() + vec2(1.8 * u + k as f32 * 2.4 * u, 3.2 * u);
                p.circle_stroke(
                    kc,
                    0.8 * u,
                    egui::Stroke::new(3.0_f32, Color32::from_gray(90)),
                );
                p.circle_stroke(
                    kc,
                    0.8 * u,
                    egui::Stroke::new(3.0_f32, if *on { ink } else { Color32::from_gray(70) }),
                );
                t(
                    p,
                    u,
                    kc + vec2(0.0, 1.35 * u),
                    egui::Align2::CENTER_CENTER,
                    ["CUTOFF", "RES"][k],
                    0.34,
                    Color32::from_gray(160),
                );
            }
        }
    });
}

/// The real step sequencer (today's design) written as `stepseq_today.png`: six pads, a one-bar clip with hits. The
/// baseline the drafts have to stay close to.
struct DraftKit;

impl crate::ui::step_seq::DrumPads for DraftKit {
    fn count(&self) -> usize {
        6
    }
    fn names(&self, pad: usize) -> (&str, &str) {
        [
            ("Kick", "808 Kick"),
            ("Snare", "808 Snare"),
            ("Hat", "808 Hat"),
            ("Clap", "808 Clap"),
            ("Perc", "Rim"),
            ("Tom", "Low Tom"),
        ][pad]
    }
    fn midi_note(&self, _: usize) -> Option<u8> {
        None
    }
    fn custom_name(&self, _: usize) -> &str {
        ""
    }
}

#[test]
fn the_step_sequencer_of_today_is_written_as_a_picture() {
    use crate::song::{ChannelKind, Event, LaneKind, Song};
    let mut song = Song::default();
    song.add_channel(ChannelKind::Drums);
    let hits: [&[u32]; 6] = [
        &[0, 4, 8, 10, 12],
        &[4, 12, 15],
        &[0, 2, 4, 6, 8, 10, 12, 14],
        &[4, 12],
        &[0, 2, 3],
        &[1, 4, 6],
    ];
    let lane = song.channels[1]
        .lanes
        .iter()
        .position(|l| l.kind == LaneKind::Drums)
        .unwrap_or(0);
    let clip = song.channels[1].lanes[lane].add_clip(0, 4.0);
    let step: u32 = 32;
    for (pad, steps) in hits.iter().enumerate() {
        for &s in *steps {
            clip.events.push(Event::Drum {
                chance: Event::ALWAYS,
                pos: s * step,
                len_beats: 0.25,
                pad: pad as u8,
                velocity: 200,
                pan: 127,
                value: Event::DEFAULT_PITCH,
                repeat: 0,
            });
        }
    }
    let id = clip.id;
    let mut view = crate::ui::step_seq::StepSeqView::default();
    (view.lane, view.clip, view.selected) = (lane, Some(id), 1);
    // The view itself needs the rig's UiCtx: drawn through a second picture of the same size.
    let m = Metrics::from_pixels_per_point(1.0, UI_SCALE_PERCENT);
    let u = m.u_px();
    let (w, h) = (
        (40.0 * u + 2.0 * MARGIN) as usize,
        (18.0 * u + 2.0 * MARGIN) as usize,
    );
    let area = Rect::from_min_size(pos2(MARGIN, MARGIN), vec2(40.0 * u, 18.0 * u));
    let mut rig = Offscreen::with_app_font();
    rig.ctx.set_pixels_per_point(1.0);
    rig.scale_percent = UI_SCALE_PERCENT;
    rig.theme_id = THEME_ID;
    rig.screen = Rect::from_min_size(pos2(0.0, 0.0), vec2(w as f32, h as f32));
    let mut canvas = Canvas::new(w, h);
    for _ in 0..4 {
        let out = rig.full_frame(Vec::new(), &mut |ui, cx| {
            let mut child = ui.new_child(egui::UiBuilder::new().max_rect(area));
            let _ = view.show(&mut child, cx, &song, 1, &DraftKit);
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
        canvas.save("stepseq_today").display()
    );
}

/// The step sequencer with the new top bar, in today's style: the real view, cut at the ruler, with the bar between the
/// ruler and the grid (the real grid moved down), the lane lengths dimmed, a playhead per lane and lock dots on hits.
#[test]
fn the_step_sequencer_with_its_new_bar_is_written_as_a_picture() {
    use crate::song::{ChannelKind, Event, LaneKind, Song};
    let mut song = Song::default();
    song.add_channel(ChannelKind::Drums);
    let hits: [&[u32]; 6] = [
        &[0, 4, 8, 10, 12],
        &[4, 12, 15],
        &[0, 2, 4, 6, 8, 10],
        &[4, 12],
        &[0, 2, 3],
        &[1, 4, 6],
    ];
    let lane = song.channels[1]
        .lanes
        .iter()
        .position(|l| l.kind == LaneKind::Drums)
        .unwrap_or(0);
    let clip = song.channels[1].lanes[lane].add_clip(0, 4.0);
    for (pad, steps) in hits.iter().enumerate() {
        for &s in *steps {
            clip.events.push(Event::Drum {
                chance: Event::ALWAYS,
                pos: s * 32,
                len_beats: 0.25,
                pad: pad as u8,
                velocity: 200,
                pan: 127,
                value: Event::DEFAULT_PITCH,
                repeat: 0,
            });
        }
    }
    let id = clip.id;
    let mut view = crate::ui::step_seq::StepSeqView::default();
    (view.lane, view.clip, view.selected) = (lane, Some(id), 1);
    let m = Metrics::from_pixels_per_point(1.0, UI_SCALE_PERCENT);
    let u = m.u_px();
    let (w, h) = (
        (40.0 * u + 2.0 * MARGIN) as usize,
        (19.5 * u + 2.0 * MARGIN) as usize,
    );
    let area = Rect::from_min_size(pos2(MARGIN, MARGIN), vec2(40.0 * u, 19.5 * u));
    let ruler_h = 1.625 * u;
    let bar_h = 1.5 * u;
    let ink = Color32::from_rgb(242, 44, 60);
    let mut rig = Offscreen::with_app_font();
    rig.ctx.set_pixels_per_point(1.0);
    // The real view is shown twice (cut into the ruler and the grid): the same widget ids are no mistake here.
    rig.ctx.options_mut(|o| o.warn_on_id_clash = false);
    rig.scale_percent = UI_SCALE_PERCENT;
    rig.theme_id = THEME_ID;
    rig.screen = Rect::from_min_size(pos2(0.0, 0.0), vec2(w as f32, h as f32));
    let mut canvas = Canvas::new(w, h);
    for _ in 0..4 {
        let out = rig.full_frame(Vec::new(), &mut |ui, cx| {
            // The ruler strip of the real view.
            let top = Rect::from_min_size(area.left_top(), vec2(area.width(), ruler_h));
            let mut c1 = ui.new_child(egui::UiBuilder::new().max_rect(area));
            c1.set_clip_rect(top);
            let _ = view.show(&mut c1, cx, &song, 1, &DraftKit);
            // The grid of the real view, a bar lower.
            let below = Rect::from_min_max(
                pos2(area.left(), area.top() + ruler_h + bar_h),
                area.right_bottom(),
            );
            let mut c2 =
                ui.new_child(egui::UiBuilder::new().max_rect(area.translate(vec2(0.0, bar_h))));
            c2.set_clip_rect(below);
            let _ = view.show(&mut c2, cx, &song, 1, &DraftKit);
            let p = ui.painter();
            let bar = Rect::from_min_size(
                area.left_top() + vec2(0.0, ruler_h),
                vec2(area.width(), bar_h),
            );
            draft_top_bar(p, u, bar, ink, "Snare", "16");
            // Geometry of the real grid (measured off today's picture).
            let (gx, gy) = (area.left() + 3.125 * u, below.top());
            let (step_w, row_h) = (0.746 * u, 1.98 * u);
            let lens = [16usize, 16, 12, 16, 5, 7];
            let heads = [9usize, 9, 9, 9, 4, 2];
            for (r, (&len, &head)) in lens.iter().zip(&heads).enumerate() {
                let y = gy + r as f32 * row_h;
                if len < 16 {
                    // Past the lane's length: dimmed and cut off from the playhead.
                    let dim = Rect::from_min_max(
                        pos2(gx + len as f32 * step_w, y),
                        pos2(gx + 16.0 * step_w, y + row_h),
                    );
                    p.rect_filled(dim, 0.0, Color32::from_black_alpha(190));
                }
                let x = gx + head as f32 * step_w;
                p.rect_filled(
                    Rect::from_min_size(pos2(x, y), vec2(0.1 * u, row_h)),
                    0.0,
                    Color32::WHITE,
                );
            }
            // Lane length badges on the headers, a lock dot on two hits.
            for (r, len) in lens.iter().enumerate() {
                let y = gy + r as f32 * row_h;
                t(
                    p,
                    u,
                    pos2(area.left() + 2.9 * u, y + 0.25 * u),
                    egui::Align2::RIGHT_TOP,
                    &format!("{len}"),
                    0.42,
                    Color32::from_gray(170),
                );
            }
            for (r, s) in [(1usize, 4usize), (2, 2), (2, 6), (0, 8)] {
                let c = pos2(
                    gx + (s as f32 + 0.72) * step_w,
                    gy + r as f32 * row_h + 0.4 * u,
                );
                p.circle_filled(c, 0.14 * u, Color32::from_rgb(255, 224, 80));
            }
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
        canvas.save("stepseq_new_bar").display()
    );
}

/// DRAFT: today's step sequencer (the real view) narrowed by a tool rail on its right edge (landscape phones lack height,
/// not width), with rounded row headers drawn over the old square ones. The rail works on the selected row; no popups.
#[test]
fn the_step_sequencer_with_a_tool_rail_is_written_as_a_picture() {
    use crate::song::{ChannelKind, Event, LaneKind, Song};
    let mut song = Song::default();
    song.add_channel(ChannelKind::Drums);
    let hits: [&[u32]; 6] = [
        &[0, 4, 8, 10, 12],
        &[4, 12, 15],
        &[0, 2, 4, 6, 8, 10],
        &[4, 12],
        &[0, 2, 3],
        &[1, 4, 6],
    ];
    let lane = song.channels[1]
        .lanes
        .iter()
        .position(|l| l.kind == LaneKind::Drums)
        .unwrap_or(0);
    let clip = song.channels[1].lanes[lane].add_clip(0, 4.0);
    for (pad, steps) in hits.iter().enumerate() {
        for &s in *steps {
            clip.events.push(Event::Drum {
                chance: Event::ALWAYS,
                pos: s * 32,
                len_beats: 0.25,
                pad: pad as u8,
                velocity: 200,
                pan: 127,
                value: Event::DEFAULT_PITCH,
                repeat: 0,
            });
        }
    }
    let id = clip.id;
    let mut view = crate::ui::step_seq::StepSeqView::default();
    (view.lane, view.clip, view.selected) = (lane, Some(id), 1);
    let m = Metrics::from_pixels_per_point(1.0, UI_SCALE_PERCENT);
    let u = m.u_px();
    let (w, h) = (
        (40.0 * u + 2.0 * MARGIN) as usize,
        (18.0 * u + 2.0 * MARGIN) as usize,
    );
    let area = Rect::from_min_size(pos2(MARGIN, MARGIN), vec2(40.0 * u, 18.0 * u));
    let rail_w = 7.6 * u;
    let grid_area =
        Rect::from_min_size(area.left_top(), vec2(area.width() - rail_w, area.height()));
    let rail = Rect::from_min_max(
        pos2(grid_area.right() + 0.2 * u, area.top()),
        area.right_bottom(),
    );
    let ink = Color32::from_rgb(242, 44, 60);
    let dark = Color32::from_rgb(24, 25, 31);
    let mut rig = Offscreen::with_app_font();
    rig.ctx.set_pixels_per_point(1.0);
    rig.scale_percent = UI_SCALE_PERCENT;
    rig.theme_id = THEME_ID;
    rig.screen = Rect::from_min_size(pos2(0.0, 0.0), vec2(w as f32, h as f32));
    let mut canvas = Canvas::new(w, h);
    for _ in 0..4 {
        let out = rig.full_frame(Vec::new(), &mut |ui, cx| {
            let mut c = ui.new_child(egui::UiBuilder::new().max_rect(grid_area));
            let _ = view.show(&mut c, cx, &song, 1, &DraftKit);
            let p = ui.painter();
            // Rounded row headers over the old square ones.
            let (gx, gy, row_h) = (area.left() + 3.125 * u, area.top() + 1.625 * u, 1.98 * u);
            let names = [
                ("Kick", "808 Kick"),
                ("Snare", "808 Snare"),
                ("Hat", "808 Hat"),
                ("Clap", "808 Clap"),
                ("Perc", "Rim"),
                ("Tom", "Low Tom"),
            ];
            let lens = [16usize, 16, 12, 16, 5, 7];
            for (r, (name, sample)) in names.iter().enumerate() {
                let y = gy + r as f32 * row_h;
                let cover =
                    Rect::from_min_max(pos2(area.left(), y), pos2(gx - 0.02 * u, y + row_h));
                p.rect_filled(cover, 0.0, Color32::from_rgb(22, 23, 28));
                let pill = cover.shrink2(vec2(0.15 * u, 0.12 * u));
                let on = r == 1;
                p.rect_filled(
                    pill,
                    0.35 * u,
                    if on {
                        ink
                    } else {
                        Color32::from_rgb(36, 38, 47)
                    },
                );
                if !on {
                    p.rect_filled(
                        Rect::from_min_size(
                            pill.left_top() + vec2(0.0, 0.3 * u),
                            vec2(0.14 * u, pill.height() - 0.6 * u),
                        ),
                        0.07 * u,
                        ink,
                    );
                }
                let (c1, c2) = if on {
                    (Color32::WHITE, Color32::from_gray(235))
                } else {
                    (Color32::from_gray(235), Color32::from_gray(150))
                };
                t(
                    p,
                    u,
                    pill.left_top() + vec2(0.5 * u, 0.5 * u),
                    egui::Align2::LEFT_CENTER,
                    name,
                    0.6,
                    c1,
                );
                t(
                    p,
                    u,
                    pill.left_top() + vec2(0.5 * u, 1.25 * u),
                    egui::Align2::LEFT_CENTER,
                    sample,
                    0.38,
                    c2,
                );
                t(
                    p,
                    u,
                    pill.right_top() + vec2(-0.3 * u, 0.5 * u),
                    egui::Align2::RIGHT_CENTER,
                    &format!("{}", lens[r]),
                    0.4,
                    c2,
                );
                // Dimmed steps past the row's length, a handle at its end.
                let step_w = 0.746 * u;
                if lens[r] < 16 {
                    let dim = Rect::from_min_max(
                        pos2(gx + lens[r] as f32 * step_w, y),
                        pos2(gx + 16.0 * step_w, y + row_h),
                    );
                    p.rect_filled(dim, 0.0, Color32::from_black_alpha(190));
                }
                let hx = gx + lens[r] as f32 * step_w;
                p.rect_filled(
                    Rect::from_center_size(pos2(hx, y + row_h * 0.5), vec2(0.22 * u, 0.9 * u)),
                    0.1 * u,
                    if on {
                        Color32::WHITE
                    } else {
                        Color32::from_gray(120)
                    },
                );
            }
            // The tool rail on the selected row.
            p.rect_filled(rail, 0.5 * u, Color32::from_rgb(30, 32, 40));
            let x0 = rail.left() + 0.5 * u;
            let wr = rail.width() - 1.0 * u;
            let mut y = rail.top() + 0.4 * u;
            t(
                p,
                u,
                pos2(x0, y + 0.4 * u),
                egui::Align2::LEFT_CENTER,
                "SNARE",
                0.6,
                ink,
            );
            y += 1.2 * u;
            let label = |p: &egui::Painter, y: f32, s: &str| {
                t(
                    p,
                    u,
                    pos2(x0, y),
                    egui::Align2::LEFT_CENTER,
                    s,
                    0.4,
                    Color32::from_gray(140),
                )
            };
            let stepper = |p: &egui::Painter, y: f32, s: &str| {
                chip(
                    p,
                    u,
                    Rect::from_min_size(pos2(x0, y), vec2(1.7 * u, 1.3 * u)),
                    "\u{25C0}",
                    false,
                    ink,
                );
                chip(
                    p,
                    u,
                    Rect::from_min_size(pos2(x0 + 1.8 * u, y), vec2(wr - 3.6 * u, 1.3 * u)),
                    s,
                    false,
                    ink,
                );
                chip(
                    p,
                    u,
                    Rect::from_min_size(pos2(x0 + wr - 1.7 * u, y), vec2(1.7 * u, 1.3 * u)),
                    "\u{25B6}",
                    false,
                    ink,
                );
            };
            label(p, y, "LENGTH");
            stepper(p, y + 0.5 * u, "16");
            y += 2.2 * u;
            label(p, y, "EUCLID  HITS");
            stepper(p, y + 0.5 * u, "5");
            y += 1.9 * u;
            label(p, y, "ROTATE");
            stepper(p, y + 0.5 * u, "2");
            y += 1.9 * u;
            chip(
                p,
                u,
                Rect::from_min_size(pos2(x0, y), vec2(wr, 1.3 * u)),
                "APPLY EUCLID",
                true,
                ink,
            );
            y += 1.9 * u;
            label(p, y, "RANDOM");
            chip(
                p,
                u,
                Rect::from_min_size(pos2(x0, y + 0.5 * u), vec2(wr * 0.48, 1.3 * u)),
                "ROLL",
                false,
                ink,
            );
            chip(
                p,
                u,
                Rect::from_min_size(pos2(x0 + wr * 0.52, y + 0.5 * u), vec2(wr * 0.48, 1.3 * u)),
                "MUTATE",
                false,
                ink,
            );
            y += 2.2 * u;
            label(p, y, "SHIFT");
            chip(
                p,
                u,
                Rect::from_min_size(pos2(x0, y + 0.5 * u), vec2(wr * 0.48, 1.3 * u)),
                "\u{25C0}",
                false,
                ink,
            );
            chip(
                p,
                u,
                Rect::from_min_size(pos2(x0 + wr * 0.52, y + 0.5 * u), vec2(wr * 0.48, 1.3 * u)),
                "\u{25B6}",
                false,
                ink,
            );
            y += 2.2 * u;
            chip(
                p,
                u,
                Rect::from_min_size(pos2(x0, y), vec2(wr, 1.3 * u)),
                "CLEAR ROW",
                false,
                ink,
            );
            let _ = dark;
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
    println!("preview written: {}", canvas.save("stepseq_rail").display());
}

/// DRAFT: the step sequencer's bottom strip, built from the app's own widgets (tabs, knobs, dropdowns, text buttons). One
/// tab is open at a time: LENGTH, EUCLID, RANDOM, SHIFT, LOCKS. Each is written as `stepseq_strip_<tab>.png` and
/// stitched under today's editor by a script.
#[test]
fn the_step_sequencer_strip_is_written_as_pictures() {
    use crate::panels::build::*;
    let cell = |part: Part| part.margins(0.1, 0.1, 0.1, 0.1);
    let btn = |id: u32, label: &'static str| {
        cell(text_toggle(id, label).font(crate::metrics::FontSize::Pt12))
    };
    let drop = |id: u32, label: &'static str, items: &'static [&'static str]| {
        cell(spinner(id, label).items(items).compact())
    };
    let tabs_row = || tabs(1, "LENGTH · EUCLID · RANDOM · SHIFT · LOCKS").h(Size::U(1.25));
    let rows: [(&str, Vec<Part>); 5] = [
        (
            "length",
            vec![
                knob(11, "Length"),
                drop(12, "Grid", &["1/16"]),
                btn(13, "Own playhead"),
                knob(14, "Offset"),
            ],
        ),
        (
            "euclid",
            vec![
                knob(11, "Hits"),
                knob(12, "Rotate"),
                drop(13, "Fill", &["Replace"]),
                btn(14, "Apply"),
            ],
        ),
        (
            "random",
            vec![
                knob(11, "Density"),
                knob(12, "Mutate"),
                btn(13, "Roll"),
                btn(14, "Mutate now"),
            ],
        ),
        (
            "shift",
            vec![
                btn(11, "<  Left"),
                btn(12, "Right  >"),
                knob(13, "By"),
                btn(14, "Clear row"),
            ],
        ),
        (
            "locks",
            vec![
                drop(11, "Param", &["Velocity"]),
                knob(12, "Probability"),
                btn(13, "Sweep"),
                btn(14, "Clear locks"),
            ],
        ),
    ];
    for (k, (name, parts)) in rows.into_iter().enumerate() {
        let panel = panels::Panel::new(vstack([
            tabs_row(),
            hstack(parts.into_iter().map(|p| p.margins(0.2, 0.1, 0.2, 0.1))).h(Size::U(2.85)),
        ]));
        let mut module = ModuleInstance::new(honeydew_audio::mseg::MSEG, 1);
        let _ = k;
        render_card_w(
            &format!("stepseq_strip_{name}"),
            &mut module,
            "",
            1.25 + 2.85 + 2.1,
            None,
            Some(&panel),
            38.0,
        );
    }
}

/// A value field in the Wavetable Osc's style: a dark rounded box, the parameter's name grey at the left, its value in the
/// channel colour at the right.
fn value_field(p: &egui::Painter, u: f32, r: Rect, name: &str, value: &str, ink: Color32) {
    p.rect_filled(r, 0.4 * u, Color32::from_rgb(34, 36, 45));
    t(
        p,
        u,
        r.left_center() + vec2(0.5 * u, 0.0),
        egui::Align2::LEFT_CENTER,
        name,
        0.5,
        Color32::from_gray(170),
    );
    t(
        p,
        u,
        r.right_center() - vec2(0.5 * u, 0.0),
        egui::Align2::RIGHT_CENTER,
        value,
        0.62,
        ink,
    );
}

/// A text button of the strip: the same dark box, the label centred (lit with `on`).
fn strip_button(p: &egui::Painter, u: f32, r: Rect, label: &str, on: bool, ink: Color32) {
    p.rect_filled(
        r,
        0.4 * u,
        if on {
            ink
        } else {
            Color32::from_rgb(34, 36, 45)
        },
    );
    let c = if on {
        Color32::from_rgb(20, 20, 24)
    } else {
        Color32::from_gray(210)
    };
    t(p, u, r.center(), egui::Align2::CENTER_CENTER, label, 0.5, c);
}

/// One thin strip row under the grid: the five tabs as plain text (the open one in the channel colour with a bar under it),
/// then the open tab's fields and buttons, and the collapse chevron at the right.
fn draft_strip_row(
    p: &egui::Painter,
    u: f32,
    rect: Rect,
    ink: Color32,
    open: usize,
    fields: &[(&str, &str)],
    buttons: &[(&str, bool)],
) {
    p.rect_filled(rect, 0.0, Color32::from_rgb(26, 28, 35));
    let tabs = ["LEN", "EUCLID", "RANDOM", "SHIFT", "LOCKS"];
    let mut x = rect.left() + 0.6 * u;
    for (i, name) in tabs.iter().enumerate() {
        let w = (0.5 * name.len() as f32 + 0.9) * u;
        let on = i == open;
        t(
            p,
            u,
            pos2(x + w * 0.5, rect.center().y - 0.1 * u),
            egui::Align2::CENTER_CENTER,
            name,
            0.5,
            if on { ink } else { Color32::from_gray(150) },
        );
        if on {
            p.rect_filled(
                Rect::from_min_size(pos2(x, rect.bottom() - 0.22 * u), vec2(w, 0.12 * u)),
                0.0,
                ink,
            );
        }
        x += w + 0.1 * u;
    }
    x += 0.5 * u;
    let (fy, fh) = (rect.top() + 0.3 * u, rect.height() - 0.6 * u);
    for (name, value) in fields {
        let w = (0.5 * name.len() as f32 + 0.5 * value.len() as f32 + 2.2) * u;
        value_field(
            p,
            u,
            Rect::from_min_size(pos2(x, fy), vec2(w, fh)),
            name,
            value,
            ink,
        );
        x += w + 0.25 * u;
    }
    for (label, on) in buttons {
        let w = (0.5 * label.len() as f32 + 1.4) * u;
        strip_button(
            p,
            u,
            Rect::from_min_size(pos2(x, fy), vec2(w, fh)),
            label,
            *on,
            ink,
        );
        x += w + 0.25 * u;
    }
    t(
        p,
        u,
        pos2(rect.right() - 0.8 * u, rect.center().y),
        egui::Align2::CENTER_CENTER,
        "\u{2304}",
        0.8,
        Color32::from_gray(170),
    );
}

/// DRAFT: today's editor, row headers slightly rounded, and one slim strip row under the grid (about 1.9 U), built from the
/// Wavetable Osc's value fields. Written as `stepseq_slim_<tab>.png`.
#[test]
fn the_step_sequencer_with_a_slim_strip_is_written_as_pictures() {
    use crate::song::{ChannelKind, Event, LaneKind, Song};
    let mut song = Song::default();
    song.add_channel(ChannelKind::Drums);
    let hits: [&[u32]; 6] = [
        &[0, 4, 8, 10, 12],
        &[4, 12, 15],
        &[0, 2, 4, 6, 8, 10],
        &[4, 12],
        &[0, 2, 3],
        &[1, 4, 6],
    ];
    let lane = song.channels[1]
        .lanes
        .iter()
        .position(|l| l.kind == LaneKind::Drums)
        .unwrap_or(0);
    let clip = song.channels[1].lanes[lane].add_clip(0, 4.0);
    for (pad, steps) in hits.iter().enumerate() {
        for &s in *steps {
            clip.events.push(Event::Drum {
                chance: Event::ALWAYS,
                pos: s * 32,
                len_beats: 0.25,
                pad: pad as u8,
                velocity: 200,
                pan: 127,
                value: Event::DEFAULT_PITCH,
                repeat: 0,
            });
        }
    }
    let id = clip.id;
    let m = Metrics::from_pixels_per_point(1.0, UI_SCALE_PERCENT);
    let u = m.u_px();
    #[allow(clippy::type_complexity)]
    let variants: [(&str, usize, Vec<(&str, &str)>, Vec<(&str, bool)>); 4] = [
        (
            "len",
            0,
            vec![("LEN", "16"), ("GRID", "1/16"), ("OFS", "0")],
            vec![("OWN PLAYHEAD", false)],
        ),
        (
            "euclid",
            1,
            vec![("HITS", "5"), ("ROT", "2")],
            vec![("APPLY", true)],
        ),
        (
            "random",
            2,
            vec![("DENS", "40 %"), ("MUT", "20 %")],
            vec![("ROLL", true), ("MUTATE", false)],
        ),
        (
            "locks",
            4,
            vec![("PARAM", "Reverb Size"), ("PROB", "100 %")],
            vec![("SWEEP", false), ("CLEAR", false)],
        ),
    ];
    for (name, open, fields, buttons) in variants {
        let mut view = crate::ui::step_seq::StepSeqView::default();
        (view.lane, view.clip, view.selected) = (lane, Some(id), 1);
        let (w, h) = (
            (40.0 * u + 2.0 * MARGIN) as usize,
            (18.0 * u + 2.0 * MARGIN) as usize,
        );
        let area = Rect::from_min_size(pos2(MARGIN, MARGIN), vec2(40.0 * u, 18.0 * u));
        let strip_h = 1.9 * u;
        let grid_area =
            Rect::from_min_size(area.left_top(), vec2(area.width(), area.height() - strip_h));
        let strip = Rect::from_min_max(pos2(area.left(), grid_area.bottom()), area.right_bottom());
        let ink = Color32::from_rgb(242, 44, 60);
        let mut rig = Offscreen::with_app_font();
        rig.ctx.set_pixels_per_point(1.0);
        rig.scale_percent = UI_SCALE_PERCENT;
        rig.theme_id = THEME_ID;
        rig.screen = Rect::from_min_size(pos2(0.0, 0.0), vec2(w as f32, h as f32));
        let mut canvas = Canvas::new(w, h);
        for _ in 0..4 {
            let out = rig.full_frame(Vec::new(), &mut |ui, cx| {
                let mut c = ui.new_child(egui::UiBuilder::new().max_rect(grid_area));
                let _ = view.show(&mut c, cx, &song, 1, &DraftKit);
                let p = ui.painter();
                // The row headers, slightly rounded and a gap between them (the selected one filled).
                let (gx, gy, row_h) = (area.left() + 3.125 * u, area.top() + 1.625 * u, 1.98 * u);
                let names = [
                    ("Kick", "808 Kick"),
                    ("Snare", "808 Snare"),
                    ("Hat", "808 Hat"),
                    ("Clap", "808 Clap"),
                    ("Perc", "Rim"),
                    ("Tom", "Low Tom"),
                ];
                for (r, (nm, sample)) in names.iter().enumerate() {
                    let y = gy + r as f32 * row_h;
                    let cover =
                        Rect::from_min_max(pos2(area.left(), y), pos2(gx - 0.02 * u, y + row_h));
                    p.rect_filled(cover, 0.0, Color32::from_rgb(22, 23, 28));
                    let pill = cover.shrink2(vec2(0.0, 0.06 * u));
                    let on = r == 1;
                    if on {
                        p.rect_filled(pill, 0.18 * u, ink);
                    }
                    let (c1, c2) = if on {
                        (Color32::from_rgb(20, 20, 24), Color32::from_rgb(40, 20, 24))
                    } else {
                        (ink, ink.gamma_multiply(0.8))
                    };
                    t(
                        p,
                        u,
                        pill.left_top() + vec2(0.4 * u, 0.7 * u),
                        egui::Align2::LEFT_CENTER,
                        nm,
                        0.6,
                        c1,
                    );
                    t(
                        p,
                        u,
                        pill.left_top() + vec2(0.4 * u, 1.35 * u),
                        egui::Align2::LEFT_CENTER,
                        sample,
                        0.38,
                        c2,
                    );
                }
                draft_strip_row(p, u, strip, ink, open, &fields, &buttons);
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
            canvas.save(&format!("stepseq_slim_{name}")).display()
        );
    }
}

/// What one container of the strip holds: its caption, its value fields (3-letter name, value) and its buttons.
struct StripGroup {
    caption: &'static str,
    fields: &'static [(&'static str, &'static str)],
    buttons: &'static [&'static str],
}

const STRIP_GROUPS: [StripGroup; 4] = [
    StripGroup {
        caption: "LANE",
        fields: &[("LEN", "16"), ("OFS", "0")],
        buttons: &[],
    },
    StripGroup {
        caption: "EUCLID",
        fields: &[("HIT", "5"), ("ROT", "2")],
        buttons: &["SET"],
    },
    StripGroup {
        caption: "RANDOM",
        fields: &[("DEN", "40"), ("VAR", "20")],
        buttons: &["ROLL", "MUT"],
    },
    StripGroup {
        caption: "SHIFT",
        fields: &[],
        buttons: &["<", ">", "CLR"],
    },
];

/// The whole strip in one row inside `rect`: a dark rounded container per category (caption grey, tiny), in it the fields
/// (name grey, value in the channel colour: dragged up and down) and the small buttons. Returns the x where it ends.
fn draft_strip_groups(p: &egui::Painter, u: f32, rect: Rect, ink: Color32, from_x: f32) -> f32 {
    let mut x = from_x;
    let (cy, ch) = (rect.top() + 0.2 * u, rect.height() - 0.4 * u);
    for g in &STRIP_GROUPS {
        let cap_w = (0.34 * g.caption.len() as f32 + 0.6) * u;
        let fields_w: f32 = g
            .fields
            .iter()
            .map(|(n, v)| (0.42 * n.len() as f32 + 0.45 * v.len() as f32 + 1.0) * u + 0.15 * u)
            .sum();
        let btn_w: f32 = g
            .buttons
            .iter()
            .map(|b| (0.42 * b.chars().count() as f32 + 1.0) * u + 0.15 * u)
            .sum();
        let w = cap_w + fields_w + btn_w + 0.25 * u;
        let c = Rect::from_min_size(pos2(x, cy), vec2(w, ch));
        p.rect_filled(c, 0.45 * u, Color32::from_rgb(30, 32, 40));
        t(
            p,
            u,
            pos2(x + 0.35 * u, c.center().y),
            egui::Align2::LEFT_CENTER,
            g.caption,
            0.34,
            Color32::from_gray(120),
        );
        let mut fx = x + cap_w;
        let (fy, fh) = (c.top() + 0.18 * u, c.height() - 0.36 * u);
        for (n, v) in g.fields {
            let fw = (0.42 * n.len() as f32 + 0.45 * v.len() as f32 + 1.0) * u;
            let r = Rect::from_min_size(pos2(fx, fy), vec2(fw, fh));
            p.rect_filled(r, 0.35 * u, Color32::from_rgb(40, 43, 54));
            t(
                p,
                u,
                r.left_center() + vec2(0.35 * u, 0.0),
                egui::Align2::LEFT_CENTER,
                n,
                0.42,
                Color32::from_gray(160),
            );
            t(
                p,
                u,
                r.right_center() - vec2(0.35 * u, 0.0),
                egui::Align2::RIGHT_CENTER,
                v,
                0.5,
                ink,
            );
            fx += fw + 0.15 * u;
        }
        for b in g.buttons {
            let bw = (0.42 * b.chars().count() as f32 + 1.0) * u;
            let r = Rect::from_min_size(pos2(fx, fy), vec2(bw, fh));
            let lit = *b == "SET" || *b == "ROLL";
            p.rect_filled(
                r,
                0.35 * u,
                if lit {
                    ink
                } else {
                    Color32::from_rgb(40, 43, 54)
                },
            );
            t(
                p,
                u,
                r.center(),
                egui::Align2::CENTER_CENTER,
                b,
                0.42,
                if lit {
                    Color32::from_rgb(20, 20, 24)
                } else {
                    Color32::from_gray(210)
                },
            );
            fx += bw + 0.15 * u;
        }
        x += w + 0.3 * u;
    }
    x
}

/// DRAFT: the strip as the owner described it (no tabs, one row, categories in dark containers). The whole strip, a wide
/// picture, and the editor with it closed (only the grip) and open (the strip slid up under the grid).
#[test]
fn the_step_sequencer_one_row_strip_is_written_as_pictures() {
    let ink = Color32::from_rgb(242, 44, 60);
    render_drawing("stepseq_row_full", 56.0, 2.4, &|p, u, a| {
        p.rect_filled(a, 0.0, Color32::from_rgb(26, 28, 35));
        let end = draft_strip_groups(p, u, a, ink, a.left() + 0.5 * u);
        t(
            p,
            u,
            pos2(a.right() - 0.3 * u, a.bottom() - 0.3 * u),
            egui::Align2::RIGHT_BOTTOM,
            &format!(
                "full width: {:.0} U (swipes sideways on a phone)",
                (end - a.left()) / u
            ),
            0.34,
            Color32::from_gray(130),
        );
    });
}

/// The strip as the owner asked for it on day 6 (his screenshots of the Wavetable Osc's fields and the graph lane's tab):
/// every category is a small chip, slightly lighter than the fields; the open one has slid its fields out to the right of
/// its chip and pushed the chips after it aside. A field is the Wavetable Osc's OCT/FIN box: dark (33,34,38), the name grey
/// (128,129,134) at the left, the value in the channel colour at the right, as wide as its text needs. `open` is the group index.
fn draft_strip_slid(p: &egui::Painter, u: f32, rect: Rect, ink: Color32, open: &[usize]) {
    let (editor, field, group, grey) = (
        Color32::from_rgb(23, 24, 28),
        Color32::from_rgb(33, 34, 38),
        Color32::from_rgb(37, 38, 43),
        Color32::from_rgb(128, 129, 134),
    );
    p.rect_filled(rect, 0.0, editor);
    let (cy, ch) = (rect.top() + 0.3 * u, rect.height() - 0.6 * u);
    let mut x = rect.left() + 0.5 * u;
    for (i, g) in STRIP_GROUPS.iter().enumerate() {
        let on = open.contains(&i);
        // A closed chip is smaller than an open container: smaller text, tighter padding, less height.
        let cap_w = if on {
            (0.5 * g.caption.len() as f32 + 0.8) * u
        } else {
            (0.4 * g.caption.len() as f32 + 0.6) * u
        };
        let fw = |n: &str, v: &str| (0.4 * n.len() as f32 + 0.44 * v.len() as f32 + 0.9) * u;
        let bw = |b: &str| (0.42 * b.chars().count() as f32 + 0.8) * u;
        // The open category is one dark container round its caption and its fields; a closed one is the caption alone.
        let inner: f32 = g
            .fields
            .iter()
            .map(|(n, v)| fw(n, v) + 0.12 * u)
            .sum::<f32>()
            + g.buttons.iter().map(|b| bw(b) + 0.12 * u).sum::<f32>();
        let w = if on { cap_w + inner + 0.1 * u } else { cap_w };
        let c = if on {
            Rect::from_min_size(pos2(x, cy), vec2(w, ch))
        } else {
            Rect::from_center_size(pos2(x + w * 0.5, cy + ch * 0.5), vec2(w, ch * 0.72))
        };
        p.rect_filled(c, if on { 0.45 * u } else { 0.34 * u }, group);
        t(
            p,
            u,
            pos2(x + cap_w * 0.5, c.center().y),
            egui::Align2::CENTER_CENTER,
            g.caption,
            if on { 0.5 } else { 0.4 },
            if on { ink } else { Color32::from_gray(190) },
        );
        if on {
            let (fy, fh) = (c.top() + 0.14 * u, c.height() - 0.28 * u);
            let mut fx = x + cap_w;
            for (n, v) in g.fields {
                let r = Rect::from_min_size(pos2(fx, fy), vec2(fw(n, v), fh));
                p.rect_filled(r, 0.35 * u, field);
                t(
                    p,
                    u,
                    r.left_center() + vec2(0.4 * u, 0.0),
                    egui::Align2::LEFT_CENTER,
                    n,
                    0.5,
                    grey,
                );
                t(
                    p,
                    u,
                    r.right_center() - vec2(0.4 * u, 0.0),
                    egui::Align2::RIGHT_CENTER,
                    v,
                    0.5,
                    ink,
                );
                fx += fw(n, v) + 0.12 * u;
            }
            for b in g.buttons {
                let r = Rect::from_min_size(pos2(fx, fy), vec2(bw(b), fh));
                let lit = *b == "SET" || *b == "ROLL";
                p.rect_filled(r, 0.35 * u, if lit { ink } else { field });
                t(
                    p,
                    u,
                    r.center(),
                    egui::Align2::CENTER_CENTER,
                    b,
                    0.46,
                    if lit {
                        Color32::from_rgb(20, 20, 24)
                    } else {
                        Color32::from_gray(205)
                    },
                );
                fx += bw(b) + 0.12 * u;
            }
        }
        x += w + 0.15 * u;
    }
}

/// The two handles, as the owner circled the graph lane's: a tab with rounded top corners and a thin outline in the editor's
/// dark, a mark in the channel colour. The first is the graph lane's (three bars), the second is ours (`SEQ`).
fn draft_handles(p: &egui::Painter, u: f32, a: Rect, ink: Color32) {
    let editor = Color32::from_rgb(23, 24, 28);
    for k in 0..2 {
        let r = Rect::from_min_size(
            pos2(a.left() + 0.5 * u + k as f32 * 2.9 * u, a.top() + 0.3 * u),
            vec2(2.6 * u, 1.75 * u),
        );
        let top = egui::CornerRadius {
            nw: (0.6 * u) as u8,
            ne: (0.6 * u) as u8,
            sw: 0,
            se: 0,
        };
        p.rect_filled(r, top, editor);
        p.rect_stroke(
            r,
            top,
            egui::Stroke::new(1.5_f32, Color32::from_rgb(52, 54, 60)),
            egui::StrokeKind::Inside,
        );
        if k == 0 {
            for (dx, h) in [(-0.45_f32, 0.5_f32), (0.0, 0.9), (0.45, 0.35)] {
                let c = r.center() + vec2(dx * u, 0.35 * u);
                p.rect_filled(
                    Rect::from_center_size(c, vec2(0.28 * u, h * u)),
                    0.12 * u,
                    ink,
                );
            }
        } else {
            t(
                p,
                u,
                r.center() + vec2(0.0, 0.1 * u),
                egui::Align2::CENTER_CENTER,
                "SEQ",
                0.55,
                ink,
            );
        }
    }
}

#[test]
fn the_step_sequencer_slide_out_strip_is_written_as_pictures() {
    let ink = Color32::from_rgb(242, 44, 60);
    let sets: [(&str, &[usize]); 4] = [
        ("none", &[]),
        ("lane_random", &[0, 2]),
        ("euclid_shift", &[1, 3]),
        ("all", &[0, 1, 2, 3]),
    ];
    for (name, open) in sets {
        render_drawing(&format!("stepseq_slid_{name}"), 40.0, 1.7, &|p, u, a| {
            draft_strip_slid(p, u, a, ink, open);
        });
    }
    render_drawing("stepseq_handles", 7.0, 2.4, &|p, u, a| {
        p.rect_filled(a, 0.0, Color32::from_rgb(23, 24, 28));
        draft_handles(p, u, a, ink);
    });
}

/// One lane of the polyrhythm draft: name, lane length in steps, the lit steps (1-based, inside the lane's own cycle).
const POLY_LANES: [(&str, usize, &[usize]); 3] = [
    ("Kick", 16, &[1, 5, 9, 13]),
    ("Snare", 7, &[1, 4, 6]),
    ("Hat", 5, &[1, 3]),
];

/// The clip with free-running lane cycles (owner, day 6): a lane counts its steps from the clip start and goes on
/// counting past the pattern's loop. Cycle 1 of each lane is bright (the one you edit), later cycles are paler but keep
/// their hits, a thin line marks where a cycle starts, and what lies after the clip end is the dark playlist.
fn draft_poly(p: &egui::Painter, u: f32, a: Rect, ink: Color32, clip_steps: usize) {
    let (editor, cell, outside, grey) = (
        Color32::from_rgb(23, 24, 28),
        Color32::from_rgb(33, 34, 38),
        Color32::from_rgb(14, 15, 18),
        Color32::from_rgb(128, 129, 134),
    );
    p.rect_filled(a, 0.0, editor);
    let (label_w, step_w, row_h, head_h) = (4.2 * u, 1.2 * u, 1.3 * u, 1.1 * u);
    let x0 = a.left() + label_w;
    let cols = 32;
    let y0 = a.top() + head_h;
    // Header: step numbers every 4, the clip end as a flag.
    for s in 0..cols {
        if s % 4 == 0 {
            t(
                p,
                u,
                pos2(x0 + s as f32 * step_w + 0.1 * u, a.top() + 0.55 * u),
                egui::Align2::LEFT_CENTER,
                &format!("{}", s + 1),
                0.42,
                grey,
            );
        }
    }
    let end_x = x0 + clip_steps as f32 * step_w;
    for (i, (name, len, hits)) in POLY_LANES.iter().enumerate() {
        let y = y0 + i as f32 * row_h;
        t(
            p,
            u,
            pos2(a.left() + 0.5 * u, y + row_h * 0.5),
            egui::Align2::LEFT_CENTER,
            &format!("{name}  {len}"),
            0.5,
            ink,
        );
        for s in 0..cols {
            let r = Rect::from_min_size(
                pos2(x0 + s as f32 * step_w + 0.05 * u, y + 0.08 * u),
                vec2(step_w - 0.1 * u, row_h - 0.16 * u),
            );
            if s >= clip_steps {
                p.rect_filled(r, 0.1 * u, outside);
                continue;
            }
            let (cycle, in_cycle) = (s / len, s % len + 1);
            p.rect_filled(r, 0.1 * u, cell);
            if hits.contains(&in_cycle) {
                let c = if cycle == 0 {
                    ink
                } else {
                    Color32::from_rgba_unmultiplied(ink.r(), ink.g(), ink.b(), 105)
                };
                p.rect_filled(r, 0.1 * u, c);
            }
            // A thin line where a repeat of the cycle begins.
            if cycle > 0 && in_cycle == 1 {
                p.line_segment(
                    [
                        pos2(r.left() - 0.05 * u, y + 0.02 * u),
                        pos2(r.left() - 0.05 * u, y + row_h - 0.02 * u),
                    ],
                    egui::Stroke::new(2.0_f32, Color32::from_gray(150)),
                );
            }
        }
    }
    // The clip's right edge handle.
    let bottom = y0 + POLY_LANES.len() as f32 * row_h;
    p.line_segment(
        [pos2(end_x, a.top() + 0.2 * u), pos2(end_x, bottom)],
        egui::Stroke::new(3.0_f32, ink),
    );
    t(
        p,
        u,
        pos2(end_x - 0.2 * u, bottom + 0.6 * u),
        egui::Align2::RIGHT_CENTER,
        &format!("Clip: {clip_steps} steps"),
        0.5,
        Color32::from_gray(200),
    );
}

#[test]
fn the_polyrhythm_clip_is_written_as_pictures() {
    let ink = Color32::from_rgb(242, 44, 60);
    for (name, steps) in [("poly_16", 16usize), ("poly_32", 32)] {
        render_drawing(name, 44.0, 6.6, &|p, u, a| draft_poly(p, u, a, ink, steps));
    }
}

/// The real step sequencer with the SEQ strip up, LANE and RANDOM open, and the Snare on a length of its own (7 steps).
#[test]
fn the_real_seq_strip_is_written_as_a_picture() {
    use crate::song::{ChannelKind, Event, LaneKind, Song};
    let mut song = Song::default();
    song.add_channel(ChannelKind::Drums);
    let hits: [&[u32]; 4] = [
        &[0, 4, 8, 12],
        &[0, 3, 5],
        &[0, 2, 4, 6, 8, 10, 12, 14],
        &[4, 12],
    ];
    let lane = (song.channels[1].lanes.iter())
        .position(|l| l.kind == LaneKind::Drums)
        .unwrap_or(0);
    let clip = song.channels[1].lanes[lane].add_clip(0, 4.0);
    for (pad, steps) in hits.iter().enumerate() {
        for &s in *steps {
            clip.events.push(Event::Drum {
                chance: Event::ALWAYS,
                pos: s * 32,
                len_beats: 0.25,
                pad: pad as u8,
                velocity: 200,
                pan: 127,
                value: Event::DEFAULT_PITCH,
                repeat: 0,
            });
        }
    }
    crate::ui::step_seq::edit::set_cycle(clip, 1, 7, 0, crate::song::TimeSig::default());
    let id = clip.id;
    let mut view = crate::ui::step_seq::StepSeqView::default();
    (view.lane, view.clip, view.selected) = (lane, Some(id), 1);
    view.seq.open = true;
    view.seq.cats = [true, false, true, true, true, false];
    // Real strip height 2.9 U: the picture is a little taller than before.
    let m = Metrics::from_pixels_per_point(1.0, UI_SCALE_PERCENT);
    let u = m.u_px();
    let (w, h) = (
        (40.0 * u + 2.0 * MARGIN) as usize,
        (14.0 * u + 2.0 * MARGIN) as usize,
    );
    let area = Rect::from_min_size(pos2(MARGIN, MARGIN), vec2(40.0 * u, 14.0 * u));
    let mut rig = Offscreen::with_app_font();
    rig.ctx.set_pixels_per_point(1.0);
    rig.scale_percent = UI_SCALE_PERCENT;
    rig.theme_id = THEME_ID;
    rig.screen = Rect::from_min_size(pos2(0.0, 0.0), vec2(w as f32, h as f32));
    rig.ctx.options_mut(|o| o.warn_on_id_clash = false);
    let mut canvas = Canvas::new(w, h);
    for _ in 0..40 {
        let out = rig.full_frame(Vec::new(), &mut |ui, cx| {
            let mut child = ui.new_child(egui::UiBuilder::new().max_rect(area));
            let _ = view.show(&mut child, cx, &song, 1, &DraftKit);
            let ink = Color32::from_rgb(242, 44, 60);
            view.graph_knob(&mut child, cx, area, ink, &mut 0.0);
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
        canvas.save("stepseq_real_strip").display()
    );
}

/// A vertical slider of the Trance Delay draft: a track with a filled part to `v` (0…1), its value over it and its name
/// under it.
fn td_slider(p: &egui::Painter, u: f32, r: Rect, name: &str, value: &str, v: f32, ink: Color32) {
    let track = Rect::from_center_size(r.center(), vec2(0.5 * u, r.height() - 2.6 * u));
    p.rect_filled(track, 0.25 * u, Color32::from_rgb(34, 36, 45));
    let fill = Rect::from_min_max(
        pos2(track.left(), track.bottom() - track.height() * v),
        track.right_bottom(),
    );
    p.rect_filled(fill, 0.25 * u, ink);
    p.circle_filled(
        pos2(track.center().x, fill.top()),
        0.42 * u,
        Color32::from_gray(235),
    );
    let c = egui::Align2::CENTER_CENTER;
    t(
        p,
        u,
        pos2(r.center().x, r.top() + 0.6 * u),
        c,
        value,
        0.55,
        ink,
    );
    t(
        p,
        u,
        pos2(r.center().x, r.bottom() - 0.6 * u),
        c,
        name,
        0.42,
        Color32::from_gray(190),
    );
}

/// A field with a small bar under it, as the draft's knobs.
fn td_knob(p: &egui::Painter, u: f32, r: Rect, name: &str, value: &str, v: f32, ink: Color32) {
    value_field(p, u, r.with_max_y(r.top() + 1.0 * u), name, value, ink);
    let bar = Rect::from_min_size(r.left_top() + vec2(0.0, 1.2 * u), vec2(r.width(), 0.25 * u));
    p.rect_filled(bar, 0.12 * u, Color32::from_rgb(45, 47, 58));
    p.rect_filled(bar.with_max_x(bar.left() + bar.width() * v), 0.12 * u, ink);
}

/// Draft of the upgraded Trance Delay (ROADMAP: 3/16 timing, modern surface): note-value chips with dotted and triplet
/// switches, a picture of the echoes (left and right lane, fading with the feedback), a 16-step gate row that shapes
/// the echoes rhythmically (the "trance"), a mode list, knobs and sliders.
#[test]
fn the_trance_delay_draft_is_written_as_a_picture() {
    let ink = Color32::from_rgb(237, 70, 86);
    render_drawing("trance_delay_draft", 22.0, 13.0, &|p, u, a| {
        p.rect_filled(a, 0.0, Color32::from_rgb(24, 25, 31));
        let al = egui::Align2::LEFT_CENTER;
        let at = |x: f32, y: f32| a.left_top() + vec2(x * u, y * u);
        let grey = Color32::from_gray(150);
        // Row 1: the time, as note values (with the 3/16 the old panel lacks), and the three switches.
        t(p, u, at(0.6, 1.0), al, "TIME", 0.5, grey);
        let times = [
            "1/32", "1/16", "1/8", "3/16", "1/4", "3/8", "1/2", "3/4", "1/1",
        ];
        for (i, name) in times.iter().enumerate() {
            let r = Rect::from_min_size(at(2.6 + i as f32 * 1.55, 0.4), vec2(1.4 * u, 1.2 * u));
            chip(p, u, r, name, i == 3, ink);
        }
        for (i, name) in ["DOT", "TRIP", "SYNC"].iter().enumerate() {
            let r = Rect::from_min_size(at(17.0 + i as f32 * 1.7, 0.4), vec2(1.55 * u, 1.2 * u));
            chip(p, u, r, name, i == 2, ink);
        }
        // The echo picture: two lanes (L, R), bars falling off by the feedback; ping-pong alternates the lanes.
        let echo = Rect::from_min_size(at(0.6, 2.2), vec2(13.0 * u, 4.6 * u));
        p.rect_filled(echo, 0.5 * u, Color32::from_rgb(31, 32, 40));
        for (lane, name) in ["L", "R"].iter().enumerate() {
            let y = echo.top() + (2.1 + lane as f32 * 2.0) * u;
            t(
                p,
                u,
                pos2(echo.left() + 0.5 * u, y - 0.9 * u),
                al,
                name,
                0.5,
                grey,
            );
            let line = [
                pos2(echo.left() + 1.4 * u, y),
                pos2(echo.right() - 0.4 * u, y),
            ];
            p.line_segment(line, egui::Stroke::new(1.0_f32, Color32::from_gray(60)));
        }
        let feedback: f32 = 0.62;
        for n in 0..9 {
            let x = echo.left() + (1.6 + n as f32 * 1.3) * u;
            let h = 1.7 * u * feedback.powi(n);
            let y = echo.top() + (2.1 + (n % 2) as f32 * 2.0) * u;
            let alpha = (255.0 * (1.0 - n as f32 * 0.07)) as u8;
            let c = Color32::from_rgba_unmultiplied(ink.r(), ink.g(), ink.b(), alpha);
            p.rect_filled(
                Rect::from_min_max(pos2(x, y - h), pos2(x + 0.6 * u, y)),
                0.1 * u,
                c,
            );
        }
        let end = egui::Align2::RIGHT_CENTER;
        t(
            p,
            u,
            echo.right_top() + vec2(-0.5 * u, 0.7 * u),
            end,
            "3/16  ·  281 ms",
            0.5,
            Color32::from_gray(190),
        );
        // The sliders: the old three and two new ones (low cut, drive).
        let sliders = [
            ("FDBK", "62", 0.62),
            ("LO CUT", "120", 0.3),
            ("HI CUT", "8k", 0.7),
            ("DRIVE", "15", 0.15),
            ("MIX", "40", 0.4),
        ];
        for (i, (name, value, v)) in sliders.iter().enumerate() {
            let r = Rect::from_min_size(at(14.4 + i as f32 * 1.5, 2.2), vec2(1.5 * u, 4.6 * u));
            td_slider(p, u, r, name, value, *v, ink);
        }
        // The gate row: a lit step lets the echoes through, a dark one mutes them.
        t(p, u, at(0.6, 7.9), al, "GATE", 0.5, grey);
        let pattern = [1, 0, 1, 1, 0, 1, 0, 1, 1, 0, 1, 0, 1, 1, 0, 1];
        for (i, on) in pattern.iter().enumerate() {
            let r = Rect::from_min_size(at(2.6 + i as f32 * 0.85, 7.3), vec2(0.7 * u, 1.2 * u));
            p.rect_filled(
                r,
                0.12 * u,
                if *on == 1 {
                    ink
                } else {
                    Color32::from_rgb(45, 47, 58)
                },
            );
        }
        for (i, (name, value)) in [("RATE", "1/16"), ("DEPTH", "70"), ("SHAPE", "Hard")]
            .iter()
            .enumerate()
        {
            let r = Rect::from_min_size(at(2.6 + i as f32 * 3.9, 8.9), vec2(3.6 * u, 1.0 * u));
            value_field(p, u, r, name, value, ink);
        }
        // The mode list and the knobs that belong to the modes.
        t(p, u, at(0.6, 11.0), al, "MODE", 0.5, grey);
        for (i, name) in ["Stereo", "Ping-Pong", "Mirror", "Cross"]
            .iter()
            .enumerate()
        {
            let r = Rect::from_min_size(at(2.6 + i as f32 * 2.9, 10.4), vec2(2.7 * u, 1.2 * u));
            chip(p, u, r, name, i == 1, ink);
        }
        for (i, (name, value, v)) in [
            ("PAN", "L 20", 0.4),
            ("SPREAD", "60", 0.6),
            ("DUCK", "35", 0.35),
        ]
        .iter()
        .enumerate()
        {
            let r = Rect::from_min_size(at(14.4 + i as f32 * 2.5, 10.2), vec2(2.3 * u, 1.5 * u));
            td_knob(p, u, r, name, value, *v, ink);
        }
        t(
            p,
            u,
            at(0.6, 12.4),
            al,
            "new: 3/16, dotted and triplet, gate, spread, duck, low and high cut, drive",
            0.42,
            Color32::from_gray(110),
        );
    });
}

/// The accent of everything that is a parameter lock in the drafts (pads' corners, knobs, bars).
const LOCK: Color32 = Color32::from_rgb(255, 184, 76);
const PAD_GREY: Color32 = Color32::from_rgb(128, 129, 134);

/// How one pad of the step-pads draft looks.
#[derive(Clone, Copy, Default)]
struct PadLook {
    set: bool,
    flash: bool,
    playhead: bool,
    held: bool,
    dim: bool,
    lock: bool,
}

/// One pad: dark when empty, a solid dimmed channel colour when set, fully lit when just struck, a white ring under the
/// playhead, an amber ring while held, a small amber corner when it carries parameter locks, hatched past the row's end.
fn draft_pad(p: &egui::Painter, u: f32, r: Rect, n: usize, look: PadLook, ink: Color32) {
    let round = 0.5 * u;
    let mix = |a: Color32, k: f32| {
        Color32::from_rgb(
            (f32::from(a.r()) * k) as u8,
            (f32::from(a.g()) * k) as u8,
            (f32::from(a.b()) * k) as u8,
        )
    };
    let base = if look.dim {
        Color32::from_rgb(22, 23, 26)
    } else {
        Color32::from_rgb(33, 34, 38)
    };
    p.rect_filled(r, round, base);
    if look.set {
        p.rect_filled(r, round, if look.flash { ink } else { mix(ink, 0.55) });
        if look.flash {
            // The strike: a lighter core.
            p.rect_filled(
                r.shrink(0.9 * u),
                round,
                Color32::from_rgba_unmultiplied(255, 255, 255, 70),
            );
        }
    }
    let border = if look.set {
        ink
    } else {
        Color32::from_rgb(52, 54, 60)
    };
    let width = if look.set { 0.1 * u } else { 0.06 * u };
    p.rect_stroke(
        r,
        round,
        egui::Stroke::new(width, border),
        egui::StrokeKind::Inside,
    );
    if look.dim {
        for k in 0..8 {
            let o = k as f32 * 0.9 * u;
            let a = pos2(r.left() + 0.3 * u + o, r.bottom() - 0.3 * u);
            let b = pos2(r.left() + 0.3 * u + o + 1.2 * u, r.top() + 0.3 * u);
            if b.x < r.right() - 0.2 * u {
                p.line_segment(
                    [a, b],
                    egui::Stroke::new(0.05 * u, Color32::from_rgb(40, 42, 48)),
                );
            }
        }
    }
    if look.playhead {
        p.rect_stroke(
            r.expand(0.06 * u),
            round,
            egui::Stroke::new(0.17 * u, Color32::WHITE),
            egui::StrokeKind::Inside,
        );
    }
    if look.held {
        p.rect_stroke(
            r.expand(0.12 * u),
            round,
            egui::Stroke::new(0.22 * u, LOCK),
            egui::StrokeKind::Inside,
        );
    }
    if look.lock {
        let c = r.right_top();
        p.add(egui::Shape::convex_polygon(
            vec![c - vec2(1.5 * u, 0.0), c, c + vec2(0.0, 1.5 * u)],
            LOCK,
            egui::Stroke::NONE,
        ));
    }
    let tint = if (n - 1).is_multiple_of(4) {
        Color32::from_gray(200)
    } else {
        PAD_GREY
    };
    let tint = if look.set {
        Color32::from_gray(235)
    } else {
        tint
    };
    t(
        p,
        u,
        r.left_top() + vec2(0.7 * u, 0.9 * u),
        egui::Align2::LEFT_CENTER,
        &n.to_string(),
        0.75,
        tint,
    );
}

/// A knob of the draft's rack card: the ring to `v`, the saved value as a tick when a lock moved it (`lock`), the value in
/// the middle and the name under it.
fn draft_knob(
    p: &egui::Painter,
    u: f32,
    c: egui::Pos2,
    name: &str,
    text: &str,
    v: f32,
    lock: Option<f32>,
    ink: Color32,
) {
    let radius = 1.05 * u;
    let start = std::f32::consts::PI * 0.75;
    let full = std::f32::consts::PI * 1.5;
    let arc = |to: f32, w: f32, col: Color32, r: f32| {
        let pts: Vec<egui::Pos2> = (0..=28)
            .map(|k| {
                let a = start + full * to * k as f32 / 28.0;
                c + vec2(a.cos(), a.sin()) * r
            })
            .collect();
        p.add(egui::Shape::line(pts, egui::Stroke::new(w, col)));
    };
    arc(1.0, 0.16 * u, Color32::from_rgb(52, 54, 62), radius);
    match lock {
        None => {
            if v > 0.0 {
                arc(v, 0.2 * u, ink, radius);
            }
        }
        Some(l) => {
            // The saved value stays as a ring in the channel colour, thin; the lock is the amber arc over it, with a tick.
            arc(v, 0.1 * u, ink.gamma_multiply(0.55), radius + 0.3 * u);
            arc(l, 0.24 * u, LOCK, radius);
            let a = start + full * v;
            let (i, o) = (radius - 0.25 * u, radius + 0.55 * u);
            p.line_segment(
                [
                    c + vec2(a.cos(), a.sin()) * i,
                    c + vec2(a.cos(), a.sin()) * o,
                ],
                egui::Stroke::new(0.1 * u, Color32::from_gray(200)),
            );
        }
    }
    let cc = egui::Align2::CENTER_CENTER;
    t(
        p,
        u,
        c,
        cc,
        text,
        0.65,
        if lock.is_some() {
            LOCK
        } else {
            Color32::from_gray(225)
        },
    );
    t(p, u, c + vec2(0.0, 1.9 * u), cc, name, 0.55, PAD_GREY);
}

/// A padlock of `size` U at `c`, in `col`.
fn draft_padlock(p: &egui::Painter, u: f32, c: egui::Pos2, size: f32, col: Color32) {
    let body = Rect::from_center_size(
        c + vec2(0.0, 0.2 * size * u),
        vec2(0.8 * size * u, 0.6 * size * u),
    );
    p.rect_filled(body, 0.1 * size * u, col);
    let pts: Vec<egui::Pos2> = (0..=12)
        .map(|k| {
            let a = std::f32::consts::PI * (1.0 + k as f32 / 12.0);
            c + vec2(0.0, -0.1 * size * u) + vec2(a.cos(), a.sin()) * 0.28 * size * u
        })
        .collect();
    p.add(egui::Shape::line(
        pts,
        egui::Stroke::new(0.1 * size * u, col),
    ));
}

/// A numbered callout of the draft.
fn draft_callout(p: &egui::Painter, u: f32, c: egui::Pos2, n: usize) {
    p.circle_filled(c, 0.7 * u, Color32::from_rgb(70, 140, 255));
    t(
        p,
        u,
        c,
        egui::Align2::CENTER_CENTER,
        &n.to_string(),
        0.8,
        Color32::WHITE,
    );
}

/// Draft: the step pads beside the unchanged step sequencer, with parameter locks per held step (see the owner's brief).
#[test]
fn the_step_pads_draft_is_written_as_pictures() {
    let ink = Color32::from_rgb(237, 70, 86);
    let al = egui::Align2::LEFT_CENTER;
    let cc = egui::Align2::CENTER_CENTER;
    let field = Color32::from_rgb(33, 34, 38);
    let chip_fill = Color32::from_rgb(37, 38, 43);
    render_drawing("step_pads_phone", 22.0, 52.2, &|p, u, a| {
        p.rect_filled(a, 0.0, Color32::from_rgb(20, 21, 24));
        let at = |x: f32, y: f32| a.left_top() + vec2(x * u, y * u);
        let pill = |r: Rect, label: &str, on: bool, col: Color32| {
            p.rect_filled(r, 0.5 * u, if on { col } else { chip_fill });
            t(
                p,
                u,
                r.center(),
                cc,
                label,
                0.62,
                if on {
                    Color32::from_rgb(20, 20, 24)
                } else {
                    Color32::from_gray(200)
                },
            );
        };
        // 1. The transport bar, as it is.
        p.rect_filled(
            Rect::from_min_size(at(0.0, 0.0), vec2(22.0 * u, 2.2 * u)),
            0.0,
            Color32::from_rgb(28, 29, 33),
        );
        for (i, s) in ["■", "▶", "●"].iter().enumerate() {
            pill(
                Rect::from_min_size(at(0.5 + i as f32 * 2.0, 0.35), vec2(1.7 * u, 1.5 * u)),
                s,
                i == 1,
                ink,
            );
        }
        t(
            p,
            u,
            at(11.0, 1.1),
            cc,
            "Drums · Clip 1",
            0.65,
            Color32::from_gray(210),
        );
        // 2. The rack, open above: the sampler's card. A held step's locks show on its knobs (amber over the saved ring).
        let rack = Rect::from_min_size(at(0.4, 2.5), vec2(21.2 * u, 11.2 * u));
        p.rect_filled(rack, 0.6 * u, Color32::from_rgb(28, 29, 33));
        t(
            p,
            u,
            rack.left_top() + vec2(0.8 * u, 0.9 * u),
            al,
            "DW Sampler",
            0.7,
            Color32::from_gray(215),
        );
        t(
            p,
            u,
            rack.left_top() + vec2(5.6 * u, 0.9 * u),
            al,
            "Kick",
            0.62,
            ink,
        );
        let badge = Rect::from_min_size(
            rack.right_top() + vec2(-8.4 * u, 0.3 * u),
            vec2(8.0 * u, 1.2 * u),
        );
        p.rect_filled(badge, 0.6 * u, Color32::from_rgb(58, 46, 26));
        draft_padlock(p, u, badge.left_center() + vec2(0.8 * u, 0.0), 1.0, LOCK);
        t(
            p,
            u,
            badge.center() + vec2(0.7 * u, 0.0),
            cc,
            "STEP 9 · 2 LOCKS",
            0.6,
            LOCK,
        );
        let knobs = [
            ("PITCH", "0", 0.5, None),
            ("CUTOFF", "78", 0.40, Some(0.78)),
            ("RESO", "20", 0.2, None),
            ("ATTACK", "0", 0.05, None),
            ("DECAY", "35", 0.60, Some(0.35)),
            ("DRIVE", "10", 0.1, None),
            ("PAN", "C", 0.5, None),
            ("SEND A", "30", 0.3, None),
            ("SEND B", "0", 0.0, None),
            ("LEVEL", "80", 0.8, None),
        ];
        for (i, (name, text, v, lock)) in knobs.iter().enumerate() {
            let c = rack.left_top()
                + vec2(
                    (2.4 + (i % 5) as f32 * 4.1) * u,
                    (4.0 + (i / 5) as f32 * 3.9) * u,
                );
            draft_knob(p, u, c, name, text, *v, *lock, ink);
        }
        draft_callout(p, u, rack.left_bottom() + vec2(0.7 * u, -0.8 * u), 2);
        // 3. The step sequencer, unchanged: rows and 16 steps of the shown bar, a lock mark in the cells that carry locks.
        let grid = Rect::from_min_size(at(0.4, 14.0), vec2(21.2 * u, 7.0 * u));
        p.rect_filled(grid, 0.0, Color32::from_rgb(24, 25, 28));
        let rows = ["Kick", "Snare", "Hat", "Clap", "Perc"];
        let kick = [0usize, 4, 8, 12];
        let sets: [&[usize]; 5] = [
            &kick,
            &[4, 12],
            &[0, 2, 4, 6, 8, 10, 12, 14],
            &[12],
            &[7, 15],
        ];
        let (hw, cw) = (4.0 * u, (21.2 * u - 4.0 * u) / 16.0);
        for (i, name) in rows.iter().enumerate() {
            let y = grid.top() + 0.2 * u + i as f32 * 1.34 * u;
            let sel = i == 0;
            let hr = Rect::from_min_size(pos2(grid.left(), y), vec2(hw - 0.2 * u, 1.24 * u));
            p.rect_filled(hr, 0.0, if sel { ink } else { field });
            t(
                p,
                u,
                hr.left_center() + vec2(0.5 * u, 0.0),
                al,
                name,
                0.62,
                if sel {
                    Color32::from_rgb(20, 20, 24)
                } else {
                    Color32::from_gray(200)
                },
            );
            for s in 0..16usize {
                let r = Rect::from_min_size(
                    pos2(grid.left() + hw + s as f32 * cw, y),
                    vec2(cw - 1.0, 1.24 * u),
                );
                let on = sets[i].contains(&s);
                let col = if on {
                    ink
                } else if (s / 4) % 2 == 0 {
                    Color32::from_rgb(36, 37, 42)
                } else {
                    Color32::from_rgb(31, 32, 36)
                };
                p.rect_filled(r, 0.0, col);
                if i == 0 && (s == 4 || s == 8) {
                    let c = r.right_top();
                    p.add(egui::Shape::convex_polygon(
                        vec![c - vec2(0.55 * u, 0.0), c, c + vec2(0.0, 0.55 * u)],
                        LOCK,
                        egui::Stroke::NONE,
                    ));
                }
            }
        }
        // The held step's column, and the playhead.
        let hx = grid.left() + hw + 8.0 * cw;
        p.rect_stroke(
            Rect::from_min_max(
                pos2(hx - 1.0, grid.top() + 0.1 * u),
                pos2(hx + cw, grid.top() + 1.5 * u),
            ),
            0.0,
            egui::Stroke::new(0.12 * u, LOCK),
            egui::StrokeKind::Outside,
        );
        let ph = grid.left() + hw + 6.4 * cw;
        p.line_segment(
            [pos2(ph, grid.top()), pos2(ph, grid.bottom())],
            egui::Stroke::new(0.1 * u, Color32::WHITE),
        );
        draft_callout(p, u, grid.right_top() + vec2(-0.7 * u, 0.8 * u), 3);
        // 4. The graph lane, pulled up as today: the Lock item, now with as many parameter tabs as you like (scrolls).
        let lane = Rect::from_min_size(at(0.4, 21.2), vec2(21.2 * u, 5.6 * u));
        p.rect_filled(lane, 0.0, Color32::from_rgb(28, 29, 33));
        let tabs = [
            ("Cutoff", true),
            ("Decay", false),
            ("Reso", false),
            ("Drive", false),
            ("Attack", false),
            ("+", false),
        ];
        let mut x = lane.left() + 0.3 * u;
        for (name, on) in tabs {
            let w = (0.55 * name.len() as f32 + 1.2) * u;
            pill(
                Rect::from_min_size(pos2(x, lane.top() + 0.25 * u), vec2(w, 1.1 * u)),
                name,
                on,
                LOCK,
            );
            x += w + 0.25 * u;
        }
        let area = Rect::from_min_max(
            pos2(lane.left() + hw, lane.top() + 1.7 * u),
            pos2(lane.right() - 0.2 * u, lane.bottom() - 0.2 * u),
        );
        p.rect_filled(area, 0.0, Color32::from_rgb(33, 34, 38));
        let saved = 0.4;
        for s in [0usize, 4, 8, 12] {
            let x0 = grid.left() + hw + s as f32 * cw + 2.0;
            let lock = match s {
                4 => Some(0.55),
                8 => Some(0.78),
                _ => None,
            };
            let (v, col) = match lock {
                Some(v) => (v, LOCK),
                None => (saved, LOCK.gamma_multiply(0.28)),
            };
            let h = area.height() * v;
            p.rect_filled(
                Rect::from_min_max(
                    pos2(x0, area.bottom() - h),
                    pos2(x0 + cw - 4.0, area.bottom()),
                ),
                0.0,
                col,
            );
        }
        p.rect_stroke(
            Rect::from_min_max(pos2(hx - 1.0, area.top()), pos2(hx + cw, area.bottom())),
            0.0,
            egui::Stroke::new(0.1 * u, LOCK),
            egui::StrokeKind::Outside,
        );
        t(
            p,
            u,
            area.left_center() + vec2(-3.7 * u, 0.0),
            al,
            "same data",
            0.55,
            PAD_GREY,
        );
        draft_callout(p, u, lane.right_bottom() + vec2(-0.9 * u, -0.9 * u), 4);
        // 5. The drag handle of the bottom panel, and the control row.
        let handle = Rect::from_center_size(at(11.0, 27.3), vec2(4.0 * u, 0.5 * u));
        p.rect_filled(handle, 0.25 * u, Color32::from_gray(90));
        t(
            p,
            u,
            at(13.4, 27.3),
            al,
            "drag to resize",
            0.5,
            Color32::from_gray(100),
        );
        draft_callout(p, u, at(8.2, 27.3), 5);
        let y = 28.1;
        let sw = Rect::from_min_size(at(0.4, y), vec2(5.2 * u, 1.7 * u));
        p.rect_filled(sw, 0.5 * u, chip_fill);
        pill(
            Rect::from_min_size(
                sw.left_top() + vec2(0.15 * u, 0.15 * u),
                vec2(2.4 * u, 1.4 * u),
            ),
            "PLAY",
            false,
            ink,
        );
        pill(
            Rect::from_min_size(
                sw.left_top() + vec2(2.65 * u, 0.15 * u),
                vec2(2.4 * u, 1.4 * u),
            ),
            "STEPS",
            true,
            ink,
        );
        let nav = |x: f32, w: f32, label: &str, col: Color32| {
            let r = Rect::from_min_size(at(x, y), vec2(w * u, 1.7 * u));
            p.rect_filled(r, 0.5 * u, chip_fill);
            t(
                p,
                u,
                r.left_center() + vec2(0.8 * u, 0.0),
                cc,
                "‹",
                0.95,
                Color32::from_gray(210),
            );
            t(p, u, r.center(), cc, label, 0.62, col);
            t(
                p,
                u,
                r.right_center() - vec2(0.8 * u, 0.0),
                cc,
                "›",
                0.95,
                Color32::from_gray(210),
            );
        };
        nav(5.9, 4.4, "BAR 1/2", Color32::from_gray(225));
        nav(10.6, 4.2, "KICK", ink);
        pill(
            Rect::from_min_size(at(15.2, y), vec2(2.9 * u, 1.7 * u)),
            "LOCK",
            true,
            LOCK,
        );
        pill(
            Rect::from_min_size(at(18.4, y), vec2(3.2 * u, 1.7 * u)),
            "CLEAR",
            false,
            LOCK,
        );
        draft_callout(p, u, at(18.1, y), 6);
        // 6. The pads: 4 × 4 steps of the shown bar. Kick: four on the floor. Step 9 is held (amber ring), steps 5 and 9
        // carry locks (amber corner), the playhead (white ring) is on step 7, step 1 was just struck. The row is 16 long.
        let pad = 4.95 * u;
        let gap = 0.4 * u;
        let x0 = a.left() + (22.0 * u - 4.0 * pad - 3.0 * gap) / 2.0;
        let top = a.top() + 30.1 * u;
        for n in 1..=16usize {
            let (col, rowi) = ((n - 1) % 4, (n - 1) / 4);
            let r = Rect::from_min_size(
                pos2(
                    x0 + col as f32 * (pad + gap),
                    top + rowi as f32 * (pad + gap),
                ),
                vec2(pad, pad),
            );
            let look = PadLook {
                set: [1, 5, 9, 13].contains(&n),
                flash: n == 1,
                playhead: n == 7,
                held: n == 9,
                dim: false,
                lock: n == 5 || n == 9,
            };
            draft_pad(p, u, r, n, look, ink);
        }
        draft_callout(
            p,
            u,
            pos2(
                x0 + (pad + gap) - 0.9 * u,
                top + 2.0 * (pad + gap) + 0.7 * u,
            ),
            1,
        );
    });

    // The legend: the pad states, and what each numbered part of the phone picture does.
    render_drawing("step_pads_states", 22.0, 27.0, &|p, u, a| {
        p.rect_filled(a, 0.0, Color32::from_rgb(20, 21, 24));
        let at = |x: f32, y: f32| a.left_top() + vec2(x * u, y * u);
        let states = [
            ("empty", PadLook::default()),
            (
                "set",
                PadLook {
                    set: true,
                    ..PadLook::default()
                },
            ),
            (
                "struck",
                PadLook {
                    set: true,
                    flash: true,
                    ..PadLook::default()
                },
            ),
            (
                "playhead",
                PadLook {
                    playhead: true,
                    ..PadLook::default()
                },
            ),
            (
                "held",
                PadLook {
                    set: true,
                    held: true,
                    ..PadLook::default()
                },
            ),
            (
                "has locks",
                PadLook {
                    set: true,
                    lock: true,
                    ..PadLook::default()
                },
            ),
            (
                "no step",
                PadLook {
                    dim: true,
                    ..PadLook::default()
                },
            ),
        ];
        for (i, (name, look)) in states.iter().enumerate() {
            let r = Rect::from_min_size(at(0.6 + i as f32 * 3.0, 0.6), vec2(2.7 * u, 2.7 * u));
            draft_pad(p, u, r, 2 + i, *look, Color32::from_rgb(237, 70, 86));
            t(
                p,
                u,
                r.center_bottom() + vec2(0.0, 0.8 * u),
                cc,
                name,
                0.55,
                Color32::from_gray(190),
            );
        }
        let lines = [
            (
                1,
                "PADS",
                [
                    "Tap sets or clears the step and plays it. Drag paints. Hold edits this step (amber ring).",
                    "With the song stopped, a tap plays the step with its locks.",
                ],
            ),
            (
                2,
                "RACK",
                [
                    "With a step held, every knob you turn locks for this step only.",
                    "Amber arc = the step's value. Thin ring and tick = the saved value. Turn it back to remove the lock.",
                ],
            ),
            (
                3,
                "SEQUENCER",
                [
                    "Unchanged. It shows the held step (amber frame) and a small amber corner",
                    "where a hit carries locks.",
                ],
            ),
            (
                4,
                "LOCK LANE",
                [
                    "The graph lane's Lock item, with one tab per locked parameter (it scrolls; + adds any rack knob).",
                    "Same data as the pads: edit in either place, the other follows.",
                ],
            ),
            (
                5,
                "HANDLE",
                [
                    "Drag up or down: the pad panel resizes and the pads scale with it.",
                    "The sequencer above keeps the rest of the room.",
                ],
            ),
            (
                6,
                "LOCK / CLEAR",
                [
                    "LOCK on: a held step shows its locks in the rack.",
                    "CLEAR with a step held removes all locks of that step, and only that step.",
                ],
            ),
        ];
        for (i, (n, k, v)) in lines.iter().enumerate() {
            let y = 5.6 + i as f32 * 3.0;
            draft_callout(p, u, at(1.2, y), *n);
            t(p, u, at(2.6, y - 0.8), al, k, 0.6, LOCK);
            for (j, line) in v.iter().enumerate() {
                t(
                    p,
                    u,
                    at(2.6, y + 0.2 + j as f32 * 0.95),
                    al,
                    line,
                    0.46,
                    Color32::from_gray(205),
                );
            }
        }
        t(
            p,
            u,
            at(0.6, 24.3),
            al,
            "A MIDI clip gets the same panel: pads are the 16 steps of the picked key (C3 ‹ ›); a hold locks that note.",
            0.46,
            Color32::from_gray(150),
        );
        t(
            p,
            u,
            at(0.6, 25.5),
            al,
            "Any knob of the rack can be locked (the Lock item today lists three; the new one scrolls).",
            0.46,
            Color32::from_gray(150),
        );
    });
}

/// Draft 3 of the step pads, made of the app's own parts: the real rack card (Dual Filter standing in for the kick's
/// filter), the real step sequencer with its graph lane open on `Lock`, and the pads drawn with the theme's colours and
/// the grid's own conventions (beats alternate `controlFill` / `moduleFill`, a hit is the channel colour, a struck hit
/// blends toward `text`, the playhead is white).
#[test]
fn the_step_pads_real_draft_is_written_as_a_picture() {
    use crate::song::{ChannelKind, Event, LaneKind, Song};
    use honeydew_audio::dual_filter as d;
    let mut song = Song::default();
    song.add_channel(ChannelKind::Drums);
    let hits: [&[u32]; 5] = [
        &[0, 4, 8, 12],
        &[4, 12],
        &[0, 2, 4, 6, 8, 10, 12, 14],
        &[12],
        &[7, 15],
    ];
    let lane = (song.channels[1].lanes.iter())
        .position(|l| l.kind == LaneKind::Drums)
        .unwrap_or(0);
    let clip = song.channels[1].lanes[lane].add_clip(0, 4.0);
    for (pad, steps) in hits.iter().enumerate() {
        for &s in *steps {
            clip.events.push(Event::Drum {
                chance: Event::ALWAYS,
                pos: s * 32,
                len_beats: 0.25,
                pad: pad as u8,
                velocity: 200,
                pan: 127,
                value: Event::DEFAULT_PITCH,
                repeat: 0,
            });
        }
    }
    let id = clip.id;
    let hue = song.channels[1].hue;
    let mut view = crate::ui::step_seq::StepSeqView::default();
    (view.lane, view.clip, view.selected) = (lane, Some(id), 0);
    view.graph.open = true;
    view.graph.item = crate::ui::graph_lane::DRUM_LOCK_ITEM;
    let mut module = ModuleInstance::new(d::DUAL_FILTER, 1);
    module.params[d::CUTOFF] = 0.55;
    module.params[d::RES] = 0.3;
    let panel = panels::panel_for(module.type_id).expect("the module has a panel");
    let mut state = PanelState::new(panel);
    let ui_h = panels::fx_dual_filter_height();
    let m = Metrics::from_pixels_per_point(1.0, UI_SCALE_PERCENT);
    let u = m.u_px();
    let seq_u = 18.0_f32;
    let pad_u = (22.0_f32 - 0.8 - 3.0 * 0.35) / 4.0;
    let (w_u, h_u) = (
        22.0_f32,
        0.2 + ui_h + 0.4 + seq_u + 0.4 + 1.2 + 1.8 + 0.5 + 4.0 * (pad_u + 0.35) + 0.4,
    );
    let (w, h) = (
        (w_u * u + 2.0 * MARGIN) as usize,
        (h_u * u + 2.0 * MARGIN) as usize,
    );
    let board = Rect::from_min_size(pos2(MARGIN, MARGIN), vec2(w_u * u, h_u * u));
    let mut rig = Offscreen::with_app_font();
    rig.ctx.set_pixels_per_point(1.0);
    rig.scale_percent = UI_SCALE_PERCENT;
    rig.theme_id = THEME_ID;
    rig.screen = Rect::from_min_size(pos2(0.0, 0.0), vec2(w as f32, h as f32));
    rig.ctx.options_mut(|o| o.warn_on_id_clash = false);
    let mut canvas = Canvas::new(w, h);
    for _ in 0..24 {
        let out = rig.full_frame(Vec::new(), &mut |ui, cx| {
            let colors = &cx.theme.colors;
            let painter = ui.painter().clone();
            painter.rect_filled(board, 0.0, colors.background.to_color32());
            let ink = crate::theme::channel_color(hue, cx.theme).to_color32();
            // The rack card, as the rack draws it.
            let card = Rect::from_min_size(
                board.left_top() + vec2(0.2 * u, 0.2 * u),
                vec2((w_u - 0.4) * u, ui_h * u),
            );
            let content = crate::ui::rack::content_rect(card, ui_h, u);
            painter.rect_filled(card, CARD_RADIUS, CARD);
            let header = Rect::from_min_size(card.min, vec2(card.width(), 1.5 * u));
            painter.rect_filled(header, CARD_RADIUS, ink);
            painter.text(
                header.center(),
                egui::Align2::CENTER_CENTER,
                "Dual Filter · Kick",
                egui::FontId::proportional(u * 0.6),
                Color32::BLACK,
            );
            let _ = panels::show(ui, cx, panel, &mut module, &mut state, content, ink);
            // Step 9 is held: its two locks. Amber arc over the knob (the step's value), the saved value stays as the
            // knob's own pointer; and the badge in the header.
            let arc = |c: egui::Pos2, radius: f32, to: f32| {
                let start = std::f32::consts::PI * 0.75;
                let full = std::f32::consts::PI * 1.5;
                let pts: Vec<egui::Pos2> = (0..=28)
                    .map(|k| {
                        let a = start + full * to * k as f32 / 28.0;
                        c + vec2(a.cos(), a.sin()) * radius
                    })
                    .collect();
                painter.add(egui::Shape::line(pts, egui::Stroke::new(0.28 * u, LOCK)));
            };
            let at_px = |x: f32, y: f32| pos2(board.left() + x - MARGIN, board.top() + y - MARGIN);
            arc(at_px(584.0, 746.0), 1.85 * u, 0.82);
            arc(at_px(340.0, 875.0), 1.45 * u, 0.3);
            let badge = Rect::from_min_size(
                header.right_top() + vec2(-8.2 * u, 0.2 * u),
                vec2(8.0 * u, 1.1 * u),
            );
            painter.rect_filled(badge, 0.55 * u, Color32::from_rgb(58, 40, 14));
            painter.text(
                badge.center(),
                egui::Align2::CENTER_CENTER,
                "STEP 9 · 2 LOCKS",
                egui::FontId::proportional(u * 0.55),
                LOCK,
            );
            // The step sequencer, as it is.
            let seq_top = card.bottom() + 0.4 * u;
            let seq = Rect::from_min_size(pos2(board.left(), seq_top), vec2(w_u * u, seq_u * u));
            let mut child = ui.new_child(egui::UiBuilder::new().max_rect(seq));
            let _ = view.show(&mut child, cx, &song, 1, &DraftKit);
            view.graph_knob(&mut child, cx, seq, ink, &mut 0.0);
            // The bottom panel: handle, controls, pads.
            let top = seq.bottom() + 0.4 * u;
            let handle = Rect::from_center_size(
                pos2(board.center().x, top + 0.5 * u),
                vec2(3.5 * u, 0.4 * u),
            );
            painter.rect_filled(handle, 0.2 * u, Color32::from_gray(90));
            let row = Rect::from_min_size(
                pos2(board.left() + 0.4 * u, top + 1.2 * u),
                vec2((w_u - 0.8) * u, 1.8 * u),
            );
            let chip = |r: Rect, label: &str, on: bool| {
                painter.rect_filled(
                    r,
                    0.4 * u,
                    if on {
                        ink
                    } else {
                        colors.menu_fill.to_color32()
                    },
                );
                painter.text(
                    r.center(),
                    egui::Align2::CENTER_CENTER,
                    label,
                    egui::FontId::proportional(u * 0.55),
                    if on {
                        Color32::BLACK
                    } else {
                        colors.text.to_color32()
                    },
                );
            };
            let slots = [
                ("PLAY", false, 2.6),
                ("STEPS", true, 2.9),
                ("‹ BAR 1 ›", false, 3.8),
                ("‹ KICK ›", false, 3.6),
                ("LOCK", false, 2.4),
                ("CLEAR", false, 2.7),
            ];
            let mut x = row.left();
            for (label, on, wu) in slots {
                chip(
                    Rect::from_min_size(pos2(x, row.top()), vec2(wu * u, row.height())),
                    label,
                    on,
                );
                x += (wu + 0.25) * u;
            }
            let gap = 0.35 * u;
            let pad = (board.width() - 0.8 * u - 3.0 * gap) / 4.0;
            let x0 = board.left() + 0.4 * u;
            let y0 = row.bottom() + 0.5 * u;
            for n in 1..=16usize {
                let (col, rowi) = ((n - 1) % 4, (n - 1) / 4);
                let r = Rect::from_min_size(
                    pos2(
                        x0 + col as f32 * (pad + gap),
                        y0 + rowi as f32 * (pad + gap),
                    ),
                    vec2(pad, pad),
                );
                let set = [1, 5, 9, 13].contains(&n);
                let beat_odd = ((n - 1) / 4) % 2 == 1;
                let base = if beat_odd {
                    colors.module_fill
                } else {
                    colors.control_fill
                }
                .to_color32();
                painter.rect_filled(r, 0.4 * u, base);
                if set {
                    let fill = if n == 1 {
                        ink.lerp_to_gamma(colors.text.to_color32(), 0.55)
                    } else {
                        ink.gamma_multiply(0.38)
                    };
                    painter.rect_filled(r, 0.4 * u, fill);
                    painter.rect_stroke(
                        r,
                        0.4 * u,
                        egui::Stroke::new(0.12 * u, ink),
                        egui::StrokeKind::Inside,
                    );
                }
                if n == 7 {
                    painter.rect_stroke(
                        r,
                        0.4 * u,
                        egui::Stroke::new(0.18 * u, Color32::WHITE),
                        egui::StrokeKind::Inside,
                    );
                }
                if n == 9 {
                    painter.rect_stroke(
                        r.expand(0.1 * u),
                        0.45 * u,
                        egui::Stroke::new(0.2 * u, LOCK),
                        egui::StrokeKind::Inside,
                    );
                }
                if n == 5 || n == 9 {
                    let c = r.right_top();
                    painter.add(egui::Shape::convex_polygon(
                        vec![c - vec2(1.4 * u, 0.0), c, c + vec2(0.0, 1.4 * u)],
                        LOCK,
                        egui::Stroke::NONE,
                    ));
                }
                painter.text(
                    r.left_top() + vec2(0.55 * u, 0.85 * u),
                    egui::Align2::LEFT_CENTER,
                    n.to_string(),
                    egui::FontId::proportional(u * 0.62),
                    if set {
                        colors.text.to_color32()
                    } else {
                        Color32::from_rgb(128, 129, 134)
                    },
                );
            }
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
        canvas.save("step_pads_real").display()
    );
}
