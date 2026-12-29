//! FILTER's panel (type 1019), one block high: the window, a row of what it is (TYPE and CHARACTER) and which page is
//! open, six knobs, and the type's own keys. All of it stays at its place; a type changes one knob's name and the keys.
//!
//! The window is a field of small lamps, 168 by 36: the sound that goes out in the track's colour, its tips bright, and
//! over it in a quiet blue what the filter took away. Where the two meet is where the filter stands (owner, 29.12.: no line
//! drawn over it). While nothing sounds, the field itself stands open where the filter lets through.
//!
//! The needle is taken hold of anywhere: sideways the cut-off, up and down the resonance. Held, the window comes closer,
//! and stays there as long as a hand turns something.

use std::sync::Arc;

use eframe::egui::{
    Align2, Color32, ColorImage, Id, Mesh, Rect, Sense, TextureHandle, TextureOptions,
    TextureWrapMode, Ui, pos2, vec2,
};
use honeydew_audio::filter as f;
use honeydew_audio::filter::view;

use crate::metrics::FontSize;
use crate::panels::build::*;
use crate::panels::{Ink, PanelState, flag};
use crate::song::ModuleInstance;
use crate::ui::widgets::gear::{self, Key};
use crate::ui::widgets::pick;
use crate::ui::{Touch, UiCtx, touches};

/// Which row of knobs is shown: a type's own ([`NAMES`]), or behind them the envelope's (screen only).
const ROW: &str = "filter row";
/// The page: 0 FILTER, 1 ENVELOPE (screen only).
const PAGE: &str = "filter page";
const RATE: f32 = 48_000.0;
const GAP: f32 = 0.1;

/// The names the type's own knob goes by.
const NAMES: [&str; 7] = [
    "SKEW", "WIDTH", "GAIN", "DAMP", "SPREAD", "VOWEL", "STRETCH",
];

fn type_now(p: &[f32]) -> usize {
    f::type_of(p[f::TYPE])
}

/// The params as the audio has them.
fn all(p: &[f32]) -> [f32; f::PARAMS] {
    std::array::from_fn(|i| p.get(i).copied().unwrap_or(f::DEFAULTS[i]))
}

fn row_of(base: u32, of: [(&'static str, usize); 6]) -> Part {
    hstack((0u32..).zip(of).map(|(k, (label, p))| {
        let part = knob(base + k, label)
            .label_ink(Ink::TextMuted)
            .font(FontSize::Pt8)
            .ink(Ink::Channel)
            .value_text()
            .margins(0.05, 0.05, 0.0, 0.05)
            .p(p);
        match label {
            "GAIN" => part.value_fn(|v| format!("{:+.1} dB", 48.0 * v - 24.0)),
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
            ("RESO", f::RESO),
            (*name, f::SHAPE),
            ("DRIVE", f::DRIVE),
            ("STEREO", f::STEREO),
            ("LEVEL", f::LEVEL),
        ];
        layer([row_of(100 + 10 * k as u32, row)]).show(Show::Flag(ROW, k))
    });
    let env = [
        ("AMOUNT", f::ENV_AMOUNT),
        ("ATTACK", f::ATTACK),
        ("DECAY", f::DECAY),
        ("SUSTAIN", f::SUSTAIN),
        ("RELEASE", f::RELEASE),
        ("KEY", f::KEY),
    ];
    let env = layer([row_of(200, env)]).show(Show::Flag(ROW, NAMES.len()));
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
        layer(own.chain([env]))
            .h(Size::U(3.45))
            .margins(0.0, 0.0, GAP, 0.0),
        display(3).draw(lower).h(Size::U(1.45)),
    ])
    .margins(0.08, 0.12, -0.32, 0.12)]))
}

/// A setting's shape for a small picture, over the whole range.
fn shape(p: &[f32; f::PARAMS]) -> Arc<[f32]> {
    const POINTS: usize = 160;
    let setup = f::Setup::new(p, 0.0, RATE);
    // Of a type whose teeth stand closer than the points, the highest between two.
    let at = |i: f32| setup.db(20.0 * 1000.0_f32.powf(i / (POINTS - 1) as f32));
    (0..POINTS)
        .map(|i| {
            let top = (0..4).map(|k| at(i as f32 + 0.25 * k as f32));
            (top.fold(-200.0, f32::max) + 36.0) / 56.0
        })
        .map(|v| v.clamp(0.0, 1.0))
        .collect()
}

/// How the list shows a type: in the character that is chosen, clearly set.
fn typical(kind: usize, character: f32) -> Arc<[f32]> {
    let mut p = f::DEFAULTS;
    p[f::TYPE] = kind as f32 / (f::TYPES.len() - 1) as f32;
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
        f::LOW_PASS | f::BAND_PASS | f::HIGH_PASS | f::NOTCH | f::PHASER => 0.5,
        _ => 0.0,
    }
}

const TYPES: [&str; 10] = [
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
    let now = kept_shape(ui, id, &p);
    let of = |k: usize| typical(k, p[f::CHARACTER]);
    let field = (id.with("type"), left.with_max_x(left.right() - gap));
    let pictures = pick::Pictures { now: &now, of: &of };
    if let Some(k) = pick::pick_pictured(ui, cx, field, "TYPE", &TYPES, kind, ink, Some(pictures)) {
        module.params[f::TYPE] = k as f32 / (TYPES.len() - 1) as f32;
        // Its own knob and keys mean something else now.
        module.params[f::SHAPE] = f::shape_rest(k);
        module.params[f::OPTION] = first_option(k);
        changed.extend([f::TYPE, f::SHAPE, f::OPTION]);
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
fn kept_shape(ui: &Ui, id: Id, p: &[f32; f::PARAMS]) -> Arc<[f32]> {
    type Kept = ([f32; f::PARAMS], Arc<[f32]>);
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
    _: &mut PanelState,
    ink: Color32,
) -> Vec<usize> {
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

/// The lamps across and up, on a phone; on another screen as many as fit whole pixels.
const ACROSS: f32 = 168.0;
const UP: f32 = 36.0;
/// The window's scale in dB.
const TOP: f32 = 20.0;
const BOTTOM: f32 = -42.0;
/// How close the window comes: a ninth of its ten octaves.
const CLOSE: f32 = 1.0 / 7.0;
/// How long after a hand's last move the window goes back (s).
const STAY: f64 = 1.0;

/// The window's memory.
#[derive(Clone, Copy, Default)]
struct Eye {
    /// How close it is, 0 … 1, and what lies in its middle (a place of the CUTOFF knob).
    near: f32,
    middle: f32,
    /// A finger is down on it since then, and the last time a hand moved something while it was close.
    held: Option<f64>,
    moved: f64,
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
    let m = cx.m;
    let kind = type_now(&module.params);
    let own = NAMES.iter().position(|n| *n == f::shape_name(kind));
    let page = st.flags.get(PAGE).copied().unwrap_or(0);
    let row = if page == 1 {
        NAMES.len()
    } else {
        own.unwrap_or(0)
    };
    st.flags.insert(ROW, row);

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
            Touch::Press(_) => {
                eye.held = Some(now);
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
    let held = eye.held.is_some_and(|t| now - t > 0.18);
    let close = held || eye.near > 0.0 && (now - eye.moved < STAY || eye.held.is_some());
    let step = ui.input(|i| i.stable_dt).min(0.05) / if close { 0.22 } else { 0.35 };
    eye.near = (eye.near + if close { step } else { -step }).clamp(0.0, 1.0);
    // It goes along before the needle reaches its edge.
    let reach = 0.32 * CLOSE;
    eye.middle = eye.middle.clamp(p[f::CUTOFF] - reach, p[f::CUTOFF] + reach);
    if eye.held.is_some() || eye.near > 0.0 && (eye.near < 1.0 || !close) {
        ui.ctx().request_repaint();
    } else if eye.near > 0.0 {
        let left = (eye.moved + STAY - now).max(0.0);
        ui.ctx()
            .request_repaint_after(std::time::Duration::from_secs_f64(left + 0.01));
    }
    ui.data_mut(|d| d.insert_temp(eye_id, eye));

    view::look();
    let heard = crate::panels::live_analysis_fast(ui, module.instance_id)
        .and_then(|slab| view::heard(&slab));
    gear::glass(ui.painter(), cx, rect, m.u(0.24));
    let field = rect
        .shrink2(vec2(m.u(0.2), m.u(0.2)))
        .with_max_y(rect.bottom() - m.u(0.62));
    let moved = heard.as_ref().map_or(0.0, |h| h.octaves);
    let field = lamps(ui, cx, field, eye.span(), &p, heard.as_ref(), ink);
    scale(ui, cx, rect, field, eye.span());
    let c4 = st.flags.get(flag::OCTAVE_OFFSET) == Some(&1);
    let key = 69.0 + 12.0 * (f::cutoff_hz(p[f::CUTOFF]) / 440.0).log2();
    let note = crate::ui::keyboard::key_name(key.round().clamp(0.0, 127.0) as u8, true, c4);
    needle(ui, cx, rect, field, eye.span(), &p, (moved, &note), ink);
    changed
}

/// The lamps' holes: one tile, dark but where its lamp shines through.
fn mask(ui: &Ui, cx: &UiCtx, (w, h): (usize, usize)) -> TextureHandle {
    let dark = gear::shade(cx, -0.5);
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

/// Paints the field and says where its lamps stand.
fn lamps(
    ui: &Ui,
    cx: &UiCtx,
    room: Rect,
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
    // Three dB an octave up, as spectra are shown.
    let tilt = |hz: f32| 10.0 * (hz / 55.0).max(0.1).log10() + 6.0;
    let sounds = heard.filter(|h| h.levels.iter().any(|l| l[1].max(l[0]) > -72.0));
    let band = |hz: f32| (hz / 20.0).ln() / 1000.0_f32.ln() * view::BANDS as f32 - 0.5;

    let glass = gear::shade(cx, -0.42);
    let off = gear::mix(gear::shade(cx, -0.5), Color32::WHITE, 0.035);
    let open = gear::mix(glass, ink, 0.24);
    let cut = gear::mix(glass, Color32::from_rgb(74, 92, 112), 0.62);
    let body = gear::mix(ink, glass, 0.1);
    let tip = gear::mix(ink, Color32::WHITE, 0.5);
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
        let Some(sound) = sounds else {
            let top = (0..=6).map(|k| setup.db(a * (b / a).powf(k as f32 / 6.0)));
            let (n, sum) = top.fold((0.0, 0.0), |(n, sum), v| (n + 1.0, sum + level(v)));
            stand((sum / n).min(up as f32), open, off);
            continue;
        };
        let (lo, hi) = (band(a), band(b));
        let of = |side: usize| {
            let read = |i: f32| {
                let i = i.clamp(0.0, (view::BANDS - 1) as f32);
                let (k, t) = (i as usize, i.fract());
                let next = (k + 1).min(view::BANDS - 1);
                sound.levels[k][side] + t * (sound.levels[next][side] - sound.levels[k][side])
            };
            let inner = (lo.ceil() as i32..=hi.floor() as i32).map(|k| read(k as f32));
            let top = inner.fold(read(lo).max(read(0.5 * (lo + hi))), f32::max);
            level(top + tilt(a))
        };
        let (came, goes) = (of(0), of(1));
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
    painter.add(eframe::egui::Shape::mesh(mesh));
    let uv = Rect::from_min_max(pos2(0.0, 0.0), pos2(across as f32, up as f32));
    painter.image(mask(ui, cx, (w, h)).id(), field, uv, Color32::WHITE);
    field
}

/// The pitches under the field.
fn scale(ui: &Ui, cx: &UiCtx, rect: Rect, field: Rect, (from, to): (f32, f32)) {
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
        &[(100.0, "100"), (1000.0, "1K"), (10_000.0, "10K")]
    };
    for (hz, word) in marks {
        let x = field.left()
            + field.width() * ((hz / 20.0).ln() / 1000.0_f32.ln() - from) / (to - from);
        let half = m.u(0.6);
        if x - half > rect.left() && x + half < rect.right() {
            let at = pos2(x, 0.5 * (field.bottom() + rect.bottom()) - m.u(0.02));
            let room = Rect::from_center_size(at, vec2(2.0 * half, m.u(0.42)));
            gear::label(
                ui.painter(),
                cx,
                room,
                Align2::CENTER_CENTER,
                word,
                6,
                gear::ink(cx, 0.45),
            );
        }
    }
}

/// The needle where CUTOFF is set, a small light where envelope and keys have it now, and what it says.
#[expect(clippy::too_many_arguments)]
fn needle(
    ui: &Ui,
    cx: &UiCtx,
    rect: Rect,
    field: Rect,
    (from, to): (f32, f32),
    p: &[f32; f::PARAMS],
    (moved, note): (f32, &str),
    ink: Color32,
) {
    let m = cx.m;
    let place = |v: f32| field.left() + field.width() * (v - from) / (to - from);
    let hz = f::cutoff_hz(p[f::CUTOFF]);
    let painter = ui.painter().with_clip_rect(rect.shrink(m.u(0.05)));
    if moved.abs() > 0.01 {
        let to = p[f::CUTOFF] + moved * 2.0_f32.ln() / 1000.0_f32.ln();
        let x = place(to.clamp(0.0, 1.0));
        let at = Rect::from_center_size(
            pos2(x, field.bottom() + m.u(0.09)),
            vec2(m.u(0.3), m.u(0.09)),
        );
        painter.rect_filled(at, m.u(0.05), gear::mix(ink, Color32::WHITE, 0.35));
    }
    let x = place(p[f::CUTOFF]);
    let line = Rect::from_center_size(pos2(x, field.center().y), vec2(m.t(), field.height()));
    painter.rect_filled(line, 0.0, Color32::from_white_alpha(34));
    let cap = Rect::from_center_size(pos2(x, rect.top() + m.u(0.42)), vec2(m.u(0.26), m.u(0.62)));
    gear::cap(&painter, cx, cap);
    let hz = match hz {
        v if v < 1000.0 => format!("{v:.0} HZ"),
        v => format!("{:.2} KHZ", v / 1000.0),
    };
    let word = match f::type_of(p[f::TYPE]) {
        f::BELL | f::TILT => format!("{hz}   {note}   {:+.1} DB", 48.0 * p[f::SHAPE] - 24.0),
        _ => format!("{hz}   {note}"),
    };
    let head = Rect::from_min_max(
        rect.min + vec2(m.u(0.35), m.u(0.13)),
        pos2(rect.right() - m.u(0.35), rect.top() + m.u(0.73)),
    );
    // On a dark ground of its own: the lamps go up to here.
    let wide = gear::width(&painter, cx, &word, 8.0);
    // The needle's cap is never behind the words.
    let right = x + m.u(0.4) < head.right() - wide || x > head.right() + m.u(0.2);
    let (align, room) = if right {
        (Align2::RIGHT_CENTER, head)
    } else {
        (Align2::LEFT_CENTER, head)
    };
    let left = if right {
        room.right() - wide
    } else {
        room.left()
    };
    let ground = Rect::from_x_y_ranges(left - m.u(0.15)..=left + wide + m.u(0.15), room.y_range());
    painter.rect_filled(
        ground,
        m.u(0.12),
        gear::shade(cx, -0.5).gamma_multiply(0.72),
    );
    gear::label(&painter, cx, room, align, &word, 8, gear::ink(cx, 0.88));
}
