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

use eframe::egui::{self, Color32, FullOutput, Rect, TextureId, epaint::Primitive, pos2, vec2};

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
/// A theme of light metal.
const SESSION_GRAY: u32 = 10;
const BACKGROUND: Color32 = Color32::from_rgb(18, 19, 24);
const CARD: Color32 = Color32::from_rgb(38, 41, 50);
const HEADER: Color32 = Color32::from_rgb(236, 90, 40);
const CARD_RADIUS: f32 = 14.0;

/// A rasterised frame, straight RGBA bytes.
pub(crate) struct Canvas {
    pub(crate) w: usize,
    pub(crate) h: usize,
    pub(crate) px: Vec<u8>,
    textures: HashMap<TextureId, std::sync::Arc<egui::ColorImage>>,
}

impl Canvas {
    pub(crate) fn new(w: usize, h: usize) -> Self {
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
    pub(crate) fn textures(&mut self, out: &FullOutput) {
        for (id, delta) in &out.textures_delta.set {
            let egui::ImageData::Color(img) = &delta.image;
            match delta.pos {
                None => {
                    self.textures.insert(*id, img.clone());
                }
                Some([x0, y0]) => {
                    if let Some(tex) = self.textures.get_mut(id) {
                        let tex = std::sync::Arc::make_mut(tex);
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

    /// Draws every mesh of `shapes` (premultiplied alpha, blended in gamma space like egui's own backends).
    pub(crate) fn paint(&mut self, ctx: &egui::Context, out: FullOutput) {
        let ppp = out.pixels_per_point;
        for clipped in ctx.tessellate(out.shapes, ppp) {
            let Primitive::Mesh(mesh) = &clipped.primitive else {
                continue;
            };
            let Some(tex) = self.textures.get(&mesh.texture_id).cloned() else {
                continue;
            };
            let clip = clipped.clip_rect;
            honeydew_preview::mesh(&mut self.px, [self.w, self.h], mesh, clip, ppp, &tex);
        }
    }

    pub(crate) fn save(&self, name: &str) -> PathBuf {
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

std::thread_local! {
    /// The page and the settings the next card is rendered with (a test sets them, the card takes them).
    static PREVIEW_FLAGS: std::cell::RefCell<Vec<(&'static str, usize)>> = const { std::cell::RefCell::new(Vec::new()) };
    /// The names the rack gives the card, and the audio's analysis of each of its frames.
    static PREVIEW_TEXTS: std::cell::RefCell<Vec<(u32, &'static str)>> = const { std::cell::RefCell::new(Vec::new()) };
    static PREVIEW_FEED: std::cell::RefCell<Vec<Vec<f32>>> = const { std::cell::RefCell::new(Vec::new()) };
    /// The sound a card that plays one gets.
    static PREVIEW_SOUND: std::cell::RefCell<Option<std::sync::Arc<honeydew_audio::sample::SampleData>>> = const { std::cell::RefCell::new(None) };
    static PREVIEW_STATE: std::cell::RefCell<(usize, Vec<(u32, f32)>)> = const { std::cell::RefCell::new((0, Vec::new())) };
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
    // A page and screen-only settings the test asked for ([`PREVIEW_STATE`]).
    PREVIEW_STATE.with(|p| {
        let (tab, settings) = p.borrow().clone();
        state.tab = tab;
        state.settings.extend(settings);
    });
    PREVIEW_FLAGS.with(|p| state.flags.extend(p.borrow().iter().copied()));
    PREVIEW_TEXTS.with(|p| {
        let texts = p.borrow();
        state
            .texts
            .extend(texts.iter().map(|&(id, t)| (id, t.to_owned())));
    });
    let feed = PREVIEW_FEED.with(|p| p.borrow().clone());
    let mut rig = Offscreen::with_app_font();
    rig.ctx.set_pixels_per_point(1.0);
    rig.scale_percent = UI_SCALE_PERCENT;
    rig.theme_id = THEME_ID;
    rig.screen = Rect::from_min_size(pos2(0.0, 0.0), vec2(w as f32, h as f32));
    let mut canvas = Canvas::new(w, h);
    // Two frames: the first lays the fonts out, the second paints with the atlas in place.
    for frame in 0..feed.len().max(3) {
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
            panels::lend_tracks(ui.ctx(), vec![(7, "Kick".to_owned())]);
            if let Some(slab) = feed.get(frame) {
                panels::post_feed(ui, module.instance_id, Some((Default::default(), slab)));
            }
            PREVIEW_SOUND.with(|p| {
                if let Some(sound) = &*p.borrow() {
                    panels::inst::slicer::post_sound(ui.ctx(), module, sound);
                }
            });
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
    // As it is added: "Basic Shapes", at 40 percent.
    let mut module = ModuleInstance::new(w::WAVETABLE_OSC, 1);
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
    module.params[w::HOLD] = 0.5;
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
    module.params[w::TABLE] = w::table_value(6);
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

/// Lets a chord of saws go through `module` and gives its card what it hears.
fn play_saws(module: &ModuleInstance) {
    let rate = 48_000.0;
    let mut effect = honeydew_audio::AudioEffect::new(module.type_id, rate).unwrap();
    for (i, v) in module.params.iter().enumerate() {
        effect.set_parameter(i, *v).unwrap();
    }
    let context = honeydew_audio::ProcessContext {
        sample_rate: rate,
        tempo_bpm: 120.0,
        start_beat: 0.0,
        playing: true,
    };
    effect.filter_notes(1 << 60, 0);
    effect.filter_notes(1 << 60, 1);
    let mut feed = Vec::new();
    for block in 0..30 {
        honeydew_audio::filter::view::look();
        let saw = |t: usize| {
            let t = (block * 512 + t) as f32 / rate;
            [55.0, 110.0, 164.8, 220.0]
                .map(|hz| 0.3 * ((t * hz).fract() - 0.5))
                .iter()
                .sum()
        };
        let mut left: Vec<f32> = (0..512).map(saw).collect();
        let mut right = left.clone();
        effect.process(&mut left, &mut right, context).unwrap();
        feed.push(effect.analysis().to_vec());
    }
    PREVIEW_FEED.with(|p| *p.borrow_mut() = feed.split_off(27));
}

/// EQ ONE's card: at rest, at work, looking for what rings, and held against a kick.
#[test]
fn the_eq_one_card_is_written_as_a_picture() {
    use honeydew_audio::eq_one as e;
    let rate = 48_000.0;
    for (name, mode, frames) in [
        ("rest", 0, 3),
        ("sound", 0, 3),
        ("find", 1, 95),
        ("clash", 2, 6),
    ] {
        let mut module = ModuleInstance::new(e::EQ_ONE, 1);
        let p = &mut module.params;
        if name != "rest" {
            for (b, hz, db, wide) in [
                (1, 120.0, 4.0, 0.5),
                (3, 2600.0, 3.5, 0.75),
                (4, 9000.0, 5.0, 0.5),
            ] {
                p[e::band(b, e::FREQ)] = e::freq_value(hz);
                p[e::band(b, e::GAIN)] = e::gain_value(db);
                p[e::band(b, e::WIDTH)] = wide;
            }
            p[e::band(e::LOW_CUT, e::ON)] = 1.0;
        }
        if name == "sound" {
            p[e::band(2, e::FREQ)] = e::freq_value(430.0);
            p[e::band(2, e::GAIN)] = e::gain_value(-9.0);
            p[e::band(2, e::DYNAMIC)] = 0.5;
        }
        module.sidechain = (name == "clash").then_some(7);
        let mut effect = honeydew_audio::AudioEffect::new(e::EQ_ONE, rate).unwrap();
        for (i, v) in module.params.iter().enumerate() {
            effect.set_parameter(i, *v).unwrap();
        }
        let context = honeydew_audio::ProcessContext {
            sample_rate: rate,
            tempo_bpm: 120.0,
            start_beat: 0.0,
            playing: true,
        };
        let (mut feed, mut seed) = (Vec::new(), 1u32);
        let mut t = 0.0f32;
        for _ in 0..30 + frames {
            honeydew_audio::filter::view::look();
            let (mut left, mut key) = (Vec::new(), Vec::new());
            for _ in 0..800 {
                t += 1.0 / rate;
                seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                let noise = (seed >> 8) as f32 / 8_388_608.0 - 1.0;
                let root = [58.3, 65.4, 49.0, 77.8][(t * 4.0) as usize % 4];
                let saws = [1.0, 2.0, 3.01].map(|k| 0.2 * ((t * root * k).fract() - 0.5));
                let ring = 0.05 * (std::f32::consts::TAU * 430.0 * t).sin();
                left.push(saws.iter().sum::<f32>() + ring + 0.01 * noise);
                key.push(0.6 * (std::f32::consts::TAU * 55.0 * t).sin());
            }
            let mut right = left.clone();
            let key = (name == "clash").then_some((&key[..], &key[..]));
            (effect.process_keyed(&mut left, &mut right, key, context)).unwrap();
            feed.push(effect.analysis().to_vec());
        }
        if name != "rest" {
            PREVIEW_FEED.with(|p| *p.borrow_mut() = feed.split_off(30));
        }
        PREVIEW_FLAGS.with(|p| *p.borrow_mut() = vec![("eq mode", mode)]);
        let name = format!("eq_one_{name}");
        render_card(&name, &mut module, "EQ One", panels::BLOCK, None, None);
        PREVIEW_FEED.with(|p| p.borrow_mut().clear());
        PREVIEW_FLAGS.with(|p| p.borrow_mut().clear());
    }
}

/// OTT's card: silent, with sound, and with a knob held, which lights up what it works on.
#[test]
fn the_ott_card_is_written_as_a_picture() {
    use honeydew_audio::ott as o;
    for (name, held) in [
        ("rest", None),
        ("sound", None),
        ("up", Some(o::UP)),
        ("gain", Some(o::IN_GAIN)),
        ("mid", Some(o::MID)),
    ] {
        let mut module = ModuleInstance::new(o::OTT, 1);
        module.params[o::HIGH] = 0.6;
        if name != "rest" {
            play_saws(&module);
        }
        let name = format!("ott_{name}");
        render_card(&name, &mut module, "OTT", panels::BLOCK, held, None);
        PREVIEW_FEED.with(|p| p.borrow_mut().clear());
    }
}

/// The Analyzer's five pages, with a bass held against a kick, and the cloud.
#[test]
fn the_analyzer_is_written_as_pictures() {
    use honeydew_audio::analyzer as a;
    use std::f32::consts::TAU;
    let rate = 48_000.0;
    for (name, page, set) in [
        ("spectrum", a::SPECTRUM, vec![(a::HOLD, 0.5)]),
        ("phase", a::PHASE, vec![]),
        ("scope", a::SCOPE, vec![(a::SPAN, 2.0 / 3.0)]),
        ("zoom", a::SCOPE, vec![(a::ZOOM, 0.7), (a::PLACE, 0.25)]),
        ("level", a::LEVEL, vec![]),
        ("stereo", a::STEREO, vec![(a::MONO_TO, 0.5)]),
        ("cloud", a::STEREO, vec![(a::CLOUD, 1.0)]),
    ] {
        let mut module = ModuleInstance::new(a::ANALYZER, 1);
        module.params[a::PAGE] = a::item_value(page, a::PAGES.len());
        for (p, v) in set {
            module.params[p] = v;
        }
        module.sidechain = Some(7);
        let mut effect = honeydew_audio::AudioEffect::new(a::ANALYZER, rate).unwrap();
        for (i, v) in module.params.iter().enumerate() {
            effect.set_parameter(i, *v).unwrap();
        }
        let mut feed = Vec::new();
        let blocks = if page == a::LEVEL { 3000 } else { 400 };
        for block in 0..blocks {
            honeydew_audio::filter::view::look();
            let at = |k: usize| (block * 512 + k) as f32 / rate;
            let kick: Vec<f32> = (0..512)
                .map(|k| {
                    let t = (at(k) * 2.0).fract() * 0.5;
                    let turns = 47.0 * t + 150.0 / 38.0 * (1.0 - (-38.0 * t).exp());
                    0.9 * (TAU * turns).sin() * (-t / 0.11).exp()
                })
                .collect();
            let bass = |t: f32, side: f32| {
                let (step, here) = ((t * 8.0) as usize % 4, (t * 8.0).fract() / 8.0);
                if step == 0 {
                    return 0.0;
                }
                let saw: f32 = (1..40)
                    .map(|n| {
                        let n = n as f32;
                        let cut = 1.0
                            / (1.0 + (52.0 * n / (300.0 + 2600.0 * (-here / 0.03).exp())).powi(2));
                        cut * (TAU * 52.0 * n * here).sin() / n
                    })
                    .sum();
                let air = (TAU * (620.0 * t + 0.2 * side * (TAU * 3.0 * t).sin())).sin();
                let wide = 0.1 * side * (TAU * 2400.0 * t).sin();
                let song = 1.0 - 0.6 * f32::from(u8::from((9.0..14.0).contains(&t)));
                song * ((-here / 0.09).exp() * 0.5 * saw + 0.06 * air + wide)
            };
            let mut left: Vec<f32> = (0..512).map(|k| bass(at(k), 1.0)).collect();
            let mut right: Vec<f32> = (0..512).map(|k| bass(at(k), -1.0)).collect();
            let context = honeydew_audio::ProcessContext {
                sample_rate: rate,
                tempo_bpm: 120.0,
                start_beat: f64::from(at(0)) * 2.0,
                playing: true,
            };
            (effect.process_keyed(&mut left, &mut right, Some((&kick, &kick)), context)).unwrap();
            if block + 30 >= blocks {
                feed.push(effect.analysis().to_vec());
            }
        }
        PREVIEW_FEED.with(|p| *p.borrow_mut() = feed.split_off(20));
        let name = format!("analyzer_{name}");
        render_card(&name, &mut module, "Analyzer", panels::BLOCK, None, None);
        PREVIEW_FEED.with(|p| p.borrow_mut().clear());
    }
}

/// Limiter One's card: at rest, with a beat on the way to its level, and as it only watches over the top.
#[test]
fn the_limiter_one_card_is_written_as_a_picture() {
    use honeydew_audio::limiter_one as l;
    for (name, target) in [("rest", l::CLUB), ("club", l::CLUB), ("safe", l::SAFE)] {
        let mut module = ModuleInstance::new(l::LIMITER, 1);
        module.params[l::TARGET] = l::target_value(target);
        if name != "rest" {
            let rate = 48_000.0;
            let mut effect = honeydew_audio::AudioEffect::new(l::LIMITER, rate).unwrap();
            for (i, v) in module.params.iter().enumerate() {
                effect.set_parameter(i, *v).unwrap();
            }
            let context = honeydew_audio::ProcessContext {
                sample_rate: rate,
                tempo_bpm: 120.0,
                start_beat: 0.0,
                playing: true,
            };
            let beat = |i: usize| {
                let t = i as f32 / rate;
                let b = (t * 2.0).fract() * 0.5;
                let kick = (std::f32::consts::TAU * 50.0 * b).sin() * (-b * 9.0).exp();
                let groove = ((t * 110.0).fract() - 0.5) * (b * 20.0).min(1.0);
                let loud = if target == l::SAFE { 1.3 } else { 0.45 };
                loud * (kick + (0.5 + 0.2 * (t * 1.3).sin()) * groove)
            };
            for block in 0..840 {
                let mut left: Vec<f32> = (0..512).map(|k| beat(block * 512 + k)).collect();
                let mut right = left.clone();
                effect.process(&mut left, &mut right, context).unwrap();
            }
            let slab = effect.analysis().to_vec();
            PREVIEW_FEED.with(|p| *p.borrow_mut() = vec![slab; 3]);
        }
        let name = format!("limiter_one_{name}");
        render_card(&name, &mut module, "Limiter One", panels::BLOCK, None, None);
        PREVIEW_FEED.with(|p| p.borrow_mut().clear());
    }
}

/// DISTORTION ONE's card: at rest, a little, and much of it between two edges.
#[test]
fn the_distortion_card_is_written_as_a_picture() {
    use honeydew_audio::distortion as d;
    let cards = [
        ("rest", d::TUBE, d::FOLD, 0.25, 0.0, (0.0, 1.0), d::PARALLEL),
        ("soft", d::TUBE, d::TAPE, 0.3, 0.3, (0.0, 1.0), d::PARALLEL),
        ("hard", d::FUZZ, d::FOLD, 0.7, 0.5, (0.32, 0.86), d::SERIES),
        (
            "near",
            d::TRANSISTOR,
            d::RATE,
            0.6,
            0.5,
            (0.42, 0.52),
            d::LOW_HIGH,
        ),
    ];
    for (name, a, b, drive, blend, (low, high), route) in cards {
        let mut module = ModuleInstance::new(d::DISTORTION, 1);
        let p = &mut module.params;
        (p[d::TYPE_A], p[d::TYPE_B]) = (a as f32 / 11.0, b as f32 / 11.0);
        (p[d::DRIVE], p[d::BLEND], p[d::ROUTE]) = (drive, blend, route as f32 / 3.0);
        (p[d::LOW], p[d::HIGH]) = (low, high);
        if name != "rest" {
            play_saws(&module);
        }
        let name = format!("distortion_{name}");
        render_card(
            &name,
            &mut module,
            "Distortion One",
            panels::BLOCK,
            None,
            None,
        );
        PREVIEW_FEED.with(|p| p.borrow_mut().clear());
    }
}

/// ROOM ONE's four pages, and presets on them.
#[test]
fn the_room_card_is_written_as_a_picture() {
    let cards = [
        ("echo", 0, "Wide Ping"),
        ("fx", 1, "Dice Glitch"),
        ("ladder", 1, "Star Ladder"),
        ("room", 2, "Far Hall"),
        ("out", 3, "Clear Eighths"),
    ];
    for (name, page, preset) in cards {
        let mut module = crate::content::named(honeydew_audio::room_one::ROOM_ONE, preset);
        PREVIEW_FLAGS.with(|p| *p.borrow_mut() = vec![("room page", page)]);
        render_card(
            &format!("room_{name}"),
            &mut module,
            "Room One",
            panels::BLOCK,
            None,
            None,
        );
        PREVIEW_FLAGS.with(|p| p.borrow_mut().clear());
    }
}

/// FILTER's card: at rest, and with a chord of saws going through it.
#[test]
fn the_filter_card_is_written_as_a_picture() {
    use honeydew_audio::filter as f;
    let cards = [
        ("rest", f::LOW_PASS, f::CLEAN, 0.6, 0.0, 0.5),
        ("reso", f::LOW_PASS, f::LADDER, 0.75, 0.0, 0.5),
        ("drive", f::HIGH_PASS, f::SCREAM, 0.5, 0.6, 0.8),
        ("vowel", f::VOWEL, f::WARM, 0.5, 0.0, 0.5),
        ("comb", f::COMB, f::CLEAN, 0.8, 0.0, 0.5),
    ];
    for (name, kind, character, reso, drive, amount) in cards {
        let mut module = ModuleInstance::new(f::FILTER, 1);
        let p = &mut module.params;
        p[f::TYPE] = kind as f32 / 9.0;
        p[f::CHARACTER] = character as f32 / 4.0;
        (p[f::CUTOFF], p[f::RESO], p[f::DRIVE]) = (0.55, reso, drive);
        (p[f::SHAPE], p[f::ENV_AMOUNT]) = (f::shape_rest(kind), amount);
        p[f::OPTION] = if kind == f::COMB { 0.0 } else { 0.5 };
        if name != "rest" {
            play_saws(&module);
        }
        let name = format!("filter_{name}");
        render_card(&name, &mut module, "Filter One", panels::BLOCK, None, None);
        PREVIEW_FEED.with(|p| p.borrow_mut().clear());
    }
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

/// Filter One's two pages.
#[test]
fn the_filter_one_card_is_written_as_pictures() {
    use honeydew_audio::filter as f;
    let mut module = ModuleInstance::new(f::FILTER, 1);
    module.params[f::RESO] = 0.45;
    module.params[f::ENV_AMOUNT] = 0.8;
    (module.params[f::ATTACK], module.params[f::DECAY]) = (0.1, 0.65);
    let cards = [
        ("filter_one", f::LOW_PASS, 0, 0),
        ("filter_one_env", f::LOW_PASS, 1, 0),
        ("filter_one_growl", f::LOW_PASS, 1, 1),
        ("filter_one_morph", f::MORPH, 0, 0),
        ("filter_one_drops", f::DROPS, 0, 0),
        ("filter_one_vowel", f::VOWEL, 0, 0),
    ];
    for (name, kind, page, part) in cards {
        f::set_kind(&mut module.params, kind);
        module.params[f::SHAPE] = f::shape_rest(kind);
        play_saws(&module);
        let flags = vec![("filter page", page), ("filter part", part)];
        PREVIEW_FLAGS.with(|p| *p.borrow_mut() = flags);
        let height = panels::fx_dual_filter_height();
        render_card(name, &mut module, "Filter One", height, None, None);
        PREVIEW_FEED.with(|p| p.borrow_mut().clear());
    }
    PREVIEW_FLAGS.with(|p| p.borrow_mut().clear());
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
    for id in (0..60u16).chain(1000..1021) {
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

/// The real step sequencer on a phone held upright, with each page of its lower block, and the Snare on a length of its own
/// (7 steps).
#[test]
fn the_step_sequencers_pages_are_written_as_pictures() {
    use crate::ui::step_seq::deck::Page;
    step_sequencer(&[
        ("drums_sample", Page::Sample),
        ("drums_plain", Page::Sample),
        ("drums_curve", Page::Sample),
    ]);
}

/// Its tools and its values, on dark metal.
#[test]
fn the_step_sequencers_tools_are_written_as_pictures() {
    use crate::ui::step_seq::deck::Page;
    step_sequencer(&[
        ("drums_groove", Page::Groove),
        ("drums_values", Page::Values),
    ]);
}

/// The same on light metal.
#[test]
fn the_step_sequencers_tools_on_light_metal_are_written_as_pictures() {
    use crate::ui::step_seq::deck::Page;
    step_sequencer(&[
        ("drums_groove_light", Page::Groove),
        ("drums_values_light", Page::Values),
    ]);
}

fn step_sequencer(pages: &[(&str, crate::ui::step_seq::deck::Page)]) {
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
                velocity: [250, 130, 190, 90][(s as usize / 2 + pad) % 4],
                pan: 127,
                value: Event::DEFAULT_PITCH,
                repeat: 0,
            });
        }
    }
    crate::ui::step_seq::edit::set_cycle(clip, 1, 7, 0, crate::song::TimeSig::default());
    let id = clip.id;
    let m = Metrics::from_pixels_per_point(1.0, UI_SCALE_PERCENT);
    let u = m.u_px();
    let (w, h) = ((17.2 * u) as usize, (24.5 * u) as usize);
    let area = Rect::from_min_size(pos2(0.0, 0.0), vec2(w as f32, h as f32));
    for &(name, page) in pages {
        let mut view = crate::ui::step_seq::StepSeqView::default();
        (view.lane, view.clip, view.selected) = (lane, Some(id), 2);
        (view.deck.on, view.deck.page) = (true, page);
        view.levels = vec![
            [0.7, 0.6],
            [0.3, 0.25],
            [1.1, 0.9],
            [0.0; 2],
            [0.0; 2],
            [0.1; 2],
        ];
        // A kit as people have it: samples of their own with long names, two of one kind, one from a named folder.
        let mut kit = crate::song::DrumKit::default();
        for (folder, sample) in [
            ("My Samples", "TR8 Kick Deep Warehouse 04"),
            ("Drum Samples/Snare", "808 Snare"),
            ("My Samples", "Closed Hat Crispy Analog Take 12 (Processed)"),
            ("Drum Samples/Clap", "808 Clap"),
            ("My Samples", "Kick Layer Sub"),
            ("Field Recordings", "Door 7"),
        ] {
            let slot = crate::song::SamplerSlot {
                name: sample.to_owned(),
                folder: folder.to_owned(),
                ..Default::default()
            };
            kit.insert_slot(kit.slots.len(), slot);
        }
        // Once with its envelope shaped, once as a new sample has it.
        if name != "drums_plain" {
            let slot = &mut kit.slots[2];
            for (param, v) in [(6, 0.3), (7, 0.36), (8, 0.35), (9, 0.4), (10, 0.6)] {
                slot.params[param] = v;
            }
        }
        // Once with a finger on the decay's point: named, and `HOLD` its bend.
        if name == "drums_curve" {
            let slot = &mut kit.slots[2];
            (slot.params[7], slot.params[9]) = (0.25, 0.0);
            slot.file.curves = [0.8, 0.2, 0.5];
        }
        // Half a second of a noisy hit that dies away.
        let mut seed = 1u32;
        let hit = |i: usize| {
            seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            let noise = (seed >> 16) as f32 / 32768.0 - 1.0;
            let t = i as f32 / 44100.0;
            (0.7 * noise + 0.5 * (t * 1300.0).sin()) * (-9.0 * t).exp() * (t * 900.0).min(1.0)
        };
        let data = honeydew_audio::sample::SampleData {
            sample_rate: 44100,
            left: (0..22050).map(hit).collect::<Vec<f32>>().into(),
            right: None,
            meta: Default::default(),
        };
        let wave = crate::sample_cache::Waveform::new(std::sync::Arc::new(data));
        let mut drums = crate::ui::drums::DrumsState::default();
        let mut rig = Offscreen::with_app_font();
        rig.ctx.set_pixels_per_point(1.0);
        rig.scale_percent = UI_SCALE_PERCENT;
        rig.theme_id = match name.ends_with("_light") {
            true => SESSION_GRAY,
            false => THEME_ID,
        };
        rig.screen = area;
        let mut canvas = Canvas::new(w, h);
        for frame in 0..if name == "drums_curve" { 14 } else { 4 } {
            let finger = pos2(500.0, 900.0);
            let events = match (name, frame) {
                ("drums_curve", 1) => vec![egui::Event::PointerMoved(finger)],
                ("drums_curve", 2) => vec![egui::Event::PointerButton {
                    pos: finger,
                    button: egui::PointerButton::Primary,
                    pressed: true,
                    modifiers: Default::default(),
                }],
                _ => Vec::new(),
            };
            let out = rig.full_frame(events, &mut |ui, cx| {
                let mut theme = cx.theme.clone();
                theme.options.roomy_menus = true;
                let cx = &crate::ui::UiCtx {
                    theme: &theme,
                    m: cx.m,
                };
                let mut child = ui.new_child(egui::UiBuilder::new().max_rect(area));
                crate::ui::contrast::begin(cx.theme);
                let _ = view.show(&mut child, cx, &song, 1, &kit);
                crate::ui::contrast::pass(ui.ctx(), cx.theme);
                let Some(page) = view.deck.sample else {
                    return;
                };
                let ink = crate::ui::drums::lane_color(&kit, 2);
                let time = crate::ui::drums::WaveTime {
                    window: 0.5,
                    played: 0.5,
                    age: 0.15,
                };
                let draw = |p: &egui::Painter,
                            r: Rect,
                            span: egui::Rangef,
                            slot: &crate::song::SamplerSlot,
                            look: &dyn Fn(f32) -> [f32; 2]| {
                    crate::ui::graph_lane::gear_wave(
                        p,
                        r,
                        span,
                        (&wave, slot.file.reverse),
                        ink,
                        look,
                        cx.m,
                    );
                };
                let _ = crate::ui::drums::show_sample(
                    &mut child,
                    cx,
                    page,
                    &mut kit,
                    2,
                    &mut drums,
                    ink,
                    &[],
                    time,
                    draw,
                );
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
}

/// A ring knob of the drafts: a thin track arc over 270°, the value arc in `ink`, the value inside, the name under it.
#[allow(clippy::too_many_arguments)]
fn ring_knob(
    p: &egui::Painter,
    u: f32,
    c: egui::Pos2,
    radius: f32,
    v: f32,
    value: &str,
    name: &str,
    ink: Color32,
) {
    use std::f32::consts::PI;
    let start = PI * 0.75;
    let arc = |to: f32| -> Vec<egui::Pos2> {
        let n = 48;
        (0..=n)
            .map(|i| {
                let a = start + (PI * 1.5) * to * i as f32 / n as f32;
                c + vec2(a.cos(), a.sin()) * radius * u
            })
            .collect()
    };
    p.circle_filled(c, (radius - 0.28) * u, Color32::from_rgb(33, 35, 44));
    p.add(egui::Shape::line(
        arc(1.0),
        egui::Stroke::new(0.16 * u, Color32::from_rgb(48, 51, 63)),
    ));
    p.add(egui::Shape::line(
        arc(v.max(0.01)),
        egui::Stroke::new(0.16 * u, ink),
    ));
    t(
        p,
        u,
        c,
        egui::Align2::CENTER_CENTER,
        value,
        0.5,
        Color32::from_gray(235),
    );
    t(
        p,
        u,
        c + vec2(0.0, (radius + 0.55) * u),
        egui::Align2::CENTER_CENTER,
        name,
        0.4,
        Color32::from_gray(150),
    );
}

/// A segmented control: the items side by side in one rounded box, the picked one lit.
fn segmented(p: &egui::Painter, u: f32, r: Rect, items: &[&str], picked: usize, ink: Color32) {
    p.rect_filled(r, 0.5 * u, Color32::from_rgb(33, 35, 44));
    let w = r.width() / items.len() as f32;
    for (i, name) in items.iter().enumerate() {
        let cell = Rect::from_min_size(pos2(r.left() + i as f32 * w, r.top()), vec2(w, r.height()))
            .shrink(0.12 * u);
        let on = i == picked;
        if on {
            p.rect_filled(cell, 0.4 * u, ink);
        }
        let colour = if on {
            Color32::from_rgb(20, 20, 24)
        } else {
            Color32::from_gray(190)
        };
        t(
            p,
            u,
            cell.center(),
            egui::Align2::CENTER_CENTER,
            name,
            0.45,
            colour,
        );
    }
}

/// Draft 2 of the upgraded Trance Delay (owner, day 11: "like a toy, not appealing"): a big time read-out with a note
/// ruler to drag along, a segmented mode control, ring knobs, no picture.
#[test]
fn the_trance_delay_draft_is_written_as_a_picture() {
    let ink = Color32::from_rgb(237, 70, 86);
    render_drawing("trance_delay_draft", 14.0, 7.0, &|p, u, a| {
        p.rect_filled(a, 0.0, Color32::from_rgb(22, 23, 29));
        let at = |x: f32, y: f32| a.left_top() + vec2(x * u, y * u);
        let c = egui::Align2::CENTER_CENTER;
        // The big read-out.
        t(
            p,
            u,
            at(0.5, 0.2),
            egui::Align2::LEFT_TOP,
            "3/16",
            1.9,
            Color32::from_gray(240),
        );
        t(
            p,
            u,
            at(0.55, 2.35),
            egui::Align2::LEFT_CENTER,
            "281 ms  ·  at 160 BPM",
            0.45,
            Color32::from_gray(130),
        );
        // The mode control and the time modifiers.
        segmented(
            p,
            u,
            Rect::from_min_size(at(7.0, 0.4), vec2(6.5 * u, 1.1 * u)),
            &["STEREO", "PING-PONG", "MIRROR"],
            1,
            ink,
        );
        segmented(
            p,
            u,
            Rect::from_min_size(at(7.0, 1.7), vec2(6.5 * u, 0.9 * u)),
            &["STRAIGHT", "DOTTED", "TRIPLET"],
            1,
            ink,
        );
        // The note ruler: ticks at the note values, the picked one with a handle.
        let ruler = Rect::from_min_size(at(0.5, 3.1), vec2(13.0 * u, 1.0 * u));
        let notes = ["1/32", "1/16", "1/8", "1/4", "1/2", "1/1"];
        let y = ruler.center().y;
        p.line_segment(
            [pos2(ruler.left(), y), pos2(ruler.right(), y)],
            egui::Stroke::new(0.08 * u, Color32::from_rgb(55, 58, 72)),
        );
        for (i, n) in notes.iter().enumerate() {
            let x = ruler.left() + ruler.width() * (0.04 + 0.92 * i as f32 / 5.0);
            p.line_segment(
                [pos2(x, y - 0.25 * u), pos2(x, y + 0.25 * u)],
                egui::Stroke::new(0.08 * u, Color32::from_rgb(90, 94, 110)),
            );
            t(
                p,
                u,
                pos2(x, y + 0.62 * u),
                c,
                n,
                0.36,
                Color32::from_gray(120),
            );
        }
        let hx = ruler.left() + ruler.width() * (0.04 + 0.92 * 1.5 / 5.0);
        p.line_segment(
            [pos2(ruler.left(), y), pos2(hx, y)],
            egui::Stroke::new(0.16 * u, ink),
        );
        p.circle_filled(pos2(hx, y), 0.34 * u, Color32::from_gray(240));
        // The ring knobs.
        let knobs = [
            ("40", "FEEDBACK", 0.40),
            ("50", "FILTER", 0.50),
            ("0", "DRIVE", 0.0),
            ("0", "DUCK", 0.0),
            ("1:1", "SKEW", 0.0),
            ("100", "MIX", 1.0),
        ];
        for (i, (value, name, v)) in knobs.iter().enumerate() {
            let cx = 1.5 + i as f32 * 2.2;
            ring_knob(p, u, at(cx, 5.55), 0.85, *v, value, name, ink);
        }
    });
}

/// Draft 3 of "Sting" (owner, day 11: the compact card has every control but no picture, the picture comes with EXPAND;
/// deeper sound and jam features; every control explained). Four cards: SEQ, SEQ expanded, SOUND, DRIVE is as the
/// Transistor Bass.
#[test]
fn the_sting_draft_is_written_as_a_picture() {
    let ink = Color32::from_rgb(120, 200, 90);
    render_drawing("sting_draft", 17.0, 36.0, &|p, u, a| {
        p.rect_filled(a, 0.0, Color32::from_rgb(22, 23, 29));
        let grey = Color32::from_gray(150);
        let c = egui::Align2::CENTER_CENTER;
        let at = |x: f32, y: f32| a.left_top() + vec2(x * u, y * u);
        // A ring knob with a one-line explanation under its name.
        let ring = |x: f32, y: f32, v: f32, value: &str, name: &str, hint: &str| {
            ring_knob(p, u, at(x, y), 0.85, v, value, name, ink);
            t(p, u, at(x, y + 1.9), c, hint, 0.34, Color32::from_gray(105));
        };
        let tabs = |top: f32, on: usize| {
            for (i, name) in ["SEQ", "SOUND", "DRIVE"].iter().enumerate() {
                chip(
                    p,
                    u,
                    Rect::from_min_size(
                        at(0.3 + i as f32 * 2.7, top + 0.2),
                        vec2(2.5 * u, 1.0 * u),
                    ),
                    name,
                    i == on,
                    ink,
                );
            }
            t(
                p,
                u,
                at(8.7, top + 0.7),
                egui::Align2::LEFT_CENTER,
                "PATTERN",
                0.36,
                grey,
            );
            for (i, name) in ["A", "B", "C", "D"].iter().enumerate() {
                chip(
                    p,
                    u,
                    Rect::from_min_size(
                        at(10.5 + i as f32 * 1.55, top + 0.2),
                        vec2(1.45 * u, 1.0 * u),
                    ),
                    name,
                    i == 0,
                    ink,
                );
            }
        };
        let buttons = |top: f32, expanded: bool| {
            let g = Rect::from_min_size(at(0.3, top + 1.5), vec2(5.4 * u, 1.5 * u));
            p.rect_filled(g, 0.75 * u, ink);
            t(
                p,
                u,
                g.center(),
                c,
                "GENERATE",
                0.7,
                Color32::from_rgb(18, 24, 16),
            );
            chip(
                p,
                u,
                Rect::from_min_size(at(5.9, top + 1.5), vec2(3.3 * u, 1.5 * u)),
                "MUTATE",
                false,
                ink,
            );
            chip(
                p,
                u,
                Rect::from_min_size(at(9.4, top + 1.5), vec2(2.4 * u, 1.5 * u)),
                "FILL",
                false,
                ink,
            );
            chip(
                p,
                u,
                Rect::from_min_size(at(12.0, top + 1.5), vec2(2.1 * u, 1.5 * u)),
                "LOCK",
                false,
                ink,
            );
            chip(
                p,
                u,
                Rect::from_min_size(at(14.3, top + 1.5), vec2(2.4 * u, 1.5 * u)),
                if expanded { "SHRINK" } else { "EXPAND" },
                expanded,
                ink,
            );
            t(
                p,
                u,
                at(0.4, top + 3.3),
                egui::Align2::LEFT_CENTER,
                "New pattern  ·  vary a little  ·  one-bar fill  ·  freeze  ·  show the notes",
                0.34,
                Color32::from_gray(105),
            );
        };
        let switch = |x: f32, y: f32, w: f32, cap: &str, val: &str| {
            let r = Rect::from_min_size(at(x, y), vec2(w * u, 1.1 * u));
            p.rect_filled(r, 0.4 * u, Color32::from_rgb(40, 43, 54));
            t(
                p,
                u,
                r.left_center() + vec2(0.4 * u, 0.0),
                egui::Align2::LEFT_CENTER,
                cap,
                0.42,
                grey,
            );
            t(
                p,
                u,
                r.right_center() - vec2(0.4 * u, 0.0),
                egui::Align2::RIGHT_CENTER,
                val,
                0.55,
                ink,
            );
        };
        // The piano roll as in draft 2.
        let notes: [(usize, f32, i32, bool, bool); 11] = [
            (0, 1.0, 0, true, false),
            (1, 1.0, 0, false, false),
            (3, 2.0, 7, false, true),
            (5, 1.0, 5, false, false),
            (6, 1.0, 12, true, false),
            (8, 1.0, 0, false, false),
            (9, 1.0, 3, true, true),
            (10, 1.0, 7, false, false),
            (12, 1.0, 5, false, false),
            (13, 1.0, 12, true, false),
            (14, 2.0, 9, false, true),
        ];
        let roll = |r: Rect| {
            p.rect_filled(r, 0.4 * u, Color32::from_rgb(29, 30, 38));
            let rows = 13;
            let rh = r.height() / rows as f32;
            let keys_w = 1.0 * u;
            let black = |s: i32| matches!(s.rem_euclid(12), 1 | 3 | 6 | 8 | 10);
            for s in 0..rows {
                let top = r.bottom() - (s + 1) as f32 * rh;
                if black(s) {
                    p.rect_filled(
                        Rect::from_min_size(pos2(r.left(), top), vec2(r.width(), rh)),
                        0.0,
                        Color32::from_rgb(25, 26, 33),
                    );
                }
                let key =
                    Rect::from_min_size(pos2(r.left(), top), vec2(keys_w, rh)).shrink(0.02 * u);
                p.rect_filled(
                    key,
                    0.1 * u,
                    if black(s) {
                        Color32::from_rgb(42, 44, 54)
                    } else {
                        Color32::from_rgb(70, 73, 88)
                    },
                );
                if s % 12 == 0 {
                    t(
                        p,
                        u,
                        key.center(),
                        c,
                        if s == 0 { "D2" } else { "D3" },
                        0.34,
                        Color32::from_gray(225),
                    );
                }
            }
            let grid = Rect::from_min_max(pos2(r.left() + keys_w, r.top()), r.right_bottom());
            let w = grid.width() / 16.0;
            for i in 0..=16 {
                let x = grid.left() + i as f32 * w;
                p.line_segment(
                    [pos2(x, r.top()), pos2(x, r.bottom())],
                    egui::Stroke::new(
                        if i % 4 == 0 { 0.05 * u } else { 0.02 * u },
                        Color32::from_rgb(50, 53, 66),
                    ),
                );
            }
            for (idx, (step, len, semi, accent, slide)) in notes.iter().enumerate() {
                let x = grid.left() + *step as f32 * w + w * 0.06;
                let top = r.bottom() - (*semi + 1) as f32 * rh;
                let nr = Rect::from_min_size(
                    pos2(x, top + rh * 0.12),
                    vec2(w * len - w * 0.12, rh * 0.76),
                );
                p.rect_filled(
                    nr,
                    0.12 * u,
                    if *accent {
                        ink
                    } else {
                        ink.gamma_multiply(0.55)
                    },
                );
                if *accent {
                    p.rect_stroke(
                        nr,
                        0.12 * u,
                        egui::Stroke::new(0.06 * u, Color32::from_gray(235)),
                        egui::StrokeKind::Outside,
                    );
                }
                if *slide && let Some(next) = notes.get(idx + 1) {
                    let nx = grid.left() + next.0 as f32 * w + w * 0.06;
                    let ny = r.bottom() - (next.2 + 1) as f32 * rh + rh * 0.5;
                    p.line_segment(
                        [pos2(nr.right(), nr.center().y), pos2(nx, ny)],
                        egui::Stroke::new(0.1 * u, ink.gamma_multiply(0.7)),
                    );
                }
            }
            p.rect_filled(
                Rect::from_min_max(
                    pos2(grid.left() + 6.0 * w, r.top()),
                    pos2(grid.left() + 7.0 * w, r.bottom()),
                ),
                0.0,
                Color32::from_white_alpha(14),
            );
        };
        // Card 1: SEQ, compact: every control, no picture.
        tabs(0.0, 0);
        buttons(0.0, false);
        for (i, (cap, val)) in [("SCALE", "PHRYGIAN"), ("ROOT", "D"), ("LENGTH", "16")]
            .iter()
            .enumerate()
        {
            switch(0.3 + i as f32 * 5.5, 4.0, 5.3, cap, val);
        }
        for (i, (cap, val)) in [("DIRECTION", "FWD"), ("RATE", "1/16"), ("LOOP", "RESET")]
            .iter()
            .enumerate()
        {
            switch(0.3 + i as f32 * 5.5, 5.3, 5.3, cap, val);
        }
        t(
            p,
            u,
            at(0.4, 6.7),
            egui::Align2::LEFT_CENTER,
            "Scale and root pick the notes · length 1-16 steps · direction and rate set how it runs · loop: reset every bar or run free",
            0.34,
            Color32::from_gray(105),
        );
        let knobs = [
            ("70", "DENSITY", 0.7, "notes vs rests"),
            ("40", "TYPES", 0.4, "tame to wild"),
            ("30", "JUMPS", 0.3, "octave leaps"),
            ("45", "ACCENT", 0.45, "loud, bright hits"),
            ("25", "SLIDE", 0.25, "glides between notes"),
            ("15", "SWING", 0.15, "shuffle and drift"),
        ];
        for (i, (v, n, x, h)) in knobs.iter().enumerate() {
            ring(1.5 + i as f32 * 2.75, 8.4, *x, v, n, h);
        }
        // Card 2: expanded: the roll; the controls stay.
        tabs(11.6, 0);
        buttons(11.6, true);
        roll(Rect::from_min_size(at(0.3, 15.2), vec2(16.4 * u, 6.0 * u)));
        t(
            p,
            u,
            at(0.4, 21.7),
            egui::Align2::LEFT_CENTER,
            "11 notes · 4 accents · 3 slides · 5 rests   —   tap a step to change it, drag to move or stretch a note",
            0.38,
            grey,
        );
        for (i, (cap, val)) in [("SCALE", "PHRYGIAN"), ("ROOT", "D"), ("LENGTH", "16")]
            .iter()
            .enumerate()
        {
            switch(0.3 + i as f32 * 5.5, 22.6, 5.3, cap, val);
        }
        // Card 3: SOUND: the acid core and the new depth.
        tabs(24.6, 1);
        t(
            p,
            u,
            at(0.4, 26.4),
            egui::Align2::LEFT_CENTER,
            "ACID CORE",
            0.4,
            grey,
        );
        let core = [
            ("62", "CUTOFF", 0.62, "filter opening"),
            ("70", "RESO", 0.70, "filter squeal"),
            ("55", "ENV MOD", 0.55, "how far the envelope opens it"),
            ("30", "DECAY", 0.30, "how fast it closes"),
            ("60", "ACCENT", 0.60, "extra punch on accents"),
            ("SAW", "WAVE", 0.0, "saw to square"),
        ];
        for (i, (v, n, x, h)) in core.iter().enumerate() {
            ring(1.5 + i as f32 * 2.75, 28.2, *x, v, n, h);
        }
        t(
            p,
            u,
            at(0.4, 31.2),
            egui::Align2::LEFT_CENTER,
            "DEPTH",
            0.4,
            grey,
        );
        let depth = [
            ("0", "SUB", 0.0, "octave-down body"),
            ("0", "DETUNE", 0.0, "second saw, fat"),
            ("24dB", "FILTER", 1.0, "24 or 12 dB slope"),
            ("50", "SLIDE TIME", 0.5, "glide speed"),
            ("0", "WOBBLE", 0.0, "synced filter LFO"),
            ("30", "KEY TRACK", 0.3, "filter follows pitch"),
        ];
        for (i, (v, n, x, h)) in depth.iter().enumerate() {
            ring(1.5 + i as f32 * 2.75, 33.0, *x, v, n, h);
        }
    });
}

// ---------------------------------------------------------------------------------------------------------------------
// DRAFT of the automation workflow (design stage, owner's brief of day 8): ONE picture, a phone in portrait, top to
// bottom: (1) the playlist with the parameter pill in an expanded track header and the curve over its clip, (2) the pill
// held and dragged (the value field's scrub, as the Wavetable Osc's OCT field), (3) the long-tap group of all lanes under
// the clip, (4) the REC button's long-press popup, (5) how a take overwrites only where the knob is moved and glides
// back. Pictures only: nothing of it exists in the app yet.
// ---------------------------------------------------------------------------------------------------------------------

/// A polyline through `pts` (x, y in 0..1 of `r`, y up).
fn wf_curve(
    p: &egui::Painter,
    u: f32,
    r: Rect,
    pts: &[(f32, f32)],
    col: Color32,
    w: f32,
    dots: bool,
) {
    let at = |(x, y): (f32, f32)| pos2(r.left() + x * r.width(), r.bottom() - y * r.height());
    let line: Vec<egui::Pos2> = pts.iter().map(|q| at(*q)).collect();
    p.add(egui::Shape::line(
        line.clone(),
        egui::Stroke::new(w * u, col),
    ));
    if dots {
        for q in line {
            p.circle_filled(q, 0.2 * u, col);
            p.circle_stroke(
                q,
                0.2 * u,
                egui::Stroke::new(0.06 * u, Color32::from_rgb(24, 26, 32)),
            );
        }
    }
}

/// The value field's look (the Wavetable Osc's `OCT 0`): a dark rounded pill, the name in grey, the value in green.
fn wf_pill(p: &egui::Painter, u: f32, r: Rect, name: &str, value: &str, lit: bool) {
    let fill = Color32::from_rgb(36, 39, 48);
    p.rect_filled(r, 0.45 * u, fill);
    if lit {
        p.rect_stroke(
            r,
            0.45 * u,
            egui::Stroke::new(0.12 * u, Color32::from_gray(235)),
            egui::StrokeKind::Outside,
        );
    }
    let size = (r.height() / u * 0.36).min(0.62);
    t(
        p,
        u,
        pos2(r.left() + 0.5 * u, r.center().y),
        egui::Align2::LEFT_CENTER,
        name,
        size,
        Color32::from_gray(150),
    );
    t(
        p,
        u,
        pos2(r.right() - 0.5 * u, r.center().y),
        egui::Align2::RIGHT_CENTER,
        value,
        size,
        Color32::from_rgb(150, 205, 110),
    );
}

/// A grey caption line.
fn wf_cap(p: &egui::Painter, u: f32, at: egui::Pos2, s: &str) {
    t(
        p,
        u,
        at,
        egui::Align2::LEFT_CENTER,
        s,
        0.5,
        Color32::from_gray(150),
    );
}

/// A section title: a number disc and a line of text.
fn wf_title(p: &egui::Painter, u: f32, at: egui::Pos2, n: &str, s: &str) {
    p.circle_filled(
        at + vec2(0.6 * u, 0.0),
        0.55 * u,
        Color32::from_rgb(60, 64, 78),
    );
    t(
        p,
        u,
        at + vec2(0.6 * u, 0.0),
        egui::Align2::CENTER_CENTER,
        n,
        0.55,
        Color32::from_gray(235),
    );
    t(
        p,
        u,
        at + vec2(1.5 * u, 0.0),
        egui::Align2::LEFT_CENTER,
        s,
        0.62,
        Color32::from_gray(235),
    );
}

/// A few note bars in `r`, for a clip's body.
fn wf_notes(p: &egui::Painter, u: f32, r: Rect, col: Color32) {
    let steps = [
        (0.0, 0.12, 0.7),
        (0.14, 0.12, 0.45),
        (0.28, 0.2, 0.6),
        (0.52, 0.1, 0.3),
        (0.64, 0.14, 0.75),
        (0.82, 0.14, 0.5),
    ];
    for (x, w, y) in steps {
        let b = Rect::from_min_size(
            pos2(
                r.left() + x * r.width(),
                r.top() + (1.0 - y) * (r.height() - 0.5 * u),
            ),
            vec2(w * r.width(), 0.32 * u),
        );
        p.rect_filled(b, 0.1 * u, col);
    }
}

/// The automation lane of the group view: a name chip on the left and the lane with its curve, points and grid.
fn wf_lane(
    p: &egui::Painter,
    u: f32,
    r: Rect,
    name: &str,
    pts: &[(f32, f32)],
    on: bool,
    ink: Color32,
) {
    let chip_w = 4.6 * u;
    let nb = Rect::from_min_size(
        r.left_top() + vec2(0.2 * u, 0.2 * u),
        vec2(chip_w, r.height() - 0.4 * u),
    );
    p.rect_filled(
        nb,
        0.3 * u,
        if on {
            ink
        } else {
            Color32::from_rgb(44, 48, 60)
        },
    );
    t(
        p,
        u,
        nb.center(),
        egui::Align2::CENTER_CENTER,
        name,
        0.5,
        if on {
            Color32::from_rgb(20, 20, 24)
        } else {
            Color32::from_gray(215)
        },
    );
    let lane = Rect::from_min_max(
        pos2(nb.right() + 0.25 * u, r.top() + 0.2 * u),
        pos2(r.right() - 0.2 * u, r.bottom() - 0.2 * u),
    );
    p.rect_filled(lane, 0.2 * u, Color32::from_rgb(24, 26, 33));
    for c in 1..8 {
        let x = lane.left() + lane.width() * c as f32 / 8.0;
        p.line_segment(
            [pos2(x, lane.top()), pos2(x, lane.bottom())],
            egui::Stroke::new(0.03 * u, Color32::from_gray(50)),
        );
    }
    wf_curve(
        p,
        u,
        lane.shrink2(vec2(0.0, 0.4 * u)),
        pts,
        if on { ink } else { Color32::from_gray(170) },
        0.13,
        true,
    );
}

const WF_CUT: [(f32, f32); 6] = [
    (0.0, 0.25),
    (0.2, 0.3),
    (0.42, 0.8),
    (0.62, 0.55),
    (0.82, 0.9),
    (1.0, 0.45),
];
const WF_RES: [(f32, f32); 4] = [(0.0, 0.2), (0.4, 0.2), (0.8, 0.6), (1.0, 0.7)];
const WF_DRV: [(f32, f32); 3] = [(0.0, 0.5), (0.55, 0.5), (1.0, 0.5)];

#[test]
fn the_automation_workflow_is_written_as_one_picture() {
    let ink = Color32::from_rgb(242, 44, 60);
    let cyan = Color32::from_rgb(120, 200, 215);
    render_drawing("automation_workflow", 22.0, 74.5, &|p, u, a| {
        p.rect_filled(a, 0.0, Color32::from_rgb(20, 22, 28));
        let x0 = a.left();
        let w = a.width();
        let mut y = a.top() + 1.0 * u;

        // ---- 1. The playlist: pill in an expanded track header, curve over its clip.
        wf_title(
            p,
            u,
            pos2(x0 + 0.4 * u, y),
            "1",
            "Playlist: Pille im Track-Kopf, Kurve klebt am Clip",
        );
        y += 1.3 * u;
        let ruler = Rect::from_min_size(pos2(x0, y), vec2(w, 1.1 * u));
        p.rect_filled(ruler, 0.0, Color32::from_rgb(28, 30, 38));
        for i in 0..5 {
            t(
                p,
                u,
                pos2(x0 + 6.2 * u + i as f32 * 3.8 * u, ruler.center().y),
                egui::Align2::LEFT_CENTER,
                &format!("{}", i + 1),
                0.45,
                Color32::from_gray(140),
            );
        }
        y += 1.2 * u;
        // Track A, expanded.
        let ta = Rect::from_min_size(pos2(x0, y), vec2(w, 7.0 * u));
        p.rect_filled(ta, 0.0, Color32::from_rgb(26, 28, 36));
        let head = Rect::from_min_size(ta.left_top(), vec2(5.6 * u, ta.height()));
        p.rect_filled(head, 0.0, ink.gamma_multiply(0.85));
        t(
            p,
            u,
            head.left_top() + vec2(0.5 * u, 1.0 * u),
            egui::Align2::LEFT_CENTER,
            "Lead",
            0.75,
            Color32::from_rgb(20, 20, 24),
        );
        t(
            p,
            u,
            head.left_top() + vec2(0.5 * u, 2.0 * u),
            egui::Align2::LEFT_CENTER,
            "Wavetable",
            0.42,
            Color32::from_rgb(70, 20, 24),
        );
        let pill = Rect::from_min_size(
            head.left_bottom() + vec2(0.4 * u, -2.5 * u),
            vec2(4.8 * u, 1.8 * u),
        );
        wf_pill(p, u, pill, "AUT", "Cutoff", false);
        let clip = Rect::from_min_size(
            pos2(x0 + 6.0 * u, ta.top() + 0.5 * u),
            vec2(8.0 * u, 6.0 * u),
        );
        p.rect_filled(clip, 0.25 * u, ink.gamma_multiply(0.35));
        wf_notes(
            p,
            u,
            clip.shrink2(vec2(0.3 * u, 0.4 * u)),
            ink.gamma_multiply(0.95),
        );
        wf_curve(
            p,
            u,
            clip.shrink2(vec2(0.2 * u, 0.5 * u)),
            &WF_CUT,
            cyan.gamma_multiply(0.85),
            0.12,
            false,
        );
        t(
            p,
            u,
            clip.left_top() + vec2(0.4 * u, 0.5 * u),
            egui::Align2::LEFT_CENTER,
            "Cutoff",
            0.4,
            cyan,
        );
        // The second clip (the same clip pasted): its curve is its own.
        let clip2 = Rect::from_min_size(
            pos2(clip.right() + 0.3 * u, ta.top() + 0.5 * u),
            vec2(7.4 * u, 6.0 * u),
        );
        p.rect_filled(clip2, 0.25 * u, ink.gamma_multiply(0.35));
        wf_notes(
            p,
            u,
            clip2.shrink2(vec2(0.3 * u, 0.4 * u)),
            ink.gamma_multiply(0.95),
        );
        wf_curve(
            p,
            u,
            clip2.shrink2(vec2(0.2 * u, 0.5 * u)),
            &WF_CUT,
            cyan.gamma_multiply(0.85),
            0.12,
            false,
        );
        y = ta.bottom() + 0.2 * u;
        // Track B, folded: no room for the pill, name only.
        let tb = Rect::from_min_size(pos2(x0, y), vec2(w, 2.4 * u));
        p.rect_filled(tb, 0.0, Color32::from_rgb(26, 28, 36));
        let hb = Rect::from_min_size(tb.left_top(), vec2(5.6 * u, tb.height()));
        p.rect_filled(
            hb,
            0.0,
            Color32::from_rgb(60, 130, 200).gamma_multiply(0.85),
        );
        t(
            p,
            u,
            hb.left_center() + vec2(0.5 * u, 0.0),
            egui::Align2::LEFT_CENTER,
            "Bass",
            0.65,
            Color32::from_rgb(10, 20, 30),
        );
        let clipb = Rect::from_min_size(
            pos2(x0 + 6.0 * u, tb.top() + 0.3 * u),
            vec2(8.0 * u, 1.8 * u),
        );
        p.rect_filled(
            clipb,
            0.2 * u,
            Color32::from_rgb(60, 130, 200).gamma_multiply(0.35),
        );
        y = tb.bottom() + 0.5 * u;
        wf_cap(
            p,
            u,
            pos2(x0 + 0.4 * u, y),
            "Aufgeklappt hat der Kopf Platz fuer die Pille. Clip verschieben = Kurve wandert mit.",
        );
        y += 1.6 * u;

        // ---- 2. The scrub: the same field as OCT, dragged up and down.
        wf_title(
            p,
            u,
            pos2(x0 + 0.4 * u, y + 0.3 * u),
            "2",
            "Pille halten und ziehen: scrubbt durch die Parameter",
        );
        y += 2.0 * u;
        let sec2 = Rect::from_min_size(pos2(x0, y), vec2(w, 12.0 * u));
        p.rect_filled(sec2, 0.0, Color32::from_rgb(24, 26, 32));
        let pill2 = Rect::from_min_size(
            sec2.left_top() + vec2(0.6 * u, 4.4 * u),
            vec2(5.2 * u, 1.8 * u),
        );
        wf_pill(p, u, pill2, "AUT", "Reso", true);
        p.circle_filled(
            pill2.center() + vec2(1.6 * u, 1.3 * u),
            0.9 * u,
            Color32::from_white_alpha(70),
        );
        // The list beside the finger, the chosen row lit.
        let card = Rect::from_min_size(
            pill2.right_top() + vec2(1.6 * u, -3.6 * u),
            vec2(11.5 * u, 9.6 * u),
        );
        p.rect_filled(card, 0.5 * u, Color32::from_rgb(40, 43, 54));
        let rows = [
            ("Cutoff", "Wavetable"),
            ("Reso", "Filter"),
            ("Drive", "Distortion"),
            ("Mix", "Delay"),
            ("Level", "Kanal"),
        ];
        for (i, (n, m)) in rows.iter().enumerate() {
            let r = Rect::from_min_size(
                card.left_top() + vec2(0.4 * u, 0.4 * u + i as f32 * 1.8 * u),
                vec2(card.width() - 0.8 * u, 1.6 * u),
            );
            let on = i == 1;
            p.rect_filled(
                r,
                0.3 * u,
                if on {
                    ink
                } else {
                    Color32::from_rgb(52, 56, 68)
                },
            );
            let tc = if on {
                Color32::from_rgb(20, 20, 24)
            } else {
                Color32::from_gray(225)
            };
            t(
                p,
                u,
                r.left_center() + vec2(0.5 * u, 0.0),
                egui::Align2::LEFT_CENTER,
                n,
                0.52,
                tc,
            );
            t(
                p,
                u,
                r.right_center() - vec2(0.5 * u, 0.0),
                egui::Align2::RIGHT_CENTER,
                m,
                0.4,
                tc.gamma_multiply(0.7),
            );
        }
        // Up and down arrows over and under the pill: the drag's directions.
        for (dy, up) in [(-1.4_f32, true), (3.3, false)] {
            let c = pill2.center() + vec2(0.0, dy * u);
            let a = 0.45 * u;
            let tri = if up {
                vec![
                    c + vec2(-a, a * 0.6),
                    c + vec2(a, a * 0.6),
                    c + vec2(0.0, -a),
                ]
            } else {
                vec![
                    c + vec2(-a, -a * 0.6),
                    c + vec2(a, -a * 0.6),
                    c + vec2(0.0, a),
                ]
            };
            p.add(egui::Shape::convex_polygon(
                tri,
                Color32::from_gray(150),
                egui::Stroke::NONE,
            ));
        }
        wf_cap(
            p,
            u,
            pill2.left_bottom() + vec2(0.0, 4.5 * u),
            "Haptik pro Einrasten, Mausrad am Desktop",
        );
        wf_cap(
            p,
            u,
            pill2.left_bottom() + vec2(0.0, 5.7 * u),
            "Die Kurve im Clip wechselt live mit",
        );
        y = sec2.bottom() + 0.8 * u;

        // ---- 3. The long tap: all lanes in a group under the clip.
        wf_title(
            p,
            u,
            pos2(x0 + 0.4 * u, y + 0.3 * u),
            "3",
            "Lang halten auf die Pille: alle Lanes als Gruppe",
        );
        y += 2.0 * u;
        let g = Rect::from_min_size(pos2(x0 + 0.6 * u, y), vec2(w - 1.2 * u, 15.6 * u));
        p.rect_filled(g, 0.6 * u, Color32::from_rgb(40, 43, 54));
        let gc = Rect::from_min_size(
            g.left_top() + vec2(5.0 * u, 0.5 * u),
            vec2(g.width() - 5.6 * u, 3.0 * u),
        );
        p.rect_filled(gc, 0.25 * u, ink.gamma_multiply(0.35));
        wf_notes(
            p,
            u,
            gc.shrink2(vec2(0.3 * u, 0.3 * u)),
            ink.gamma_multiply(0.95),
        );
        t(
            p,
            u,
            g.left_top() + vec2(0.6 * u, 2.0 * u),
            egui::Align2::LEFT_CENTER,
            "Clip",
            0.5,
            Color32::from_gray(200),
        );
        let lanes: [(&str, &[(f32, f32)]); 4] = [
            ("Cutoff", &WF_CUT),
            ("Reso", &WF_RES),
            ("Drive", &WF_DRV),
            ("Mix", &WF_RES),
        ];
        for (i, (n, c)) in lanes.iter().enumerate() {
            let r = Rect::from_min_size(
                g.left_top() + vec2(0.0, 3.8 * u + i as f32 * 2.9 * u),
                vec2(g.width(), 2.8 * u),
            );
            wf_lane(p, u, r, n, c, i == 0, ink);
        }
        // A point being dragged, with its value.
        let drag = pos2(
            g.left() + 5.5 * u + (g.width() - 5.9 * u) * 0.42,
            g.top() + 3.8 * u + 0.2 * u + 0.4 * u + (2.4 * u - 0.8 * u) * 0.2,
        );
        p.circle_stroke(
            drag,
            0.55 * u,
            egui::Stroke::new(0.12 * u, Color32::from_gray(235)),
        );
        let bubble = Rect::from_center_size(drag + vec2(0.0, -1.2 * u), vec2(2.6 * u, 1.1 * u));
        p.rect_filled(bubble, 0.3 * u, Color32::from_gray(235));
        t(
            p,
            u,
            bubble.center(),
            egui::Align2::CENTER_CENTER,
            "64 %",
            0.45,
            Color32::from_rgb(20, 20, 24),
        );
        y = g.bottom() + 0.6 * u;
        wf_cap(
            p,
            u,
            pos2(x0 + 0.4 * u, y),
            "Alle Lanes des Clips untereinander, Punkte direkt verschieben",
        );
        y += 2.0 * u;

        // ---- 4. REC long press.
        wf_title(
            p,
            u,
            pos2(x0 + 0.4 * u, y + 0.3 * u),
            "4",
            "REC lang druecken: Aufnahme-Modus",
        );
        y += 2.2 * u;
        let pop = Rect::from_min_size(pos2(x0 + 6.0 * u, y), vec2(14.0 * u, 7.6 * u));
        p.rect_filled(pop, 0.5 * u, Color32::from_rgb(40, 43, 54));
        let modes = [
            ("Overdub", "nur wo du schraubst"),
            ("Touch", "beim Anfassen, dann zurueck"),
            ("Latch", "ab Anfassen bis Stopp"),
            ("Replace", "ganze Kurve im Loop"),
        ];
        for (i, (n, d)) in modes.iter().enumerate() {
            let r = Rect::from_min_size(
                pop.left_top() + vec2(0.4 * u, 0.4 * u + i as f32 * 1.8 * u),
                vec2(pop.width() - 0.8 * u, 1.6 * u),
            );
            let on = i == 0;
            p.rect_filled(
                r,
                0.3 * u,
                if on {
                    ink
                } else {
                    Color32::from_rgb(52, 56, 68)
                },
            );
            let tc = if on {
                Color32::from_rgb(20, 20, 24)
            } else {
                Color32::from_gray(225)
            };
            t(
                p,
                u,
                r.left_center() + vec2(0.5 * u, 0.0),
                egui::Align2::LEFT_CENTER,
                n,
                0.52,
                tc,
            );
            t(
                p,
                u,
                r.right_center() - vec2(0.5 * u, 0.0),
                egui::Align2::RIGHT_CENTER,
                d,
                0.38,
                tc.gamma_multiply(0.75),
            );
        }
        let bar = Rect::from_min_size(pos2(x0, pop.bottom() + 0.4 * u), vec2(w, 2.6 * u));
        p.rect_filled(bar, 0.0, Color32::from_rgb(28, 30, 38));
        let rec = pos2(x0 + 6.5 * u, bar.center().y);
        p.circle_filled(rec, 0.55 * u, ink);
        p.circle_stroke(
            rec,
            1.0 * u,
            egui::Stroke::new(0.12 * u, Color32::from_gray(235)),
        );
        t(
            p,
            u,
            rec + vec2(0.0, 1.6 * u),
            egui::Align2::CENTER_CENTER,
            "REC",
            0.4,
            Color32::from_gray(180),
        );
        y = bar.bottom() + 1.0 * u;

        // ---- 5. What a take does: overwrites where the knob moves, glides back after.
        wf_title(
            p,
            u,
            pos2(x0 + 0.4 * u, y + 0.3 * u),
            "5",
            "Aufnahme: nur ueberschrieben, wo du schraubst",
        );
        y += 1.8 * u;
        let g5 = Rect::from_min_size(pos2(x0 + 0.6 * u, y), vec2(w - 1.2 * u, 7.4 * u));
        p.rect_filled(g5, 0.3 * u, Color32::from_rgb(26, 28, 36));
        let inner = g5.shrink2(vec2(0.4 * u, 1.2 * u));
        let old = [
            (0.0, 0.3),
            (0.3, 0.35),
            (0.55, 0.7),
            (0.8, 0.5),
            (1.0, 0.55),
        ];
        wf_curve(p, u, inner, &old, Color32::from_gray(120), 0.1, false);
        // The touched span (x 0.36 to 0.6): the new values replace the old; after the release a glide back.
        let new = [(0.36, 0.38), (0.44, 0.9), (0.52, 0.8), (0.6, 0.95)];
        wf_curve(p, u, inner, &new, ink, 0.16, true);
        let glide = [(0.6, 0.95), (0.7, 0.72), (0.8, 0.5)];
        wf_curve(p, u, inner, &glide, ink.gamma_multiply(0.55), 0.12, false);
        let tx = |x: f32| inner.left() + x * inner.width();
        for (x, s) in [(0.36, "Anfassen"), (0.6, "Loslassen")] {
            p.line_segment(
                [
                    pos2(tx(x), inner.top() - 0.3 * u),
                    pos2(tx(x), inner.bottom()),
                ],
                egui::Stroke::new(0.05 * u, Color32::from_gray(110)),
            );
            t(
                p,
                u,
                pos2(tx(x), g5.top() + 0.5 * u),
                egui::Align2::CENTER_CENTER,
                s,
                0.4,
                Color32::from_gray(200),
            );
        }
        t(
            p,
            u,
            pos2(tx(0.7), inner.bottom() + 0.7 * u),
            egui::Align2::CENTER_CENTER,
            "gleitet zurueck",
            0.4,
            Color32::from_gray(200),
        );
        let gl = Rect::from_min_size(
            pos2(g5.right() - 6.4 * u, g5.top() + 0.4 * u),
            vec2(6.0 * u, 1.3 * u),
        );
        wf_pill(p, u, gl, "GLIDE", "120 ms", false);
        y = g5.bottom() + 0.6 * u;
        wf_cap(
            p,
            u,
            pos2(x0 + 0.4 * u, y),
            "Grau: alte Kurve. Rot: neu aufgenommen. Gleitzeit noch offen.",
        );
    });
}

/// The Modules browser as the app draws it (the real panel, `ui::modules_browser`), in the phone's size: the start
/// page of tiles, a category's list and a search with its coloured results.
fn render_modules_browser(name: &str, open: Option<&'static str>, query: &str) {
    use crate::ui::modules_browser::{ModulesBrowser, Takes};
    let m = Metrics::from_pixels_per_point(1.0, UI_SCALE_PERCENT);
    let u = m.u_px();
    let (w, h) = ((18.0 * u) as usize, (36.0 * u) as usize);
    let mut rig = Offscreen::with_app_font();
    rig.ctx.set_pixels_per_point(1.0);
    rig.scale_percent = UI_SCALE_PERCENT;
    rig.theme_id = THEME_ID;
    rig.screen = Rect::from_min_size(pos2(0.0, 0.0), vec2(w as f32, h as f32));
    let mut browser = ModulesBrowser::in_place();
    browser.fold_all();
    browser.preview(open, query);
    let mut canvas = Canvas::new(w, h);
    for _ in 0..4 {
        let out = rig.full_frame(Vec::new(), &mut |ui, cx| {
            let _ = browser.show(ui.ctx(), cx, Takes::Instruments);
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
fn the_modules_browser_is_written_as_pictures() {
    // Side by side: each is a picture of its own.
    std::thread::scope(|s| {
        s.spawn(|| render_modules_browser("modules_start", None, ""));
        s.spawn(|| render_modules_browser("modules_category", Some("DYNAMICS"), ""));
        s.spawn(|| render_modules_browser("modules_search", None, "re"));
    });
}

/// A sample folder for the previews: the names of the owner's own library (the sample browser's screenshot).
struct PreviewSamples;

impl crate::ui::main_menu::library::SongLibrary for PreviewSamples {
    fn list(
        &self,
        _: Option<&std::path::Path>,
    ) -> std::io::Result<Vec<crate::ui::main_menu::SongEntry>> {
        let entry = |name: &str, is_folder| crate::ui::main_menu::SongEntry {
            name: name.to_owned(),
            path: PathBuf::from("/samples").join(name),
            is_folder,
            recency: 0,
        };
        let mut rows = vec![
            entry("BVKER - Custom Wavetables", true),
            entry("Riemann Techno Oneshots Bundle 2", true),
            entry("SerumTables", true),
        ];
        for name in [
            "AKWF_0001.wav",
            "BERLÍN FELICITÀ [QmA3dSZk3ow].mp3",
            "EDMGP_UP_E_Bass_Multi_06_4135783.wav",
            "EO_90sDT_124_G_Synth_Chord_Stab_01.wav",
            "ETERNAL_Wavetable_FM_1_3213596.wav",
            "LA_ALT_FD_140_Bm_FX_Psy_Oracle_01.wav",
            "LK_6AMS_one-shot_HiHat_02_5205505.wav",
            "Kick_Punch_02_one-shot.wav",
            "Snare_Rim_Loop_03.wav",
            "PCDO_Chords_keyFm_115bpm_5203.wav",
            "PSA1_Laser_2_5202810.wav",
            "SAP3_E_Kick_23_4392026.wav",
            "Vocal_Chop_Am_one-shot.wav",
        ] {
            rows.push(entry(name, false));
        }
        Ok(rows)
    }

    fn read(&self, _: &std::path::Path) -> std::io::Result<Vec<u8>> {
        Err(std::io::ErrorKind::Unsupported.into())
    }

    fn store(&mut self, _: &str, _: &[u8]) -> std::io::Result<()> {
        Err(std::io::ErrorKind::Unsupported.into())
    }
}

/// The sample browser as the app draws it (the real picker), in the phone's size.
fn render_sample_browser(name: &str, lit: &[crate::ui::sample_tags::Tag], query: &str) {
    use crate::ui::preset_picker::PresetPicker;
    let m = Metrics::from_pixels_per_point(1.0, UI_SCALE_PERCENT);
    let u = m.u_px();
    let (w, h) = ((18.0 * u) as usize, (36.0 * u) as usize);
    let mut rig = Offscreen::with_app_font();
    rig.ctx.set_pixels_per_point(1.0);
    rig.scale_percent = UI_SCALE_PERCENT;
    rig.theme_id = THEME_ID;
    rig.screen = Rect::from_min_size(pos2(0.0, 0.0), vec2(w as f32, h as f32));
    let mut picker = PresetPicker::new("Samples", Some(PathBuf::from("/samples")), "wav", false)
        .of_exts(&["wav", "mp3"])
        .with_tags();
    picker.preview(lit, query);
    let library = PreviewSamples;
    let mut canvas = Canvas::new(w, h);
    for _ in 0..4 {
        let out = rig.full_frame(Vec::new(), &mut |ui, cx| {
            let _ = picker.show(ui.ctx(), cx, &library);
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
fn the_sample_browser_is_written_as_pictures() {
    use crate::ui::sample_tags::Tag;
    render_sample_browser("samples_start", &[], "");
    render_sample_browser("samples_filtered", &[Tag::Kick, Tag::Hat], "");
}

/// The real Trance Gate card at its start pattern (16 steps) and with 32 steps, and the real OTT card at rest.
#[test]
fn the_real_trance_gate_and_ott_cards_are_written_as_pictures() {
    use honeydew_audio::trance_gate as g;
    let mut module = ModuleInstance::new(g::TRANCE_GATE, 1);
    render_card(
        "real_trance_gate_16",
        &mut module,
        "TRANCE GATE",
        crate::panels::fx_trance_gate_height(),
        None,
        None,
    );
    module.params[g::STEPS] = g::steps_value(32);
    for i in 16..32 {
        module.params[g::LEVEL0 + i] = if i % 3 == 0 { 1.0 } else { 0.0 };
    }
    render_card(
        "real_trance_gate_32",
        &mut module,
        "TRANCE GATE",
        crate::panels::fx_trance_gate_height(),
        None,
        None,
    );
    // Split lanes with 16 steps, and expanded with 32 steps.
    module.params[g::STEPS] = g::steps_value(16);
    module.params[g::LANES] = 1.0;
    for i in 0..16 {
        module.params[g::R_LEVEL0 + i] = if i % 4 == 1 { 1.0 } else { 0.0 };
    }
    render_card(
        "real_trance_gate_split",
        &mut module,
        "TRANCE GATE",
        crate::panels::fx_trance_gate_height(),
        None,
        None,
    );
    module.params[g::STEPS] = g::steps_value(32);
    render_card(
        "real_trance_gate_expanded",
        &mut module,
        "TRANCE GATE",
        crate::panels::fx_trance_gate_expanded_height(),
        None,
        None,
    );
}

/// The real Trance Delay card: Stereo with the ruler untouched, and Ping-Pong with the ruler on a dotted note.
#[test]
fn the_real_trance_delay_card_is_written_as_pictures() {
    let mut module = ModuleInstance::new(16, 3);
    render_card(
        "real_trance_delay_stereo",
        &mut module,
        "TRANCE DELAY",
        9.0,
        None,
        None,
    );
    module.params[5] = 0.5; // Ping-Pong
    module.params[8] = 1.0; // the note switch
    module.params[9] = 0.4; // 1/8
    module.params[10] = 0.5; // dotted
    render_card(
        "real_trance_delay_pingpong",
        &mut module,
        "TRANCE DELAY",
        9.0,
        None,
        None,
    );
}

/// The Sting card: every page, each row of SEQ that looks different, a pattern over three octaves, and FLIP turned over.
#[test]
fn the_sting_card_is_written_as_pictures() {
    use honeydew_audio::{sting as st, sting_line as line};
    let mut module = ModuleInstance::new(st::STING, 4);
    let shot = |name: &str, module: &mut ModuleInstance, tab: usize, row: usize| {
        PREVIEW_STATE.with(|p| *p.borrow_mut() = (tab, Vec::new()));
        PREVIEW_FLAGS.with(|p| *p.borrow_mut() = vec![("sting row", row)]);
        render_card(name, module, "STING", crate::panels::BLOCK, None, None);
        PREVIEW_STATE.with(|p| *p.borrow_mut() = (0, Vec::new()));
        PREVIEW_FLAGS.with(|p| p.borrow_mut().clear());
    };
    shot("sting_seq", &mut module, 0, line::NOTE);
    for (k, v) in [1, 1, 2, 1, 3, 5].into_iter().enumerate() {
        module.params[st::CHAIN0 + k] = st::value(v, 6);
    }
    module.params[st::CHAIN_ON] = 1.0;
    module.params[st::CHANGE0 + 3] = 0.0;
    shot("sting_dice", &mut module, 1, line::NOTE);
    module.params[st::GROOVE] = st::value(5, 8);
    module.params[st::PLAY] = st::value(3, 7);
    module.params[st::MIRROR] = 1.0;
    shot("sting_flip", &mut module, 2, line::NOTE);
    module.params[st::WAVE] = st::value(14, 15);
    module.params[st::DRIVE_KIND] = st::value(2, 7);
    shot("sting_sound", &mut module, 3, line::NOTE);
    for (k, kind) in [1, 2, 8].into_iter().enumerate() {
        module.params[st::FX0 + k * st::PLACE_PARAMS] = st::value(kind, 9);
    }
    shot("sting_fx", &mut module, 4, line::NOTE);
    // Three octaves, a note of four steps, slides and rolls, and twelve steps.
    let held = line::Step {
        tie: true,
        ..line::Step::note(0, 3)
    };
    let mut wide = [line::Step::REST; line::STEPS];
    wide[..4].copy_from_slice(&[held, held, held, line::Step::note(0, 0)]);
    wide[4] = line::Step::note(14, 2).slid();
    wide[5] = line::Step::note(20, 0);
    wide[7] = line::Step {
        hits: 3,
        ..line::Step::note(7, 1)
    };
    wide[10] = line::Step::note(3, 3);
    for (k, s) in wide.into_iter().enumerate() {
        module.params[st::PATTERN0 + k] = line::encode(s);
    }
    module.params[st::LENGTH] = st::value(11, 16);
    shot("sting_wide", &mut module, 0, line::ROLL);
    shot("sting_accent", &mut module, 0, line::ACCENT);
}

/// The Snake's snake crawls along `cells`, some frames on each.
fn crawl(cells: &[usize]) {
    let slab = |&cell: &usize| {
        let mut slab = vec![0.0; honeydew_audio::analysis::SNAKE_LEN];
        slab[..4].copy_from_slice(&[1.0, cell as f32, 1.0, cell as f32]);
        std::iter::repeat_n(slab, 6)
    };
    PREVIEW_FEED.with(|p| *p.borrow_mut() = cells.iter().flat_map(slab).collect());
}

/// The Snake's card while it runs.
#[test]
fn the_real_snake_card_is_written_as_a_picture() {
    use honeydew_audio::snake as s;
    let mut module = ModuleInstance::new(s::SNAKE, 4);
    module.params[s::STEP_ON + 9] = 0.0;
    crawl(&[0, 1, 2, 3, 7, 6, 5]);
    let height = crate::panels::BLOCK;
    render_card("snake_notes", &mut module, "Snake", height, None, None);
    PREVIEW_FEED.with(|p| p.borrow_mut().clear());
}

/// The Snake's MOD page with two targets, along a drawn way.
#[test]
fn the_real_snake_mod_page_is_written_as_a_picture() {
    use honeydew_audio::snake as s;
    let mut module = ModuleInstance::new(s::SNAKE, 4);
    module.params[s::STEP_ON + 9] = 0.0;
    let way = [0, 1, 5, 6, 2, 3, 7, 11, 10, 9, 13, 14, 4, 8, 12, 15];
    for (i, cell) in way.into_iter().enumerate() {
        module.params[s::WAY + i] = cell as f32 / 15.0;
        let turn = i as f32 / 12.0 * std::f32::consts::TAU;
        module.params[s::CUSTOM + cell] = 0.5 + 0.4 * turn.sin();
    }
    module.params[s::DRAWN] = 1.0;
    module.params[s::STEPS] = 11.0 / 15.0;
    module.params[s::PAGE] = s::menu_value(3);
    module.params[s::MOD_AMOUNT] = 0.8;
    module.params[s::MOD_AMOUNT_2] = 0.35;
    module.params[s::GLIDE] = 0.4;
    crawl(&way[..6]);
    PREVIEW_TEXTS.with(|p| {
        *p.borrow_mut() = vec![(9000, "Cutoff : Filter"), (9001, "Drive : Distortion")];
    });
    let height = crate::panels::BLOCK;
    render_card("snake_mod", &mut module, "Snake", height, None, None);
    PREVIEW_TEXTS.with(|p| p.borrow_mut().clear());
    PREVIEW_FEED.with(|p| p.borrow_mut().clear());
}

// ---------------------------------------------------------------------------------------------------------------
// Draft: the "Flux" synth (working title) – a three-oscillator morphing synth, portrait layout. Pure painter drawing,
// no module yet: the pictures are for talking the layout through with the owner before any engine code is written.
// ---------------------------------------------------------------------------------------------------------------

const FLUX_ORANGE: Color32 = Color32::from_rgb(236, 100, 52);
const FLUX_CYAN: Color32 = Color32::from_rgb(70, 190, 230);
const FLUX_VIOLET: Color32 = Color32::from_rgb(176, 120, 240);
const FLUX_PANEL: Color32 = Color32::from_rgb(46, 50, 62);
const FLUX_WELL: Color32 = Color32::from_rgb(28, 30, 38);

/// A rect given in U relative to `o`.
fn ur(o: Rect, u: f32, x: f32, y: f32, w: f32, h: f32) -> Rect {
    Rect::from_min_size(o.min + vec2(x * u, y * u), vec2(w * u, h * u))
}

/// A rounded sub-panel with an optional title at its top left.
fn flux_panel(p: &egui::Painter, u: f32, r: Rect, title: &str, lit: Option<Color32>) {
    p.rect_filled(r, 0.5 * u, FLUX_PANEL);
    if let Some(c) = lit {
        p.rect_stroke(
            r,
            0.5 * u,
            egui::Stroke::new(0.12 * u, c),
            egui::StrokeKind::Inside,
        );
    }
    if !title.is_empty() {
        t(
            p,
            u,
            r.min + vec2(0.5 * u, 0.6 * u),
            egui::Align2::LEFT_CENTER,
            title,
            0.55,
            Color32::from_gray(215),
        );
    }
}

/// A knob with its value arc (`val` 0..1), an optional modulation ring (`modr` = depth) and its label underneath.
#[allow(clippy::too_many_arguments)]
fn flux_knob(
    p: &egui::Painter,
    u: f32,
    c: egui::Pos2,
    r: f32,
    val: f32,
    label: &str,
    ink: Color32,
    modr: Option<f32>,
) {
    use std::f32::consts::PI;
    let (a0, span) = (0.75 * PI, 1.5 * PI);
    let arc = |from: f32, to: f32, rad: f32, col: Color32, w: f32| {
        let n = 28;
        let pts: Vec<_> = (0..=n)
            .map(|i| {
                let a = a0 + span * (from + (to - from) * i as f32 / n as f32);
                c + vec2(a.cos(), a.sin()) * rad
            })
            .collect();
        p.add(egui::Shape::line(pts, egui::Stroke::new(w, col)));
    };
    p.circle_filled(c, r * 0.78, Color32::from_rgb(58, 62, 76));
    arc(0.0, 1.0, r, Color32::from_rgb(30, 32, 40), 0.2 * u);
    arc(0.0, val, r, ink, 0.2 * u);
    if let Some(d) = modr {
        arc(
            (val - d).max(0.0),
            (val + d).min(1.0),
            r + 0.28 * u,
            FLUX_CYAN,
            0.1 * u,
        );
    }
    let a = a0 + span * val;
    p.line_segment(
        [
            c + vec2(a.cos(), a.sin()) * r * 0.25,
            c + vec2(a.cos(), a.sin()) * r * 0.72,
        ],
        egui::Stroke::new(0.14 * u, Color32::from_gray(235)),
    );
    t(
        p,
        u,
        c + vec2(0.0, r + 0.75 * u),
        egui::Align2::CENTER_CENTER,
        label,
        0.46,
        Color32::from_gray(170),
    );
}

/// A filled curve `f(x in 0..1) -> y in -1..1` inside `r`, with a soft fill towards the middle line.
fn flux_curve(
    p: &egui::Painter,
    r: Rect,
    ink: Color32,
    f: &dyn Fn(f32) -> f32,
    w: f32,
    fill: bool,
) {
    let n = 160;
    let mid = r.center().y;
    let pt = |i: usize| {
        let x = i as f32 / n as f32;
        pos2(
            r.min.x + r.width() * x,
            mid - f(x).clamp(-1.0, 1.0) * r.height() * 0.44,
        )
    };
    if fill {
        for i in 0..=n {
            let q = pt(i);
            p.line_segment(
                [q, pos2(q.x, mid)],
                egui::Stroke::new(r.width() / n as f32 + 0.5, ink.gamma_multiply(0.22)),
            );
        }
    }
    p.add(egui::Shape::line(
        (0..=n).map(pt).collect(),
        egui::Stroke::new(w, ink),
    ));
}

/// A morphing wave: sine at `shape` 0, towards saw/square with `shape`, bent by `warp` and `skew`.
fn flux_wave(x: f32, warp: f32, shape: f32, skew: f32, fm: f32) -> f32 {
    use std::f32::consts::TAU;
    let ph = (x * 2.0 + skew * 0.4 * (x * TAU).sin() * 0.3).fract();
    let ph = ph + warp * 0.12 * (ph * TAU * 2.0).sin() + fm * 0.18 * (ph * TAU * 3.0).sin();
    let sine = (ph * TAU).sin();
    let saw = 2.0 * ph.rem_euclid(1.0) - 1.0;
    let sq = if ph.rem_euclid(1.0) < 0.5 { 0.8 } else { -0.8 };
    let a = (shape * 2.0).min(1.0);
    let b = (shape * 2.0 - 1.0).max(0.0);
    (sine * (1.0 - a) + saw * a) * (1.0 - b) + sq * b
}

/// The five-tab strip under the preset bar; `on` is the lit tab.
fn flux_tabs(p: &egui::Painter, u: f32, r: Rect, on: usize) {
    let names = ["OSC", "MOD", "ENV", "FX", "GENES"];
    let w = r.width() / names.len() as f32;
    for (i, n) in names.iter().enumerate() {
        let tr = Rect::from_min_size(r.min + vec2(w * i as f32, 0.0), vec2(w, r.height()));
        let col = if i == on {
            FLUX_ORANGE
        } else {
            Color32::from_gray(150)
        };
        t(p, u, tr.center(), egui::Align2::CENTER_CENTER, n, 0.62, col);
        if i == on {
            p.rect_filled(
                Rect::from_min_size(
                    pos2(tr.min.x + 0.4 * u, tr.max.y - 0.14 * u),
                    vec2(w - 0.8 * u, 0.14 * u),
                ),
                0.07 * u,
                FLUX_ORANGE,
            );
        }
    }
}

/// Header + preset bar + tabs shared by both pictures; returns the y (in U) where the page starts.
fn flux_head(p: &egui::Painter, u: f32, o: Rect, tab: usize) -> f32 {
    t(
        p,
        u,
        o.min + vec2(0.3 * u, 0.9 * u),
        egui::Align2::LEFT_CENTER,
        "FLUX",
        1.15,
        Color32::from_gray(240),
    );
    t(
        p,
        u,
        o.min + vec2(o.width() - 0.3 * u, 0.9 * u),
        egui::Align2::RIGHT_CENTER,
        "WORKING TITLE",
        0.5,
        Color32::from_gray(120),
    );
    let bar = ur(o, u, 0.0, 1.9, 17.0, 1.5);
    p.rect_filled(bar, 0.4 * u, FLUX_WELL);
    t(
        p,
        u,
        bar.center(),
        egui::Align2::CENTER_CENTER,
        "Sub Wobble / Default",
        0.6,
        Color32::from_gray(225),
    );
    for (x, s) in [(0.7, "<"), (16.3, ">")] {
        t(
            p,
            u,
            bar.min + vec2(x * u, 0.75 * u),
            egui::Align2::CENTER_CENTER,
            s,
            0.7,
            Color32::from_gray(170),
        );
    }
    flux_tabs(p, u, ur(o, u, 0.0, 3.6, 17.0, 1.4), tab);
    5.4
}

/// One oscillator's mini card on the right (`on` = the one in the big editor).
fn flux_mini_osc(p: &egui::Painter, u: f32, r: Rect, n: usize, on: bool, warp: f32, fm: f32) {
    flux_panel(
        p,
        u,
        r,
        &format!("OSC {n}"),
        if on { Some(FLUX_ORANGE) } else { None },
    );
    let d = Rect::from_min_max(
        r.min + vec2(0.4 * u, 1.3 * u),
        r.max - vec2(0.4 * u, 1.9 * u),
    );
    p.rect_filled(d, 0.3 * u, FLUX_WELL);
    flux_curve(
        p,
        d.shrink(0.2 * u),
        FLUX_ORANGE,
        &|x| flux_wave(x, warp, 0.35 + n as f32 * 0.1, 0.2, fm),
        0.12 * u,
        true,
    );
    // Level bar and on/off dot along the bottom.
    let bar = Rect::from_min_size(
        pos2(r.min.x + 0.5 * u, r.max.y - 1.0 * u),
        vec2(r.width() - 1.0 * u, 0.28 * u),
    );
    p.rect_filled(bar, 0.14 * u, Color32::from_rgb(30, 32, 40));
    p.rect_filled(
        Rect::from_min_size(
            bar.min,
            vec2(bar.width() * (0.8 - 0.2 * n as f32 * 0.5), bar.height()),
        ),
        0.14 * u,
        FLUX_ORANGE,
    );
}

fn draft_flux_osc(name: &str) {
    render_drawing(name, 17.0, 36.0, &|p, u, o| {
        p.rect_filled(o.expand(0.5 * u), 0.8 * u, CARD);
        let y0 = flux_head(p, u, o, 0);
        let osc_h = 10.6;
        // --- the big oscillator editor (OSC 1) and the two small ones, click one = it moves into the big area ---
        let big = ur(o, u, 0.0, y0, 12.8, osc_h);
        flux_panel(p, u, big, "OSC 1", None);
        chip(
            p,
            u,
            ur(o, u, 8.4, y0 + 0.2, 4.2, 0.95),
            "WARP-FM  v",
            false,
            FLUX_ORANGE,
        );
        let d = ur(o, u, 0.4, y0 + 1.4, 12.0, 3.6);
        p.rect_filled(d, 0.4 * u, FLUX_WELL);
        flux_curve(
            p,
            d.shrink(0.3 * u),
            FLUX_ORANGE,
            &|x| flux_wave(x, 0.45, 0.3, 0.3, 0.3),
            0.15 * u,
            true,
        );
        let kx = |i: usize| o.min.x + (1.6 + 3.2 * i as f32) * u;
        let (k1, k2) = (o.min.y + (y0 + 6.3) * u, o.min.y + (y0 + 9.0) * u);
        for (i, (l, v, m)) in [
            ("WARP", 0.45, Some(0.15)),
            ("SHAPE", 0.3, None),
            ("SKEW", 0.55, None),
            ("INDEX", 0.4, Some(0.2)),
        ]
        .iter()
        .enumerate()
        {
            flux_knob(p, u, pos2(kx(i), k1), 0.8 * u, *v, l, FLUX_ORANGE, *m);
        }
        // The second row: what FM needs – how much of OSC 2 and OSC 3 phase-modulates this one, plus level and tune.
        for (i, (l, v, ink)) in [
            ("FM <-2", 0.35, FLUX_VIOLET),
            ("FM <-3", 0.0, FLUX_VIOLET),
            ("LEVEL", 0.8, FLUX_ORANGE),
            ("TUNE", 0.5, FLUX_ORANGE),
        ]
        .iter()
        .enumerate()
        {
            flux_knob(p, u, pos2(kx(i), k2), 0.8 * u, *v, l, *ink, None);
        }
        flux_mini_osc(p, u, ur(o, u, 13.1, y0, 3.9, 5.1), 2, false, 0.5, 0.2);
        flux_mini_osc(p, u, ur(o, u, 13.1, y0 + 5.5, 3.9, 5.1), 3, false, 0.2, 0.0);
        // --- filters: two filters that morph between types, series/parallel, and the drive/noise stack ---
        let y1 = y0 + osc_h + 0.4;
        let fh = 7.6;
        let fp = ur(o, u, 0.0, y1, 13.2, fh);
        flux_panel(p, u, fp, "FILTERS", None);
        chip(
            p,
            u,
            ur(o, u, 7.0, y1 + 0.2, 2.7, 0.95),
            "SERIES",
            true,
            FLUX_CYAN,
        );
        chip(
            p,
            u,
            ur(o, u, 9.9, y1 + 0.2, 3.0, 0.95),
            "PARALLEL",
            false,
            FLUX_CYAN,
        );
        let fd = ur(o, u, 0.4, y1 + 1.4, 12.4, 3.4);
        p.rect_filled(fd, 0.4 * u, FLUX_WELL);
        let bell = |x: f32, c: f32, w: f32| (-((x - c) / w).powi(2)).exp();
        flux_curve(
            p,
            fd.shrink(0.2 * u),
            FLUX_CYAN,
            &|x| -0.9 + 1.7 * bell(x, 0.42, 0.2) + 0.4 * bell(x, 0.42, 0.05),
            0.13 * u,
            true,
        );
        flux_curve(
            p,
            fd.shrink(0.2 * u),
            FLUX_ORANGE,
            &|x| -0.9 + 1.5 * bell(x, 0.62, 0.17) + 0.3 * bell(x, 0.62, 0.04),
            0.13 * u,
            true,
        );
        let fy = o.min.y + (y1 + 5.9) * u;
        for (i, (l, v, m)) in [
            ("CUTOFF", 0.45, Some(0.18)),
            ("RESO", 0.3, None),
            ("MORPH", 0.6, None),
            ("SPLIT", 0.5, None),
        ]
        .iter()
        .enumerate()
        {
            flux_knob(
                p,
                u,
                pos2(o.min.x + (1.7 + 3.2 * i as f32) * u, fy),
                0.8 * u,
                *v,
                l,
                FLUX_CYAN,
                *m,
            );
        }
        flux_panel(p, u, ur(o, u, 13.5, y1, 3.5, 3.7), "DRIVE", None);
        flux_knob(
            p,
            u,
            pos2(o.min.x + 15.25 * u, o.min.y + (y1 + 2.2) * u),
            0.75 * u,
            0.35,
            "PRE",
            FLUX_ORANGE,
            None,
        );
        flux_panel(p, u, ur(o, u, 13.5, y1 + 3.9, 3.5, 3.7), "NOISE", None);
        flux_knob(
            p,
            u,
            pos2(o.min.x + 15.25 * u, o.min.y + (y1 + 6.1) * u),
            0.75 * u,
            0.2,
            "COLOR",
            FLUX_ORANGE,
            None,
        );
        // --- envelopes and LFOs ---
        let y2 = y1 + fh + 0.4;
        let eh = 6.9;
        let ep = ur(o, u, 0.0, y2, 8.4, eh);
        flux_panel(p, u, ep, "", None);
        for (i, n) in ["AMP", "FILT", "ENV 3"].iter().enumerate() {
            chip(
                p,
                u,
                ur(o, u, 0.3 + 2.7 * i as f32, y2 + 0.25, 2.5, 0.95),
                n,
                i == 0,
                FLUX_CYAN,
            );
        }
        let ed = ur(o, u, 0.4, y2 + 1.4, 7.6, 2.6);
        p.rect_filled(ed, 0.4 * u, FLUX_WELL);
        flux_curve(
            p,
            ed.shrink(0.2 * u),
            FLUX_CYAN,
            &|x| {
                if x < 0.15 {
                    -0.9 + 1.7 * x / 0.15
                } else if x < 0.35 {
                    0.8 - 0.5 * (x - 0.15) / 0.2
                } else if x < 0.7 {
                    0.3
                } else {
                    0.3 - 1.2 * (x - 0.7) / 0.3
                }
            },
            0.13 * u,
            true,
        );
        for (i, l) in ["ATK", "DEC", "SUS", "REL"].iter().enumerate() {
            flux_knob(
                p,
                u,
                pos2(
                    o.min.x + (1.2 + 2.0 * i as f32) * u,
                    o.min.y + (y2 + 5.4) * u,
                ),
                0.6 * u,
                [0.1, 0.4, 0.6, 0.35][i],
                l,
                FLUX_CYAN,
                None,
            );
        }
        let lp = ur(o, u, 8.7, y2, 8.3, eh);
        flux_panel(p, u, lp, "LFO 1", None);
        chip(
            p,
            u,
            ur(o, u, 13.6, y2 + 0.25, 3.1, 0.95),
            "SYNC  v",
            false,
            FLUX_CYAN,
        );
        let ld = ur(o, u, 9.1, y2 + 1.4, 7.5, 2.6);
        p.rect_filled(ld, 0.4 * u, FLUX_WELL);
        flux_curve(
            p,
            ld.shrink(0.2 * u),
            FLUX_CYAN,
            &|x| (x * 5.0 * std::f32::consts::TAU).sin() * 0.8,
            0.13 * u,
            true,
        );
        for (i, l) in ["RATE", "DEPTH", "PHASE"].iter().enumerate() {
            flux_knob(
                p,
                u,
                pos2(
                    o.min.x + (10.3 + 2.5 * i as f32) * u,
                    o.min.y + (y2 + 5.4) * u,
                ),
                0.6 * u,
                [0.4, 0.6, 0.2][i],
                l,
                FLUX_CYAN,
                None,
            );
        }
        // --- the Genes strip: the entry to the mutate page ---
        let y3 = y2 + eh + 0.4;
        let gp = ur(o, u, 0.0, y3, 17.0, 2.9);
        flux_panel(p, u, gp, "", Some(FLUX_VIOLET));
        t(
            p,
            u,
            gp.min + vec2(0.6 * u, 1.45 * u),
            egui::Align2::LEFT_CENTER,
            "GENES",
            0.7,
            FLUX_VIOLET,
        );
        chip(
            p,
            u,
            ur(o, u, 4.0, y3 + 0.7, 3.4, 1.5),
            "PARENT",
            false,
            FLUX_VIOLET,
        );
        chip(
            p,
            u,
            ur(o, u, 7.7, y3 + 0.7, 3.8, 1.5),
            "MUTATE",
            true,
            FLUX_VIOLET,
        );
        flux_knob(
            p,
            u,
            pos2(o.min.x + 13.3 * u, o.min.y + (y3 + 1.2) * u),
            0.55 * u,
            0.3,
            "AMOUNT",
            FLUX_VIOLET,
            None,
        );
        t(
            p,
            u,
            gp.max - vec2(0.5 * u, 1.45 * u),
            egui::Align2::RIGHT_CENTER,
            "OPEN >",
            0.55,
            Color32::from_gray(170),
        );
    });
}

fn draft_flux_genes(name: &str) {
    render_drawing(name, 17.0, 36.0, &|p, u, o| {
        p.rect_filled(o.expand(0.5 * u), 0.8 * u, CARD);
        let y0 = flux_head(p, u, o, 4);
        // Parent (the sound you keep) and the amount of change.
        let pp = ur(o, u, 0.0, y0, 17.0, 5.2);
        flux_panel(p, u, pp, "PARENT", Some(FLUX_VIOLET));
        let pd = ur(o, u, 0.4, y0 + 1.2, 8.2, 3.6);
        p.rect_filled(pd, 0.4 * u, FLUX_WELL);
        flux_curve(
            p,
            pd.shrink(0.2 * u),
            FLUX_ORANGE,
            &|x| flux_wave(x, 0.45, 0.3, 0.3, 0.3),
            0.12 * u,
            false,
        );
        flux_curve(
            p,
            pd.shrink(0.2 * u),
            FLUX_CYAN,
            &|x| -0.9 + 1.5 * (-((x - 0.5) / 0.2).powi(2)).exp(),
            0.1 * u,
            false,
        );
        t(
            p,
            u,
            pos2(o.min.x + 8.9 * u, o.min.y + (y0 + 1.7) * u),
            egui::Align2::LEFT_CENTER,
            "Sub Wobble",
            0.6,
            Color32::from_gray(225),
        );
        t(
            p,
            u,
            pos2(o.min.x + 8.9 * u, o.min.y + (y0 + 2.5) * u),
            egui::Align2::LEFT_CENTER,
            "from preset, unsaved edits",
            0.42,
            Color32::from_gray(140),
        );
        chip(
            p,
            u,
            ur(o, u, 8.9, y0 + 3.3, 3.6, 1.2),
            "FROM SOUND",
            false,
            FLUX_VIOLET,
        );
        chip(
            p,
            u,
            ur(o, u, 12.8, y0 + 3.3, 3.8, 1.2),
            "FROM PRESET",
            false,
            FLUX_VIOLET,
        );
        // What may change: lock the groups that must stay.
        let y1 = y0 + 5.6;
        let lp = ur(o, u, 0.0, y1, 17.0, 3.2);
        flux_panel(p, u, lp, "WHAT MAY CHANGE", None);
        for (i, (n, on)) in [
            ("OSC", true),
            ("FILTER", true),
            ("MOD", true),
            ("ENV", false),
            ("FX", false),
        ]
        .iter()
        .enumerate()
        {
            chip(
                p,
                u,
                ur(o, u, 0.4 + 3.3 * i as f32, y1 + 1.5, 3.1, 1.3),
                n,
                *on,
                FLUX_VIOLET,
            );
        }
        // Amount, mutate button, how wild.
        let y2 = y1 + 3.6;
        let ap = ur(o, u, 0.0, y2, 17.0, 4.2);
        flux_panel(p, u, ap, "", None);
        flux_knob(
            p,
            u,
            pos2(o.min.x + 2.2 * u, o.min.y + (y2 + 1.8) * u),
            1.0 * u,
            0.35,
            "AMOUNT",
            FLUX_VIOLET,
            None,
        );
        flux_knob(
            p,
            u,
            pos2(o.min.x + 5.6 * u, o.min.y + (y2 + 1.8) * u),
            1.0 * u,
            0.6,
            "SPREAD",
            FLUX_VIOLET,
            None,
        );
        chip(
            p,
            u,
            ur(o, u, 8.2, y2 + 0.7, 8.4, 1.8),
            "MUTATE  (4 children)",
            true,
            FLUX_VIOLET,
        );
        chip(
            p,
            u,
            ur(o, u, 8.2, y2 + 2.6, 4.1, 1.2),
            "SEED  v",
            false,
            FLUX_VIOLET,
        );
        chip(
            p,
            u,
            ur(o, u, 12.5, y2 + 2.6, 4.1, 1.2),
            "BREED A+B",
            false,
            FLUX_VIOLET,
        );
        // The children: tap = listen, hold = take it as the new parent, > = load into the synth.
        let y3 = y2 + 4.6;
        t(
            p,
            u,
            pos2(o.min.x + 0.4 * u, o.min.y + (y3 + 0.5) * u),
            egui::Align2::LEFT_CENTER,
            "CHILDREN",
            0.55,
            Color32::from_gray(215),
        );
        for (i, (wv, sh, wp)) in [
            (0.5, 0.4, 0.3),
            (0.7, 0.2, 0.5),
            (0.3, 0.6, 0.2),
            (0.6, 0.5, 0.7),
        ]
        .iter()
        .enumerate()
        {
            let (cx, cy) = ((i % 2) as f32 * 8.6, (i / 2) as f32 * 5.6);
            let r = ur(o, u, cx, y3 + 1.1 + cy, 8.4, 5.3);
            flux_panel(
                p,
                u,
                r,
                &format!("#{}", i + 1),
                if i == 1 { Some(FLUX_ORANGE) } else { None },
            );
            let d = ur(o, u, cx + 0.3, y3 + 2.2 + cy, 7.8, 2.4);
            p.rect_filled(d, 0.3 * u, FLUX_WELL);
            flux_curve(
                p,
                d.shrink(0.15 * u),
                FLUX_ORANGE,
                &|x| flux_wave(x, *wv, *sh, *wp, 0.2),
                0.11 * u,
                true,
            );
            flux_curve(
                p,
                d.shrink(0.15 * u),
                FLUX_CYAN,
                &|x| -0.9 + 1.4 * (-((x - 0.3 - wp * 0.4) / 0.18).powi(2)).exp(),
                0.09 * u,
                false,
            );
            chip(
                p,
                u,
                ur(o, u, cx + 0.3, y3 + 4.8 + cy, 3.6, 0.9),
                "LISTEN",
                false,
                FLUX_VIOLET,
            );
            chip(
                p,
                u,
                ur(o, u, cx + 4.3, y3 + 4.8 + cy, 3.8, 0.9),
                "KEEP",
                i == 1,
                FLUX_VIOLET,
            );
        }
        // History line: undo for experiments.
        let y4 = y3 + 12.6;
        let hp = ur(o, u, 0.0, y4, 17.0, 1.9);
        flux_panel(p, u, hp, "", None);
        t(
            p,
            u,
            hp.min + vec2(0.5 * u, 0.95 * u),
            egui::Align2::LEFT_CENTER,
            "GEN 3",
            0.6,
            FLUX_VIOLET,
        );
        for i in 0..4 {
            p.circle_filled(
                pos2(
                    o.min.x + (4.4 + 1.2 * i as f32) * u,
                    o.min.y + (y4 + 0.95) * u,
                ),
                0.3 * u,
                if i == 3 {
                    FLUX_VIOLET
                } else {
                    Color32::from_gray(90)
                },
            );
        }
        chip(
            p,
            u,
            ur(o, u, 10.2, y4 + 0.35, 3.0, 1.2),
            "BACK",
            false,
            FLUX_VIOLET,
        );
        chip(
            p,
            u,
            ur(o, u, 13.5, y4 + 0.35, 3.2, 1.2),
            "APPLY",
            true,
            FLUX_ORANGE,
        );
    });
}

#[test]
fn the_flux_synth_draft_is_written_as_pictures() {
    draft_flux_osc("draft_flux_osc");
    draft_flux_genes("draft_flux_genes");
}

// ---------------------------------------------------------------------------------------------------------------
// Draft: track groups (like Logic Pro), the tidied long-press menu and "Show hidden tracks". Pure painter drawing: it
// shows the playlist's header column and clip area in the app's graphite look, no real song data.
// ---------------------------------------------------------------------------------------------------------------

const TG_DRUMS: Color32 = Color32::from_rgb(232, 96, 72);
const TG_BASS: Color32 = Color32::from_rgb(156, 116, 236);
const TG_LEAD: Color32 = Color32::from_rgb(70, 190, 230);
const TG_FX: Color32 = Color32::from_rgb(110, 200, 130);
const TG_DANGER: Color32 = Color32::from_rgb(240, 90, 80);

/// A small round mute / solo chip in a header.
fn tg_ms(p: &egui::Painter, u: f32, c: egui::Pos2, label: &str, on: bool, ink: Color32) {
    let r = 0.62 * u;
    p.circle_filled(
        c,
        r,
        if on {
            ink
        } else {
            Color32::from_rgb(58, 62, 76)
        },
    );
    t(
        p,
        u,
        c,
        egui::Align2::CENTER_CENTER,
        label,
        0.5,
        if on {
            Color32::from_rgb(20, 20, 24)
        } else {
            Color32::from_gray(190)
        },
    );
}

/// A clip block in `r`, with a few bars drawn inside as its content.
fn tg_clip(p: &egui::Painter, u: f32, r: Rect, ink: Color32, seed: usize) {
    p.rect_filled(r, 0.3 * u, ink.gamma_multiply(0.55));
    p.rect_stroke(
        r,
        0.3 * u,
        egui::Stroke::new(0.06 * u, ink),
        egui::StrokeKind::Inside,
    );
    let n = 9;
    for i in 0..n {
        let h = (0.2 + 0.6 * ((padlab_free_noise(seed * 31 + i)).abs())) * (r.height() - 0.8 * u);
        let x = r.min.x + 0.4 * u + (r.width() - 0.8 * u) * i as f32 / n as f32;
        p.rect_filled(
            Rect::from_min_size(pos2(x, r.max.y - 0.4 * u - h), vec2(0.28 * u, h)),
            0.1 * u,
            Color32::from_white_alpha(150),
        );
    }
}

/// A deterministic noise in -1..1 for the clip content.
fn padlab_free_noise(i: usize) -> f32 {
    let mut x = (i as u32).wrapping_mul(2654435761).wrapping_add(777);
    x ^= x >> 13;
    x = x.wrapping_mul(0x5bd1e995);
    x ^= x >> 15;
    (x % 2000) as f32 / 1000.0 - 1.0
}

/// One normal track row: the icon cell in the channel colour, name, M / S, a small level bar, and its clips. `indent` is
/// the group bracket's width on its left, in the group's colour.
#[allow(clippy::too_many_arguments)]
fn tg_track(
    p: &egui::Painter,
    u: f32,
    o: Rect,
    y: f32,
    h: f32,
    name: &str,
    ink: Color32,
    group: Option<Color32>,
    clips: &[(f32, f32)],
    muted: bool,
) {
    let hx = if group.is_some() { 0.35 } else { 0.0 };
    if let Some(g) = group {
        // The bracket: a bar in the group colour that runs through all the group's rows.
        p.rect_filled(ur(o, u, 0.0, y, 0.14, h), 0.0, g);
    }
    let head = ur(o, u, hx + 0.1, y + 0.1, 7.1 - hx, h - 0.2);
    p.rect_filled(head, 0.35 * u, FLUX_PANEL);
    let cell = ur(o, u, hx + 0.1, y + 0.1, 1.9, h - 0.2);
    p.rect_filled(
        cell,
        0.35 * u,
        ink.gamma_multiply(if muted { 0.35 } else { 0.9 }),
    );
    t(
        p,
        u,
        cell.center(),
        egui::Align2::CENTER_CENTER,
        &name[..1],
        0.9,
        Color32::from_rgb(24, 24, 28),
    );
    t(
        p,
        u,
        pos2(head.min.x + 2.3 * u, head.center().y - 0.55 * u),
        egui::Align2::LEFT_CENTER,
        name,
        0.58,
        Color32::from_gray(if muted { 130 } else { 235 }),
    );
    tg_ms(
        p,
        u,
        pos2(head.min.x + 2.9 * u, head.center().y + 0.65 * u),
        "M",
        muted,
        Color32::from_rgb(240, 180, 60),
    );
    tg_ms(
        p,
        u,
        pos2(head.min.x + 4.3 * u, head.center().y + 0.65 * u),
        "S",
        false,
        FLUX_CYAN,
    );
    // The level meters, two thin bars at the cell's right edge.
    for (i, v) in [0.6f32, 0.45].iter().enumerate() {
        let x = cell.max.x - (0.5 - 0.22 * i as f32) * u;
        p.rect_filled(
            Rect::from_min_max(
                pos2(x, cell.max.y - 0.3 * u - (h - 0.9) * u * v * 0.7),
                pos2(x + 0.12 * u, cell.max.y - 0.3 * u),
            ),
            0.0,
            Color32::from_black_alpha(120),
        );
    }
    flux_knob(
        p,
        u,
        pos2(head.max.x - 0.95 * u, head.center().y),
        0.5 * u,
        0.7,
        "",
        ink,
        None,
    );
    let lane = ur(o, u, 7.4, y, 9.6, h);
    p.rect_filled(lane, 0.0, Color32::from_rgb(34, 37, 46));
    for (i, (cx, cw)) in clips.iter().enumerate() {
        tg_clip(
            p,
            u,
            ur(o, u, 7.5 + cx, y + 0.3, *cw, h - 0.6),
            if muted { ink.gamma_multiply(0.4) } else { ink },
            i + name.len(),
        );
    }
}

/// A group's header row, dressed like any other track (no tint): the colour cell with its letter and a tiny fold
/// chevron, the name with the track count, the submix knob; no M / S under it. In the clip area a folded group
/// shows a quiet preview of where its sub-tracks have clips, as thin bars in their own colours. `ring` is the drop
/// hold: a loading ring around the cell while a dragged track waits to join.
#[allow(clippy::too_many_arguments)]
fn tg_group(
    p: &egui::Painter,
    u: f32,
    o: Rect,
    y: f32,
    name: &str,
    count: usize,
    ink: Color32,
    open: bool,
    ring: Option<f32>,
) {
    let h = 2.4;
    let head = ur(o, u, 0.1, y + 0.1, 7.1, h - 0.2);
    p.rect_filled(head, 0.35 * u, FLUX_PANEL);
    let cell = ur(o, u, 0.1, y + 0.1, 1.9, h - 0.2);
    p.rect_filled(cell, 0.35 * u, ink.gamma_multiply(0.9));
    t(
        p,
        u,
        cell.center() + vec2(0.0, -0.1 * u),
        egui::Align2::CENTER_CENTER,
        &name[..1],
        0.9,
        Color32::from_rgb(24, 24, 28),
    );
    // The fold chevron: small, in the cell's lower right corner.
    let c = cell.max - vec2(0.36 * u, 0.36 * u);
    let r = 0.16 * u;
    let tri = if open {
        vec![
            c + vec2(-r, -r * 0.5),
            c + vec2(r, -r * 0.5),
            c + vec2(0.0, r * 0.7),
        ]
    } else {
        vec![
            c + vec2(-r * 0.5, -r),
            c + vec2(-r * 0.5, r),
            c + vec2(r * 0.7, 0.0),
        ]
    };
    p.add(egui::Shape::convex_polygon(
        tri,
        Color32::from_rgb(24, 24, 28),
        egui::Stroke::NONE,
    ));
    t(
        p,
        u,
        pos2(head.min.x + 2.3 * u, head.center().y - 0.4 * u),
        egui::Align2::LEFT_CENTER,
        name,
        0.58,
        Color32::from_gray(235),
    );
    t(
        p,
        u,
        pos2(head.min.x + 2.3 * u, head.center().y + 0.55 * u),
        egui::Align2::LEFT_CENTER,
        &format!("{count} tracks"),
        0.4,
        Color32::from_gray(150),
    );
    flux_knob(
        p,
        u,
        pos2(head.max.x - 0.95 * u, head.center().y),
        0.42 * u,
        0.62,
        "",
        ink,
        None,
    );
    let lane = ur(o, u, 7.4, y, 9.6, h);
    p.rect_filled(lane, 0.0, Color32::from_rgb(34, 37, 46));
    if !open {
        // Folded: three thin rows of bars, one per sub-track colour, each as high as a third of the lane.
        let rows: [(Color32, &[(f32, f32)]); 3] = [
            (TG_DRUMS, &[(0.1, 2.0), (2.6, 2.0), (5.1, 2.0), (7.6, 1.9)]),
            (TG_BASS, &[(0.1, 4.4), (4.8, 4.4)]),
            (TG_LEAD, &[(2.4, 3.4), (6.0, 3.4)]),
        ];
        let bh = (h - 0.6) / 3.0;
        for (i, (col, bars)) in rows.iter().enumerate() {
            for (x, w) in bars.iter() {
                p.rect_filled(
                    ur(o, u, 7.5 + x, y + 0.3 + bh * i as f32 + 0.06, *w, bh - 0.12),
                    0.12 * u,
                    col.gamma_multiply(0.85),
                );
            }
        }
    }
    if let Some(f) = ring {
        let c = cell.center();
        p.circle_stroke(
            c,
            0.95 * u,
            egui::Stroke::new(0.14 * u, Color32::from_white_alpha(40)),
        );
        let n = 24;
        let pts: Vec<_> = (0..=(n as f32 * f) as usize)
            .map(|i| {
                let a = -std::f32::consts::FRAC_PI_2 + i as f32 / n as f32 * std::f32::consts::TAU;
                c + vec2(a.cos(), a.sin()) * 0.7 * u
            })
            .collect();
        p.add(egui::Shape::line(
            pts,
            egui::Stroke::new(0.18 * u, FLUX_CYAN),
        ));
    }
}

fn draft_groups(name: &str, drag: bool) {
    render_drawing(name, 17.0, 25.0, &|p, u, o| {
        p.rect_filled(o.expand(0.5 * u), 0.8 * u, CARD);
        // The ruler row.
        p.rect_filled(ur(o, u, 0.0, 0.0, 17.0, 1.6), 0.0, FLUX_WELL);
        for i in 0..9 {
            let x = 7.4 + 1.1 * i as f32;
            p.line_segment(
                [o.min + vec2(x * u, 0.9 * u), o.min + vec2(x * u, 1.6 * u)],
                egui::Stroke::new(0.05 * u, Color32::from_gray(100)),
            );
            t(
                p,
                u,
                o.min + vec2((x + 0.15) * u, 0.5 * u),
                egui::Align2::LEFT_CENTER,
                &(i + 1).to_string(),
                0.42,
                Color32::from_gray(150),
            );
        }
        let mut y = 1.7;
        tg_group(
            p,
            u,
            o,
            y,
            "DRUMS",
            3,
            TG_DRUMS,
            true,
            if drag { Some(0.6) } else { None },
        );
        y += 2.4;
        tg_track(
            p,
            u,
            o,
            y,
            3.0,
            "Kick",
            TG_DRUMS,
            Some(TG_DRUMS),
            &[(0.1, 2.0), (2.6, 2.0), (5.1, 2.0), (7.6, 1.9)],
            false,
        );
        y += 3.0;
        tg_track(
            p,
            u,
            o,
            y,
            3.0,
            "Snare",
            TG_DRUMS,
            Some(TG_DRUMS),
            &[(1.3, 2.0), (3.8, 2.0), (6.3, 2.0)],
            false,
        );
        y += 3.0;
        if drag {
            // A track dragged between two group tracks: the gap opens, the group colour lights it, the finger holds the row.
            p.rect_filled(
                ur(o, u, 0.0, y, 17.0, 3.0),
                0.0,
                TG_DRUMS.gamma_multiply(0.12),
            );
            p.rect_stroke(
                ur(o, u, 0.75, y + 0.2, 16.0, 2.6),
                0.4 * u,
                egui::Stroke::new(0.12 * u, FLUX_CYAN),
                egui::StrokeKind::Inside,
            );
            t(
                p,
                u,
                o.min + vec2(8.75 * u, (y + 1.5) * u),
                egui::Align2::CENTER_CENTER,
                "Hold on DRUMS to join",
                0.62,
                FLUX_CYAN,
            );
            p.rect_filled(ur(o, u, 0.0, y, 0.14, 3.0), 0.0, TG_DRUMS);
        } else {
            tg_track(
                p,
                u,
                o,
                y,
                3.0,
                "Hats",
                TG_DRUMS,
                Some(TG_DRUMS),
                &[
                    (0.1, 1.2),
                    (1.5, 1.2),
                    (2.9, 1.2),
                    (4.3, 1.2),
                    (5.7, 1.2),
                    (7.1, 1.2),
                ],
                false,
            );
        }
        y += 3.0;
        // Closing cap of the bracket.
        p.rect_filled(ur(o, u, 0.0, y - 0.1, 0.6, 0.1), 0.0, TG_DRUMS);
        y += 0.1;
        if drag {
            // The lifted track floats over the rows under the finger.
            let fl = ur(o, u, 0.4, y + 0.2, 7.6, 3.0);
            p.rect_filled(
                fl.translate(vec2(0.0, 0.2 * u)),
                0.4 * u,
                Color32::from_black_alpha(120),
            );
            p.rect_filled(fl, 0.4 * u, FLUX_PANEL);
            p.rect_stroke(
                fl,
                0.4 * u,
                egui::Stroke::new(0.12 * u, TG_BASS),
                egui::StrokeKind::Inside,
            );
            p.rect_filled(ur(o, u, 0.4, y + 0.2, 1.9, 3.0), 0.4 * u, TG_BASS);
            t(
                p,
                u,
                o.min + vec2(3.0 * u, (y + 1.7) * u),
                egui::Align2::LEFT_CENTER,
                "Bass",
                0.62,
                Color32::from_gray(240),
            );
            y += 3.4;
        } else {
            tg_track(
                p,
                u,
                o,
                y,
                3.0,
                "Bass",
                TG_BASS,
                None,
                &[(0.1, 4.4), (4.8, 4.4)],
                false,
            );
            y += 3.0;
        }
        tg_track(
            p,
            u,
            o,
            y,
            3.0,
            "Lead",
            TG_LEAD,
            None,
            &[(2.4, 3.4), (6.0, 3.4)],
            true,
        );
        y += 3.0;
        tg_group(p, u, o, y, "FX BUS", 3, TG_FX, false, None);
        y += 2.4;
        // The hidden-tracks bar: always at the foot of the playlist while something is hidden.
        let bar = ur(o, u, 0.0, y + 0.5, 17.0, 1.7);
        p.rect_filled(bar, 0.5 * u, FLUX_WELL);
        t(
            p,
            u,
            bar.min + vec2(0.7 * u, 0.85 * u),
            egui::Align2::LEFT_CENTER,
            "2 hidden tracks",
            0.55,
            Color32::from_gray(190),
        );
        chip(
            p,
            u,
            ur(o, u, 11.6, y + 0.7, 2.6, 1.3),
            "SHOW",
            false,
            FLUX_CYAN,
        );
        chip(
            p,
            u,
            ur(o, u, 14.4, y + 0.7, 2.4, 1.3),
            "ALL",
            true,
            FLUX_CYAN,
        );
    });
}

/// A popup menu column: `sections` of (title, items), an item is (label, state): 0 normal, 1 danger, 2 disabled, 3 more (>).
fn tg_menu(p: &egui::Painter, u: f32, r: Rect, title: &str, sections: &[(&str, &[(&str, u8)])]) {
    p.rect_filled(
        r.translate(vec2(0.0, 0.25 * u)).expand(0.1 * u),
        0.7 * u,
        Color32::from_black_alpha(110),
    );
    p.rect_filled(r, 0.7 * u, Color32::from_rgb(52, 56, 70));
    t(
        p,
        u,
        r.min + vec2(0.7 * u, 0.9 * u),
        egui::Align2::LEFT_CENTER,
        title,
        0.6,
        Color32::from_gray(245),
    );
    let mut y = r.min.y + 1.8 * u;
    for (si, (name, items)) in sections.iter().enumerate() {
        if !name.is_empty() {
            // A heading: a thin line above, a tinted band across the menu, the name small in accent colour.
            p.line_segment(
                [pos2(r.min.x, y), pos2(r.max.x, y)],
                egui::Stroke::new(0.05 * u, Color32::from_gray(95)),
            );
            p.rect_filled(
                Rect::from_min_max(pos2(r.min.x, y + 0.05 * u), pos2(r.max.x, y + 1.1 * u)),
                0.0,
                Color32::from_rgb(40, 43, 55),
            );
            t(
                p,
                u,
                pos2(r.min.x + 0.7 * u, y + 0.6 * u),
                egui::Align2::LEFT_CENTER,
                &name.to_uppercase(),
                0.4,
                FLUX_ORANGE.gamma_multiply(0.9),
            );
            y += 1.2 * u;
        } else if si > 0 {
            y += 0.2 * u;
        }
        for (label, st) in items.iter() {
            let col = match st {
                1 => TG_DANGER,
                2 => Color32::from_gray(110),
                _ => Color32::from_gray(235),
            };
            t(
                p,
                u,
                pos2(r.min.x + 0.9 * u, y + 0.7 * u),
                egui::Align2::LEFT_CENTER,
                label,
                0.56,
                col,
            );
            if *st == 3 {
                t(
                    p,
                    u,
                    pos2(r.max.x - 0.8 * u, y + 0.7 * u),
                    egui::Align2::CENTER_CENTER,
                    ">",
                    0.6,
                    Color32::from_gray(170),
                );
            }
            y += 1.4 * u;
        }
    }
}

fn draft_group_menus(name: &str) {
    render_drawing(name, 17.0, 30.4, &|p, u, o| {
        p.rect_filled(o.expand(0.5 * u), 0.8 * u, Color32::from_rgb(26, 28, 34));
        t(
            p,
            u,
            o.min + vec2(0.3 * u, 0.5 * u),
            egui::Align2::LEFT_CENTER,
            "Long press on a track",
            0.5,
            Color32::from_gray(150),
        );
        t(
            p,
            u,
            o.min + vec2(8.9 * u, 0.5 * u),
            egui::Align2::LEFT_CENTER,
            "Long press on a group",
            0.5,
            Color32::from_gray(150),
        );
        tg_menu(
            p,
            u,
            ur(o, u, 0.0, 1.2, 8.4, 28.2),
            "Snare",
            &[
                (
                    "Track",
                    &[
                        ("Add track", 0),
                        ("Collapse", 0),
                        ("Hide track", 0),
                        ("Delete track", 1),
                    ],
                ),
                (
                    "Group",
                    &[
                        ("Add to group", 3),
                        ("Remove from DRUMS", 0),
                        ("New group from track", 0),
                    ],
                ),
                (
                    "Channel",
                    &[
                        ("Channel settings", 0),
                        ("Clone channel", 0),
                        ("Insert channel", 0),
                        ("More for drums", 3),
                        ("Delete channel", 1),
                    ],
                ),
                (
                    "View",
                    &[
                        ("Show hidden tracks (2)", 0),
                        ("Collapse all", 0),
                        ("Expand all", 2),
                    ],
                ),
            ],
        );
        tg_menu(
            p,
            u,
            ur(o, u, 8.7, 1.2, 8.3, 17.8),
            "DRUMS",
            &[
                (
                    "Group",
                    &[
                        ("Rename", 0),
                        ("Colour", 3),
                        ("Add track to group", 0),
                        ("Fold group", 0),
                    ],
                ),
                (
                    "Danger",
                    &[("Ungroup (keep tracks)", 0), ("Delete group and tracks", 1)],
                ),
                (
                    "View",
                    &[("Show hidden tracks (2)", 0), ("Collapse all", 0)],
                ),
            ],
        );
        // The "Add to group" submenu, as it opens from the track menu.
        tg_menu(
            p,
            u,
            ur(o, u, 8.7, 19.6, 8.3, 7.6),
            "Add to group",
            &[("", &[("DRUMS", 0), ("FX BUS", 0), ("New group...", 0)])],
        );
        t(
            p,
            u,
            o.min + vec2(8.9 * u, 28.2 * u),
            egui::Align2::LEFT_CENTER,
            "Tracks of a group always sit together.",
            0.42,
            Color32::from_gray(140),
        );
        t(
            p,
            u,
            o.min + vec2(8.9 * u, 29.1 * u),
            egui::Align2::LEFT_CENTER,
            "Drop a track on a group header: a ring",
            0.42,
            Color32::from_gray(140),
        );
        t(
            p,
            u,
            o.min + vec2(8.9 * u, 29.9 * u),
            egui::Align2::LEFT_CENTER,
            "fills for 1 s, then it joins.",
            0.42,
            Color32::from_gray(140),
        );
    });
}

#[test]
fn the_track_group_draft_is_written_as_pictures() {
    draft_groups("draft_groups", false);
    draft_groups("draft_groups_drag", true);
    draft_group_menus("draft_group_menus");
}

// ---------------------------------------------------------------------------------------------------------------
// Audio clip inspector drafts v2 (Bitwig-style, Build 3): the existing sample row under the transport bar gets tabs
// (CLIP, WARP, FADE, SLICE) and the existing audio editor gets a GAIN lane, fade handles and slice markers.
// ---------------------------------------------------------------------------------------------------------------

const AU_INK: Color32 = Color32::from_rgb(70, 190, 230);
const AU_FILL: Color32 = Color32::from_rgb(52, 56, 68);

/// A pseudo waveform of `n` bars across `r`, shrinking under fades (`fade_in`, `fade_out`: shares of the width).
fn au_wave(p: &egui::Painter, r: Rect, n: usize, ink: Color32, fade_in: f32, fade_out: f32) {
    let w = r.width() / n as f32;
    for i in 0..n {
        let x = i as f32 / n as f32;
        let env = (1.0 - (x * 6.0).fract()).powf(2.2) * 0.8 + 0.12;
        let mut a = env * (((i * 7919) % 13) as f32 / 13.0 * 0.3 + 0.7);
        if x < fade_in {
            a *= x / fade_in;
        }
        if x > 1.0 - fade_out {
            a *= (1.0 - x) / fade_out;
        }
        let h = (a * r.height() * 0.46).max(0.5);
        p.rect_filled(
            Rect::from_center_size(
                pos2(r.min.x + (i as f32 + 0.5) * w, r.center().y),
                vec2((w * 0.62).max(1.0), h * 2.0),
            ),
            w * 0.3,
            ink,
        );
    }
}

/// One control of the sample row: a label line, a slider track with its fill (`from` to `to`, shares) and the value
/// under it, as the existing row draws its sliders.
fn au_slider(p: &egui::Painter, u: f32, r: Rect, label: &str, value: &str, from: f32, to: f32) {
    t(
        p,
        u,
        pos2(r.center().x, r.min.y + 0.3 * u),
        egui::Align2::CENTER_CENTER,
        label,
        0.36,
        Color32::from_gray(150),
    );
    let track = Rect::from_min_size(
        pos2(r.min.x + 0.2 * u, r.min.y + 0.78 * u),
        vec2(r.width() - 0.4 * u, 0.3 * u),
    );
    p.rect_filled(track, 0.15 * u, FLUX_WELL);
    let (a, b) = (from.min(to), from.max(to));
    p.rect_filled(
        Rect::from_min_max(
            pos2(track.min.x + track.width() * a, track.min.y),
            pos2(track.min.x + track.width() * b, track.max.y),
        ),
        0.15 * u,
        AU_INK,
    );
    p.circle_filled(
        pos2(track.min.x + track.width() * to, track.center().y),
        0.3 * u,
        Color32::from_gray(235),
    );
    t(
        p,
        u,
        pos2(r.center().x, r.max.y - 0.35 * u),
        egui::Align2::CENTER_CENTER,
        value,
        0.45,
        Color32::from_gray(235),
    );
}

/// A round toggle disc with its label, as the row's REV and SYNC.
fn au_disc(p: &egui::Painter, u: f32, r: Rect, label: &str, on: bool) {
    let c = pos2(r.center().x, r.min.y + 0.75 * u);
    p.circle_filled(c, 0.7 * u, if on { AU_INK } else { FLUX_WELL });
    t(
        p,
        u,
        pos2(r.center().x, r.max.y - 0.3 * u),
        egui::Align2::CENTER_CENTER,
        label,
        0.38,
        if on {
            Color32::from_gray(240)
        } else {
            Color32::from_gray(160)
        },
    );
}

/// A small button of the row (a dropdown or an action): a pill with a caption on top and its text.
fn au_pill(p: &egui::Painter, u: f32, r: Rect, label: &str, text: &str, ink: Option<Color32>) {
    t(
        p,
        u,
        pos2(r.center().x, r.min.y + 0.3 * u),
        egui::Align2::CENTER_CENTER,
        label,
        0.36,
        Color32::from_gray(150),
    );
    let pill = Rect::from_min_max(
        pos2(r.min.x + 0.15 * u, r.min.y + 0.65 * u),
        pos2(r.max.x - 0.15 * u, r.max.y - 0.1 * u),
    );
    p.rect_filled(pill, 0.4 * u, ink.unwrap_or(FLUX_WELL));
    t(
        p,
        u,
        pill.center(),
        egui::Align2::CENTER_CENTER,
        text,
        0.45,
        if ink.is_some() {
            Color32::from_rgb(20, 20, 24)
        } else {
            Color32::from_gray(235)
        },
    );
}

/// The sample icon button (the row's first cell).
fn au_pick(p: &egui::Painter, u: f32, r: Rect) {
    p.circle_filled(
        pos2(r.center().x, r.center().y),
        0.7 * u,
        Color32::from_gray(230),
    );
    au_wave(
        p,
        Rect::from_center_size(r.center(), vec2(0.9 * u, 0.7 * u)),
        5,
        Color32::from_rgb(40, 44, 54),
        0.0,
        0.0,
    );
}

/// The tab strip above the row.
fn au_tabs(p: &egui::Painter, u: f32, r: Rect, on: usize) {
    p.rect_filled(r, 0.4 * u, FLUX_WELL);
    let w = r.width() / 4.0;
    for (i, l) in ["CLIP", "WARP", "FADE", "SLICE"].iter().enumerate() {
        let c = Rect::from_min_size(pos2(r.min.x + w * i as f32, r.min.y), vec2(w, r.height()))
            .shrink(0.1 * u);
        if i == on {
            p.rect_filled(c, 0.3 * u, AU_INK);
        }
        t(
            p,
            u,
            c.center(),
            egui::Align2::CENTER_CENTER,
            l,
            0.45,
            if i == on {
                Color32::from_rgb(20, 20, 24)
            } else {
                Color32::from_gray(200)
            },
        );
    }
}

/// The inspector block (tabs and the control row) at `y` in `o`, showing tab `tab`; 3.5 U tall.
fn au_inspector(p: &egui::Painter, u: f32, o: Rect, y: f32, tab: usize) {
    let block = ur(o, u, 0.0, y, 17.0, 3.5);
    p.rect_filled(block, 0.5 * u, FLUX_PANEL);
    au_tabs(p, u, ur(o, u, 0.5, y + 0.2, 16.0, 1.0), tab);
    let row = |x: f32, w: f32| ur(o, u, x, y + 1.4, w, 2.0);
    // Cells in a 17 U row: pick 1.6, then slider cells of 2.9 U, discs of 1.7 U.
    au_pick(p, u, row(0.3, 1.6));
    match tab {
        0 => {
            au_slider(p, u, row(2.0, 3.0), "GAIN", "-2.5 dB", 0.0, 0.62);
            au_slider(p, u, row(5.1, 3.0), "PAN", "center", 0.5, 0.5);
            au_slider(p, u, row(8.2, 3.0), "PITCH", "+3 st", 0.5, 0.56);
            au_slider(p, u, row(11.3, 3.0), "FINE", "-12 ct", 0.5, 0.45);
            au_disc(p, u, row(14.4, 1.2), "REV", false);
            au_pill(p, u, row(15.5, 1.5), "", "NORM", None);
        }
        1 => {
            au_disc(p, u, row(2.0, 1.4), "WARP", true);
            au_pill(p, u, row(3.5, 3.4), "MODE", "BEATS  v", None);
            au_slider(p, u, row(7.0, 3.0), "SPEED", "1.00x", 0.5, 0.5);
            au_pill(p, u, row(10.1, 2.6), "CLIP BPM", "120.0", None);
            au_pill(p, u, row(12.8, 1.6), "", "x2  /2", None);
            au_disc(p, u, row(14.5, 1.3), "SYNC", true);
            au_pill(p, u, row(15.7, 1.2), "", "TAP", None);
        }
        2 => {
            au_slider(p, u, row(2.0, 3.0), "FADE IN", "120 ms", 0.0, 0.2);
            au_slider(p, u, row(5.1, 3.0), "FADE OUT", "450 ms", 0.0, 0.45);
            au_pill(p, u, row(8.2, 2.4), "CURVE", "EXP  v", None);
            au_disc(p, u, row(10.7, 1.6), "GAIN ENV", true);
            au_slider(p, u, row(12.4, 3.0), "CLIP GAIN", "-2.5 dB", 0.0, 0.62);
            au_pill(p, u, row(15.5, 1.5), "", "NORM", None);
        }
        _ => {
            au_slider(p, u, row(2.0, 3.4), "SENSITIVITY", "62 %", 0.0, 0.62);
            au_pill(p, u, row(5.5, 2.3), "", "DETECT", Some(AU_INK));
            au_pill(p, u, row(7.9, 2.4), "GRID", "1/8  v", None);
            au_pill(p, u, row(10.4, 1.8), "", "CLEAR", None);
            au_pill(p, u, row(12.3, 2.3), "SLICE TO", "CLIPS", Some(FLUX_ORANGE));
            au_pill(p, u, row(14.7, 2.2), "", "PADS", Some(FLUX_ORANGE));
        }
    }
}

/// The audio clip editor as it is (ruler, lane list, waveform), with the new GAIN lane, fade handles and slice
/// markers; `tab` decides what the clip shows over its waveform.
fn au_editor(p: &egui::Painter, u: f32, o: Rect, h: f32, tab: usize) {
    p.rect_filled(ur(o, u, 0.0, 0.0, 17.0, 1.4), 0.0, FLUX_WELL);
    for i in 0..8 {
        t(
            p,
            u,
            o.min + vec2((2.3 + 1.9 * i as f32) * u, 0.7 * u),
            egui::Align2::LEFT_CENTER,
            &(i + 1).to_string(),
            0.4,
            Color32::from_gray(150),
        );
    }
    for (i, l) in ["VOL", "PAN", "SPEED", "GAIN"].iter().enumerate() {
        let lit = (tab == 2 && i == 3) || (tab != 2 && i == 0);
        let r = ur(o, u, 0.1, 1.6 + 1.5 * i as f32, 1.9, 1.3);
        p.rect_filled(r, 0.3 * u, if lit { FLUX_ORANGE } else { AU_FILL });
        t(
            p,
            u,
            r.center(),
            egui::Align2::CENTER_CENTER,
            l,
            0.38,
            if lit {
                Color32::from_rgb(20, 20, 24)
            } else {
                Color32::from_gray(210)
            },
        );
    }
    let wave = ur(o, u, 2.2, 1.5, 14.8, h - 1.5);
    p.rect_filled(wave, 0.0, Color32::from_rgb(34, 37, 46));
    let (fi, fo) = if tab == 2 { (0.12, 0.2) } else { (0.02, 0.04) };
    au_wave(p, wave.shrink2(vec2(0.0, 0.3 * u)), 100, AU_INK, fi, fo);
    if tab == 2 {
        // Fade triangles with their handles at the clip's top corners, and the clip gain line.
        let wi = wave.width() * fi;
        let wo = wave.width() * fo;
        p.add(egui::Shape::convex_polygon(
            vec![
                wave.left_top(),
                pos2(wave.min.x + wi, wave.min.y),
                wave.left_bottom(),
            ],
            Color32::from_black_alpha(90),
            egui::Stroke::NONE,
        ));
        p.add(egui::Shape::convex_polygon(
            vec![
                pos2(wave.max.x - wo, wave.min.y),
                wave.right_top(),
                wave.right_bottom(),
            ],
            Color32::from_black_alpha(90),
            egui::Stroke::NONE,
        ));
        for x in [wave.min.x + wi, wave.max.x - wo] {
            p.circle_filled(
                pos2(x, wave.min.y + 0.35 * u),
                0.3 * u,
                Color32::from_gray(240),
            );
        }
        let pts: Vec<_> = [
            (0.0f32, 0.9f32),
            (fi, 0.2),
            (0.55, 0.3),
            (1.0 - fo, 0.2),
            (1.0, 0.9),
        ]
        .iter()
        .map(|(x, y)| {
            pos2(
                wave.min.x + x * wave.width(),
                wave.min.y + y * wave.height() * 0.5 + 0.3 * u,
            )
        })
        .collect();
        p.add(egui::Shape::line(
            pts.clone(),
            egui::Stroke::new(0.12 * u, FLUX_ORANGE),
        ));
        for q in &pts[1..4] {
            p.circle_filled(*q, 0.28 * u, FLUX_ORANGE);
        }
    }
    if tab == 3 {
        for x in [0.14f32, 0.28, 0.43, 0.57, 0.71, 0.86] {
            let px = wave.min.x + x * wave.width();
            p.line_segment(
                [pos2(px, wave.min.y), pos2(px, wave.max.y)],
                egui::Stroke::new(0.08 * u, FLUX_ORANGE),
            );
            p.circle_filled(pos2(px, wave.min.y + 0.3 * u), 0.24 * u, FLUX_ORANGE);
        }
    }
    if tab == 1 {
        // Warp markers on the ruler: the beat grid pinned to transients.
        for x in [0.12f32, 0.3, 0.5, 0.74] {
            let px = wave.min.x + x * wave.width();
            p.add(egui::Shape::convex_polygon(
                vec![
                    pos2(px - 0.25 * u, o.min.y + 0.6 * u),
                    pos2(px + 0.25 * u, o.min.y + 0.6 * u),
                    pos2(px, o.min.y + 1.3 * u),
                ],
                FLUX_ORANGE,
                egui::Stroke::NONE,
            ));
        }
    }
}

/// The screen: the audio editor, the transport bar and the inspector under it, on tab `tab`.
fn draft_audio_inspector(name: &str, tab: usize) {
    render_drawing(name, 17.0, 22.2, &|p, u, o| {
        p.rect_filled(o.expand(0.5 * u), 0.8 * u, CARD);
        au_editor(p, u, o, 13.0, tab);
        // The transport bar, as the app has it: a plain strip here.
        let bar = ur(o, u, 0.0, 13.4, 17.0, 2.2);
        p.rect_filled(bar, 0.5 * u, Color32::from_rgb(58, 62, 76));
        for (i, l) in ["REV", "PLAY", "REC", "SNAP"].iter().enumerate() {
            chip(
                p,
                u,
                ur(o, u, 0.5 + 2.6 * i as f32, 13.7, 2.4, 1.6),
                l,
                i == 1,
                AU_INK,
            );
        }
        t(
            p,
            u,
            o.min + vec2(16.5 * u, 14.5 * u),
            egui::Align2::RIGHT_CENTER,
            "120 BPM   1.1.1",
            0.5,
            Color32::from_gray(200),
        );
        // Where the keyboard is on other tracks: the sample row, now with tabs.
        au_inspector(p, u, o, 16.0, tab);
        t(
            p,
            u,
            o.min + vec2(0.3 * u, 20.3 * u),
            egui::Align2::LEFT_CENTER,
            [
                "CLIP: the sliders you know, plus FINE and NORM",
                "WARP: mode, speed, clip BPM, sync, tap",
                "FADE: fades, clip-gain envelope on its own GAIN lane",
                "SLICE: detect onsets, move markers, cut to clips or pads",
            ][tab],
            0.42,
            Color32::from_gray(150),
        );
    });
}

/// The four tab states of the row, side by side as strips.
fn draft_audio_tabs(name: &str) {
    render_drawing(name, 17.0, 16.0, &|p, u, o| {
        p.rect_filled(o.expand(0.5 * u), 0.8 * u, CARD);
        for tab in 0..4 {
            au_inspector(p, u, o, 0.2 + 3.9 * tab as f32, tab);
        }
    });
}

#[test]
fn the_audio_inspector_draft_is_written_as_pictures() {
    for tab in 0..4 {
        draft_audio_inspector(&format!("draft_audio_{tab}"), tab);
    }
    draft_audio_tabs("draft_audio_tabs");
}

/// Every module's card with its real panel, for looking over the whole system at once.
#[test]
fn every_module_card_is_written_as_a_picture() {
    let ids = (0..=60u16).chain(1000..=1021);
    for id in ids {
        if panels::panel_for(id).is_none() {
            continue;
        }
        let mut module = ModuleInstance::new(id, 3);
        let height = crate::ui::rack::card_height(&module);
        let name = crate::ui::rack::module_name(id).to_owned();
        render_card(
            &format!("all_{id:04}"),
            &mut module,
            &name,
            height,
            None,
            None,
        );
    }
}

/// The real rack as it stands on a phone held upright: its strip, the cards' headers and what follows them.
#[test]
fn the_rack_is_written_as_pictures() {
    use crate::song::{Channel, ChannelKind};
    use crate::ui::rack::RackPanel;
    // Name, modules, folded ones, height in U, scroll in U.
    type Case = (&'static str, &'static [u16], &'static [usize], f32, f32);
    let cases: [Case; 5] = [
        ("rack_full", &[1017, 1013, 16, 12], &[], 28.0, 0.0),
        ("rack_effects", &[1017, 1013, 16, 12, 8, 6], &[], 28.0, 13.8),
        (
            "rack_folded",
            &[1017, 1013, 16, 12, 8],
            &[0, 1, 2, 3, 4],
            18.0,
            0.0,
        ),
        ("rack_half", &[1013, 16], &[], 14.5, 0.0),
        ("rack_sends", &[1013], &[0], 16.0, 0.0),
    ];
    for (name, types, folded, height, scroll) in cases {
        let m = Metrics::from_pixels_per_point(1.0, UI_SCALE_PERCENT);
        let u = m.u_px();
        let mut channel = Channel::new("Lead".into(), ChannelKind::Instrument, 0.055);
        channel.file.sends.push(Default::default());
        if name == "rack_sends" {
            channel.file.sends.push(crate::song::SendState {
                target_channel_id: 3,
                level: 0.4,
                ..Default::default()
            });
            channel.file.midi_sends.push(crate::song::MidiSend {
                target_channel_id: 5,
                enabled: true,
            });
        }
        for &t in types {
            channel.rack.add(t);
        }
        for (i, module) in channel.rack.modules.iter_mut().enumerate() {
            module.minimized = folded.contains(&i);
            module.file.preset_name =
                ["Acid Rain", "Warm Sweep", "Ping Pong", "Hall"][i % 4].into();
        }
        if let Some(module) = channel.rack.modules.get_mut(3) {
            module.params[0] = 0.0;
        }
        let mut rack = RackPanel::default();
        rack.sheet = true;
        let screen = Rect::from_min_size(
            pos2(0.0, 0.0),
            vec2((17.2 * u).round(), (height * u).round()),
        );
        let (w, h) = (screen.width() as usize, screen.height() as usize);
        let mut rig = Offscreen::with_app_font();
        rig.ctx.set_pixels_per_point(1.0);
        rig.scale_percent = UI_SCALE_PERCENT;
        rig.theme_id = THEME_ID;
        rig.screen = screen;
        let mut canvas = Canvas::new(w, h);
        for k in 0..5 {
            // The first frame takes the channel over, at its top.
            if k > 0 {
                rack.preview_scroll(scroll * m.u(1.0));
            }
            let out = rig.full_frame(Vec::new(), &mut |ui, cx| {
                let _ = rack.show(ui, cx, screen, 1, &mut channel);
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
}

/// The browser's player while its sample sounds: the bars glow where the sound is, with no line.
#[test]
fn the_browsers_player_is_written_as_a_picture_while_it_plays() {
    use crate::ui::picker_preview::SampleStrip;
    let rate = 44_100;
    let left: Vec<f32> = (0..rate)
        .map(|i| {
            let t = i as f32 / rate as f32;
            (t * 900.0).sin() * (-4.0 * ((t * 4.0) % 1.0)).exp()
        })
        .collect();
    let wave = crate::sample_cache::Waveform::new(std::sync::Arc::new(
        honeydew_audio::sample::SampleData {
            sample_rate: rate,
            left: left.into(),
            right: None,
            meta: Default::default(),
        },
    ));
    let (w, h) = (860, 160);
    let mut rig = Offscreen::with_app_font();
    rig.ctx.set_pixels_per_point(1.0);
    rig.scale_percent = UI_SCALE_PERCENT;
    rig.theme_id = THEME_ID;
    rig.screen = Rect::from_min_size(pos2(0.0, 0.0), vec2(w as f32, h as f32));
    let mut strip = SampleStrip::new("Drum loop".into(), Some(wave));
    let mut canvas = Canvas::new(w, h);
    // Half a second of its second.
    for _ in 0..31 {
        let screen = rig.screen;
        let out = rig.full_frame(Vec::new(), &mut |ui, cx| {
            let mut theme = cx.theme.clone();
            theme.options.roomy_menus = true;
            let cx = &crate::ui::UiCtx {
                theme: &theme,
                ..*cx
            };
            strip.show(ui, cx, screen, egui::Id::new("player"));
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
    assert!(strip.playing());
    let path = canvas.save("browser_player");
    println!("preview written: {}", path.display());
    // The hit under the sound is brighter than the equal one still to come.
    let light = |x0: usize, x1: usize| {
        let sums = (x0..x1).flat_map(|x| (60..130).map(move |y| 4 * (y * w + x)));
        let sums = sums.map(|at| (canvas.px[at..at + 3].iter()).map(|&v| u32::from(v)).sum());
        sums.max().unwrap_or(0u32)
    };
    assert!(light(340, 385) > light(510, 555) + 60);
}

/// A made-up break of eight hits, two bars at 120.
fn a_break() -> std::sync::Arc<honeydew_audio::sample::SampleData> {
    let rate = 44_100;
    let frames = 4 * rate;
    let hit = frames / 16;
    // Kick, hat, snare, hat …: how loud, how low, how long.
    let kinds = [0, 2, 1, 2, 0, 0, 1, 2, 2, 0, 1, 2, 0, 2, 1, 1];
    let mut seed = 7_u32;
    let mut held = 0.0_f32;
    let left: Vec<f32> = (0..frames)
        .map(|i| {
            seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            let noise = seed as f32 / u32::MAX as f32 * 2.0 - 1.0;
            held += (noise - held) * 0.3;
            let (kind, t) = (kinds[i / hit], (i % hit) as f32 / rate as f32);
            let tone = |hz: f32| (std::f32::consts::TAU * hz * t).sin();
            match kind {
                0 => 0.95 * (-t * 9.0).exp() * tone(52.0 + 60.0 * (-t * 40.0).exp()),
                1 => (-t * 14.0).exp() * (0.4 * tone(190.0) + 0.75 * held),
                _ => 0.35 * (-t * 32.0).exp() * noise,
            }
        })
        .collect();
    std::sync::Arc::new(honeydew_audio::sample::SampleData {
        sample_rate: rate as u32,
        left: left.into(),
        right: None,
        meta: Default::default(),
    })
}

/// A Sampler that has a sound.
fn loaded_sampler() -> ModuleInstance {
    let mut module = ModuleInstance::new(honeydew_audio::sampler::SAMPLER, 5);
    let path = b"@L@\0Dusty Break.wav";
    let mut cstm = b"PATH".to_vec();
    cstm.extend((4 + path.len() as u32).to_le_bytes());
    cstm.extend((path.len() as u32).to_le_bytes());
    cstm.extend(path);
    module.file.custom_data = Some(cstm);
    module
}

/// A tone whose colour changes over two seconds.
fn a_tone() -> std::sync::Arc<honeydew_audio::sample::SampleData> {
    let wave = |n: usize| {
        let t = n as f32 / 44_100.0;
        let part = |h: f32| (std::f32::consts::TAU * 110.0 * h * t).sin();
        let open = (1.5 * t).sin().abs();
        0.35 * (part(1.0) + open * part(2.0) + (1.0 - open) * 0.7 * part(3.0) + 0.4 * t * part(5.0))
    };
    std::sync::Arc::new(honeydew_audio::sample::SampleData {
        sample_rate: 44_100,
        left: (0..88_200).map(wave).collect(),
        ..Default::default()
    })
}

/// The Sampler `module` as `name` on `page` and its half `half`, with `grains` of them sounding, or what SPECTRAL puts out.
fn sampler_card(
    name: &str,
    module: &mut ModuleInstance,
    (page, half): (usize, usize),
    grains: usize,
) {
    use honeydew_audio::sampler as s;
    let mode = s::item(module.params[s::MODE], s::MODES.len());
    let sound = if mode == s::CYCLES {
        a_tone()
    } else {
        a_break()
    };
    PREVIEW_SOUND.with(|p| *p.borrow_mut() = Some(sound));
    // One voice, and in the grains some of them.
    let mut slab = vec![0.0; s::LIVE];
    slab[..3].copy_from_slice(&[1.0, 0.31, 0.9]);
    let at = 1 + 2 * s::VOICES;
    slab[at] = grains as f32;
    for k in 0..grains {
        let f = |by: f32| ((k as f32 + 1.0) * by).sin();
        slab[at + 1 + 4 * k..][..4].copy_from_slice(&[
            0.42 + 0.1 * f(12.9),
            0.03,
            9.0 * f(7.3),
            0.5 + 0.4 * f(3.1),
        ]);
    }
    if mode == s::SPECTRAL {
        for (k, bar) in slab[at + 1 + 4 * s::LIVE_GRAINS..][..s::LIVE_BARS]
            .iter_mut()
            .enumerate()
        {
            let hz = 40.0 * 450.0_f32.powf(k as f32 / s::LIVE_BARS as f32);
            let near = ((hz / 110.0).fract() - 0.5).abs() * 2.0;
            *bar = 0.5 * (110.0 / hz).min(1.0) * near.powi(2) + 0.004;
        }
    }
    PREVIEW_FEED.with(|p| *p.borrow_mut() = vec![slab; 3]);
    PREVIEW_FLAGS.with(|p| {
        *p.borrow_mut() = vec![(panels::SAMPLER_PAGE, page), ("sampler half", half)];
    });
    render_card(
        name,
        module,
        "Sampler",
        panels::fx_sampler_height(),
        None,
        None,
    );
    PREVIEW_FLAGS.with(|p| p.borrow_mut().clear());
    PREVIEW_FEED.with(|p| p.borrow_mut().clear());
    PREVIEW_SOUND.with(|p| *p.borrow_mut() = None);
}

/// A loaded Sampler that plays in the way `mode`, with some of its params set.
fn set_sampler(mode: usize, sets: &[(usize, f32)]) -> ModuleInstance {
    use honeydew_audio::sampler as s;
    let mut module = loaded_sampler();
    module.params[s::MODE] = s::place(mode, s::MODES.len());
    for &(param, v) in sets {
        module.params[param] = v;
    }
    module
}

/// A sound that is worked on: a loop, a filter with an envelope, a level that falls.
const WORKED_ON: [(usize, f32); 10] = {
    use honeydew_audio::sampler as s;
    [
        (s::LOOP, 0.5),
        (s::LOOP_START, 0.5),
        (s::END, 0.875),
        (s::FILTER, 0.1),
        (s::CUTOFF, 0.55),
        (s::ATTACK, 0.35),
        (s::DECAY, 0.5),
        (s::SUSTAIN, 0.5),
        (s::RELEASE, 0.5),
        (s::DRIVE, 0.4),
    ]
};

#[test]
fn the_sampler_is_written_empty() {
    let mut empty = ModuleInstance::new(honeydew_audio::sampler::SAMPLER, 5);
    let height = panels::fx_sampler_height();
    render_card("sampler_empty", &mut empty, "Sampler", height, None, None);
}

#[test]
fn the_sampler_is_written_as_a_sample() {
    use honeydew_audio::sampler as s;
    let mut module = set_sampler(s::REPITCH, &WORKED_ON);
    sampler_card("sampler_sample", &mut module, (0, 0), 0);
    sampler_card("sampler_sample_form", &mut module, (1, 0), 0);
    sampler_card("sampler_pitch", &mut module, (2, 0), 0);
}

#[test]
fn the_sampler_is_written_with_its_filter_and_its_envelope() {
    use honeydew_audio::sampler as s;
    let mut module = set_sampler(s::REPITCH, &WORKED_ON);
    sampler_card("sampler_filter", &mut module, (3, 0), 0);
    sampler_card("sampler_filter_envelope", &mut module, (3, 1), 0);
    sampler_card("sampler_shaper", &mut module, (3, 2), 0);
    sampler_card("sampler_amp", &mut module, (4, 0), 0);
    sampler_card("sampler_touch", &mut module, (4, 1), 0);
}

#[test]
fn the_sampler_is_written_in_grains() {
    use honeydew_audio::sampler as s;
    let mut module = set_sampler(s::GRAINS, &[(s::G_POSITION, 0.42), (s::G_SPREAD, 0.24)]);
    sampler_card("sampler_grains", &mut module, (0, 0), 14);
    sampler_card("sampler_grains_form", &mut module, (1, 0), 0);
    sampler_card("sampler_grains_tone", &mut module, (1, 1), 0);
    module.params[s::G_PACK] = s::place(s::BY_KEY, s::PACKS.len());
    sampler_card("sampler_grains_key", &mut module, (0, 0), 14);
}

#[test]
fn the_sampler_is_written_in_cycles() {
    use honeydew_audio::sampler as s;
    let mut module = set_sampler(s::CYCLES, &[(s::C_POSITION, 0.2)]);
    sampler_card("sampler_cycles", &mut module, (0, 0), 0);
    module.params[s::C_WARP] = 0.6;
    module.params[s::C_WARP2] = 0.3;
    sampler_card("sampler_cycles_form", &mut module, (1, 0), 0);
}

#[test]
fn the_sampler_is_written_in_spectral() {
    use honeydew_audio::sampler as s;
    let mut module = set_sampler(s::SPECTRAL, &[]);
    sampler_card("sampler_spectral", &mut module, (0, 0), 0);
    sampler_card("sampler_spectral_form", &mut module, (1, 0), 0);
    sampler_card("sampler_spectral_space", &mut module, (1, 1), 0);
}

/// Cut in eight, some with effects.
#[test]
fn the_sampler_is_written_in_slices() {
    use honeydew_audio::sampler as s;
    let mut module = set_sampler(s::REPITCH, &[(s::SLICE, 1.0)]);
    let own = module.file.custom_data.clone().unwrap();
    module.file.custom_data =
        panels::cstm::with_sensitivity(&own, honeydew_audio::slicer::sensitivity_for(6));
    sampler_card("sampler_hits", &mut module, (5, 0), 0);
    module.file.custom_data = Some(own);
    let mut data = crate::audio_engine::slicer_data::SliceData::default();
    data.set_grid(a_break().frames(), 8);
    let set = data.settings_mut(2).unwrap();
    (set.fade_in, set.fade_out, set.gain) = (0.15, 0.6, 1.2);
    data.settings_mut(1).unwrap().reverse = true;
    data.settings_mut(5).unwrap().pitch = -12.0;
    data.fx_mut(3).unwrap().roll = 3;
    data.fx_mut(7).unwrap().chance = 0.0;
    let blob = data.write_into(module.file.custom_data.as_deref().unwrap());
    module.file.custom_data = Some(blob);
    PREVIEW_STATE.with(|p| *p.borrow_mut() = (0, vec![(panels::inst::slicer::SEL, 2.0)]));
    sampler_card("sampler_slices", &mut module, (5, 0), 0);
    sampler_card("sampler_slices_more", &mut module, (5, 1), 0);
    PREVIEW_STATE.with(|p| *p.borrow_mut() = (0, Vec::new()));
}
