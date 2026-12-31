//! FILTER's panel (type 1019), one block high: the window, a row of what it is (TYPE and CHARACTER) and which page is
//! open, six knobs, and the type's own keys. All of it stays at its place; a type changes one knob's name and the keys.
//!
//! The window is a field of small lamps, 168 by 36: the sound that goes out in the track's colour, its tips bright, and
//! over it in a quiet blue what the filter took away. Where the two meet is where the filter stands (owner, 29.12.: no line
//! drawn over it). While nothing sounds, the field itself stands open where the filter lets through.
//!
//! The needle is taken hold of anywhere: sideways the cut-off, up and down the resonance. Held still for half a second,
//! the window comes closer, and stays there as long as a hand turns something.

use eframe::egui::{
    Color32, ColorImage, Id, Mesh, Rect, Sense, Shape, Stroke, TextureHandle, TextureOptions,
    TextureWrapMode, Ui, pos2, vec2,
};
use honeydew_audio::filter as f;
use honeydew_audio::filter::view;
use honeydew_audio::wavetable_osc::{envelope_seconds, fall, rise};

use super::display as shown;
use crate::metrics::FontSize;
use crate::panels::build::*;
use crate::panels::{Ink, PanelState, flag};
use crate::song::ModuleInstance;
use crate::ui::widgets::envelope;
use crate::ui::widgets::gear::{self, Key};
use crate::ui::widgets::pick;
use crate::ui::widgets::picture::Picture;
use crate::ui::{Touch, UiCtx, touches};

/// Which row of knobs is shown: a type's own ([`NAMES`]), or behind them the envelope's (screen only).
const ROW: &str = "filter row";
/// The page: 0 FILTER, 1 ENVELOPE (screen only).
const PAGE: &str = "filter page";
/// What the ENVELOPE page has: 0 the envelope, 1 GROWL and KEY (screen only).
const PART: &str = "filter part";
const RATE: f32 = 48_000.0;
const GAP: f32 = 0.1;

/// The names the type's own knob goes by.
const NAMES: [&str; 9] = [
    "SKEW", "WIDTH", "GAIN", "DAMP", "SPREAD", "VOWEL", "STRETCH", "MORPH", "MIX",
];
/// The rows behind them: the envelope's knobs, and what else moves the cut-off with a key.
const ENVELOPE_ROW: usize = NAMES.len();
const GROWL_ROW: usize = NAMES.len() + 1;

fn type_now(p: &[f32]) -> usize {
    f::kind_of(p)
}

/// The params as the audio has them.
fn all(p: &[f32]) -> [f32; f::PARAMS] {
    std::array::from_fn(|i| p.get(i).copied().unwrap_or(f::DEFAULTS[i]))
}

fn row_of(base: u32, of: &[(&'static str, usize)]) -> Part {
    hstack((0u32..).zip(of).map(|(k, &(label, p))| {
        let part = knob(base + k, label)
            .label_ink(Ink::TextMuted)
            .font(FontSize::Pt8)
            .ink(Ink::Channel)
            .value_text()
            .margins(0.05, 0.05, 0.0, 0.05)
            .p(p);
        match label {
            "GAIN" => part.value_fn(|v| format!("{:+.1} dB", 48.0 * v - 24.0)),
            "HOLD" => part.value_fn(|v| match v > 0.0 {
                true => format!("{:.0} ms", 1000.0 * envelope_seconds(v)),
                false => "OFF".to_owned(),
            }),
            "MORPH" => part.value_fn(|v| {
                let word = match (20.0 * v).round() as i32 {
                    0 => "LOW",
                    1..=9 => "LOW > BAND",
                    10 => "BAND",
                    11..=19 => "BAND > HIGH",
                    _ => "HIGH",
                };
                word.to_owned()
            }),
            "VOWEL" => part.value_fn(|v| {
                let names = f::options(f::VOWEL);
                names[(v * (names.len() - 1) as f32).round() as usize].to_owned()
            }),
            _ => part,
        }
    }))
}

pub(in crate::panels) fn panel() -> Panel {
    let own = NAMES.iter().enumerate().map(|(k, name)| {
        let row = [
            ("CUTOFF", f::CUTOFF),
            (if *name == "MIX" { "PINCH" } else { "RESO" }, f::RESO),
            (*name, f::SHAPE),
            ("DRIVE", f::DRIVE),
            ("STEREO", f::STEREO),
            ("LEVEL", f::LEVEL),
        ];
        layer([row_of(100 + 10 * k as u32, &row)]).show(Show::Flag(ROW, k))
    });
    let env = [
        ("AMOUNT", f::ENV_AMOUNT),
        ("ATTACK", f::ATTACK),
        ("HOLD", f::HOLD),
        ("DECAY", f::DECAY),
        ("SUSTAIN", f::SUSTAIN),
        ("RELEASE", f::RELEASE),
    ];
    let env = layer([row_of(200, &env)]).show(Show::Flag(ROW, ENVELOPE_ROW));
    let growl = [
        ("GROWL", f::GROWL),
        ("PITCH", f::GROWL_PITCH),
        ("KEY", f::KEY),
    ];
    let growl = layer([row_of(220, &growl)]).show(Show::Flag(ROW, GROWL_ROW));
    let row = |id, draw: Draw, h: f32| {
        display(id)
            .draw(draw)
            .h(Size::U(h))
            .margins(0.0, 0.0, GAP, 0.0)
    };
    Panel::new(vstack([vstack([
        display(2)
            .draw(window)
            .h(Size::Flex(1.0))
            .margins(0.0, 0.0, GAP, 0.0),
        row(1, upper, 1.5),
        layer(own.chain([env, growl]))
            .h(Size::U(3.45))
            .margins(0.0, 0.0, GAP, 0.0),
        display(3).draw(lower).h(Size::U(1.45)),
    ])
    .margins(0.08, 0.12, -0.32, 0.12)]))
}

/// A setting's shape for a small picture, over the whole range.
fn shape(p: &[f32; f::PARAMS]) -> Picture {
    const POINTS: usize = 160;
    let setup = f::Setup::new(p, 0.0, RATE);
    // Of a type whose teeth stand closer than the points, the highest between two.
    let at = |i: f32| setup.shown(20.0 * 1000.0_f32.powf(i / (POINTS - 1) as f32));
    let points = (0..POINTS)
        .map(|i| {
            let top = (0..4).map(|k| at(i as f32 + 0.25 * k as f32));
            (top.fold(-200.0, f32::max) + 36.0) / 56.0
        })
        .map(|v| v.clamp(0.0, 1.0));
    Picture::Form(points.collect())
}

/// How the list shows a type: in the character that is chosen, clearly set.
fn typical(kind: usize, character: f32) -> Picture {
    let mut p = f::DEFAULTS;
    f::set_kind(&mut p, kind);
    (p[f::CHARACTER], p[f::CUTOFF]) = (character, 0.55);
    p[f::RESO] = if kind == f::COMB || kind == f::PHASER {
        0.75
    } else {
        0.45
    };
    p[f::SHAPE] = f::shape_rest(kind);
    p[f::OPTION] = first_option(kind);
    if kind == f::COMB {
        p[f::CUTOFF] = 0.42;
    }
    shape(&p)
}

/// The key a type starts with.
fn first_option(kind: usize) -> f32 {
    match kind {
        f::LOW_PASS | f::BAND_PASS | f::HIGH_PASS | f::NOTCH | f::PHASER | f::MORPH | f::DROPS => {
            0.5
        }
        _ => 0.0,
    }
}

const TYPES: [&str; 12] = [
    "LOW PASS",
    "BAND PASS",
    "HIGH PASS",
    "NOTCH",
    "BELL",
    "TILT",
    "COMB",
    "PHASER",
    "VOWEL",
    "RESONATOR",
    "MORPH",
    "DROPS",
];
const CHARACTERS: [&str; 5] = ["CLEAN", "WARM", "LADDER", "ACID", "SCREAM"];

fn upper(
    ui: &mut Ui,
    cx: &UiCtx,
    id: Id,
    rect: Rect,
    module: &mut ModuleInstance,
    st: &mut PanelState,
    ink: Color32,
) -> Vec<usize> {
    let mut changed = Vec::new();
    let gap = cx.m.u(GAP);
    let (left, right) = rect.split_left_right_at_x(rect.left() + 0.4 * rect.width());
    let (mid, right) = right.split_left_right_at_x(right.left() + 0.44 * right.width());
    let p = all(&module.params);
    let kind = type_now(&p);
    // As it sounds: the picture goes along with what moves the cut-off (owner, 30.12.).
    let now = kept_shape(ui, id, module, st);
    let of = |k: usize| typical(k, p[f::CHARACTER]);
    let field = (id.with("type"), left.with_max_x(left.right() - gap));
    let pictures = pick::Pictures {
        now: &now,
        of: &of,
        says: &|_| "",
    };
    if let Some(k) = pick::pick_pictured(ui, cx, field, "TYPE", &TYPES, kind, ink, Some(pictures)) {
        f::set_kind(&mut module.params, k);
        // Its own knob and keys mean something else now.
        module.params[f::SHAPE] = f::shape_rest(k);
        module.params[f::OPTION] = first_option(k);
        changed.extend([f::TYPE, f::MORE, f::SHAPE, f::OPTION]);
    }
    let character = f::character_of(p[f::CHARACTER]);
    let field = (id.with("character"), mid.with_max_x(mid.right() - gap));
    if let Some(k) = pick::pick(ui, cx, field, "CHARACTER", &CHARACTERS, character, ink) {
        module.params[f::CHARACTER] = k as f32 / (CHARACTERS.len() - 1) as f32;
        changed.push(f::CHARACTER);
    }
    let page = st.flags.get(PAGE).copied().unwrap_or(0);
    let on = |k: usize| (page == k).then_some(ink);
    let keys = [Key::new("FILTER", on(0)), Key::new("ENVELOPE", on(1))];
    if let Some(k) = gear::rail(ui, cx, id.with("page"), right, &keys).tapped {
        st.flags.insert(PAGE, k);
        crate::haptics::fine(ui.ctx());
    }
    changed
}

/// [`shape`] of what is set, worked out again only when something is.
fn kept_shape(ui: &Ui, id: Id, module: &ModuleInstance, st: &PanelState) -> Picture {
    let mut p = all(&super::wavetable_osc::live_params(ui, module, st));
    let octaves = crate::panels::live_analysis_fast(ui, module.instance_id)
        .and_then(|slab| view::heard(&slab))
        .map_or(0.0, |h| h.octaves);
    // In steps no eye tells apart at this size, so that it is not worked out with every frame.
    let cutoff = p[f::CUTOFF] + octaves * 2.0_f32.ln() / 1000.0_f32.ln();
    p[f::CUTOFF] = (cutoff.clamp(0.0, 1.0) * 128.0).round() / 128.0;
    let p = &p;
    type Kept = ([f32; f::PARAMS], Picture);
    let id = id.with("shape");
    if let Some((_, kept)) = ui.data(|d| d.get_temp::<Kept>(id)).filter(|k| k.0 == *p) {
        return kept;
    }
    let new = shape(p);
    ui.data_mut(|d| d.insert_temp(id, (*p, new.clone())));
    new
}

fn lower(
    ui: &mut Ui,
    cx: &UiCtx,
    id: Id,
    rect: Rect,
    module: &mut ModuleInstance,
    st: &mut PanelState,
    ink: Color32,
) -> Vec<usize> {
    if st.flags.get(PAGE) == Some(&1) {
        let part = st.flags.get(PART).copied().unwrap_or(0);
        let on = |k: usize| (part == k).then_some(ink);
        let keys = [Key::new("ENVELOPE", on(0)), Key::new("GROWL", on(1))];
        if let Some(k) = gear::rail(ui, cx, id.with("part"), rect, &keys).tapped {
            st.flags.insert(PART, k);
            crate::haptics::fine(ui.ctx());
        }
        return Vec::new();
    }
    let kind = type_now(&module.params);
    let words = f::options(kind);
    // VOWEL's keys are places of its knob; the others' are the module's own param.
    let (param, now) = match kind {
        f::VOWEL => (f::SHAPE, module.params[f::SHAPE] * (words.len() - 1) as f32),
        _ => (
            f::OPTION,
            f::option_of(module.params[f::OPTION]).min(words.len() - 1) as f32,
        ),
    };
    let on = |k: usize| ((now - k as f32).abs() < 0.02).then_some(ink);
    let keys: Vec<Key> = (words.iter().enumerate())
        .map(|(k, word)| Key::new(word, on(k)))
        .collect();
    let Some(k) = gear::rail(ui, cx, id, rect, &keys).tapped else {
        return Vec::new();
    };
    crate::haptics::fine(ui.ctx());
    module.params[param] = match kind {
        f::VOWEL => k as f32 / (words.len() - 1) as f32,
        _ => 0.5 * k as f32,
    };
    vec![param]
}

/// The ENVELOPE page's window.
fn envelope_window(
    ui: &mut Ui,
    cx: &UiCtx,
    id: Id,
    rect: Rect,
    module: &mut ModuleInstance,
    ink: Color32,
) -> Vec<usize> {
    const PLACES: [usize; 8] = [
        f::ATTACK,
        f::HOLD,
        f::DECAY,
        f::SUSTAIN,
        f::RELEASE,
        f::BENDS[0],
        f::BENDS[1],
        f::BENDS[2],
    ];
    view::look();
    let now = crate::panels::live_analysis_fast(ui, module.instance_id)
        .and_then(|slab| view::heard(&slab))
        .and_then(|h| h.place);
    let p = all(&module.params);
    let mut v = PLACES.map(|k| p[k]);
    gear::glass(ui.painter(), cx, rect, cx.m.u(0.24));
    let curve = p[f::CURVE];
    let look = envelope::Look {
        secs: &stage_seconds,
        way: &|stage, bend, t| match stage {
            0 => rise(t, (curve + bend - 0.5).clamp(0.0, 1.0)),
            1 => 1.0 - fall((-4.6 * t).exp(), (0.5 - curve + bend).clamp(0.0, 1.0)),
            _ => 1.0 - fall(1.0 - t, (0.5 - curve + bend).clamp(0.0, 1.0)),
        },
        // It moves the cut-off down with AMOUNT below its middle, and its line hangs then.
        reach: if p[f::ENV_AMOUNT] < 0.5 {
            (1.0, 0.0)
        } else {
            (0.0, 1.0)
        },
        ink,
        release: true,
        now,
    };
    let moved = envelope::edit(ui, cx, (id.with("envelope"), rect), &mut v, &look);
    (moved.into_iter())
        .map(|k| {
            module.params[PLACES[k]] = v[k];
            PLACES[k]
        })
        .collect()
}

/// How long a stage of an envelope takes whose knobs go from 1 ms to 5 s; a hold at 0 is none.
pub(super) fn stage_seconds(stage: usize, v: f32) -> f32 {
    match stage == envelope::HOLD && v <= 0.0 {
        true => 0.0,
        false => envelope_seconds(v),
    }
}

/// The lamps across and up, on a phone; on another screen as many as fit whole pixels.
const ACROSS: f32 = 168.0;
const UP: f32 = 36.0;
/// The window's scale in dB.
const TOP: f32 = 20.0;
const BOTTOM: f32 = -42.0;
/// How close the window comes: a little under half of its ten octaves, near enough to aim and wide enough to know where one
/// is (owner, 29.12.: a seventh was far too close).
const CLOSE: f32 = 0.45;
/// How long the needle is held still before the window comes closer (s), so that a plain turn never does it (owner, 30.12.).
const STILL: f64 = 0.5;
/// How far a finger may tremble in that time, in U, and how near it has to come down to the needle.
const TREMBLE: f32 = 0.12;
const NEAR: f32 = 1.4;
/// How long after a hand's last move the window goes back (s).
const STAY: f64 = 1.0;

/// The window's memory.
#[derive(Clone, Copy, Default)]
struct Eye {
    /// How close it is, 0 … 1, and what lies in its middle (a place of the CUTOFF knob).
    near: f32,
    middle: f32,
    /// The needle is held and has not moved since then, and the last time a hand moved something while it was close.
    held: Option<f64>,
    moved: f64,
    /// How far the finger went since then (points).
    strayed: f32,
    /// The knobs as last seen.
    seen: [f32; f::PARAMS],
}

impl Eye {
    /// The places the window shows from and to.
    fn span(&self) -> (f32, f32) {
        let ease = self.near * self.near * (3.0 - 2.0 * self.near);
        let wide = 1.0 - ease * (1.0 - CLOSE);
        let from = (self.middle - 0.5 * wide).clamp(0.0, 1.0 - wide);
        (from, from + wide)
    }
}

fn window(
    ui: &mut Ui,
    cx: &UiCtx,
    id: Id,
    rect: Rect,
    module: &mut ModuleInstance,
    st: &mut PanelState,
    ink: Color32,
) -> Vec<usize> {
    let kind = type_now(&module.params);
    let own = NAMES.iter().position(|n| *n == f::shape_name(kind));
    let page = st.flags.get(PAGE).copied().unwrap_or(0);
    let part = st.flags.get(PART).copied().unwrap_or(0);
    let row = match (page, part) {
        (1, 0) => ENVELOPE_ROW,
        (1, _) => GROWL_ROW,
        _ => own.unwrap_or(0),
    };
    st.flags.insert(ROW, row);
    if row == ENVELOPE_ROW {
        return envelope_window(ui, cx, id, rect, module, ink);
    }

    let mut changed = Vec::new();
    let eye_id = id.with("eye");
    let now = ui.input(|i| i.time);
    let mut eye: Eye = ui.data(|d| d.get_temp(eye_id)).unwrap_or(Eye {
        seen: all(&module.params),
        ..Default::default()
    });
    ui.interact(rect, id, Sense::click_and_drag());
    let (from, to) = eye.span();
    for touch in touches(ui, id) {
        match touch {
            Touch::Press(at) => {
                let field = shown::field(cx, rect);
                let place = (module.params[f::CUTOFF] - from) / (to - from);
                let needle = field.left() + field.width() * place;
                eye.held = ((at.x - needle).abs() < cx.m.u(NEAR)).then_some(now);
                eye.strayed = 0.0;
                if eye.near == 0.0 {
                    eye.middle = module.params[f::CUTOFF];
                }
                crate::haptics::play(ui.ctx(), crate::haptics::Kind::DragStart);
            }
            Touch::Drag(_, by) => {
                let across = by.x / rect.width() * (to - from);
                let cutoff = (module.params[f::CUTOFF] + across).clamp(0.0, 1.0);
                let reso = (module.params[f::RESO] - 0.6 * by.y / rect.height()).clamp(0.0, 1.0);
                (module.params[f::CUTOFF], module.params[f::RESO]) = (cutoff, reso);
                changed.extend([f::CUTOFF, f::RESO]);
                eye.strayed += by.length();
                if eye.near == 0.0 && eye.strayed > cx.m.u(TREMBLE) {
                    // It moves: the wait begins again.
                    eye.held = eye.held.map(|_| now);
                    (eye.strayed, eye.middle) = (0.0, cutoff);
                }
            }
            Touch::Release { double, .. } => {
                eye.held = None;
                if double {
                    module.params[f::CUTOFF] = f::DEFAULTS[f::CUTOFF];
                    module.params[f::RESO] = f::DEFAULTS[f::RESO];
                    changed.extend([f::CUTOFF, f::RESO]);
                }
            }
        }
    }
    if ui.input(crate::ui::focus_lost) || !ui.input(|i| i.pointer.any_down() || i.any_touches()) {
        eye.held = None;
    }
    let p = all(&module.params);
    if p != eye.seen {
        eye.seen = p;
        eye.moved = now;
    }
    let held = eye.held.is_some_and(|t| now - t >= STILL);
    let close = held || eye.near > 0.0 && (now - eye.moved < STAY || eye.held.is_some());
    let step = ui.input(|i| i.stable_dt).min(0.05) / if close { 0.22 } else { 0.35 };
    eye.near = (eye.near + if close { step } else { -step }).clamp(0.0, 1.0);
    // It goes along before the needle reaches its edge.
    let reach = 0.32 * CLOSE;
    eye.middle = eye.middle.clamp(p[f::CUTOFF] - reach, p[f::CUTOFF] + reach);
    if held && eye.near < 1.0 || eye.near > 0.0 && (eye.near < 1.0 || !close) {
        ui.ctx().request_repaint();
    } else if let (Some(since), true) = (eye.held, eye.near == 0.0) {
        let left = (since + STILL - now).max(0.0);
        ui.ctx()
            .request_repaint_after(std::time::Duration::from_secs_f64(left + 0.01));
    } else if eye.near > 0.0 {
        let left = (eye.moved + STAY - now).max(0.0);
        ui.ctx()
            .request_repaint_after(std::time::Duration::from_secs_f64(left + 0.01));
    }
    ui.data_mut(|d| d.insert_temp(eye_id, eye));

    view::look();
    let heard = crate::panels::live_analysis_fast(ui, module.instance_id)
        .and_then(|slab| view::heard(&slab));
    let (hole, groove) = shown::display(ui, cx, rect);
    let field = shown::field(cx, hole);
    let moved = heard.as_ref().map_or(0.0, |h| h.octaves);
    // Off, it has no sound of its own: the window shows how it is set.
    let heard = heard.filter(|_| p[0] >= 0.5);
    let sounding = all(&super::wavetable_osc::live_params(ui, module, st));
    let field = lamps(
        ui,
        cx,
        field,
        id,
        eye.span(),
        &sounding,
        heard.as_ref(),
        ink,
    );
    scale(ui, cx, groove, field, eye.span());
    let c4 = st.flags.get(flag::OCTAVE_OFFSET) == Some(&1);
    let key = 69.0 + 12.0 * (f::cutoff_hz(p[f::CUTOFF]) / 440.0).log2();
    let note = crate::ui::keyboard::key_name(key.round().clamp(0.0, 127.0) as u8, true, c4);
    needle(
        ui,
        cx,
        (hole, groove),
        field,
        eye.span(),
        &p,
        (moved, &note),
        ink,
    );
    changed
}

/// The lamps' holes: one tile, dark but where its lamp shines through.
fn mask(ui: &Ui, cx: &UiCtx, (w, h): (usize, usize)) -> TextureHandle {
    let dark = gear::shade(cx, -0.8);
    let id = Id::new(("filter lamps", w, h, dark));
    if let Some(kept) = ui.data(|d| d.get_temp::<TextureHandle>(id)) {
        return kept;
    }
    // Side to side a pixel of dark, its corners off.
    let (left, low) = (w / 6 + usize::from(w >= 4), h / 6 + usize::from(h >= 4));
    let pixels = (0..w * h).map(|i| {
        let (x, y) = (i % w, i / w);
        let rim = x < left || y < low;
        let ends = |v: usize, from: usize, to: usize| v == from || v + 1 == to;
        let corner = w >= 5 && h >= 5 && ends(x, left, w) && ends(y, low, h);
        match (rim, corner) {
            (true, _) => dark,
            (_, true) => dark.gamma_multiply(0.55),
            _ => Color32::TRANSPARENT,
        }
    });
    let image = ColorImage::new([w, h], pixels.collect());
    let look = TextureOptions {
        wrap_mode: TextureWrapMode::Repeat,
        ..TextureOptions::NEAREST
    };
    let tile = ui.ctx().load_texture("filter lamps", image, look);
    ui.data_mut(|d| d.insert_temp(id, tile.clone()));
    tile
}

/// How long the lamps take from one picture to the next (s).
const FADE: f64 = 0.35;

/// What the lamps showed: which filter it was, how high its form stood in each column, and since when it is another one.
#[derive(Clone, Default)]
struct Glow {
    of: [f32; 3],
    form: Vec<f32>,
    before: Vec<f32>,
    turned: f64,
    /// How far the form's lamps are lit: 1 in silence, 0 while something sounds.
    lit: f32,
    fresh: bool,
}

/// Paints the field and says where its lamps stand.
#[expect(clippy::too_many_arguments)]
fn lamps(
    ui: &Ui,
    cx: &UiCtx,
    room: Rect,
    id: Id,
    (from, to): (f32, f32),
    p: &[f32; f::PARAMS],
    heard: Option<&view::Heard>,
    ink: Color32,
) -> Rect {
    let ppp = ui.ctx().pixels_per_point();
    let size = |length: f32, count: f32| ((length * ppp / count).round() as usize).max(2);
    let (w, h) = (size(room.width(), ACROSS), size(room.height(), UP));
    let (across, up) = (
        (room.width() * ppp / w as f32).floor() as usize,
        (room.height() * ppp / h as f32).floor() as usize,
    );
    let whole = vec2((across * w) as f32, (up * h) as f32) / ppp;
    let px = |v: f32| (v * ppp).round() / ppp;
    let min = room.center() - 0.5 * whole;
    let field = Rect::from_min_size(pos2(px(min.x), px(min.y)), whole);
    let painter = ui.painter();

    // The filter as it stands now, with the envelope's and the key's way.
    let octaves = heard.map_or(0.0, |h| h.octaves);
    let setup = f::Setup::new(p, octaves, RATE);
    let hz = |i: f32| 20.0 * 1000.0_f32.powf(from + (to - from) * i / across as f32);
    let level = |db: f32| ((db - BOTTOM) / (TOP - BOTTOM)).clamp(0.0, 1.2) * up as f32;
    let sounds = shown::sounding(heard);

    let glass = gear::shade(cx, -0.42);
    let off = gear::mix(gear::shade(cx, -0.7), Color32::WHITE, 0.03);
    let open = gear::mix(glass, ink, 0.24);
    let cut = gear::mix(glass, Color32::from_rgb(74, 92, 112), 0.62);
    let body = gear::mix(ink, glass, 0.1);
    let tip = gear::mix(ink, Color32::WHITE, 0.5);
    // From one picture to the next the lamps go down and come up by themselves, each at its place (owner, 30.12.).
    let glow_id = id.with("glow");
    let now = ui.input(|i| i.time);
    let mut glow: Glow = ui
        .data(|d| d.get_temp::<std::sync::Arc<Glow>>(glow_id))
        .map_or_else(Glow::default, |g| (*g).clone());
    let silent = f32::from(sounds.is_none());
    let step = ui.input(|i| i.stable_dt).min(0.05) / FADE as f32;
    glow.lit = match glow.fresh {
        true => glow.lit + (silent - glow.lit).clamp(-step, step),
        false => silent,
    };
    let form: Vec<f32> = match glow.lit > 0.0 {
        true => (0..across)
            .map(|x| {
                let (a, b) = (hz(x as f32), hz(x as f32 + 1.0));
                let top = (0..=6).map(|k| setup.shown(a * (b / a).powf(k as f32 / 6.0)));
                let sum: f32 = top.map(&level).sum();
                (sum / 7.0).min(up as f32)
            })
            .collect(),
        false => Vec::new(),
    };
    let of = [f::kind_of(p) as f32, p[f::CHARACTER], p[f::OPTION]];
    if glow.of != of {
        if glow.fresh {
            (glow.before, glow.turned) = (std::mem::take(&mut glow.form), now);
        }
        glow.of = of;
    }
    let old = 1.0 - ((now - glow.turned) / FADE).clamp(0.0, 1.0) as f32;
    let old = if glow.before.len() == form.len() {
        old
    } else {
        0.0
    };
    if old > 0.0 || glow.lit != silent {
        ui.ctx().request_repaint();
    }
    let (lit, before) = (glow.lit, std::mem::take(&mut glow.before));
    let mut mesh = Mesh::default();
    let (lamp_w, lamp_h) = (w as f32 / ppp, h as f32 / ppp);
    let mut run = |x: usize, low: usize, high: usize, c: Color32| {
        if high > low {
            let left = field.left() + x as f32 * lamp_w;
            let y = |r: usize| field.bottom() - r as f32 * lamp_h;
            let r = Rect::from_min_max(pos2(left, y(high)), pos2(left + lamp_w, y(low)));
            mesh.add_colored_rect(r, c);
        }
    };
    for x in 0..across {
        run(x, 0, up, off);
        // A column stands as high as `v`: whole lamps, and the one on top as bright as it is filled.
        let mut stand = |v: f32, c: Color32, under: Color32| {
            let full = (v as usize).min(up);
            run(x, 0, full, c);
            if full < up {
                run(x, full, full + 1, gear::mix(under, c, v.fract()));
            }
            full
        };
        let (a, b) = (hz(x as f32), hz(x as f32 + 1.0));
        if let Some(&v) = form.get(x) {
            // What only the old form lit goes down, what only the new one lights comes up, the rest stays.
            let was = before.get(x).copied().filter(|_| old > 0.0).unwrap_or(v);
            let part = if v > was { 1.0 - old } else { old };
            stand(v.max(was), gear::mix(off, open, lit * part), off);
            stand(v.min(was), gear::mix(off, open, lit), off);
        }
        let Some(sound) = sounds else { continue };
        let [came, goes] = shown::loudness(sound, a, b).map(&level);
        if came > goes {
            stand(came, cut, off);
        }
        let under = if came > goes + 1.0 { cut } else { off };
        let full = stand(goes, body, under);
        // The upper lamps go over into light.
        for k in 0..5.min(full) {
            let t = (1.0 - k as f32 / 5.0).powf(1.4) * 0.9;
            run(x, full - k - 1, full - k, gear::mix(body, tip, t));
        }
    }
    if old > 0.0 {
        glow.before = before;
    }
    (glow.form, glow.fresh) = (form, true);
    ui.data_mut(|d| d.insert_temp(glow_id, std::sync::Arc::new(glow)));
    painter.add(Shape::mesh(mesh));
    let uv = Rect::from_min_max(pos2(0.0, 0.0), pos2(across as f32, up as f32));
    painter.image(mask(ui, cx, (w, h)).id(), field, uv, Color32::WHITE);
    field
}

/// The pitches in the groove under the field.
fn scale(ui: &Ui, cx: &UiCtx, groove: Rect, field: Rect, (from, to): (f32, f32)) {
    let m = cx.m;
    // The closer, the more of them.
    let near = to - from < 0.5;
    let marks: &[(f32, &str)] = if near {
        &[
            (50.0, "50"),
            (100.0, "100"),
            (200.0, "200"),
            (400.0, "400"),
            (700.0, "700"),
            (1000.0, "1K"),
            (2000.0, "2K"),
            (4000.0, "4K"),
            (7000.0, "7K"),
            (10_000.0, "10K"),
            (15_000.0, "15K"),
        ]
    } else {
        &shown::MARKS
    };
    for (hz, word) in marks {
        let x = field.left()
            + field.width() * ((hz / 20.0).ln() / 1000.0_f32.ln() - from) / (to - from);
        let half = m.u(0.6);
        if x - half > groove.left() && x + half < groove.right() {
            shown::mark(ui, cx, x, groove, word, Color32::from_white_alpha(170));
        }
    }
}

/// The needle where CUTOFF is set, its cap at the window's top and its point in the groove; there a small light where
/// envelope and keys have it now, and beside the cap what it says.
#[expect(clippy::too_many_arguments)]
fn needle(
    ui: &Ui,
    cx: &UiCtx,
    (hole, groove): (Rect, Rect),
    field: Rect,
    (from, to): (f32, f32),
    p: &[f32; f::PARAMS],
    (moved, note): (f32, &str),
    ink: Color32,
) {
    let m = cx.m;
    let painter = ui.painter();
    let place = |v: f32| field.left() + field.width() * (v - from) / (to - from);
    if moved.abs() > 0.01 {
        let to = p[f::CUTOFF] + moved * 2.0_f32.ln() / 1000.0_f32.ln();
        let x = place(to.clamp(0.0, 1.0));
        if groove.x_range().contains(x) {
            let at = pos2(x, groove.top() + m.u(0.07));
            let light = Rect::from_center_size(at, vec2(m.u(0.34), m.u(0.08)));
            painter.rect_filled(light, m.u(0.04), gear::mix(ink, Color32::WHITE, 0.35));
        }
    }
    let x = place(p[f::CUTOFF]);
    let foot = groove.top() + m.u(0.13);
    let half = 0.4 * m.t();
    let wire = Rect::from_x_y_ranges(x - half..=x + half, hole.top() + m.u(0.3)..=foot - m.u(0.1));
    let shadow = wire.translate(vec2(0.5 * m.t(), 0.0));
    painter.rect_filled(shadow, 0.0, Color32::from_black_alpha(110));
    let steel = gear::mix(gear::shade(cx, 0.1), Color32::WHITE, 0.55);
    painter.rect_filled(wire, 0.0, steel);
    let (w, up) = (m.u(0.12), foot - m.u(0.24));
    painter.add(Shape::convex_polygon(
        vec![pos2(x - w, up), pos2(x + w, up), pos2(x, foot)],
        ink,
        Stroke::NONE,
    ));
    let cap = Rect::from_center_size(pos2(x, hole.top() + m.u(0.34)), vec2(m.u(0.28), m.u(0.62)));
    gear::cap(painter, cx, cap);
    let line = Rect::from_center_size(cap.center(), vec2(m.u(0.06), m.u(0.34)));
    painter.rect_filled(line, 1.0, ink);
    let hz = match f::cutoff_hz(p[f::CUTOFF]) {
        v if v < 1000.0 => format!("{v:.0} HZ"),
        v => format!("{:.2} KHZ", v / 1000.0),
    };
    let word = match f::kind_of(p) {
        f::BELL | f::TILT => format!("{hz}   {note}   {:+.1} DB", 48.0 * p[f::SHAPE] - 24.0),
        _ => format!("{hz}   {note}"),
    };
    shown::word(ui, cx, x, hole, &word, false, ink);
}

#[cfg(test)]
mod tests {
    use eframe::egui::{Event, PointerButton, Pos2, Rect, pos2, vec2};

    use super::*;
    use crate::panels::tests::Rig;

    fn button(pos: Pos2, pressed: bool) -> Event {
        Event::PointerButton {
            pos,
            button: PointerButton::Primary,
            pressed,
            modifiers: Default::default(),
        }
    }

    /// The window comes closer only while the needle itself is held still for half a second; the nearer scale has a 700.
    #[test]
    fn only_a_needle_held_still_brings_the_window_closer() {
        let rect = Rect::from_min_size(pos2(10.0, 10.0), vec2(600.0, 500.0));
        let mut rig = Rig::new(f::FILTER, panel(), rect);
        rig.module.params[f::CUTOFF] = 0.5;
        rig.frame(vec![]);
        let window = rig.rect_of(2);
        let near = |rig: &Rig| rig.texts().iter().any(|(t, _)| t == "700");
        let mut at = pos2(window.center().x, window.center().y);
        let wait = |rig: &mut Rig, frames: usize| {
            for _ in 0..frames {
                rig.frame(vec![]);
            }
            near(rig)
        };
        // Always on the move.
        rig.frame(vec![Event::PointerMoved(at)]);
        rig.frame(vec![button(at, true)]);
        for k in 0..90 {
            at.x += if k % 20 < 10 { 6.0 } else { -6.0 };
            rig.frame(vec![Event::PointerMoved(at)]);
            assert!(!near(&rig), "frame {k}");
        }
        // It rests, and half a second later the window comes.
        assert!(!wait(&mut rig, 24));
        assert!(wait(&mut rig, 30));
        rig.frame(vec![button(at, false)]);
        assert!(!wait(&mut rig, 120));
        // Held far from the needle.
        let far = pos2(window.left() + 20.0, at.y);
        rig.frame(vec![Event::PointerMoved(far)]);
        rig.frame(vec![button(far, true)]);
        assert!(!wait(&mut rig, 60));
    }
}
