//! The Sampler panel (type 1018): one sound, large in a window ([`window`]) that shows what the hand turns, and under it how
//! it is played. The upper part is always there: the ways to play, the window, its keys and fields, and the five knobs of
//! the way that is chosen, with its three characters. The lower one holds SOUND (pitch, shaper, filter and envelope, as on
//! the Sting: small pictures that are the choice), SLICES (a pad for each slice, and what is set for it alone) or ZONES (a
//! map of the keys and how hard they are struck, with more sounds beside the first).
//!
//! What is set for a slice is no param: it lies in the module's `CSTM` with the markers
//! ([`crate::audio_engine::slicer_data`]), as the Slicer's, and [`slices::follow`] carries it to the knobs and back.

use eframe::egui::{Align2, Color32, Id, Rect, Sense, Stroke, Ui, pos2, vec2};
use honeydew_audio::sampler as s;

use super::sting::pictures::{self, Picture, curve};
use super::sting::{NO_MENU, Spec, names, scrub_row};
use crate::metrics::FontSize;
use crate::panels::build::*;
use crate::panels::{Ink, PanelState, flag};
use crate::song::ModuleInstance;
use crate::theme::Accent;
use crate::ui::widgets::gear::{self, Key};
use crate::ui::{Touch, UiCtx, touches};

pub(in crate::panels) mod slices;
mod turned;
mod window;
mod zones;

/// The rows of the card, in U.
const KEYS_H: f32 = 1.45;
const LINE_H: f32 = 1.4;
const OWN_H: f32 = 3.9;
const PICTURES_H: f32 = 2.6;
const KNOBS_H: f32 = 4.4;
const CELL_H: f32 = 1.95;
const GAP_H: f32 = 0.6;
const LOWER_H: f32 = KEYS_H + PICTURES_H + KNOBS_H + 2.0 * CELL_H;

/// The card's height in U: two blocks and a half, which a phone held upright shows whole.
pub const HEIGHT: f32 =
    2.0 * crate::panels::BLOCK + crate::panels::HALF_BLOCK + 2.0 * crate::panels::BLOCK_GAP;
/// Where the lower part starts, in U under the card's top: the rack's scroll rests there too.
pub const LOWER_TOP: f32 = HEIGHT - 0.5 - LOWER_H - 0.5 * GAP_H;

/// The picture that is chosen on the SOUND page (screen only).
const PICTURE: &str = "sampler picture";
/// LOAD was tapped: the rack opens the picker.
pub const LOAD: &str = "sampler load";
/// The window's id in the panel.
const WINDOW: u32 = 2;

fn knob_cell(id: u32, label: &'static str) -> Part {
    knob(id, label)
        .label_ink(Ink::TextMuted)
        .font(FontSize::Pt8)
        .ink(Ink::Channel)
        .value_text()
        .margins(0.05, 0.05, 0.0, 0.05)
}

fn cell(id: u32, label: &'static str) -> Part {
    h_slider(id, label).margins(0.1, 0.1, 0.1, 0.1)
}

fn knobs(base: u32, of: [(&'static str, usize); 5]) -> Part {
    hstack(
        (0u32..)
            .zip(of)
            .map(|(k, (label, param))| knob_cell(base + k, label).p(param)),
    )
}

fn picks(id: u32, draw: Draw) -> Part {
    display(id).draw(draw).margins(0.15, 0.15, 0.15, 0.15)
}

/// The five knobs each way to play has of its own.
fn own(mode: usize) -> [(&'static str, usize); 5] {
    match mode {
        s::REPITCH => [
            ("SPEED", s::SPEED),
            ("DRIVE", s::DRIVE),
            ("WOBBLE", s::WOBBLE),
            ("AGE", s::AGE),
            ("TONE", s::TONE),
        ],
        s::CYCLES => [
            ("POSITION", s::C_POSITION),
            ("SPEED", s::C_SPEED),
            ("WIDTH", s::C_WIDTH),
            ("WARP", s::C_WARP),
            ("ODD / EVEN", s::C_EVEN),
        ],
        s::SPECTRAL => [
            ("SPEED", s::X_SPEED),
            ("FORMANT", s::X_FORMANT),
            ("BEND", s::X_BEND),
            ("BLUR", s::X_BLUR),
            ("TO NOTE", s::X_NOTE),
        ],
        s::TEXTURE => [
            ("SPEED", s::T_SPEED),
            ("SIZE", s::T_SIZE),
            ("SCATTER", s::T_SCATTER),
            ("SHIMMER", s::T_SHIMMER),
            ("WIDTH", s::T_WIDTH),
        ],
        _ => [
            ("DENSITY", s::DENSITY),
            ("SIZE", s::G_SIZE),
            ("SPREAD", s::G_SPREAD),
            ("PITCH RND", s::G_PITCH),
            ("REVERSE", s::G_REVERSE),
        ],
    }
}

pub(in crate::panels) fn panel() -> Panel {
    let upper = vstack([
        display(1)
            .draw(modes)
            .h(Size::U(KEYS_H))
            .margins(0.0, 0.05, 0.12, 0.05),
        display(WINDOW)
            .draw(window::show)
            .h(Size::Flex(1.0))
            .margins(0.0, 0.05, 0.12, 0.05),
        display(3)
            .draw(keys)
            .h(Size::U(KEYS_H))
            .margins(0.0, 0.05, 0.12, 0.05),
        display(4)
            .draw(fields)
            .h(Size::U(LINE_H))
            .margins(0.0, 0.05, 0.1, 0.05),
        hstack([
            layer([0, 1, 2, 3, 4].map(|mode| {
                knobs(100 + 10 * mode as u32, own(mode)).show(Show::Item(s::MODE, mode))
            }))
            .w(Size::Flex(1.0)),
            display(5)
                .draw(characters)
                .w(Size::U(3.6))
                .margins(0.1, 0.05, 0.1, 0.1),
        ])
        .h(Size::U(OWN_H)),
    ])
    .h(Size::Flex(1.0));
    let page = |k: usize, accent, of, row: Part| {
        tint(
            vstack([
                knobs(200 + 20 * k as u32, of).h(Size::U(KNOBS_H)),
                row.h(Size::U(CELL_H)),
            ]),
            accent,
        )
        .show(Show::Flag(PICTURE, k))
    };
    let sound = vstack([
        display(70)
            .draw(small)
            .h(Size::U(PICTURES_H))
            .margins(0.1, 0.05, 0.1, 0.05),
        layer([
            page(
                0,
                Accent::Osc,
                [
                    ("SEMI", s::SEMI),
                    ("FINE", s::FINE),
                    ("ENV", s::PITCH_ENV),
                    ("DECAY", s::PITCH_DECAY),
                    ("DRIFT", s::DRIFT),
                ],
                hstack([
                    picks(300, play_pick).w(Size::Flex(1.0)),
                    cell(301, "GLIDE").p(s::GLIDE).w(Size::Flex(3.0)),
                ]),
            ),
            page(
                1,
                Accent::Mod,
                [
                    ("DRIVE", s::S_DRIVE),
                    ("BIAS", s::S_BIAS),
                    ("CRUSH", s::S_CRUSH),
                    ("TONE", s::S_TONE),
                    ("MIX", s::S_MIX),
                ],
                hstack([picks(310, shaper_pick)]),
            ),
            page(
                2,
                Accent::Filter,
                [
                    ("CUTOFF", s::CUTOFF),
                    ("RESO", s::RESO),
                    ("ENV", s::F_ENV),
                    ("KEY", s::F_KEY),
                    ("DRIVE", s::F_DRIVE),
                ],
                hstack([
                    picks(320, filter_pick),
                    cell(321, "VELOCITY").p(s::F_VELOCITY),
                    cell(322, "ATTACK").p(s::F_ATTACK),
                    cell(323, "DECAY").p(s::F_DECAY),
                ]),
            ),
            page(
                3,
                Accent::Envelope,
                [
                    ("ATTACK", s::ATTACK),
                    ("HOLD", s::HOLD),
                    ("DECAY", s::DECAY),
                    ("SUSTAIN", s::SUSTAIN),
                    ("RELEASE", s::RELEASE),
                ],
                hstack([
                    cell(330, "VELOCITY").p(s::VELOCITY),
                    cell(331, "PUNCH").p(s::PUNCH),
                ]),
            ),
        ])
        .h(Size::Flex(1.0)),
        hstack([cell(340, "LEVEL").p(s::LEVEL), cell(341, "PAN").p(s::PAN)]).h(Size::U(CELL_H)),
    ]);
    Panel::new(vstack([
        upper,
        spacer(41).h(Size::U(GAP_H)),
        vstack([
            display(6).draw(pages).h(Size::U(KEYS_H)),
            layer([
                sound.show(Show::Tab(0)),
                slices::page().show(Show::Tab(1)),
                zones::page().show(Show::Tab(2)),
            ])
            .h(Size::Flex(1.0)),
        ])
        .h(Size::U(LOWER_H)),
    ]))
    .underlay(|ui, cx, _, _, _, content, _| {
        let y = content.top() + cx.m.u(LOWER_TOP - 1.5);
        gear::groove(ui.painter(), cx, content.x_range(), y);
    })
}

/// The rect of the window, where a dragged library file is dropped ([`crate::ui::rack`]).
pub fn window_rect(
    module: &ModuleInstance,
    state: &PanelState,
    content: Rect,
    u: f32,
) -> Option<Rect> {
    let panel = crate::panels::panel_for(s::SAMPLER)?;
    (crate::panels::place(panel, module, state, content, u).iter())
        .find(|(leaf, _)| leaf.id == WINDOW)
        .map(|(_, r)| *r)
}

fn on(params: &[f32], param: usize) -> bool {
    params.get(param).is_some_and(|&v| v >= 0.5)
}

fn flip(ui: &Ui, module: &mut ModuleInstance, param: usize) -> Vec<usize> {
    let now = !on(&module.params, param);
    module.params[param] = if now { 1.0 } else { 0.0 };
    crate::haptics::toggle(ui.ctx(), now);
    vec![param]
}

/// Gives the parts of a rail their long-press menus (automation, MIDI).
fn menus(ui: &mut Ui, id: Id, rect: Rect, params: &[Option<usize>]) {
    let rects = gear::key_rects(rect, &vec![1.0; params.len()]);
    for (k, (r, param)) in rects.into_iter().zip(params).enumerate() {
        if let Some(param) = param {
            let own = id.with(("menu", k));
            crate::ui::widgets::add_field(ui, own, own.with(0), r, *param);
        }
    }
}

/// How the sound is played.
fn modes(
    ui: &mut Ui,
    cx: &UiCtx,
    id: Id,
    rect: Rect,
    module: &mut ModuleInstance,
    _: &mut PanelState,
    ink: Color32,
) -> Vec<usize> {
    if module.params.len() < s::PARAMS {
        return Vec::new();
    }
    let mode = s::item(module.params[s::MODE], s::MODES.len());
    let keys = [0, 1, 2, 3, 4].map(|k| Key::new(s::MODES[k], (k == mode).then_some(ink)));
    match gear::rail(ui, cx, id, rect, &keys).tapped {
        Some(k) if k != mode => {
            module.params[s::MODE] = s::place(k, s::MODES.len());
            crate::haptics::fine(ui.ctx());
            vec![s::MODE]
        }
        _ => Vec::new(),
    }
}

/// What the window does, a tap each.
fn keys(
    ui: &mut Ui,
    cx: &UiCtx,
    id: Id,
    rect: Rect,
    module: &mut ModuleInstance,
    state: &mut PanelState,
    ink: Color32,
) -> Vec<usize> {
    if module.params.len() < s::PARAMS {
        return Vec::new();
    }
    const KEYS: [(&str, usize); 6] = [
        ("LOOP", s::LOOP),
        ("SLICE", s::SLICE),
        ("REVERSE", s::REVERSE),
        ("FREEZE", s::FREEZE),
        ("TO BEAT", s::TO_BEAT),
        ("KEY", s::KEY),
    ];
    let looped = s::item(module.params[s::LOOP], s::LOOPS.len()) > 0;
    let lit = |param: usize| match param {
        s::LOOP => looped,
        _ => on(&module.params, param),
    };
    let rail = KEYS.map(|(word, param)| Key::new(word, lit(param).then_some(ink)));
    let tapped = gear::rail(ui, cx, id, rect, &rail).tapped;
    menus(ui, id, rect, &KEYS.map(|(_, param)| Some(param)));
    let Some(k) = tapped else {
        return Vec::new();
    };
    match KEYS[k].1 {
        s::LOOP => {
            module.params[s::LOOP] = s::place(usize::from(!looped), s::LOOPS.len());
            crate::haptics::toggle(ui.ctx(), !looped);
            vec![s::LOOP]
        }
        s::SLICE => {
            let changed = flip(ui, module, s::SLICE);
            // What it cuts is set on the page of the slices.
            state.tab = usize::from(on(&module.params, s::SLICE));
            changed
        }
        param => flip(ui, module, param),
    }
}

/// A switch over the names of the keys.
fn key_names(param: usize, caption: &'static str, state: &PanelState) -> Spec<'static> {
    let c4 = state.flags.get(flag::OCTAVE_OFFSET) == Some(&1);
    Spec {
        count: 128,
        name: Box::new(move |k| crate::ui::keyboard::key_name(k as u8, true, c4)),
        ..names(param, caption, &[""])
    }
}

/// The settings of the window in one line: of the sound as a whole, or of its cuts.
fn fields(
    ui: &mut Ui,
    cx: &UiCtx,
    id: Id,
    rect: Rect,
    module: &mut ModuleInstance,
    state: &mut PanelState,
    _: Color32,
) -> Vec<usize> {
    if module.params.len() < s::PARAMS {
        return Vec::new();
    }
    gear::glass(ui.painter(), cx, rect, cx.m.u(0.24));
    if on(&module.params, s::SLICE) {
        let parts = gear::key_rects(rect, &[2.0, 3.0]);
        slices::cuts(ui, cx, id.with("cuts"), parts[0], module);
        let x = parts[1].left();
        let line = [
            pos2(x, rect.top() + 0.24 * rect.height()),
            pos2(x, rect.bottom() - 0.24 * rect.height()),
        ];
        let faint = Stroke::new(cx.m.t() * 0.4, gear::ink(cx, 0.16));
        ui.painter().line_segment(line, faint);
        let specs = [
            key_names(s::ROOT, "FIRST KEY", state),
            names(s::BEATS, "LENGTH", &s::BEAT_LENGTHS),
            names(s::ON_RELEASE, "RELEASE", &s::RELEASES),
        ];
        return scrub_row(ui, cx, id.with("sliced"), parts[1], module, false, &specs);
    }
    let fade = Spec {
        count: 101,
        name: Box::new(|k| k.to_string()),
        ..names(s::LOOP_FADE, "LOOP FADE", &[""])
    };
    let mut specs = vec![
        key_names(s::ROOT, "ROOT", state),
        names(s::BEATS, "LENGTH", &s::BEAT_LENGTHS),
        names(s::LOOP, "LOOP", &s::LOOPS),
        fade,
        names(s::ON_RELEASE, "RELEASE", &s::RELEASES),
    ];
    // Another sound than the first has its root among its own numbers.
    if zones::seen(module, state) > 0 {
        specs.remove(0);
    }
    scrub_row(ui, cx, id, rect, module, false, &specs)
}

/// The three characters of the way to play, one under the other.
fn characters(
    ui: &mut Ui,
    cx: &UiCtx,
    id: Id,
    rect: Rect,
    module: &mut ModuleInstance,
    _: &mut PanelState,
    ink: Color32,
) -> Vec<usize> {
    if module.params.len() < s::PARAMS {
        return Vec::new();
    }
    let m = cx.m;
    let words = s::characters(s::item(module.params[s::MODE], s::MODES.len()));
    let mut chosen = s::item(module.params[s::CHARACTER], 3);
    gear::glass(ui.painter(), cx, rect, m.u(0.24));
    let mut changed = Vec::new();
    let h = rect.height() / 3.0;
    let place = |k: usize| {
        Rect::from_min_size(rect.min + vec2(0.0, h * k as f32), vec2(rect.width(), h))
            .shrink(m.u(0.07))
    };
    ui.interact(rect, id, Sense::click());
    for touch in touches(ui, id) {
        if let Touch::Release { at, tap: true, .. } = touch
            && let Some(k) = (0..3).find(|&k| place(k).contains(at))
            && k != chosen
        {
            chosen = k;
            module.params[s::CHARACTER] = s::place(k, 3);
            changed.push(s::CHARACTER);
            crate::haptics::fine(ui.ctx());
        }
    }
    let own = id.with("menu");
    crate::ui::widgets::add_field(ui, own, own.with(0), rect, s::CHARACTER);
    for (k, word) in words.iter().enumerate() {
        let light = (k == chosen).then_some(ink);
        gear::key_cap(ui.painter(), cx, place(k), light, false);
        let color = gear::key_ink(cx, light, 0.68);
        gear::label(
            ui.painter(),
            cx,
            place(k),
            Align2::CENTER_CENTER,
            word,
            8,
            color,
        );
    }
    changed
}

/// The lower part's own row: SOUND, SLICES and ZONES, and beside them what is done to the chosen slice or zone.
fn pages(
    ui: &mut Ui,
    cx: &UiCtx,
    id: Id,
    rect: Rect,
    module: &mut ModuleInstance,
    state: &mut PanelState,
    ink: Color32,
) -> Vec<usize> {
    if module.params.len() < s::PARAMS {
        return Vec::new();
    }
    let m = cx.m;
    let row = rect.shrink2(vec2(m.u(0.05), 0.0));
    let page = state.tab.min(2);
    let words = ["SOUND", "SLICES", "ZONES"];
    let rail = [0, 1, 2].map(|k| Key::new(words[k], (k == page).then_some(ink)));
    let left = row.with_max_x(row.left() + m.u(8.4));
    let mut changed = Vec::new();
    if let Some(k) = gear::rail(ui, cx, id.with("pages"), left, &rail).tapped {
        state.tab = k;
        // Slices are set where they sound, and zones where they do: cut, only the first sound plays.
        let sliced = on(&module.params, s::SLICE);
        if k == 1 && !sliced || k == 2 && sliced {
            module.params[s::SLICE] = if k == 1 { 1.0 } else { 0.0 };
            changed.push(s::SLICE);
        }
        crate::haptics::fine(ui.ctx());
    }
    let right = row.with_min_x(left.right() + m.u(0.3));
    match page {
        1 => slices::tools(ui, cx, id.with("tools"), right, module, state, ink),
        2 => changed.extend(zones::tools(
            ui,
            cx,
            id.with("zones"),
            right,
            module,
            state,
            ink,
        )),
        _ => {}
    }
    changed
}

fn play_pick(
    ui: &mut Ui,
    cx: &UiCtx,
    id: Id,
    rect: Rect,
    module: &mut ModuleInstance,
    _: &mut PanelState,
    _: Color32,
) -> Vec<usize> {
    let plays = [names(s::PLAY, "PLAY", &s::PLAYS)];
    scrub_row(ui, cx, id, rect, module, true, &plays)
}

fn shaper_pick(
    ui: &mut Ui,
    cx: &UiCtx,
    id: Id,
    rect: Rect,
    module: &mut ModuleInstance,
    _: &mut PanelState,
    ink: Color32,
) -> Vec<usize> {
    if module.params.len() < s::PARAMS {
        return Vec::new();
    }
    let kind = s::item(module.params[s::SHAPER], s::SHAPERS.len());
    let keys = [0, 1, 2, 3].map(|k| Key::new(s::SHAPERS[k], (k == kind).then_some(ink)));
    let tapped = gear::rail(ui, cx, id, rect, &keys).tapped;
    let own = id.with("menu");
    crate::ui::widgets::add_field(ui, own, own.with(0), rect, s::SHAPER);
    match tapped {
        Some(k) if k != kind => {
            module.params[s::SHAPER] = s::place(k, s::SHAPERS.len());
            crate::haptics::fine(ui.ctx());
            vec![s::SHAPER]
        }
        _ => Vec::new(),
    }
}

fn filter_pick(
    ui: &mut Ui,
    cx: &UiCtx,
    id: Id,
    rect: Rect,
    module: &mut ModuleInstance,
    _: &mut PanelState,
    _: Color32,
) -> Vec<usize> {
    let kinds = [names(s::FILTER, "FILTER", &s::FILTERS)];
    scrub_row(ui, cx, id, rect, module, true, &kinds)
}

/// The SOUND page's four small pictures: a tap chooses whose knobs are under them.
fn small(
    ui: &mut Ui,
    cx: &UiCtx,
    id: Id,
    rect: Rect,
    module: &mut ModuleInstance,
    state: &mut PanelState,
    _: Color32,
) -> Vec<usize> {
    let p = &module.params;
    if p.len() < s::PARAMS {
        return Vec::new();
    }
    let color = |a: Accent| a.color(&cx.theme.colors);
    let bend = 2.0 * p[s::PITCH_ENV] - 1.0;
    let tune = (2.0 * p[s::SEMI] - 1.0) * 0.3;
    let fall = 2.0 + 10.0 * (1.0 - p[s::PITCH_DECAY]);
    let wave = |x: f32| 0.8 * (std::f32::consts::TAU * 1.5 * x).sin();
    let folds = s::item(p[s::SHAPER], s::SHAPERS.len()) > 0;
    let filters = s::item(p[s::FILTER], s::FILTERS.len()) > 0;
    let all = [
        Picture {
            name: "PITCH",
            color: color(Accent::Osc),
            curves: vec![curve(|x| {
                0.5 + 0.44 * (tune + 0.7 * bend * (-fall * x).exp())
            })],
            floor: 0.5,
            live: true,
        },
        Picture {
            name: "SHAPER",
            color: color(Accent::Mod),
            curves: vec![curve(|x| {
                0.5 + 0.46 * s::picture::shaped(p, wave(x)).clamp(-1.0, 1.0)
            })],
            floor: 0.5,
            live: folds,
        },
        Picture {
            name: "FILTER",
            color: color(Accent::Filter),
            curves: vec![curve(|x| turned::gain_height(p, 0.0, x))],
            floor: 0.0,
            live: filters,
        },
        Picture {
            name: "ENVELOPE",
            color: color(Accent::Envelope),
            curves: vec![curve(|x| 0.03 + 0.9 * turned::Envelope::of(p).at(x))],
            floor: 0.03,
            live: true,
        },
    ];
    pictures::row(ui, cx, id, rect, state, PICTURE, &all);
    Vec::new()
}
