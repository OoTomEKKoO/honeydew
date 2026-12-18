//! The Sting panel (type 1017): three pages (SEQ, SOUND, DRIVE). SEQ has every control of the pattern generator in a
//! compact card: GENERATE, MUTATE, FILL and LOCK, the pattern slots A to D, six switches that scrub (scale, root, length,
//! direction, rate, loop) and six macro knobs. With EXPAND a piano roll of the pattern opens over them: the notes as
//! blocks on the keys, an accent as a bright block, a slide as a bridge to the next note, a rest as a gap. A tap on a
//! step sets its note (or clears it), the two strips under the roll switch a step's accent and slide.

use eframe::egui::{
    Align2, Color32, Id, Pos2, Rect, Sense, Shape, Stroke, StrokeKind, Ui, pos2, vec2,
};
use honeydew_audio::sting as s;

use super::trance_gate::pills;
use crate::metrics::FontSize;
use crate::panels::build::*;
use crate::panels::{Ink, PanelState};
use crate::song::ModuleInstance;
use crate::ui::{Touch, UiCtx, touches};

/// MAP: the next tap on a target knob gives it to the LFO (screen only; two switches, one on SOUND, one on FX).
const MAP_SOUND: u32 = 61;
const MAP_FX: u32 = 62;
const BUTTONS: f32 = 2.4;
const SCRUB: f32 = 1.3;
/// The air inside a group's soft backdrop, above and below its rows, and the gap between groups.
const PAD: f32 = 0.4;
const KNOBS: f32 = 2.8;
/// The LFO's knobs are smaller than the rest (owner, day 13).
const LFO_KNOBS: f32 = 2.0;
/// The FX page's scrub switches are a little taller than the others: its rows have the room.
const FX_SCRUB: f32 = 1.9;
/// The waveform row on the SOUND page (the bank switch and the WAVE slider).
const WAVE_ROW: f32 = 2.0;
/// The card's height in U on the SOUND and FX pages (each page has its own: owner, day 14).
pub const HEIGHT: f32 = 24.6;
/// The SEQ page with EXPAND off: the pattern is a picture, no strips.
pub const SEQ_HEIGHT: f32 = 19.6;
/// The SEQ page with EXPAND on: the tall roll to edit in, and the strips under it.
pub const EXPANDED_HEIGHT: f32 = 26.2;

/// The card height for page `tab` with the params `params`.
pub fn card_height(params: &[f32], tab: usize) -> f32 {
    match (tab, expanded(params)) {
        (0, true) => EXPANDED_HEIGHT,
        (0, false) => SEQ_HEIGHT,
        _ => HEIGHT,
    }
}
/// The semitones the roll shows: two octaves and the top note.
const ROWS: usize = 25;
/// A strip under the roll (accent, slide, tie): tall enough for a thumb.
const STRIP: f32 = 1.0;

/// Whether EXPAND is on in `params`: the card is taller and shows the roll.
pub fn expanded(params: &[f32]) -> bool {
    params.get(s::EXPAND_VIEW).is_some_and(|&v| v >= 0.5)
}

fn knob_cell(id: u32, label: &'static str, param: usize) -> Part {
    knob(id, label)
        .p(param)
        .label_ink(Ink::TextMuted)
        .font(FontSize::Pt10)
        .margins(0.1, 0.1, 0.1, 0.1)
}

/// A very soft light plate behind a group of controls.
fn backdrop(
    ui: &mut Ui,
    cx: &UiCtx,
    _: Id,
    rect: Rect,
    _: &mut ModuleInstance,
    _: &mut PanelState,
    _: Color32,
) -> Vec<usize> {
    ui.painter()
        .rect_filled(rect, cx.m.u(0.6), Color32::from_white_alpha(9));
    Vec::new()
}

/// `content` on a soft backdrop; `id` is the backdrop's control id.
fn group(id: u32, content: Part) -> Part {
    layer([
        display(id).draw(backdrop).margins(0.05, 0.1, 0.05, 0.1),
        content.margins(0.2, 0.25, 0.2, 0.25),
    ])
}

/// A row of one scrub display, `rows` high.
fn scrub_part(id: u32, draw: Draw) -> Part {
    display(id).draw(draw).margins(0.05, 0.0, 0.05, 0.0)
}

/// The generator's macro knobs (two copies of the control ids: one for the compact SEQ page, one under the roll).
fn macro_knobs(base: u32, two_rows: bool) -> Part {
    let knobs = [
        knob_cell(base + 1, "DENSITY", s::DENSITY),
        knob_cell(base + 2, "VARY", s::TYPES),
        knob_cell(base + 3, "JUMPS", s::JUMPS),
        knob_cell(base + 4, "ACCENT", s::ACCENTS),
        knob_cell(base + 5, "SLIDE", s::SLIDES),
        knob_cell(base + 6, "SWING", s::SWING),
        knob_cell(base + 7, "RATCHET", s::RATCHET),
    ];
    let [a, b, c, d, e, f, g] = knobs;
    group(
        base,
        // Compact, where the card has room to spare: two rows of four, so that the knobs are big.
        if two_rows {
            vstack([hstack([a, b, c, d]), hstack([e, f, g])])
        } else {
            hstack([a, b, c, d, e, f, g])
        },
    )
}

/// A group of the LFO's depth knobs: one per target, only the selected target's shows.
fn lfo_depth(base: u32) -> Part {
    layer((0..s::LFO_TARGETS.len()).map(|k| {
        knob(base + k as u32, "DEPTH")
            .p(s::LFO_AMT0 + k)
            .label_ink(Ink::TextMuted)
            .font(FontSize::Pt10)
            .margins(0.1, 0.1, 0.1, 0.1)
            .show(Show::Item(s::LFO_SEL, k))
    }))
}

/// The LFO group: its shape, sync and polarity, the MAP switch, the rate and the depth of the mapped knob. The SOUND page
/// and the FX page each have one (control numbers of their own), so that each page maps its own knobs.
fn lfo_group(group_id: u32, scrubs: u32, map: u32, rate: u32, depth: u32, label: u32) -> Part {
    group(
        group_id,
        vstack([
            hstack([
                display(scrubs)
                    .draw(scrubs_lfo)
                    .margins(0.05, 0.0, 0.05, 0.0),
                text_toggle(map, "MAP").w(Size::U(2.6)),
            ])
            .h(Size::U(SCRUB)),
            hstack([
                knob_cell(rate, "RATE", 12),
                lfo_depth(depth),
                display(label).draw(lfo_label).w(Size::Flex(3.0)),
            ]),
        ]),
    )
    .h(Size::U(SCRUB + LFO_KNOBS + PAD * 2.0))
}

pub(in crate::panels) fn panel() -> Panel {
    Panel::new(vstack([
        // The tab strip, and the MAP hook (a sliver that draws nothing: it takes the taps of MAP, whatever page shows).
        hstack([
            tabs(0, "SEQ · SOUND · FX").ink(Ink::Text),
            display(60).draw(map_hook).w(Size::U(0.05)),
        ])
        .h(Size::U(1.25)),
        // The SEQ page.
        vstack([
            // The top row: the die with the four small pills, PAT over SEED, and EXPAND at the outer edge.
            hstack([
                display(2).draw(buttons).w(Size::Flex(1.7)),
                display(4).draw(scrubs_pattern).w(Size::Flex(1.0)),
                display(8).draw(expand_button).w(Size::U(BUTTONS)),
            ])
            .margins(0.1, 0.05, 0.1, 0.05)
            .h(Size::U(BUTTONS)),
            // The roll of the pattern (or, CHAIN on, the chain's grid in its place): a picture to look at, and with
            // EXPAND on the tall roll to edit in, with the strips under it.
            hstack([layer([
                display(3)
                    .draw(roll)
                    .margins(0.1, 0.1, 0.1, 0.1)
                    .show(Show::Item(s::CHAIN_VIEW, 0)),
                display(7)
                    .draw(chain_grid)
                    .margins(0.1, 0.1, 0.1, 0.1)
                    .show(Show::Item(s::CHAIN_VIEW, 1)),
            ])])
            .h(Size::Flex(1.0)),
            // The scale, the root, the octave and the transpose.
            group(15, scrub_part(5, scrubs_key)).h(Size::U(SCRUB + PAD)),
            // The length (and rate on a tap), the direction and the loop.
            group(17, scrub_part(13, scrubs_play)).h(Size::U(SCRUB + PAD)),
            // Compact: two rows of knobs; with the roll open one row.
            macro_knobs(200, true)
                .h(Size::U(2.0 * KNOBS + PAD))
                .show(Show::Item(s::EXPAND_VIEW, 0)),
            macro_knobs(220, false)
                .h(Size::U(KNOBS + PAD))
                .show(Show::Item(s::EXPAND_VIEW, 1)),
        ])
        .show(Show::Tab(0)),
        // The SOUND page, top to bottom: LFO (touched least), oscillator, envelope, filter (touched most, and the
        // thumb works from the bottom: owner, day 13).
        vstack([
            lfo_group(40, 41, MAP_SOUND, 42, 100, 43),
            group(
                38,
                vstack([
                    // The waveform: its bank (a scrub switch) and, beside it, the knob that morphs inside the bank.
                    hstack([
                        display(74).draw(bank_scrub).w(Size::Flex(1.0)),
                        h_slider(26, "WAVE").p(1).w(Size::Flex(1.0)),
                    ])
                    .h(Size::U(WAVE_ROW)),
                    hstack([
                        knob_cell(27, "SUB", s::SUB),
                        knob_cell(185, "BODY", s::BODY),
                        knob_cell(28, "DETUNE", s::DETUNE),
                        knob_cell(35, "UNISON", s::UNISON),
                        knob_cell(36, "NOISE", s::NOISE),
                        knob_cell(39, "PW", 11),
                        knob_cell(30, "GLIDE", s::SLIDE_TIME),
                    ]),
                ]),
            )
            .h(Size::U(KNOBS + PAD * 2.0 + WAVE_ROW)),
            // The envelope: its form, how far it opens the filter, how it falls, and what else it carries.
            group(
                186,
                vstack([
                    hstack([
                        knob_cell(23, "ENV MOD", 4),
                        knob_cell(24, "DECAY", 5),
                        knob_cell(33, "ATTACK", s::ENV_ATTACK),
                        knob_cell(34, "CURVE", s::ENV_CURVE),
                        knob_cell(25, "ACCENT", 6),
                        // The gate length is a sound knob (it changes live), not a pattern one.
                        knob_cell(184, "GATE", s::GATE),
                    ]),
                    hstack([
                        display(180).draw(env_scrub).w(Size::Flex(3.0)),
                        knob_cell(181, "SMACK", s::SMACK),
                        knob_cell(182, "ENV>WAVE", s::ENV_WAVE),
                        knob_cell(183, "ENV>PITCH", s::ENV_PITCH),
                    ]),
                ]),
            )
            .h(Size::U(2.0 * KNOBS + PAD * 2.0)),
            // The filter, at the bottom where the thumb is.
            group(
                31,
                vstack([
                    display(29).draw(filter_scrub).h(Size::U(1.4)),
                    hstack([
                        knob_cell(21, "CUTOFF", 2),
                        knob_cell(22, "RESO", 3),
                        knob_cell(32, "KEY TRACK", s::KEY_TRACK),
                        knob_cell(37, "WOBBLE", s::WOBBLE),
                    ]),
                ]),
            )
            .h(Size::U(KNOBS + 1.4 + PAD * 2.0)),
        ])
        .show(Show::Tab(1)),
        // The FX page: distortion, resonator and modulation, each with its mode switch and its knobs.
        vstack([
            hstack([
                text_toggle(44, "FX ON").p(s::FX_ON).w(Size::U(4.0)),
                display(45).draw(fx_hint),
            ])
            .h(Size::U(1.5)),
            // The page's own LFO, the same as the SOUND page's (its MAP switch is this one).
            lfo_group(240, 241, MAP_FX, 242, 300, 243),
            // The four stage groups in the order they run in: one layout per order (24), the one that matches
            // shows. Every layout has control ids of its own.
            layer((0..24).map(fx_layout)),
        ])
        .show(Show::Tab(2)),
    ]))
}

// The preview test holds the Resonator's grip down this far (in pixels), to picture a drag.
#[cfg(test)]
thread_local! {
    pub(crate) static PREVIEW_DRAG: std::cell::Cell<Option<f32>> = const { std::cell::Cell::new(None) };
}

/// The height of a stage's group on the FX page, and so how far a drag must go to pass the next one.
const FX_GROUP_H: f32 = 4.0;

/// The FX page's four stage groups in the order `index` (one of the 24 orders) runs them in, top first.
fn fx_layout(index: usize) -> Part {
    let order = honeydew_audio::sting_fx::order_from_index(index);
    // Ids: 1000 on, 40 per order, 10 per place (so every control of every layout has an id of its own).
    let base = 1000 + index as u32 * 40;
    vstack(
        order.iter().enumerate().map(|(place, &stage)| {
            fx_group(stage, base + place as u32 * 10).h(Size::U(FX_GROUP_H))
        }),
    )
    .show(Show::Item(s::FX_ORDER, index))
}

/// One stage's group (its mode switch and knobs) with a grip on its left to drag it to another place.
fn fx_group(stage: u8, b: u32) -> Part {
    let (grip, body): (Part, Vec<Part>) = match stage {
        0 => (
            display(b + 8).draw(category_cell::<0>),
            vec![
                display(b + 1).draw(dist_scrub).w(Size::Flex(2.4)),
                knob_cell(b + 2, "DRIVE", 9),
                knob_cell(b + 3, "DRIVE HP", 8),
                knob_cell(b + 4, "MIX", s::DIST_MIX),
                knob_cell(b + 5, "VOL", 10),
                knob_cell(b + 6, "ACCENT", s::ACC_FX),
            ],
        ),
        1 => (
            display(b + 8).draw(category_cell::<1>),
            vec![
                display(b + 1).draw(res_scrub).w(Size::Flex(2.4)),
                knob_cell(b + 2, "FREQ", s::RES_FREQ),
                knob_cell(b + 3, "RES / FB", s::RES_FB),
                knob_cell(b + 4, "MIX", s::RES_MIX),
                knob_cell(b + 5, "ACCENT", s::ACC_FX + 1),
            ],
        ),
        2 => (
            display(b + 8).draw(category_cell::<2>),
            vec![
                display(b + 1).draw(shift_scrub).w(Size::Flex(2.4)),
                knob_cell(b + 2, "AMOUNT", s::SHIFT_AMT),
                knob_cell(b + 3, "MIX", s::SHIFT_MIX),
                knob_cell(b + 4, "ACCENT", s::ACC_FX + 2),
            ],
        ),
        _ => (
            display(b + 8).draw(category_cell::<3>),
            vec![
                display(b + 1).draw(mod_scrub).w(Size::Flex(2.4)),
                knob_cell(b + 2, "RATE", s::MOD_RATE),
                knob_cell(b + 3, "DEPTH", s::MOD_DEPTH),
                knob_cell(b + 4, "MIX", s::MOD_MIX),
                knob_cell(b + 5, "ACCENT", s::ACC_FX + 3),
            ],
        ),
    };
    let mut row = vec![grip.w(Size::Flex(2.2))];
    row.extend(body);
    group(b + 9, hstack(row))
}

/// The names of the effect categories, which the first switch of a row picks (the four there are now).
const FX_CATEGORIES: [&str; 4] = ["DRIVE", "RESONATOR", "SHIFT", "SPACE"];

/// The row's category as a scrub switch: it names the effect (DRIVE, RESONATOR, SHIFT, SPACE), and its place in the row
/// order is the place the effect has in the chain. PREVIEW of the design: it does not switch yet.
fn category_cell<const S: u8>(
    ui: &mut Ui,
    cx: &UiCtx,
    _: Id,
    rect: Rect,
    module: &mut ModuleInstance,
    _: &mut PanelState,
    ink: Color32,
) -> Vec<usize> {
    if module.params.len() < s::PARAMS {
        return Vec::new();
    }
    let m = cx.m;
    let order = honeydew_audio::sting_fx::order_of(module.params[s::FX_ORDER]);
    let place = order.iter().position(|&o| o == S).unwrap_or(0);
    let r = Rect::from_center_size(rect.center(), vec2(rect.width(), m.u(FX_SCRUB)));
    ui.painter()
        .rect_filled(r, m.u(0.4), Color32::from_black_alpha(80));
    let name = FX_CATEGORIES[S as usize];
    let wide = |s: &str, font: FontSize| {
        ui.painter()
            .layout_no_wrap(s.to_string(), m.font_id(font), ink)
            .size()
            .x
    };
    // The place only shows where it fits beside the name.
    if wide("FX 1", FontSize::Pt8) + wide(name, FontSize::Pt10) + m.u(1.2) <= r.width() {
        ui.painter().text(
            pos2(r.left() + m.u(0.4), r.center().y),
            Align2::LEFT_CENTER,
            format!("FX {}", place + 1),
            m.font_id(FontSize::Pt8),
            cx.theme.colors.text.to_color32().gamma_multiply(0.5),
        );
    }
    ui.painter().text(
        pos2(r.right() - m.u(0.4), r.center().y),
        Align2::RIGHT_CENTER,
        name,
        m.font_id(FontSize::Pt10),
        ink,
    );
    Vec::new()
}

/// The grip of the stage `S`'s group: six dots. Drag it up or down; passing a neighbour's height moves the group one
/// place, and the new order is written when you let go (the layouts have their own control ids, so the grip that is
/// held must not change under the finger).
fn grip<const S: u8>(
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
    let (m, text) = (cx.m, cx.theme.colors.text.to_color32());
    let order = honeydew_audio::sting_fx::order_of(module.params[s::FX_ORDER]);
    let place = order.iter().position(|&o| o == S).unwrap_or(0);
    let pitch = m.u(FX_GROUP_H);
    ui.interact(rect, id, Sense::click_and_drag());
    let drag_id = id.with("dy");
    let mut dy: Option<f32> = ui.data(|d| d.get_temp(drag_id));
    let mut changed = Vec::new();
    for touch in touches(ui, id) {
        match touch {
            Touch::Press(_) => {
                dy = Some(0.0);
                crate::haptics::play(ui.ctx(), crate::haptics::Kind::DragStart);
            }
            Touch::Drag(_, delta) => {
                let was = dy.unwrap_or(0.0);
                let now = was + delta.y;
                if (was / pitch).round() != (now / pitch).round() {
                    crate::haptics::play(ui.ctx(), crate::haptics::Kind::Tick);
                }
                dy = Some(now);
            }
            Touch::Release { .. } => {
                if let Some(d) = dy.take() {
                    let target = (place as i32 + (d / pitch).round() as i32).clamp(0, 3) as usize;
                    if target != place {
                        let mut next: Vec<u8> = order.iter().copied().filter(|&o| o != S).collect();
                        next.insert(target, S);
                        module.params[s::FX_ORDER] = honeydew_audio::sting_fx::order_value([
                            next[0], next[1], next[2], next[3],
                        ]);
                        changed.push(s::FX_ORDER);
                        crate::haptics::play(ui.ctx(), crate::haptics::Kind::DragEnd);
                    }
                }
            }
        }
    }
    match dy {
        Some(v) => ui.data_mut(|d| d.insert_temp(drag_id, v)),
        None => ui.data_mut(|d| d.remove::<f32>(drag_id)),
    }
    #[cfg(test)]
    if S == 1
        && let Some(v) = PREVIEW_DRAG.with(|p| p.get())
    {
        dy = Some(v);
    }
    let held = dy.is_some();
    let painter = ui.painter();
    let c = rect.center();
    let dot =
        Color32::from_rgba_unmultiplied(text.r(), text.g(), text.b(), if held { 230 } else { 110 });
    for col in [-1.0f32, 1.0] {
        for row in [-1.0f32, 0.0, 1.0] {
            painter.circle_filled(c + vec2(col * m.u(0.24), row * m.u(0.5)), m.u(0.11), dot);
        }
    }
    if let Some(d) = dy {
        // Drag and drop: the group lifts off as a card under the finger, its place is dimmed, and the place it would
        // land in is framed; the groups swap when the finger lets go.
        let names = ["GRIT", "RESONATOR", "SHIFT", "SPACE"];
        let wide = (ui.max_rect().right() - m.u(0.5)).max(rect.right() + m.u(4.0));
        let home = Rect::from_min_max(
            pos2(rect.left() - m.u(0.25), rect.top() - m.u(0.25)),
            pos2(wide, rect.top() - m.u(0.25) + pitch - m.u(0.1)),
        );
        let target = (place as i32 + (d / pitch).round() as i32).clamp(0, 3);
        let slot = home.translate(vec2(0.0, (target - place as i32) as f32 * pitch));
        // On a layer of its own, above the groups that are painted after this one.
        let over = ui.ctx().layer_painter(eframe::egui::LayerId::new(
            eframe::egui::Order::Foreground,
            id.with("lifted"),
        ));
        over.rect_filled(home, m.u(0.6), Color32::from_black_alpha(70));
        over.rect_stroke(
            slot,
            m.u(0.6),
            Stroke::new(m.u(0.2), ink),
            StrokeKind::Inside,
        );
        let low = -(place as f32) * pitch;
        let high = (3 - place) as f32 * pitch;
        let card = home.translate(vec2(0.0, d.clamp(low, high)));
        over.rect_filled(
            card.translate(vec2(0.0, m.u(0.25))),
            m.u(0.6),
            Color32::from_black_alpha(80),
        );
        over.rect_filled(card, m.u(0.6), ink.gamma_multiply(0.92));
        over.text(
            card.center(),
            Align2::CENTER_CENTER,
            names[usize::from(S)],
            m.font_id(FontSize::Pt14),
            Color32::from_black_alpha(230),
        );
    }
    changed
}

/// One mode switch centred in its cell: the section's modes.
fn mode_scrub(
    ui: &mut Ui,
    cx: &UiCtx,
    id: Id,
    rect: Rect,
    module: &mut ModuleInstance,
    ink: Color32,
    spec: Spec,
) -> Vec<usize> {
    let r = Rect::from_center_size(rect.center(), vec2(rect.width(), cx.m.u(FX_SCRUB)));
    scrub_row(ui, cx, id, r, module, ink, &[spec])
}

/// The oscillator's bank as a scrub switch.
fn bank_scrub(
    ui: &mut Ui,
    cx: &UiCtx,
    id: Id,
    rect: Rect,
    module: &mut ModuleInstance,
    _: &mut PanelState,
    ink: Color32,
) -> Vec<usize> {
    mode_scrub(
        ui,
        cx,
        id,
        rect,
        module,
        ink,
        names(s::BANK, "OSC", &honeydew_audio::transistor_bass::BANKS),
    )
}

fn shift_scrub(
    ui: &mut Ui,
    cx: &UiCtx,
    id: Id,
    rect: Rect,
    module: &mut ModuleInstance,
    _: &mut PanelState,
    ink: Color32,
) -> Vec<usize> {
    mode_scrub(
        ui,
        cx,
        id,
        rect,
        module,
        ink,
        names(
            s::SHIFT_MODE,
            "TYPE",
            &honeydew_audio::sting_fx::SHIFT_MODES,
        ),
    )
}

fn dist_scrub(
    ui: &mut Ui,
    cx: &UiCtx,
    id: Id,
    rect: Rect,
    module: &mut ModuleInstance,
    _: &mut PanelState,
    ink: Color32,
) -> Vec<usize> {
    let items = ["OFF", "TUBE", "303", "CLIP", "FOLD", "CRUSH"];
    mode_scrub(
        ui,
        cx,
        id,
        rect,
        module,
        ink,
        names(s::DIST_MODE, "TYPE", &items),
    )
}

fn res_scrub(
    ui: &mut Ui,
    cx: &UiCtx,
    id: Id,
    rect: Rect,
    module: &mut ModuleInstance,
    _: &mut PanelState,
    ink: Color32,
) -> Vec<usize> {
    let items = honeydew_audio::sting_fx::RES_MODES;
    mode_scrub(
        ui,
        cx,
        id,
        rect,
        module,
        ink,
        names(s::RES_MODE, "TYPE", &items),
    )
}

fn mod_scrub(
    ui: &mut Ui,
    cx: &UiCtx,
    id: Id,
    rect: Rect,
    module: &mut ModuleInstance,
    _: &mut PanelState,
    ink: Color32,
) -> Vec<usize> {
    let items = ["OFF", "CHORUS", "FLANGER", "WIDENER"];
    mode_scrub(
        ui,
        cx,
        id,
        rect,
        module,
        ink,
        names(s::MOD_MODE, "TYPE", &items),
    )
}

/// The LFO's shape and sync as two switches in a row.
fn scrubs_lfo(
    ui: &mut Ui,
    cx: &UiCtx,
    id: Id,
    rect: Rect,
    module: &mut ModuleInstance,
    _: &mut PanelState,
    ink: Color32,
) -> Vec<usize> {
    let shapes = ["SINE", "TRI", "SAW", "SQUARE", "S&H", "NOTE"];
    let syncs = [
        "FREE", "1/16", "1/8", "1/4", "1/2", "1 BAR", "2 BARS", "4 BARS",
    ];
    scrub_row(
        ui,
        cx,
        id,
        rect,
        module,
        ink,
        &[
            names(s::LFO_SHAPE, "LFO", &shapes),
            names(s::LFO_SYNC, "SYNC", &syncs),
            names(s::LFO_POLAR, "POLAR", &["UNI", "BI"]),
        ],
    )
}

/// The name of the knob the depth knob works on, or what to do to map one.
fn lfo_label(
    ui: &mut Ui,
    cx: &UiCtx,
    _: Id,
    rect: Rect,
    module: &mut ModuleInstance,
    state: &mut PanelState,
    ink: Color32,
) -> Vec<usize> {
    if module.params.len() < s::PARAMS {
        return Vec::new();
    }
    let m = cx.m;
    let mapped = |k: usize| (module.params[s::LFO_AMT0 + k] - 0.5).abs() > 1e-4;
    let any = (0..s::LFO_TARGETS.len()).any(mapped);
    let map_on = map_on(state);
    let sel = item_of(module.params[s::LFO_SEL], s::LFO_TARGETS.len());
    let text = cx.theme.colors.text.to_color32();
    let (line1, line2, colour) = if map_on {
        ("MAP IS ON", "TAP A KNOB TO ADD OR REMOVE IT", ink)
    } else if any {
        let name = if mapped(sel) {
            s::LFO_TARGETS[sel].1
        } else {
            "-"
        };
        ("DEPTH FOR", name, ink)
    } else {
        (
            "NOTHING MAPPED",
            "TAP MAP, THEN A KNOB",
            text.gamma_multiply(0.5),
        )
    };
    let p = ui.painter();
    p.text(
        pos2(rect.left() + m.u(0.3), rect.center().y - m.u(0.6)),
        Align2::LEFT_CENTER,
        line1,
        m.font_id(FontSize::Pt8),
        text.gamma_multiply(0.5),
    );
    p.text(
        pos2(rect.left() + m.u(0.3), rect.center().y + m.u(0.35)),
        Align2::LEFT_CENTER,
        line2,
        m.font_id(FontSize::Pt10),
        colour,
    );
    Vec::new()
}

/// A line on the FX page: what MAP does there.
fn fx_hint(
    ui: &mut Ui,
    cx: &UiCtx,
    _: Id,
    rect: Rect,
    _: &mut ModuleInstance,
    state: &mut PanelState,
    ink: Color32,
) -> Vec<usize> {
    let m = cx.m;
    let (text, colour) = if map_on(state) {
        ("TAP DRIVE OR RES FREQ TO MAP THE LFO", ink)
    } else {
        ("", Color32::TRANSPARENT)
    };
    ui.painter().text(
        pos2(rect.left() + m.u(0.4), rect.center().y),
        Align2::LEFT_CENTER,
        text,
        m.font_id(FontSize::Pt8),
        colour,
    );
    Vec::new()
}

/// A menu param's item index.
fn item_of(v: f32, count: usize) -> usize {
    ((count - 1) as f32 * v.clamp(0.0, 1.0)).round() as usize
}

fn map_on(state: &PanelState) -> bool {
    [MAP_SOUND, MAP_FX]
        .iter()
        .any(|k| state.settings.get(k).is_some_and(|&v| v >= 0.5))
}

/// The LFO's routes: a press on a target knob while MAP is on gives the knob to the LFO (at +50 %) or takes it away
/// again; a press on a mapped knob otherwise selects it for the depth knob. Every mapped knob gets its ring.
fn map_hook(
    ui: &mut Ui,
    _: &UiCtx,
    id: Id,
    _: Rect,
    module: &mut ModuleInstance,
    state: &mut PanelState,
    ink: Color32,
) -> Vec<usize> {
    if module.params.len() < s::PARAMS {
        return Vec::new();
    }
    let mut changed = Vec::new();
    // EXPAND flips: the card springs open or folds shut (felt like a bounce).
    let open = expanded(&module.params);
    let was: Option<bool> = ui.data(|d| d.get_temp(id.with("expanded")));
    ui.data_mut(|d| d.insert_temp(id.with("expanded"), open));
    if was.is_some_and(|w| w != open) {
        crate::haptics::expand(ui.ctx(), open);
    }
    // The LFO's live offsets from the audio (only fetched once a knob is mapped: they keep the card repainting).
    let any =
        (0..s::LFO_TARGETS.len()).any(|k| (module.params[s::LFO_AMT0 + k] - 0.5).abs() > 1e-4);
    let live = any
        .then(|| super::live_analysis_fast(ui, module.instance_id))
        .flatten();
    // The rings: from the knob's value by the depth, both ways round it (the LFO swings both ways).
    for (k, &(param, _)) in s::LFO_TARGETS.iter().enumerate() {
        let amount = module.params[s::LFO_AMT0 + k] * 2.0 - 1.0;
        if amount.abs() > 1e-4 {
            state.rings.insert(
                param,
                crate::ui::widgets::Modulation {
                    amount: amount.abs(),
                    color: ink,
                    // The dot runs with the LFO: the knob's value plus what the LFO adds now.
                    now: live
                        .as_ref()
                        .and_then(|slab| slab.get(3 + k))
                        .map(|m| (module.params[param] + m).clamp(0.0, 1.0)),
                    bipolar: true,
                },
            );
        }
    }
    // A press that has just begun on a target knob.
    let held = state.held_shown;
    let last: Option<usize> = ui.data(|d| d.get_temp(id.with("held")));
    ui.data_mut(|d| match held {
        Some(p) => d.insert_temp(id.with("held"), p),
        None => d.remove::<usize>(id.with("held")),
    });
    let Some(param) = held.filter(|&p| Some(p) != last) else {
        return changed;
    };
    let Some(k) = s::LFO_TARGETS.iter().position(|&(p, _)| p == param) else {
        return changed;
    };
    let at = s::LFO_AMT0 + k;
    let mapped = (module.params[at] - 0.5).abs() > 1e-4;
    if map_on(state) {
        if mapped {
            module.params[at] = 0.5;
        } else {
            module.params[at] = 0.75;
        }
        changed.push(at);
        crate::haptics::fine(ui.ctx());
    }
    if mapped || module.params[at] != 0.5 {
        let sel = if s::LFO_TARGETS.len() > 1 {
            k as f32 / (s::LFO_TARGETS.len() - 1) as f32
        } else {
            0.0
        };
        if module.params[s::LFO_SEL] != sel {
            module.params[s::LFO_SEL] = sel;
            changed.push(s::LFO_SEL);
        }
    }
    changed
}

/// A seed that differs on every press.
fn seed(ui: &Ui) -> u64 {
    (ui.input(|i| i.time) * 1000.0) as u64 ^ ui.ctx().cumulative_frame_nr().rotate_left(32)
}

/// Writes `pattern` into slot `slot`; the params it changed.
fn write(params: &mut [f32], slot: usize, pattern: &[s::Step; s::STEPS]) -> Vec<usize> {
    let mut changed = Vec::new();
    for (i, step) in pattern.iter().enumerate() {
        let at = s::PATTERN0 + slot * s::STEPS + i;
        let value = s::encode(*step);
        if (params[at] - value).abs() > 1e-6 {
            params[at] = value;
            changed.push(at);
        }
    }
    changed
}

/// GENERATE, MUTATE, FILL and LOCK.
fn buttons(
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
    let locked = module.params[s::LOCK] > 0.5;
    let m = cx.m;
    let gap = m.u(0.3);
    // GENERATE is a big square with a die on it; beside it two columns of two small pills: MUTATE over LOCK and FILL
    // over LIVE (owner, day 14: no row grows because of the die, and EXPAND stands apart at the outer edge).
    let dice = Rect::from_min_size(rect.min, vec2(rect.height(), rect.height()));
    let pills_rect = Rect::from_min_max(pos2(dice.right() + gap, rect.top()), rect.right_bottom());
    let row_h = (pills_rect.height() - m.u(0.25)) / 2.0;
    let upper_rect = Rect::from_min_size(pills_rect.min, vec2(pills_rect.width(), row_h));
    let lower_rect = Rect::from_min_size(
        pos2(pills_rect.left(), pills_rect.bottom() - row_h),
        vec2(pills_rect.width(), row_h),
    );
    let live = module.params[s::LIVE] > 0.5;
    let upper = pills(ui, cx, id, upper_rect, &["MUTATE", "FILL"], &[1.0, 1.0]);
    let lower = pills(
        ui,
        cx,
        id.with("lower"),
        lower_rect,
        &[if locked { "LOCKED" } else { "LOCK" }, "LIVE"],
        &[1.0, 1.0],
    );
    // `pills` leaves 0.25U between its pills; the second one is FILL (above) and LIVE (below).
    let pill_gap = m.u(0.25);
    let half = (pills_rect.width() - pill_gap) / 2.0;
    let second = |r: Rect| {
        Rect::from_min_size(
            pos2(r.left() + half + pill_gap, r.top()),
            vec2(half, r.height()),
        )
    };
    if live {
        let r = second(lower_rect);
        ui.painter()
            .rect_filled(r, m.u(0.4), ink.gamma_multiply(0.45));
        ui.painter().text(
            r.center(),
            Align2::CENTER_CENTER,
            "LIVE",
            m.font_id(FontSize::Pt10),
            Color32::WHITE,
        );
    }
    let fill = cx.theme.colors.control_fill.to_color32();
    // The die: its own tap target, drawn as a rounded square like a pill.
    ui.interact(dice, id.with("dice"), Sense::click());
    let mut dice_tap = false;
    let mut dice_down = false;
    for touch in touches(ui, id.with("dice")) {
        match touch {
            Touch::Press(_) => dice_down = true,
            Touch::Release { tap, .. } => dice_tap |= tap,
            Touch::Drag(..) => {}
        }
    }
    let held: bool = ui
        .data(|d| d.get_temp(id.with("dice held")))
        .unwrap_or(false);
    let held = (held || dice_down) && !dice_tap;
    ui.data_mut(|d| d.insert_temp(id.with("dice held"), held));
    ui.painter().rect_filled(
        dice,
        m.u(0.6),
        if held { fill.gamma_multiply(1.6) } else { fill },
    );
    draw_die(ui, dice, ink);
    // 0 the die, 1 MUTATE, 2 FILL, 3 LOCK, 4 LIVE.
    let picked = if dice_tap {
        Some(0)
    } else {
        upper.map(|k| [1, 2][k]).or(lower.map(|k| [3, 4][k]))
    };
    let pill = second(upper_rect);
    // FILL is held, so it has no long-press menu (a held finger would open it); the fill number scrubber can be automated.
    // While a fill plays, the FILL pill glows in the channel colour.
    if super::live_analysis_fast(ui, module.instance_id)
        .is_some_and(|slab| slab.get(2).is_some_and(|&f| f > 0.5))
    {
        ui.painter()
            .rect_filled(pill, cx.m.u(0.4), ink.gamma_multiply(0.45));
        ui.painter().text(
            pill.center(),
            Align2::CENTER_CENTER,
            "FILL",
            cx.m.font_id(FontSize::Pt10),
            Color32::WHITE,
        );
    }
    // FILL plays only while the pill is held: the press rolls a new fill number and switches the fill on, the release
    // switches it off again (the pattern is back at once). A FILL that automation switched on is left alone.
    let down = ui
        .data(|d| d.get_temp::<bool>(id.with((1usize, "pill down"))))
        .unwrap_or(false);
    let by_hand = id.with("fill held by hand");
    let was_down = ui.data(|d| d.get_temp::<bool>(by_hand)).unwrap_or(false);
    if down && !was_down {
        ui.data_mut(|d| d.insert_temp(by_hand, true));
        crate::haptics::play(ui.ctx(), crate::haptics::Kind::Roll);
        module.params[s::FILL] = 1.0;
        let old = (module.params[s::FILL_NUM] * (s::FILLS - 1) as f32).round() as usize;
        let mut n = (seed(ui) % s::FILLS as u64) as usize;
        if n == old {
            n = (n + 1) % s::FILLS;
        }
        module.params[s::FILL_NUM] = n as f32 / (s::FILLS - 1) as f32;
        return vec![s::FILL, s::FILL_NUM];
    }
    if !down && was_down {
        ui.data_mut(|d| d.insert_temp(by_hand, false));
        module.params[s::FILL] = 0.0;
        return vec![s::FILL];
    }
    let Some(k) = picked.filter(|&k| k != 2) else {
        return Vec::new();
    };
    let slot = s::slot_of(module.params[s::SLOT]);
    let generator = s::Generator::from_params(&module.params);
    // Each button feels like what it does: a made pattern clicks, a locked slot refuses, a fill rolls, LOCK switches.
    let ctx = ui.ctx().clone();
    match k {
        0 | 1 if locked => crate::haptics::play(&ctx, crate::haptics::Kind::Reject),
        0 => crate::haptics::strong(&ctx),
        1 => crate::haptics::fine(&ctx),
        3 => crate::haptics::toggle(&ctx, !locked),
        _ => crate::haptics::toggle(&ctx, !live),
    }
    match k {
        // A locked slot is left alone by the two that rewrite it.
        0 if !locked => {
            // A new seed, kept in the Seed param: the pattern can be found again by its number.
            let n = (seed(ui) % s::SEEDS as u64) as usize;
            module.params[s::SEED] = s::seed_value(n);
            let pattern = s::generate(s::seed_of(module.params[s::SEED]), generator);
            let mut changed = write(&mut module.params, slot, &pattern);
            changed.push(s::SEED);
            changed
        }
        1 if !locked => {
            let current = s::read_pattern(&module.params, slot);
            let pattern = s::mutate(&current, seed(ui), generator);
            write(&mut module.params, slot, &pattern)
        }
        3 => {
            module.params[s::LOCK] = if locked { 0.0 } else { 1.0 };
            vec![s::LOCK]
        }
        4 => {
            module.params[s::LIVE] = if live { 0.0 } else { 1.0 };
            vec![s::LIVE]
        }
        _ => Vec::new(),
    }
}

/// EXPAND: a small dark square with the app's full-screen sign in white, at the outer edge of the top row. A white rim
/// shows while the pattern is open for editing; its state is a param, so that the song keeps it.
fn expand_button(
    ui: &mut Ui,
    cx: &UiCtx,
    id: Id,
    rect: Rect,
    module: &mut ModuleInstance,
    _: &mut PanelState,
    _: Color32,
) -> Vec<usize> {
    if module.params.len() < s::PARAMS {
        return Vec::new();
    }
    let m = cx.m;
    let side = rect.width().min(rect.height()) * 0.8;
    let square = Rect::from_center_size(rect.center(), vec2(side, side));
    let open = module.params[s::EXPAND_VIEW] >= 0.5;
    ui.interact(square, id, Sense::click());
    let mut changed = Vec::new();
    for touch in touches(ui, id) {
        if let Touch::Release { tap: true, .. } = touch {
            module.params[s::EXPAND_VIEW] = if open { 0.0 } else { 1.0 };
            changed.push(s::EXPAND_VIEW);
            crate::haptics::toggle(ui.ctx(), !open);
        }
    }
    // Dark with a white sign, open or shut (owner, day 14: not in the channel colour); open it gets a white rim.
    ui.painter()
        .rect_filled(square, m.u(0.5), Color32::from_black_alpha(150));
    if open {
        ui.painter().rect_stroke(
            square,
            m.u(0.5),
            Stroke::new(m.u(0.12), Color32::WHITE.gamma_multiply(0.85)),
            StrokeKind::Inside,
        );
    }
    crate::icons::draw_icon(
        ui.painter(),
        square,
        crate::icons::IconId::Expand,
        Color32::WHITE,
        0.6,
        m,
    );
    changed
}

/// A die showing five: the GENERATE button's face.
fn draw_die(ui: &Ui, r: Rect, ink: Color32) {
    let side = r.width().min(r.height()) * 0.62;
    let die = Rect::from_center_size(r.center(), vec2(side, side));
    let painter = ui.painter();
    painter.rect_stroke(
        die,
        side * 0.22,
        Stroke::new(side * 0.09, ink),
        StrokeKind::Inside,
    );
    for (dx, dy) in [
        (-1.0, -1.0),
        (1.0, -1.0),
        (0.0, 0.0),
        (-1.0, 1.0),
        (1.0, 1.0),
    ] {
        painter.circle_filled(
            pos2(
                die.center().x + dx * side * 0.26,
                die.center().y + dy * side * 0.26,
            ),
            side * 0.08,
            ink,
        );
    }
}

/// One scrub switch: its param, caption, how many items it has, their names and how wide it is (a share of the row).
struct Spec<'a> {
    param: usize,
    caption: &'a str,
    count: usize,
    name: Box<dyn Fn(usize) -> String + 'a>,
    span: f32,
    /// The param the long-press menu (automation) belongs to, when it is not `param` (the pattern scrubber's).
    menu: Option<usize>,
    /// A second param the tap steps instead of this one (a drag still turns `param`): the length switch's tap goes
    /// through the rates. Its names show after the main name.
    tap: Option<(usize, &'a [&'a str])>,
}

/// A switch over a list of names.
fn names<'a>(param: usize, caption: &'a str, items: &'a [&'a str]) -> Spec<'a> {
    Spec {
        param,
        caption,
        count: items.len(),
        name: Box::new(move |i| items[i.min(items.len() - 1)].to_string()),
        span: 1.0,
        menu: None,
        tap: None,
    }
}

/// A switch over `count` numbers shown as `first + i`.
fn numbers<'a>(
    param: usize,
    caption: &'a str,
    count: usize,
    first: i32,
    suffix: &'static str,
) -> Spec<'a> {
    Spec {
        param,
        caption,
        count,
        name: Box::new(move |i| {
            let n = first + i as i32;
            if first < 0 && n > 0 {
                format!("+{n}{suffix}")
            } else {
                format!("{n}{suffix}")
            }
        }),
        span: 1.0,
        menu: None,
        tap: None,
    }
}

/// The scrub switches of a row: drag up and down to go through the items, a tap goes on.
fn scrub_row(
    ui: &mut Ui,
    cx: &UiCtx,
    id: Id,
    rect: Rect,
    module: &mut ModuleInstance,
    ink: Color32,
    specs: &[Spec],
) -> Vec<usize> {
    if module.params.len() < s::PARAMS {
        return Vec::new();
    }
    let (m, colors) = (cx.m, &cx.theme.colors);
    let gap = m.u(0.25);
    let shares: f32 = specs.iter().map(|sp| sp.span).sum();
    let unit_w = (rect.width() - gap * (specs.len() - 1) as f32) / shares;
    let mut changed = Vec::new();
    let mut x = rect.left();
    for (k, spec) in specs.iter().enumerate() {
        let w = unit_w * spec.span;
        let r = Rect::from_min_size(pos2(x, rect.top()), vec2(w, rect.height()));
        x += w + gap;
        ui.interact(r, id.with(k), Sense::click_and_drag());
        // A knob's menu on a long press: Reset, MIDI link, Add automation track (the panel adds it).
        crate::ui::widgets::add_field(ui, id, id.with(k), r, spec.menu.unwrap_or(spec.param));
        let count = spec.count;
        let current =
            ((count - 1) as f32 * module.params[spec.param].clamp(0.0, 1.0)).round() as usize;
        let (acc_id, down_id) = (id.with((k, "acc")), id.with((k, "down")));
        let axis_id = id.with((k, "axis"));
        let mut next = current;
        // A long list (the seeds) goes faster than a short one.
        let step = if count > 100 { m.u(0.15) } else { m.u(0.7) };
        for touch in touches(ui, id.with(k)) {
            match touch {
                Touch::Press(_) => ui.data_mut(|d| {
                    d.insert_temp(acc_id, 0.0f32);
                    d.insert_temp(down_id, true);
                    d.remove::<bool>(axis_id);
                }),
                Touch::Drag(_, delta) => {
                    // A drag that starts sideways is no scrub: only an up and down drag turns the switch.
                    let vertical = ui.data_mut(|d| {
                        *d.get_temp_mut_or_insert_with(axis_id, || delta.y.abs() >= delta.x.abs())
                    });
                    if !vertical {
                        continue;
                    }
                    let mut acc: f32 = ui.data(|d| d.get_temp(acc_id)).unwrap_or(0.0);
                    acc -= delta.y;
                    while acc >= step {
                        next = (next + 1).min(count - 1);
                        acc -= step;
                    }
                    while acc <= -step {
                        next = next.saturating_sub(1);
                        acc += step;
                    }
                    ui.data_mut(|d| d.insert_temp(acc_id, acc));
                }
                Touch::Release { tap, .. } => {
                    if tap {
                        if let Some((tap_param, tap_names)) = spec.tap {
                            let n = tap_names.len();
                            let at = ((n - 1) as f32 * module.params[tap_param].clamp(0.0, 1.0))
                                .round() as usize;
                            module.params[tap_param] = ((at + 1) % n) as f32 / (n - 1) as f32;
                            changed.push(tap_param);
                            crate::haptics::fine(ui.ctx());
                        } else {
                            next = (next + 1) % count;
                        }
                    }
                    ui.data_mut(|d| d.remove::<bool>(down_id));
                }
            }
        }
        if next != current {
            crate::haptics::fine(ui.ctx());
            module.params[spec.param] = next as f32 / (count - 1) as f32;
            changed.push(spec.param);
        }
        let pressed = ui.data(|d| d.get_temp::<bool>(down_id)).unwrap_or(false);
        // Dark on the group's light plate.
        let fill = Color32::from_black_alpha(if pressed { 120 } else { 80 });
        ui.painter().rect_filled(r, m.u(0.4), fill);
        let text = colors.text.to_color32();
        // A switch that taps another param (LENGTH: a drag scrubs the length, a tap goes through the rates) shows its
        // caption in the middle, its own value on the left and the tapped one on the right.
        if let Some((tap_param, tap_names)) = spec.tap {
            let n = tap_names.len();
            let at = ((n - 1) as f32 * module.params[tap_param].clamp(0.0, 1.0)).round() as usize;
            let painter = ui.painter();
            painter.text(
                pos2(r.left() + m.u(0.5), r.center().y),
                Align2::LEFT_CENTER,
                (spec.name)(next.min(count - 1)),
                m.font_id(FontSize::Pt10),
                ink,
            );
            painter.text(
                r.center(),
                Align2::CENTER_CENTER,
                spec.caption,
                m.font_id(FontSize::Pt8),
                text.gamma_multiply(0.5),
            );
            painter.text(
                pos2(r.right() - m.u(0.5), r.center().y),
                Align2::RIGHT_CENTER,
                tap_names[at],
                m.font_id(FontSize::Pt10),
                ink,
            );
            continue;
        }
        let value = (spec.name)(next.min(count - 1));
        // The caption only shows where it fits beside the value (a narrow switch shows just its value).
        let painter = ui.painter();
        let width_of = |s: &str, font: FontSize, colour: Color32| {
            painter
                .layout_no_wrap(s.to_string(), m.font_id(font), colour)
                .size()
                .x
        };
        let caption_w = width_of(spec.caption, FontSize::Pt8, text);
        let value_w = width_of(&value, FontSize::Pt10, ink);
        if caption_w + value_w + m.u(0.7) <= r.width() {
            painter.text(
                pos2(r.left() + m.u(0.4), r.center().y),
                Align2::LEFT_CENTER,
                spec.caption,
                m.font_id(FontSize::Pt8),
                text.gamma_multiply(0.5),
            );
        }
        painter.text(
            pos2(r.right() - m.u(0.4), r.center().y),
            Align2::RIGHT_CENTER,
            value,
            m.font_id(FontSize::Pt10),
            ink,
        );
    }
    changed
}

const LENGTHS: [&str; 16] = [
    "1", "2", "3", "4", "5", "6", "7", "8", "9", "10", "11", "12", "13", "14", "15", "16",
];

/// The filter envelope's form as a scrub switch, centred in its cell.
fn env_scrub(
    ui: &mut Ui,
    cx: &UiCtx,
    id: Id,
    rect: Rect,
    module: &mut ModuleInstance,
    _: &mut PanelState,
    ink: Color32,
) -> Vec<usize> {
    let r = Rect::from_center_size(rect.center(), vec2(rect.width(), cx.m.u(SCRUB)));
    scrub_row(
        ui,
        cx,
        id,
        r,
        module,
        ink,
        &[names(
            s::ENV_SHAPE,
            "ENV",
            &["EXP", "LIN", "REVERSE", "PUMP", "BOUNCE"],
        )],
    )
}

/// The filter's type as a scrub switch, centred in its cell.
fn filter_scrub(
    ui: &mut Ui,
    cx: &UiCtx,
    id: Id,
    rect: Rect,
    module: &mut ModuleInstance,
    _: &mut PanelState,
    ink: Color32,
) -> Vec<usize> {
    let r = Rect::from_center_size(rect.center(), vec2(rect.width(), cx.m.u(SCRUB)));
    scrub_row(
        ui,
        cx,
        id,
        r,
        module,
        ink,
        &[names(
            s::SLOPE,
            "FILTER",
            &[
                "LP 24", "LP 18", "LP 12", "LP 12 PK", "LP 6", "BAND", "BAND 12", "HIGH",
                "HIGH 12", "NOTCH",
            ],
        )],
    )
}

/// The params whose turn writes the pattern again while LIVE is on.
const LIVE_PARAMS: [usize; 6] = [
    s::DENSITY,
    s::JUMPS,
    s::ACCENTS,
    s::SLIDES,
    s::SCALE,
    s::LENGTH,
];

/// Row one: the pattern slot, the seed and LIVE. A new seed writes the slot's pattern from it at once; with LIVE on,
/// a turn of the generator's macros writes it again from the same seed, so one setting always gives one pattern.
fn scrubs_pattern(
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
    // The pattern scrubber has a fifth item, CHAIN: it shows the chain in the visualiser. A to D show (and edit) that
    // pattern; the chain goes on playing whichever is shown. Its value is derived from the slot and the chain view.
    let slots = ["A", "B", "C", "D", "CHAIN"];
    let shown = if module.params[s::CHAIN_VIEW] >= 0.5 {
        4
    } else {
        s::slot_of(module.params[s::SLOT])
    };
    module.params[s::PATTERN_VIEW] = shown as f32 / 4.0;
    // PAT over SEED, two small switches that stand beside the die (owner, day 14).
    let half = (rect.height() - cx.m.u(0.25)) / 2.0;
    let upper = Rect::from_min_size(rect.min, vec2(rect.width(), half));
    let lower = Rect::from_min_size(
        pos2(rect.left(), rect.bottom() - half),
        vec2(rect.width(), half),
    );
    let mut changed = scrub_row(
        ui,
        cx,
        id,
        upper,
        module,
        ink,
        &[Spec {
            menu: Some(s::SLOT),
            ..names(s::PATTERN_VIEW, "PAT", &slots)
        }],
    );
    changed.extend(scrub_row(
        ui,
        cx,
        id.with("seed"),
        lower,
        module,
        ink,
        &[Spec {
            param: s::SEED,
            caption: "SEED",
            count: s::SEEDS,
            name: Box::new(|i| format!("#{}", i + 1)),
            span: 1.0,
            menu: None,
            tap: None,
        }],
    ));
    if let Some(at) = changed.iter().position(|&p| p == s::PATTERN_VIEW) {
        changed.remove(at);
        let picked = (module.params[s::PATTERN_VIEW] * 4.0).round() as usize;
        let chain_view = if picked == 4 { 1.0 } else { 0.0 };
        if (module.params[s::CHAIN_VIEW] - chain_view).abs() > 1e-6 {
            module.params[s::CHAIN_VIEW] = chain_view;
            changed.push(s::CHAIN_VIEW);
        }
        if picked < 4 {
            module.params[s::SLOT] = picked as f32 / 3.0;
            changed.push(s::SLOT);
        }
    }
    let macros: Vec<f32> = LIVE_PARAMS.iter().map(|&i| module.params[i]).collect();
    let before: Option<Vec<f32>> = ui.data(|d| d.get_temp(id.with("macros")));
    ui.data_mut(|d| d.insert_temp(id.with("macros"), macros.clone()));
    let turned = before.is_some_and(|b| b != macros);
    let new_seed = changed.contains(&s::SEED);
    if module.params[s::LOCK] <= 0.5 && (new_seed || (turned && module.params[s::LIVE] > 0.5)) {
        let slot = s::slot_of(module.params[s::SLOT]);
        let generator = s::Generator::from_params(&module.params);
        let pattern = s::generate(s::seed_of(module.params[s::SEED]), generator);
        changed.extend(write(&mut module.params, slot, &pattern));
    }
    changed
}

/// The scale, the root, the octave and the transpose.
fn scrubs_key(
    ui: &mut Ui,
    cx: &UiCtx,
    id: Id,
    rect: Rect,
    module: &mut ModuleInstance,
    _: &mut PanelState,
    ink: Color32,
) -> Vec<usize> {
    let mut scale = names(s::SCALE, "SCALE", &s::SCALES);
    scale.span = 1.8;
    let mut root = names(s::ROOT, "KEY", &s::ROOTS);
    root.span = 0.9;
    let mut octave = numbers(s::OCTAVE, "OCT", 5, -2, "");
    octave.span = 0.75;
    let mut transpose = numbers(s::TRANSPOSE, "TRANSP", 25, -12, "");
    transpose.span = 1.0;
    scrub_row(
        ui,
        cx,
        id,
        rect,
        module,
        ink,
        &[scale, root, octave, transpose],
    )
}

/// The length (a tap goes through the rates), the direction and the loop.
fn scrubs_play(
    ui: &mut Ui,
    cx: &UiCtx,
    id: Id,
    rect: Rect,
    module: &mut ModuleInstance,
    _: &mut PanelState,
    ink: Color32,
) -> Vec<usize> {
    let length = Spec {
        tap: Some((s::RATE, &s::RATE_NAMES)),
        span: 2.0,
        ..names(s::LENGTH, "LENGTH", &LENGTHS)
    };
    let mut dir = names(s::DIRECTION, "DIR", &["FWD", "BWD", "PING", "RAND"]);
    dir.span = 1.0;
    let mut looped = names(s::LOOP, "LOOP", &["RST", "FREE"]);
    looped.span = 0.9;
    scrub_row(ui, cx, id, rect, module, ink, &[length, dir, looped])
}

/// Where the roll's parts lie in `rect`: the keys, the grid, and the two strips under it (accents, slides).
struct Layout {
    grid: Rect,
    /// The three strips under the grid, top to bottom: accent, slide, tie.
    strips: [Rect; 3],
}

impl Layout {
    /// `compact`: the pattern only to look at (EXPAND off): no strips under the grid.
    fn new(rect: Rect, m: &crate::metrics::Metrics, compact: bool) -> Self {
        let strip = if compact { 0.0 } else { m.u(STRIP) };
        let roll = Rect::from_min_max(
            rect.min,
            pos2(
                rect.right(),
                rect.bottom() - 3.0 * strip - if compact { 0.0 } else { m.u(0.2) },
            ),
        );
        // No keyboard and no labels (owner, day 12): the grid has the full width.
        let keys_w = 0.0;
        let grid = Rect::from_min_max(pos2(roll.left() + keys_w, roll.top()), roll.right_bottom());
        let cell = |row: f32| {
            Rect::from_min_size(
                pos2(grid.left(), roll.bottom() + m.u(0.1) + row * strip),
                vec2(grid.width(), strip),
            )
        };
        Self {
            grid,
            strips: [cell(0.0), cell(1.0), cell(2.0)],
        }
    }

    /// The strip (0 accent, 1 slide, 2 tie) a point lies in.
    fn strip_at(&self, y: f32) -> Option<usize> {
        self.strips
            .iter()
            .position(|r| y >= r.top() && y <= r.bottom())
    }

    fn row_height(&self) -> f32 {
        self.grid.height() / ROWS as f32
    }

    fn column(&self, x: f32) -> usize {
        (((x - self.grid.left()) / (self.grid.width() / s::STEPS as f32))
            .floor()
            .max(0.0) as usize)
            .min(s::STEPS - 1)
    }
}

/// The scale degree whose key lies nearest to semitone `semitone` over the root.
fn degree_near(scale: usize, semitone: i32) -> u8 {
    (0..s::degrees(scale))
        .min_by_key(|&d| (s::key_of(0, scale, d) - semitone).abs())
        .unwrap_or(0) as u8
}

/// The entry names of the chain's palette and cells: empty, A to D, FILL.
const CHAIN_NAMES: [&str; 6] = ["-", "A", "B", "C", "D", "FILL"];

/// The chain: a palette (the brush: A, B, C, D, FILL or an eraser) over the 16 cells. A finger on a cell paints the
/// brush into it, dragging across cells paints each; a cell that already holds the brush is cleared instead (the whole
/// swipe then clears). The chain ends at the first empty cell; the cell that plays shows lit.
fn chain_grid(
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
    let (m, colors) = (cx.m, &cx.theme.colors);
    let text = colors.text.to_color32();
    let gap = m.u(0.3);
    // Laid out like a recorder: a head (caption, length, play switch), the chain as a strip of small blocks, and
    // under it big keys that append a pattern at the end. No brush, no empty giant cells.
    let inner = rect.shrink2(vec2(m.u(0.35), m.u(0.35)));
    let head_h = m.u(1.5);
    let head = Rect::from_min_size(inner.min, vec2(inner.width(), head_h));
    let switch = Rect::from_min_size(
        pos2(head.right() - m.u(3.8), head.top()),
        vec2(m.u(3.8), head_h),
    );
    let cols = 8usize;
    let rows = s::CHAIN_STEPS / cols;
    let block_h = m.u(2.6);
    let strip = Rect::from_min_size(
        pos2(inner.left(), head.bottom() + gap * 2.0),
        vec2(
            inner.width(),
            block_h * rows as f32 + gap * (rows - 1) as f32,
        ),
    );
    let block_w = (strip.width() - gap * (cols - 1) as f32) / cols as f32;
    let block = |i: usize| {
        let (r, c) = (i / cols, i % cols);
        Rect::from_min_size(
            pos2(
                strip.left() + c as f32 * (block_w + gap),
                strip.top() + r as f32 * (block_h + gap),
            ),
            vec2(block_w, block_h),
        )
    };
    // Keys: A B C D FILL and a back key, two rows of three, taking the rest of the room.
    let keys = Rect::from_min_max(pos2(inner.left(), strip.bottom() + gap * 3.0), inner.max);
    let (key_cols, key_rows) = (3usize, 2usize);
    let key_w = (keys.width() - gap * (key_cols - 1) as f32) / key_cols as f32;
    let key_h = ((keys.height() - gap) / key_rows as f32).min(m.u(5.0));
    let key = |k: usize| {
        let (r, c) = (k / key_cols, k % key_cols);
        Rect::from_min_size(
            pos2(
                keys.left() + c as f32 * (key_w + gap),
                keys.top() + r as f32 * (key_h + gap),
            ),
            vec2(key_w, key_h),
        )
    };
    ui.interact(rect, id, Sense::click_and_drag());
    let mut changed = Vec::new();
    let len = s::chain_len(&module.params);
    let read =
        |params: &[f32]| -> Vec<u8> { (0..len).map(|i| s::chain_entry(params, i)).collect() };
    for touch in touches(ui, id) {
        let Touch::Release { at, tap: true, .. } = touch else {
            continue;
        };
        let mut list = read(&module.params);
        let mut edited = false;
        if switch.contains(at) {
            let on = module.params[s::CHAIN_ON] < 0.5;
            module.params[s::CHAIN_ON] = if on { 1.0 } else { 0.0 };
            changed.push(s::CHAIN_ON);
            crate::haptics::toggle(ui.ctx(), on);
        } else if let Some(k) = (0..6).find(|&k| key(k).contains(at)) {
            if k < 5 && list.len() < s::CHAIN_STEPS {
                list.push(k as u8 + 1);
                edited = true;
            } else if k == 5 && !list.is_empty() {
                list.pop();
                edited = true;
            }
        } else if let Some(i) = (0..len).find(|&i| block(i).contains(at)) {
            // A block that is tapped leaves the chain, and the ones after it move up.
            list.remove(i);
            edited = true;
        }
        if edited {
            for i in 0..s::CHAIN_STEPS {
                let v = list.get(i).copied().unwrap_or(0);
                if s::chain_entry(&module.params, i) != v {
                    changed.push(s::set_chain_entry(&mut module.params, i, v));
                }
            }
            crate::haptics::play(ui.ctx(), crate::haptics::Kind::Tick);
        }
    }
    changed.dedup();
    let playing = super::live_analysis_fast(ui, module.instance_id)
        .and_then(|slab| slab.get(14).copied())
        .filter(|&v| v >= 0.0)
        .map(|v| v as usize);
    let len = s::chain_len(&module.params);
    let chain_on = module.params[s::CHAIN_ON] >= 0.5;
    let painter = ui.painter();
    let dark = Color32::from_black_alpha(230);
    painter.text(
        pos2(head.left() + m.u(0.1), head.center().y),
        Align2::LEFT_CENTER,
        "CHAIN",
        m.font_id(FontSize::Pt10),
        text.gamma_multiply(0.7),
    );
    painter.text(
        pos2(switch.left() - m.u(0.5), head.center().y),
        Align2::RIGHT_CENTER,
        if len == 0 {
            "EMPTY".to_string()
        } else {
            format!("{len} / {}", s::CHAIN_STEPS)
        },
        m.font_id(FontSize::Pt10),
        text.gamma_multiply(0.5),
    );
    painter.rect_filled(
        switch,
        m.u(0.5),
        if chain_on {
            ink
        } else {
            Color32::from_black_alpha(90)
        },
    );
    painter.text(
        switch.center(),
        Align2::CENTER_CENTER,
        if chain_on { "PLAYING" } else { "OFF" },
        m.font_id(FontSize::Pt10),
        if chain_on {
            dark
        } else {
            text.gamma_multiply(0.6)
        },
    );
    for i in 0..s::CHAIN_STEPS {
        let r = block(i);
        let entry = s::chain_entry(&module.params, i);
        if i >= len {
            painter.rect_filled(r, m.u(0.4), Color32::from_black_alpha(40));
            continue;
        }
        let lit = chain_on && playing == Some(i);
        painter.rect_filled(
            r,
            m.u(0.4),
            ink.gamma_multiply(if lit { 1.0 } else { 0.85 }),
        );
        if lit {
            painter.rect_stroke(
                r,
                m.u(0.4),
                Stroke::new(m.u(0.2), Color32::WHITE),
                eframe::egui::StrokeKind::Inside,
            );
        }
        painter.text(
            r.center(),
            Align2::CENTER_CENTER,
            CHAIN_NAMES[usize::from(entry)],
            m.font_id(FontSize::Pt14),
            if lit {
                dark
            } else {
                Color32::from_black_alpha(190)
            },
        );
    }
    painter.text(
        pos2(keys.left() + m.u(0.1), keys.top() - gap * 1.5),
        Align2::LEFT_CENTER,
        "TAP TO ADD   -   TAP A BLOCK TO REMOVE IT",
        m.font_id(FontSize::Pt8),
        text.gamma_multiply(0.4),
    );
    for k in 0..6 {
        let r = key(k);
        painter.rect_filled(r, m.u(0.6), Color32::from_black_alpha(85));
        painter.text(
            r.center(),
            Align2::CENTER_CENTER,
            if k == 5 { "DEL" } else { CHAIN_NAMES[k + 1] },
            m.font_id(FontSize::Pt14),
            if k == 5 {
                text.gamma_multiply(0.6)
            } else {
                ink
            },
        );
    }
    changed
}

/// The piano roll of the pattern, with its two strips; a tap edits a step.
fn roll(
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
    let (m, colors) = (cx.m, &cx.theme.colors);
    // With EXPAND off the roll is a picture of the pattern: no strips, and no editing at that size.
    let compact = module.params[s::EXPAND_VIEW] < 0.5;
    let layout = Layout::new(rect, m, compact);
    let slot = s::slot_of(module.params[s::SLOT]);
    let scale = s::scale_index(module.params[s::SCALE]);
    let length = s::length_of(module.params[s::LENGTH]);
    let mut pattern = s::read_pattern(&module.params, slot);
    let mut ties = s::tie_mask(&module.params, slot);
    let (mut changed, mut tie_changed) = (Vec::new(), false);
    if !compact {
        ui.interact(rect, id, Sense::click_and_drag());
    }
    let paint_id = id.with("paint");
    for touch in touches(ui, id).into_iter().filter(|_| !compact) {
        // A press or a drag over a strip paints it: the first step's new state (the opposite of what it had) goes on
        // every step the finger passes, so one swipe fills or clears a run.
        let (at, first) = match touch {
            Touch::Press(at) => (Some(at), true),
            Touch::Drag(at, _) => (Some(at), false),
            Touch::Release { tap, at, .. } => {
                // A swipe over the bars that painted something ends with a falling tick.
                if ui
                    .data_mut(|d| d.remove_temp::<(usize, bool)>(paint_id))
                    .is_some()
                    && !tap
                {
                    crate::haptics::play(ui.ctx(), crate::haptics::Kind::DragEnd);
                }
                if tap && layout.strip_at(at.y).is_none() && layout.grid.contains(at) {
                    let i = layout.column(at.x);
                    if i < length {
                        let row =
                            ((layout.grid.bottom() - at.y) / layout.row_height()).floor() as i32;
                        let degree = degree_near(scale, row.clamp(0, ROWS as i32 - 1));
                        if !pattern[i].rest && pattern[i].degree == degree {
                            pattern[i] = s::Step::REST;
                        } else {
                            pattern[i] = s::Step {
                                rest: false,
                                degree,
                                ..pattern[i]
                            };
                        }
                        changed.push(i);
                        // A note set or taken away is struck like a key.
                        crate::haptics::play(ui.ctx(), crate::haptics::Kind::Key);
                    }
                }
                (None, false)
            }
        };
        let Some(at) = at else { continue };
        let Some(strip) = layout.strip_at(at.y) else {
            continue;
        };
        let i = layout.column(at.x);
        if i >= length || pattern[i].rest {
            continue;
        }
        let now = [pattern[i].accent, pattern[i].slide, ties >> i & 1 == 1][strip];
        let value = if first {
            let v = !now;
            ui.data_mut(|d| d.insert_temp(paint_id, (strip, v)));
            v
        } else {
            match ui.data(|d| d.get_temp::<(usize, bool)>(paint_id)) {
                Some((painting, v)) if painting == strip => v,
                _ => continue,
            }
        };
        // A slide and a tie lead into the next step: the last one has none.
        if strip > 0 && i + 1 >= length {
            continue;
        }
        if now != value {
            // The first bar of a swipe grabs (a rise), each further one ticks.
            let kind = if first {
                crate::haptics::Kind::DragStart
            } else {
                crate::haptics::Kind::Tick
            };
            crate::haptics::play(ui.ctx(), kind);
            match strip {
                0 => pattern[i].accent = value,
                1 => pattern[i].slide = value,
                _ => {
                    ties = if value {
                        ties | (1 << i)
                    } else {
                        ties & !(1 << i)
                    };
                    tie_changed = true;
                }
            }
            if strip < 2 {
                changed.push(i);
            }
            crate::haptics::fine(ui.ctx());
        }
    }
    let mut written = Vec::new();
    for i in changed {
        let at = s::PATTERN0 + slot * s::STEPS + i;
        module.params[at] = s::encode(pattern[i]);
        written.push(at);
    }
    if tie_changed {
        let at = s::TIE0 + slot;
        module.params[at] = s::tie_value(ties);
        written.push(at);
    }
    draw_roll(ui, cx, &layout, ink, &pattern, ties, scale, length, module);
    let _ = colors;
    written
}

#[allow(clippy::too_many_arguments)]
fn draw_roll(
    ui: &mut Ui,
    cx: &UiCtx,
    layout: &Layout,
    ink: Color32,
    pattern: &[s::Step; s::STEPS],
    ties: u16,
    scale: usize,
    length: usize,
    module: &ModuleInstance,
) {
    let (m, colors) = (cx.m, &cx.theme.colors);
    let text = colors.text.to_color32();
    let painter = ui.painter();
    let (grid, rh) = (layout.grid, layout.row_height());
    painter.rect_filled(grid, m.u(0.3), Color32::from_black_alpha(80));
    let root = (module.params[s::ROOT] * 11.0).round() as i32;
    let lit: Vec<i32> = (0..s::degrees(scale))
        .map(|d| s::key_of(0, scale, d))
        .collect();
    for row in 0..ROWS {
        let top = grid.bottom() - (row as f32 + 1.0) * rh;
        let r = Rect::from_min_size(pos2(grid.left(), top), vec2(grid.width(), rh));
        let black = matches!((row as i32 + root).rem_euclid(12), 1 | 3 | 6 | 8 | 10);
        if black {
            painter.rect_filled(r, 0.0, Color32::from_black_alpha(40));
        }
        // The scale's rows are a little lighter; the root of each octave carries its note name at the left.
        if lit.contains(&(row as i32)) {
            painter.rect_filled(r, 0.0, text.gamma_multiply(0.07));
        }
    }
    let w = grid.width() / s::STEPS as f32;
    for i in 0..=s::STEPS {
        let x = grid.left() + i as f32 * w;
        painter.line_segment(
            [pos2(x, grid.top()), pos2(x, grid.bottom())],
            Stroke::new(
                m.u(if i % 4 == 0 { 0.05 } else { 0.025 }),
                text.gamma_multiply(if i % 4 == 0 { 0.32 } else { 0.12 }),
            ),
        );
    }
    // The steps past the length are dimmed.
    if length < s::STEPS {
        painter.rect_filled(
            Rect::from_min_max(
                pos2(grid.left() + length as f32 * w, grid.top()),
                grid.right_bottom(),
            ),
            0.0,
            Color32::from_black_alpha(90),
        );
    }
    let row_of =
        |step: &s::Step| (s::key_of(0, scale, usize::from(step.degree)) as usize).min(ROWS - 1);
    for (i, step) in pattern.iter().enumerate().take(length) {
        let x = grid.left() + i as f32 * w;
        // The three strips look different (owner, day 12): ACCENT is a white outline only, SLIDE a bar filled in the
        // channel colour, TIE a white arc that reaches over to the next step.
        let bar = |strip: Rect, kind: usize, on: bool, joined: bool| {
            let h = strip.height() * 0.7;
            let top = strip.center().y - h * 0.5;
            let cell = Rect::from_min_max(pos2(x + w * 0.05, top), pos2(x + w * 0.95, top + h));
            painter.rect_filled(cell, m.u(0.3), text.gamma_multiply(0.07));
            if !on {
                // The first cell of an empty strip carries a faint sign of what the strip is (no words, no room lost).
                if i == 0 {
                    let c = cell.center();
                    let faint = Color32::from_white_alpha(70);
                    match kind {
                        0 => {
                            painter.rect_stroke(
                                Rect::from_center_size(c, vec2(w * 0.5, h * 0.45)),
                                m.u(0.2),
                                Stroke::new(m.u(0.06), faint),
                                StrokeKind::Inside,
                            );
                        }
                        1 => {
                            painter.rect_filled(
                                Rect::from_center_size(c, vec2(w * 0.5, h * 0.45)),
                                m.u(0.2),
                                ink.gamma_multiply(0.35),
                            );
                        }
                        _ => {
                            let pts: Vec<Pos2> = (0..=10)
                                .map(|k| {
                                    let u = k as f32 / 10.0;
                                    pos2(
                                        c.x - w * 0.25 + w * 0.5 * u,
                                        c.y - h * 0.1 + 4.0 * u * (1.0 - u) * h * 0.3,
                                    )
                                })
                                .collect();
                            painter.add(Shape::line(pts, Stroke::new(m.u(0.06), faint)));
                        }
                    }
                }
                return;
            }
            let white = Color32::from_gray(235);
            match kind {
                0 => {
                    painter.rect_stroke(
                        cell.shrink(m.u(0.04)),
                        m.u(0.3),
                        Stroke::new(m.u(0.09), white),
                        StrokeKind::Inside,
                    );
                }
                1 => {
                    let r = Rect::from_min_max(
                        cell.min,
                        pos2(x + w * if joined { 1.05 } else { 0.95 }, cell.bottom()),
                    );
                    painter.rect_filled(r, m.u(0.3), ink);
                }
                _ => {
                    // The arc: from the middle of this cell, dipping, to the middle of the next one (to the cell's
                    // end on the last step).
                    let from = pos2(cell.center().x, cell.center().y - h * 0.1);
                    let to = pos2(
                        if joined || i + 1 < s::STEPS {
                            cell.center().x + w
                        } else {
                            cell.right()
                        },
                        from.y,
                    );
                    let points: Vec<Pos2> = (0..=12)
                        .map(|k| {
                            let u = k as f32 / 12.0;
                            pos2(
                                from.x + (to.x - from.x) * u,
                                from.y + (4.0 * u * (1.0 - u)) * h * 0.55,
                            )
                        })
                        .collect();
                    painter.add(Shape::line(points, Stroke::new(m.u(0.12), white)));
                    painter.circle_filled(from, m.u(0.14), white);
                    painter.circle_filled(to, m.u(0.14), white);
                }
            }
        };
        let next_has = |f: &dyn Fn(&s::Step) -> bool, bit: Option<bool>| {
            i + 1 < length
                && match bit {
                    Some(b) => b && !pattern[i + 1].rest,
                    None => f(&pattern[i + 1]) && !pattern[i + 1].rest,
                }
        };
        let tie_on = ties >> i & 1 == 1 && !step.rest;
        bar(
            layout.strips[0],
            0,
            step.accent && !step.rest,
            step.accent && !step.rest && next_has(&|n| n.accent, None),
        );
        bar(
            layout.strips[1],
            1,
            step.slide && !step.rest,
            step.slide && !step.rest && next_has(&|n| n.slide, None),
        );
        bar(
            layout.strips[2],
            2,
            tie_on,
            tie_on && next_has(&|_| false, Some(ties >> (i + 1) & 1 == 1)),
        );
        if step.rest {
            continue;
        }
        let row = row_of(step);
        let top = grid.bottom() - (row as f32 + 1.0) * rh;
        let note =
            Rect::from_min_size(pos2(x + w * 0.06, top + rh * 0.1), vec2(w * 0.88, rh * 0.8));
        // A slide note is the full channel colour, a plain note a little softer; an accent is only a white outline.
        let colour = if step.slide {
            ink
        } else {
            ink.gamma_multiply(0.6)
        };
        // A slide: a smooth ribbon from the middle of this note to the middle of the next one, drawn under both so it
        // grows out of the first and melts into the second.
        if step.slide
            && let Some(next) = pattern.get(i + 1).filter(|n| !n.rest && i + 1 < length)
        {
            let ny = grid.bottom() - (row_of(next) as f32 + 0.5) * rh;
            let from = pos2(note.center().x, note.center().y);
            let to = pos2(x + w + w * 0.5, ny);
            slide_ribbon(painter, from, to, note.height(), colour);
        }
        // The note is a lit bar: a soft glow around it, the body, a bright upper half and a darker lower edge, so
        // that it looks round and sharp instead of a flat patch (owner, day 13).
        let radius = m.u(0.16);
        painter.rect_filled(
            note.expand(m.u(0.1)),
            radius + m.u(0.1),
            ink.gamma_multiply(if step.accent { 0.1 } else { 0.2 }),
        );
        if step.accent {
            painter.rect_filled(note, radius, ink.gamma_multiply(0.12));
        } else {
            painter.rect_filled(note, radius, colour);
            let upper = Rect::from_min_max(
                note.min + vec2(m.u(0.06), m.u(0.06)),
                pos2(note.right() - m.u(0.06), note.center().y),
            );
            painter.rect_filled(
                upper,
                radius * 0.7,
                Color32::from_white_alpha(if step.slide { 46 } else { 34 }),
            );
            painter.rect_stroke(
                note,
                radius,
                Stroke::new(m.u(0.04), Color32::from_black_alpha(90)),
                StrokeKind::Inside,
            );
        }
        // A tied note holds on into the next step: the bar runs on to the next note, with no new start between.
        if tie_on && i + 1 < length && !pattern[i + 1].rest {
            painter.rect_filled(
                Rect::from_min_max(
                    pos2(note.right() - m.u(0.1), note.top() + note.height() * 0.2),
                    pos2(x + w + w * 0.08, note.bottom() - note.height() * 0.2),
                ),
                m.u(0.05),
                colour,
            );
        }
        if step.accent {
            painter.rect_stroke(
                note,
                m.u(0.12),
                Stroke::new(m.u(0.06), Color32::from_gray(235)),
                StrokeKind::Outside,
            );
        }
    }
    // The step that sounds now: a faint column.
    // While the chain plays, the pattern that sounds is the chain's, so the column only runs on the pattern shown if it is
    // the one that sounds (a fill takes the pattern of the closest slot before it).
    let sounding = |slab: &[f32]| -> bool {
        let Some(&idx) = slab.get(14).filter(|&&v| v >= 0.0) else {
            return true;
        };
        let idx = idx as usize;
        (0..=idx)
            .rev()
            .map(|i| s::chain_entry(&module.params, i))
            .find(|&e| (1..=4).contains(&e))
            .is_none_or(|e| usize::from(e) - 1 == s::slot_of(module.params[s::SLOT]))
    };
    if let Some(slab) = super::live_analysis_fast(ui, module.instance_id)
        && let Some(&at) = slab.first()
        && at >= 0.0
        && sounding(&slab)
    {
        let i = at as usize;
        // A fill plays: the whole roll takes the colour, so the variation is easy to see (and hear).
        if slab.get(2).is_some_and(|&f| f > 0.5) {
            ui.painter()
                .rect_filled(grid, m.u(0.3), ink.gamma_multiply(0.14));
            ui.painter().text(
                pos2(grid.right() - m.u(0.4), grid.top() + m.u(0.4)),
                Align2::RIGHT_TOP,
                "FILL",
                m.font_id(FontSize::Pt10),
                ink,
            );
        }
        let column = Rect::from_min_size(
            pos2(grid.left() + i as f32 * w, grid.top()),
            vec2(w, grid.height()),
        );
        ui.painter()
            .rect_filled(column, 0.0, Color32::from_white_alpha(16));
    }
}

/// A slide between two notes: an S-shaped ribbon that leaves the first note and flows into the second, as thick as the
/// notes at both ends and thinner in between (like the glide of the sound), so it melts into the notes.
fn slide_ribbon(
    painter: &eframe::egui::Painter,
    from: Pos2,
    to: Pos2,
    thick: f32,
    colour: Color32,
) {
    const STEPS: usize = 16;
    let mut mesh = eframe::egui::Mesh::default();
    let (mut top, mut bottom) = (Vec::with_capacity(STEPS + 1), Vec::with_capacity(STEPS + 1));
    for i in 0..=STEPS {
        let u = i as f32 / STEPS as f32;
        // Smoothstep: flat at both ends, so the ribbon runs level into each note.
        let e = u * u * (3.0 - 2.0 * u);
        let centre = pos2(from.x + (to.x - from.x) * u, from.y + (to.y - from.y) * e);
        // The half thickness: as thick as a note at the ends, a third of that in the middle.
        let half = thick * 0.5 * (0.3 + 0.7 * (2.0 * u - 1.0).powi(2));
        // The ribbon's width lies across its direction, so a steep slide keeps its body (not just a hairline).
        let tangent = vec2(to.x - from.x, (to.y - from.y) * 6.0 * u * (1.0 - u));
        let normal = vec2(-tangent.y, tangent.x) / tangent.length().max(1e-3);
        mesh.colored_vertex(centre - normal * half, colour);
        top.push(mesh.vertices.len() as u32 - 1);
        mesh.colored_vertex(centre + normal * half, colour);
        bottom.push(mesh.vertices.len() as u32 - 1);
    }
    for i in 0..STEPS {
        mesh.add_triangle(top[i], top[i + 1], bottom[i]);
        mesh.add_triangle(top[i + 1], bottom[i + 1], bottom[i]);
    }
    painter.add(eframe::egui::Shape::mesh(mesh));
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every control of the card has its own `#n`: two controls with one number work as one.
    #[test]
    fn every_control_has_its_own_number() {
        let panel = panel();
        let mut ids: Vec<u32> = panel.root.leaves().iter().map(|l| l.id).collect();
        let count = ids.len();
        ids.sort_unstable();
        ids.dedup();
        assert_eq!(ids.len(), count, "a control number is used twice");
    }
}
