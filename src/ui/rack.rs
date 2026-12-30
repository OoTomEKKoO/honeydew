//! The rack side panel: one channel's module cards under a channel-coloured header bar, each card's ≡ menu, the Mix /
//! Post Gain / Wet Pan dialog (an instrument's level popup), `Add Module`, the SENDS section and, on an audio-record
//! channel, the audio-input row.
//!
//! [`RackPanel::show`] draws it in the rect it is given ([`rack_rect`]: 20 U at the content area's right) and edits the
//! channel in place. What the app must do about it comes back as [`RackActions`]: the param edits to send to the
//! engine, whether the engine needs the song again, where the Modules browser should insert, the modules copied, the
//! preset picker to open and a close request.
//! The geometry ([`flow`], [`content_rect`], [`ui_height`], [`level_popup_rect`]) and the effect on the rack of the
//! card menu ([`apply`]), of `Clear Rack` ([`clear`]), of a browser pick ([`insert`]) or `Paste` ([`paste`]) and of a
//! rack preset ([`load_rack`]) are pure functions.
//!
//! The clipboard is a list of modules: a card's `Copy` puts its one, and `Copy Rack` puts every module of the rack, the
//! instrument included, top to bottom, with all settings, with no message. The Modules picker's `Paste` row pastes.
//!
//! Instrument cards are effect cards with the instrument's height, icon 2 and the `Set Range` menu row. Their panel
//! (tab strip included) is the panel tree's business: the card only gives it the module area ([`content_rect`]).
//!
//! The card's preset button shows its module's preset name and opens the preset picker, as the rack menu's `Load Rack
//! preset` does; its ▶ is drawn only, with no next-preset step. Honeydew change (#149, 0.5.5): a plugin module's card
//! has them too, and its `Save preset`: a preset of its plugin's state.
//!
//! The cards' bound controls (module params, the enable toggle, the common params of the dialog) report their press and
//! their parameter menu's `Add automation track` as a [`Touch`], for the app's recent control. A card's `Delete` on a
//! module that automation lanes target leaves the module in place and asks the app to ask `Delete automation?`
//! ([`RackActions::ask_delete`]); so does `Clear Rack` ([`RackActions::ask_remove`]).
//!
//! A card's `Set Range` (`Set First Note` on a Slicer) learns the module's `ADD1` key range from the next keys played
//! ([`RackPanel::key_played`]); the SENDS section edits the channel's `SEND`s by the channels the host names
//! ([`RackPanel::targets`], [`send_targets`]); `Create FX Channel` asks the host ([`create_send`]).
//!
//! Honeydew's own: a dynamics card (a module that [takes a key](crate::song::ModuleInstance::takes_key), Lemon
//! Vocoder's too) has `Sidechain` in its ≡ menu, which picks the channel whose output keys its detector, or `Sidechain:
//! Off` ([`RackPanel::key_menu`]); its header shows the source's name. A Modulator's ≡ menu adds `Modulate recent
//! control` and `Clear target`, which set the param it drives ([`retarget`], a final song edit and so an undo step); its
//! header shows the target's name.

use std::collections::HashMap;

use eframe::egui::{
    Align2, Area, Color32, Event, FontId, Id, Mesh, Order, Painter, Pos2, Rangef, Rect, Sense,
    Shape, Stroke, Ui, Vec2, pos2, vec2,
};
use honeydew_audio::MeterSnapshot;
use honeydew_audio::device::{AudioCommand, ModuleKey, ModuleMeter};
use honeydew_audio::instrument::KEY_LEARN;
use honeydew_audio::sampler::SAMPLER;

use crate::audio_engine::settings;
use crate::audio_engine::slicer::plays_slices;
use crate::audio_engine::slicer_data::SliceData;
use crate::audio_engine::zones::Zones as KeyZones;
use crate::icons::{IconId, draw_icon};
use crate::metrics::{FontSize, Metrics};
use crate::midi::links;
use crate::panels::inst::soundfont_player::{self, Press, SoundFonts};
use crate::panels::inst::{slicer, three_osc};
use crate::panels::{self, PanelState, cstm};
use crate::panels::{BLOCK, DOUBLE_BLOCK, HALF_BLOCK};
use crate::params::{COMMON_PARAMS, ParamSpec, Role, module_spec};
use crate::project_files::PresetSource;
use crate::song::{
    AutomationTarget, Channel, ChannelKind, LaneKind, MidiSend, Modulation, ModuleInstance, Rack,
    SendState, Song, SynthKind, output_bus,
};
use crate::theme::channel_color;
use crate::ui::ctrl_menu::{CtrlAction, Touch};
use crate::ui::gesture;
use crate::ui::layout::{self, Node, Size};
use crate::ui::modules_browser::{InsertAt, Takes, add_module, paste_module};
use crate::ui::popup::{self, PopupItem};
use crate::ui::scroller::{self, Axis, Scroller, Y, Zones};
use crate::ui::widgets::{self, Button, Control, ParamMenu};
use crate::ui::{UiCtx, focus_lost, housing};

pub(crate) mod glyph;
pub(crate) mod lemon_card;
mod plugin_card;
mod strip;
#[cfg(test)]
mod tests;

// Sizes in U unless noted.
/// The header at the top, its 2 px border included: in a full-screen rack, and in a side one.
const HEADER_FULL: f32 = 1.75;
const HEADER_SIDE: f32 = 1.3;
/// The head in the housing, under its rim, and the trough of its three keys.
const HEADER_HOUSED: f32 = 1.72;
const HOUSED_KEYS: f32 = 4.7;
/// The margin on each side of the header and the card column: 1.5 U beside a 20 U rack, less as the rack narrows,
/// down to 0.5 U.
const MARGIN_MAX: f32 = 1.5;
const MARGIN_MIN: f32 = 0.5;
/// The gap between cards, trunc(0.35 U) px; the first card starts half of it under the header.
const CARD_GAP: f32 = crate::panels::BLOCK_GAP;
/// A card's header row; a minimized card is only that.
const CARD_HEADER: f32 = 1.5;
/// A card's corners.
const CARD_CORNER: f32 = 0.4;
/// The side rack's collapse tab: its size, its inset from the rack's left edge and its outline ring in device px, just
/// outside the pill.
const COLLAPSE: Vec2 = vec2(1.0, 1.6);
const COLLAPSE_INSET: f32 = 0.25;
const COLLAPSE_RING_PX: f32 = 2.0;
/// The collapse tab's icon size factor.
const COLLAPSE_ICON: f32 = 0.6;
/// The side rack's shadow over the view on its left, and its alpha at the rack's edge.
const SHADOW: f32 = 0.75;
const SHADOW_ALPHA: f32 = 0.28;
/// `Add Module`, the SENDS header, a send row and `Add Send`.
const ROW: f32 = 1.75;
/// Above the SENDS header, on the same plate.
const SENDS_GAP: f32 = 0.1875;
/// How much lower `Add Module` sits when there are no cards and no input row.
const EMPTY_DROP: f32 = 1.0;
/// The audio-input row above the cards, and its record button.
const INPUT_ROW: f32 = 4.0;
const INPUT_BUTTON: f32 = 2.0;
/// The Multiband Compressor's type id: its soloed band goes to the engine without a `CSTM`.
const MULTIBAND: u16 = 36;
/// The Note Echo's type id: its card shows whether echoes are pending.
const NOTE_ECHO: u16 = 47;
/// An icon button's disc: 0.7 × half the rect height.
const ICON_DISC: f32 = 0.7;
/// The header's ≡ and close X: their icons' size factor, and the X's disc, this × the square's side in radius.
const HEADER_BUTTON_ICON: f32 = 0.6;
const CLOSE_DISC: f32 = 0.375;
/// Icon size factors in the card header and the send row.
const HEADER_ICON: f32 = 0.6;
const SEND_ICON: f32 = 0.75;
/// The Mix / Post Gain / Wet Pan dialog: its size and content inset.
const DIALOG: Vec2 = vec2(10.0, 8.0);
const DIALOG_INSET: f32 = 0.25;
/// A send level's default: unity.
const SEND_UNITY: f32 = 0.85312;

/// The common params in the dialog's order, with the reserved indices the engine takes.
const COMMON: [(i32, ParamSpec); 3] = [
    (-3, COMMON_PARAMS[2]),
    (-2, COMMON_PARAMS[1]),
    (-1, COMMON_PARAMS[0]),
];

/// Honeydew change (GitHub #135): the SoundFont Player's card height in a phone-size window (its shorter side
/// under [`PHONE_SIDE`]), for longer sliders, where it was 8.5 U; in a portrait one, whose full-width rack
/// is too narrow for the ten labels side by side, they take two rows of five ([`soundfont_player::TWO_ROWS`]).
const SOUNDFONT_PHONE: f32 = BLOCK;
const SOUNDFONT_PORTRAIT: f32 = BLOCK;
/// The GMSynth's card height in a portrait phone window, where its tab strip shows two pages at once, one above the
/// other, each under its own tab strip: two strips and two pages of about 5.7 U, close to a landscape card's page.
const GMSYNTH_PORTRAIT: f32 = DOUBLE_BLOCK;
/// The same card with one page under one tab strip.
const GMSYNTH_SINGLE: f32 = BLOCK;
/// The shorter side of a phone-size window: phones are about 16 U across (U = 1/6 inch), tablets and a 1280 × 800
/// desktop window 25 U or more.
const PHONE_SIDE: f32 = 20.0;

/// The card height of module type `type_id` in U: half a block, a block or two ([`BLOCK`]). `None` for an unknown type.
pub fn ui_height(type_id: u16) -> Option<f32> {
    use honeydew_audio::{
        de_esser, denoise, dual_filter, dynamic_eq, fm_mod, half_time, lemon, modulator, mseg, ott,
        snake, sting, trance_gate, wavetable_osc,
    };
    Some(match type_id {
        // One row of controls, some under a tab strip.
        5 | 6 | 8..=13 | 15 | 18..=20 | 24 | 28 | 29 | 32 | 34 | 40 | 43 | 44 | 48..=50 => {
            HALF_BLOCK
        }
        lemon::REVERB
        | lemon::LIMITER
        | de_esser::DE_ESSER
        | denoise::DENOISE
        | half_time::HALF_TIME
        | fm_mod::FM_MOD => HALF_BLOCK,
        // Pictures, several rows, or long faders.
        0..=4
        | 7
        | 14
        | 16
        | 23
        | 25..=27
        | 30
        | 33
        | 35
        | 36
        | 39
        | 41
        | 42
        | 45..=47
        | 51
        | 52 => BLOCK,
        // Plugin modules: their status, the editor button and a page of params.
        crate::song::plugin::PLUGIN_INSTRUMENT | crate::song::plugin::PLUGIN_EFFECT => BLOCK,
        dynamic_eq::DYNAMIC_EQ
        | modulator::MODULATOR
        | mseg::MSEG
        | mseg::RANDOM
        | dual_filter::DUAL_FILTER
        | honeydew_audio::filter::FILTER
        | honeydew_audio::distortion::DISTORTION
        | honeydew_audio::room_one::ROOM_ONE
        | ott::OTT
        | trance_gate::TRANCE_GATE => BLOCK,
        snake::SNAKE => crate::panels::BLOCK,
        // A sequencer over a whole block of controls.
        sting::STING => DOUBLE_BLOCK,
        // A sound, how it is played, and what is done to it: a whole phone.
        SAMPLER => crate::panels::fx_sampler_height(),
        wavetable_osc::WAVETABLE_OSC => BLOCK,
        _ => return None,
    })
}

/// The name a card shows: the registry's display name, or the instrument's. Empty for an unknown type.
pub fn module_name(type_id: u16) -> &'static str {
    module_spec(type_id)
        .map(|s| s.display_name)
        .or_else(|| instrument(type_id).map(SynthKind::label))
        .unwrap_or("")
}

/// The instrument of module type `type_id`, `None` for an effect or an unknown type.
pub(crate) fn instrument(type_id: u16) -> Option<SynthKind> {
    SynthKind::ALL.into_iter().find(|s| s.type_id() == type_id)
}

/// The keys instrument module `module` plays, `None` for an effect. A plugin instrument plays every key.
pub(crate) fn key_range(module: &ModuleInstance) -> Option<(i8, i8)> {
    match module.type_id {
        crate::song::plugin::PLUGIN_INSTRUMENT => Some((0, 127)),
        t => instrument(t).map(|_| (module.file.key_low, module.file.key_high)),
    }
}

/// The card icon. Instruments have icon 2 (keys), effects icon 8 (faders) and note effects icon 75 (notes).
fn module_icon(type_id: u16) -> IconId {
    match module_spec(type_id).map(|s| s.role) {
        Some(Role::Effect) => IconId::Mixer,
        Some(Role::NoteEffect) => IconId::Music,
        Some(Role::Instrument) | None => IconId::Piano,
    }
}

/// The built-in Lemon plugin module `module` hosts, if any ([`crate::plugins::builtin`]).
pub(crate) fn lemon_plugin(
    module: &ModuleInstance,
) -> Option<&'static crate::plugins::builtin::Builtin> {
    let plugin = module.file.plugin.as_deref()?;
    (crate::song::plugin::is_plugin(module.type_id))
        .then(|| crate::plugins::builtin::of(plugin))
        .flatten()
}

/// A card's height in U: its UI height, or the header alone when it is minimized or its type is unknown.
pub fn card_height(module: &ModuleInstance) -> f32 {
    match ui_height(module.type_id) {
        Some(h) if !module.minimized => h,
        _ => CARD_HEADER,
    }
}

/// The module panel's content rect in card `card` of a module `ui_height` U tall: 2 px in from the sides, 1 px under
/// the header row, (card width − 4 px) × ((`ui_height` − 2) U − 1 px), unrounded. Device pixels, like `u`.
pub fn content_rect(card: Rect, ui_height: f32, u: f32) -> Rect {
    Rect::from_min_size(
        card.min + vec2(2.0, CARD_HEADER * u + 1.0),
        vec2(card.width() - 4.0, (ui_height - 2.0) * u - 1.0),
    )
}

/// Where the rack's scrolling content goes, in device pixels. Every row is in the card column.
#[derive(Clone, Debug, PartialEq)]
pub struct Flow {
    /// The audio-input row above the first card, on an audio-record channel.
    pub input: Option<Rect>,
    pub cards: Vec<Rect>,
    pub add_module: Rect,
    /// The SENDS section, when the rack shows sends.
    pub sends: Option<SendsFlow>,
    /// Where the content ends, unrounded.
    pub bottom: f32,
}

/// What the SENDS section holds: a row per send, and whether the `Disconnected from MASTER` row shows; on a channel that
/// plays notes, a row per MIDI send and `Add MIDI Send`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SendRows {
    pub rows: usize,
    pub disconnected: bool,
    pub midi: Option<usize>,
}

/// The SENDS section's rows, in device pixels.
#[derive(Clone, Debug, PartialEq)]
pub struct SendsFlow {
    pub header: Rect,
    /// One per send, in the channel's `SEND` order.
    pub rows: Vec<Rect>,
    /// One per MIDI send, in the channel's order.
    pub midi_rows: Vec<Rect>,
    /// `Add Send`.
    pub add: Rect,
    /// `Add MIDI Send`, the right half of `Add Send`'s row.
    pub midi_add: Option<Rect>,
    /// The `Disconnected from MASTER` label's row.
    pub disconnected: Option<Rect>,
}

/// [`flow_sends`] with `sends` one send row (a channel's default send to the master).
pub fn flow(rack: Rect, scroll: f32, u: f32, input: bool, heights: &[f32], sends: bool) -> Flow {
    let rows = SendRows {
        rows: 1,
        ..SendRows::default()
    };
    flow_sends(rack, scroll, u, input, heights, sends.then_some(rows))
}

/// Lays out the content of `rack` scrolled up by `scroll`, with cards `heights` U tall, at `u` per U (all in device
/// pixels): the column is the [`Chrome`] margin in from both sides; with `input`, the 4 U audio-input row starts half a
/// card gap under the header and the first card directly under it, else the first card starts there; the others a
/// card gap (trunc(0.35 U)) apart;
/// `Add Module` follows like another card (1 U lower when there are no cards and no input row); with `sends`, the
/// SENDS header 0.75 U under it, a row per send, a row per MIDI send, 1 px, `Add Send` (sharing its row with `Add MIDI
/// Send`, half each, on a channel that plays notes), and the `Disconnected from MASTER` row when that applies. Edges are
/// floored to whole pixels one by one.
pub fn flow_sends(
    rack: Rect,
    scroll: f32,
    u: f32,
    input: bool,
    heights: &[f32],
    sends: Option<SendRows>,
) -> Flow {
    flow_in(
        &Chrome::new(rack, u),
        rack,
        scroll,
        u,
        input,
        heights,
        sends,
    )
}

/// [`flow_sends`] in a rack framed by `c`.
fn flow_in(
    c: &Chrome,
    rack: Rect,
    scroll: f32,
    u: f32,
    input: bool,
    heights: &[f32],
    sends: Option<SendRows>,
) -> Flow {
    let x = (rack.left() + c.margin).floor()..=(rack.right() - c.margin).floor();
    let row = |y: &mut f32, h: f32, gap: f32| {
        let r = Rect::from_x_y_ranges(x.clone(), y.floor()..=(*y + h).floor());
        *y += h + gap;
        r
    };
    let gap = card_gap(u);
    let mut y = c.header_bottom - scroll + (gap / 2.0).floor();
    let input = input.then(|| row(&mut y, INPUT_ROW * u, 0.0));
    let cards: Vec<Rect> = heights.iter().map(|&h| row(&mut y, h * u, gap)).collect();
    if cards.is_empty() && input.is_none() {
        y += EMPTY_DROP * u;
    }
    let add_module = row(&mut y, ROW * u, 0.0);
    let sends = sends.map(|sends| {
        y += SENDS_GAP * u;
        let header = row(&mut y, ROW * u, 0.0);
        let rows = (0..sends.rows).map(|_| row(&mut y, ROW * u, 0.0)).collect();
        let midi = sends.midi.unwrap_or(0);
        let midi_rows = (0..midi).map(|_| row(&mut y, ROW * u, 0.0)).collect();
        y += 1.0;
        let mut add = row(&mut y, ROW * u, 0.0);
        let midi_add = sends.midi.map(|_| {
            let (left, right) = add.split_left_right_at_x(add.center().x.floor());
            add = left;
            right
        });
        SendsFlow {
            header,
            rows,
            midi_rows,
            add,
            midi_add,
            disconnected: sends.disconnected.then(|| row(&mut y, ROW * u, 0.0)),
        }
    });
    Flow {
        input,
        cards,
        add_module,
        sends,
        bottom: y + c.foot,
    }
}

/// The rack's width, in U, capped at the area's.
const RACK_W: f32 = 20.0;

/// The column at the left of a housed rack on a phone on its side, in U of the screen's scale: the modules' signs and the rack's
/// two keys, which an upright phone has in the rack's head.
const COLUMN_W: f32 = 1.75;
/// What one whole module needs in such a rack, in U: the rim, a gap, the card and the sill.
const SIDE_ONE_U: f32 = crate::ui::split::ONE_U - HEADER_HOUSED - 0.5 + SILL;
/// The metal under its cards and its column, in U.
const SILL: f32 = 0.2;

/// The scale of a housed rack in the `area` over the plate of a phone on its side: one whole module fits (owner). Never
/// larger than everything else, and no smaller than a finger can use.
pub fn side_metrics(area: Rect, m: &Metrics) -> Metrics {
    let k = area.height() / m.u(SIDE_ONE_U);
    match k < 1.0 {
        true => m.scaled(k.max(0.62)),
        false => *m,
    }
}

/// The place of a housed rack at the right of the `area` on a phone on its side: the cards at their scale, the column of
/// their signs left of them.
pub fn side_rect(area: Rect, m: &Metrics) -> Rect {
    let w = (side_metrics(area, m).u(RACK_W) + m.u(COLUMN_W)).min(area.width());
    area.with_min_x(m.round_px(area.right() - w))
}

/// The rack over the content `area` (the screen above the keyboard panel), slid in by `open` (0 closed … 1 open). In a
/// `portrait` window ([`is_portrait`](crate::metrics::is_portrait)) it is a sheet as wide as the area that comes up from its
/// bottom edge: `open` is the share of the height it covers, and it rests at [`half_place`] too, with the song in view
/// above it. Below that it keeps its height and slides out under the edge. Else it comes in from the right:
/// R = trunc(min(20 U, W)) wide and the area's height, its left edge at the area's right − `open`·R; closed, it lies just
/// past the area's right edge.
pub fn rack_rect(area: Rect, open: f32, portrait: bool, m: &Metrics) -> Rect {
    rack_rect_over(area, open, portrait, half_place(area, m), m)
}

/// [`rack_rect`] whose half open sheet has the share `half` of the area.
pub fn rack_rect_over(area: Rect, open: f32, portrait: bool, half: f32, m: &Metrics) -> Rect {
    if portrait {
        let top = area.bottom() - open * area.height();
        let height = open.max(half) * area.height();
        return Rect::from_x_y_ranges(area.x_range(), top..=top + height);
    }
    let ppp = m.ppp();
    // Both are whole pixels: rounding the width first keeps float noise from truncating a pixel away.
    let full = (area.width() * ppp).round();
    let w = (RACK_W * m.u_px()).min(full) / ppp;
    let left = area.right() - open * w;
    Rect::from_x_y_ranges(left..=left + w, area.y_range())
}

/// How much of the area's height the half open rack of a portrait window takes: the header and one whole block of a card
/// ([`crate::panels::fx_sting_lower_top`]), as long as the song keeps a good third.
pub fn half_place(area: Rect, m: &Metrics) -> f32 {
    let block = m.u(HEADER_FULL + crate::panels::fx_sting_lower_top() + 0.6);
    (block / area.height().max(1.0)).clamp(0.4, 0.62)
}

/// A finger on a portrait rack's header, which is the sheet's handle ([`RackActions::sheet`]).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Sheet {
    /// Moved by this much, in points (down is more).
    Drag(f32),
    /// Let go, at this speed (points per second).
    Release(f32),
    /// Tapped twice: to the other place.
    Double,
}

/// Where a sheet let go at `open` with the finger at `speed` (shares of the height per second, up is more) comes to rest:
/// closed (0), at `half` or full (1). A flick goes on to the next place in its direction, a slow finger to the closest.
pub fn settle(open: f32, speed: f32, half: f32) -> f32 {
    const FLICK: f32 = 0.7;
    let places = [0.0, half, 1.0];
    if speed > FLICK {
        return places.into_iter().find(|&p| p > open).unwrap_or(1.0);
    }
    if speed < -FLICK {
        return places.into_iter().rev().find(|&p| p < open).unwrap_or(0.0);
    }
    let near = |p: &f32| (p - open).abs();
    (places.into_iter())
        .min_by(|a, b| near(a).total_cmp(&near(b)))
        .unwrap_or(1.0)
}

/// One frame of the rack's slide: `r` moves the share `step` of the way to `target` ([`anim::step`](crate::ui::anim::step),
/// about half at 60 fps), snapping to it once within a pixel of the area's `width_px`.
pub fn slide(r: f32, target: f32, width_px: f32, step: f32) -> f32 {
    let r = r + step * (target - r);
    if (target - r).abs() < 1.0 / width_px {
        target
    } else {
        r
    }
}

/// The gap between cards at `u` px per U, in px: trunc(0.35 U).
pub fn card_gap(u: f32) -> f32 {
    (CARD_GAP * u).trunc()
}

/// The rack's frame, in device px: the header and its buttons.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Chrome {
    /// The housing's sill under the cards, in px: a rack on its side has one, as its column does.
    foot: f32,
    /// The rack covers the whole width: it is narrower than 20 U, or wider in a portrait window ([`rack_rect`]).
    pub full: bool,
    /// The header's and the card column's inset from each side: clamp(1.5 U − (20 U − R)/2, 0.5 U, 1.5 U).
    pub margin: f32,
    /// The channel-colour header bar: the margins in, at the top, 1.75 U (full screen) or 1.3 U (side) tall less its
    /// 2 px border.
    pub bar: Rect,
    /// Where the header and its border end; the content scrolls under it.
    pub header_bottom: f32,
    /// The ≡ at the bar's left end, a square of its height.
    pub menu: Rect,
    /// Full screen: the close X at the bar's right end, the same square.
    pub close: Option<Rect>,
    /// In the housing: the key of the MOD bar, in one trough with the other two.
    pub mods: Option<Rect>,
    /// The channel name's room: between the buttons with equal insets (full screen), else right of the ≡.
    pub name: Rect,
}

impl Chrome {
    /// The frame of the rack `rack` (device pixels) in the app's housing (`DESIGN.md`): the names, the channel and the
    /// two keys stand in its metal, at the places an editor's tab row has them, and the cards lie in its window.
    fn housed(rack: Rect, m: &Metrics) -> Self {
        let (ppp, u) = (m.ppp(), m.u_px());
        let inner = housing::inner(rack / ppp, m) * ppp;
        let header_bottom = (inner.top() + HEADER_HOUSED * u).floor();
        let bar = inner
            .with_max_y(header_bottom)
            .shrink2(vec2(0.12 * u, 0.13 * u));
        let seat = bar.with_min_x(bar.right() - HOUSED_KEYS * u);
        let keys = widgets::gear::key_rects(seat.shrink(0.04 * u), &[1.25, 1.0, 1.0]);
        Self {
            foot: 0.0,
            full: true,
            margin: inner.left() - rack.left() + 0.07 * u,
            bar,
            header_bottom,
            mods: Some(keys[0]),
            menu: keys[1],
            close: Some(keys[2]),
            name: bar.with_max_x(seat.left() - 0.12 * u),
        }
    }

    /// [`Self::housed`] on a phone on its side: `cards` is what the rack leaves right of its `column`, which has the signs
    /// and the two keys, and no head stands over the cards.
    fn standing(cards: Rect, column: Rect, m: &Metrics) -> Self {
        let (ppp, u) = (m.ppp(), m.u_px());
        let inner = housing::inner(cards / ppp, m) * ppp;
        // Its troughs end where the cards' window does, above and below: one frame.
        let foot = (SILL * u).round();
        let x = (column.left() + 0.2 * u).round()..=(column.right() - 0.02 * u).round();
        let bar = Rect::from_x_y_ranges(x, inner.top()..=column.bottom() - foot);
        let key = bar.width();
        let close = bar.with_min_y(bar.bottom() - key);
        let menu = close.translate(vec2(0.0, -key));
        let mods = menu.translate(vec2(0.0, -key));
        Self {
            foot,
            full: true,
            margin: inner.left() - cards.left() + 0.07 * u,
            bar,
            header_bottom: inner.top(),
            menu,
            close: Some(close),
            mods: Some(mods),
            name: bar.with_max_y(mods.top() - 0.14 * u),
        }
    }

    /// The frame of the rack `rack` at `u` px per U.
    pub fn new(rack: Rect, u: f32) -> Self {
        // Only the side rack is exactly 20 U wide ([`rack_rect`]).
        // ponytail: a portrait window exactly 20 U wide gets the side chrome; pass the mode in if that ever matters.
        let full = (rack.width() - RACK_W * u).abs() > 0.5;
        let margin = (MARGIN_MAX * u - (RACK_W * u - rack.width()) / 2.0)
            .clamp(MARGIN_MIN * u, MARGIN_MAX * u);
        let header = if full { HEADER_FULL } else { HEADER_SIDE } * u;
        let header_bottom = (rack.top() + header).floor();
        let bar = Rect::from_x_y_ranges(
            (rack.left() + margin).floor()..=(rack.right() - margin).floor(),
            rack.top()..=header_bottom - 2.0,
        );
        let square =
            |left: f32| Rect::from_min_size(pos2(left, bar.top()), Vec2::splat(bar.height()));
        let menu = square(bar.left());
        let close = full.then(|| square(bar.right() - bar.height()));
        let name = match full {
            true => bar.shrink2(vec2(bar.height(), 0.0)),
            false => bar.with_min_x(menu.right()),
        };
        Self {
            foot: 0.0,
            full,
            margin,
            bar,
            header_bottom,
            menu,
            close,
            mods: None,
            name,
        }
    }
}

/// A side rack's collapse tab on `rack` at `u` per U (device px): 1 × 1.6 U, 0.25 U in from the rack's left edge,
/// centred on the rack tab's height `tab_y` ([`crate::ui::main_screen::rack_tab_pill`]).
pub fn collapse_tab(rack: Rect, u: f32, tab_y: f32) -> Rect {
    let size = COLLAPSE * u;
    Rect::from_center_size(
        pos2(rack.left() + COLLAPSE_INSET * u + size.x / 2.0, tab_y),
        size,
    )
}

/// The y range of `rack` (px) in points.
fn rect_y(rack: Rect, ppp: f32) -> Rangef {
    Rangef::new(rack.top() / ppp, rack.bottom() / ppp)
}

/// The rack tab's pill, U.
const RACK_TAB: Vec2 = vec2(1.5, 2.43);

/// The rack tab's pill on `screen` over the content area `area` at `u` per U: its left edge 2.1 U from the screen's
/// right edge, at `place` in its room (0 at the top, 1 at the bottom, the default 0.5 centred in the space left), so a
/// dragged place keeps its share as the room changes. The room runs from the area's top, 0.25 U clear of the logo (its
/// bottom 1.7 U down) where that reaches in, down to 0.25 U above the area's bottom, or above `floor` where that is
/// higher (the show-keyboard `↖` in the corner under it, #114). In a room shorter than the pill the bottom wins (GitHub
/// #57), and only a pill forced above its room's top slides right off the edge under the logo (top < 2.75 U → x +=
/// 2.75 U − top), eased in at 4 × the overshoot so that it does not jump.
pub fn rack_tab(screen: Rect, area: Rect, floor: f32, u: f32, place: f32) -> Rect {
    let size = RACK_TAB * u;
    let room =
        area.top().max(screen.top() + 1.95 * u)..=area.bottom().min(floor) - 0.25 * u - size.y;
    let top = (room.start() + place * (room.end() - room.start())).min(*room.end());
    let nudge = (2.75 * u - (top - screen.top()))
        .min(4.0 * (room.start() - top))
        .max(0.0);
    Rect::from_min_size(pos2(screen.right() - 2.1 * u + nudge, top), size)
}

/// Where a held card whose on-screen top is `top` goes with the finger at height `finger_y` (`u` per U and `gap`, the
/// 5 px between cards, in the same unit). Held, every card is 1.5 U tall. Nowhere while the finger is in its band
/// [top − gap, top + 1.5 U + gap], at any x; else a slot up (the card menu's `Move up`) while the finger is at most
/// 1.5 U below the top, and a slot down below that.
pub fn drag_step(top: f32, finger_y: f32, u: f32, gap: f32) -> Option<CardAction> {
    let bottom = top + CARD_HEADER * u;
    if (top - gap..=bottom + gap).contains(&finger_y) {
        None
    } else if finger_y <= bottom {
        Some(CardAction::MoveUp)
    } else {
        Some(CardAction::MoveDown)
    }
}

/// How long (s) after a step a held card does not step again, its new top at `top` and the finger at height
/// `finger_y` (`u` per U, same unit): 0.3·(1.15 − 0.8·min(1, |finger y − top| / 1.5 U)), 345 ms on the top and 105 ms
/// 1.5 U from it or more.
pub fn step_interval(top: f32, finger_y: f32, u: f32) -> f64 {
    let far = ((finger_y - top).abs() / (CARD_HEADER * u)).min(1.0);
    0.3 * (1.15 - 0.8 * f64::from(far))
}

/// The items of a card's ≡ menu.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CardAction {
    /// Minimize, or Maximize when minimized.
    Minimize,
    SavePreset,
    MoveUp,
    MoveDown,
    Copy,
    InsertAbove,
    InsertBelow,
    Replace,
    Delete,
    /// `Set Range` (`Set First Note` on a Slicer): instrument cards only.
    SetRange,
    /// `Set Full Range`: instrument cards but the Slicer's, while the key range is not 0–127.
    SetFullRange,
    /// `Sidechain`: a module that takes a key; opens its source menu ([`RackPanel::key_menu`]).
    Sidechain,
    /// A Modulator's `Modulate recent control` (a controller's `Link recent control`) and `Clear target`
    /// ([`modulator_menu`]).
    Modulate,
    ClearTarget,
    /// A DW Sampler's `New from samples…`: the instrument builder ([`builder_item`]).
    NewFromSamples,
    /// An MSEG's `Copy settings` and `Paste settings`, for the page its card shows ([`mseg_settings_menu`]).
    CopySettings,
    PasteSettings,
    /// A GMSynth's `One page` / `Two pages` in a portrait phone window: its tab strips show one page or two.
    TogglePages,
}

/// What a preset picker loads into.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PresetTarget {
    /// A card's preset button: a module preset into the module with this instance id.
    Module(i32),
    /// The rack ≡ `Load Rack preset`: a rack preset replaces the rack's modules ([`load_rack`]).
    RackReplace,
    /// The Modules browser's `Rack Preset`: its `Channel Racks` list in the browser's panel, where each pick replaces the
    /// rack's modules as [`Self::RackReplace`] does. The browser's insert point, for its Back.
    ModulesRack(InsertAt),
    /// The Modules browser's `Instrument`: the Instruments list in the browser's panel, whose pick adds a module of the
    /// preset's instrument at this insert point, loaded with it; each later pick replaces the module the last one added.
    ModulesInstrument(InsertAt),
    /// The add-channel `Rack`: a new Rack channel holding a rack preset, last or (`Insert Channel`) at this index.
    NewChannel(Option<usize>),
    /// `Load Drumset` (the rack ≡ menu's and the drums track menu's): a drum kit template replaces the channel's kit.
    Drumset,
    /// A chord set (`.chords`) replaces the song's `KEYB` set. It belongs to the song, not a channel. The keyboard
    /// settings' ChordSet ≡ `Load` opens it (`views/keyboard_settings.rs`).
    ChordSet,
    /// The Instruments picker, opened by the add-channel `Instrument`: an instrument preset into the rack's top card
    /// when it is of the preset's type, else in place of it, appended at the bottom.
    Instruments,
}

/// What a card action did to the rack.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome {
    Nothing,
    /// The chain changed: the engine needs the song again.
    ChainChanged,
    /// The Modules browser should open to insert there.
    Browse(InsertAt),
    /// The card was minimized or maximized: a song edit the audio does not hear.
    Minimized,
    /// `Copy`: the module goes on the app clipboard, alone; the rack is unchanged.
    Copied,
    /// `Save preset`: the preset dialog opens on the module; the rack is unchanged.
    SavePreset,
}

/// Applies `action` from the menu of module `instance_id`'s card to `rack`. Moves past either end and a missing module
/// do nothing, and so does `Set Range` here: its key-learn is the panel's ([`RackPanel::key_played`]).
pub fn apply(rack: &mut Rack, instance_id: i32, action: CardAction) -> Outcome {
    let Some(index) = rack.index_of(instance_id) else {
        return Outcome::Nothing;
    };
    let chain = |changed| {
        if changed {
            Outcome::ChainChanged
        } else {
            Outcome::Nothing
        }
    };
    match action {
        CardAction::Minimize => {
            rack.modules[index].minimized ^= true;
            Outcome::Minimized
        }
        CardAction::MoveUp => chain(rack.move_up(instance_id)),
        CardAction::MoveDown => chain(rack.move_down(instance_id)),
        CardAction::Delete => chain(rack.remove(instance_id).is_some()),
        CardAction::InsertAbove => Outcome::Browse(InsertAt::Above(instance_id)),
        CardAction::InsertBelow => Outcome::Browse(InsertAt::Below(instance_id)),
        CardAction::Replace => Outcome::Browse(InsertAt::Replace(instance_id)),
        CardAction::Copy => Outcome::Copied,
        CardAction::SavePreset => Outcome::SavePreset,
        CardAction::SetRange
        | CardAction::Sidechain
        | CardAction::Modulate
        | CardAction::ClearTarget
        | CardAction::NewFromSamples
        | CardAction::CopySettings
        | CardAction::PasteSettings
        | CardAction::TogglePages => Outcome::Nothing,
        // The engine reads the key range at build.
        CardAction::SetFullRange => {
            let file = &mut rack.modules[index].file;
            (file.key_low, file.key_high) = (0, 127);
            Outcome::ChainChanged
        }
    }
}

/// `Clear Rack`: removes every module but the instruments, plugin instruments too (#149).
pub fn clear(rack: &mut Rack) -> Outcome {
    let before = rack.modules.len();
    rack.modules.retain(|m| is_instrument(m.type_id));
    if rack.modules.len() < before {
        Outcome::ChainChanged
    } else {
        Outcome::Nothing
    }
}

/// An edit [`hold_removal`] held back, for the app to ask `Delete automation?` and make it on the answer.
#[derive(Clone, Debug, PartialEq)]
pub struct Held {
    /// The channel's index.
    pub channel: usize,
    /// The channel as the edit leaves it.
    pub after: Channel,
    /// The modules a rack preset's load skipped: its `Skipped N incompatible module(s)` shows once the edit is made.
    pub skipped: usize,
}

/// Puts `channel` back as it was (`before`) when an edit removed modules that its automation lanes target, and
/// returns the edited channel: the app asks `Delete automation?` first. `None` leaves the edit.
pub fn hold_removal(channel: &mut Channel, before: Channel) -> Option<Channel> {
    let gone = |id: i32| before.rack.get(id).is_some() && channel.rack.get(id).is_none();
    let automated = (before.lanes.iter()).any(|l| l.target.is_some_and(|t| gone(t.instance_id)));
    automated.then(|| std::mem::replace(channel, before))
}

/// Adds module `type_id`, picked in the Modules browser, at `at` (what [`RackActions::open_browser`] asked for), with
/// its defaults and a fresh instance id. The chain always changes: the engine needs the song again, or it drops the
/// new module's param edits.
pub fn insert(rack: &mut Rack, type_id: u16, at: InsertAt) -> Outcome {
    add_module(rack, type_id, at);
    Outcome::ChainChanged
}

/// Loads the rack preset `modules`, in file order, into `channel`'s rack, each with a fresh instance id.
/// - Without `at` (`Load Rack preset`, a new Rack channel) they replace the rack's modules, and the preset's
///   instruments the channel's, which stay when the preset has none. Each goes where `Add Module` puts it; an
///   instrument goes under the note effects and the instruments already there, above any effect.
/// - With `at` they go where [`paste`] puts the same modules: from `+` appended at the bottom, else at `at`, in file
///   order.
///
/// A module is skipped by the rule `Paste` follows ([`attaches`]): an unknown type, and an instrument where the channel
/// does not take one ([`takes_instruments`]: Master, Effect Track, audio, Drums), as the browser's SYNTH rows do; a
/// channel that does takes all the instruments, beside the ones it has. Returns whether the chain changed (never when
/// every module is skipped, or there are none) and how many modules were skipped. [`load_rack_into`] also names the
/// channel after the instrument taken.
pub(crate) fn load_rack(
    channel: &mut Channel,
    modules: &[ModuleInstance],
    at: Option<InsertAt>,
) -> (Outcome, usize) {
    let room = takes_instruments(channel);
    let skipped = modules.iter().filter(|m| !attaches(m, room)).count();
    if let Some(at) = at {
        return (paste(channel, modules, at), skipped);
    }
    if skipped == modules.len() {
        return (Outcome::Nothing, skipped);
    }
    let is_instrument = |m: &ModuleInstance| is_instrument(m.type_id);
    let takes = room && modules.iter().any(is_instrument);
    let rack = &mut channel.rack;
    rack.modules.retain(|m| is_instrument(m) && !takes);
    let note =
        |m: &ModuleInstance| module_spec(m.type_id).is_some_and(|s| s.role == Role::NoteEffect);
    for module in modules.iter().filter(|m| attaches(m, room)) {
        let here = if is_instrument(module) {
            // Under the instruments there, else under the note effects, above any effect.
            let last = rack.modules.iter().rfind(|m| is_instrument(m));
            let first = rack.modules.iter().find(|m| !note(m));
            match (last, first) {
                (Some(m), _) => InsertAt::Below(m.instance_id),
                (None, Some(m)) => InsertAt::Above(m.instance_id),
                (None, None) => InsertAt::End,
            }
        } else {
            InsertAt::End
        };
        paste_module(rack, module, here);
    }
    (Outcome::ChainChanged, skipped)
}

/// [`load_rack`] into channel `index` of `song`; the instrument it takes, if any, names the channel
/// ([`name_song_channel`]): its preset, or none while it is at its defaults (`Default`).
pub fn load_rack_into(
    song: &mut Song,
    index: usize,
    modules: &[ModuleInstance],
    at: Option<InsertAt>,
) -> (Outcome, usize) {
    let Some(ch) = song.channels.get_mut(index) else {
        return (Outcome::Nothing, 0);
    };
    let last = ch.rack.last_instance_id;
    let loaded = load_rack(ch, modules, at);
    let taken =
        (ch.rack.modules.iter()).find(|m| m.instance_id > last && instrument(m.type_id).is_some());
    if let Some(module) = taken {
        let preset = match module.file.preset_name.as_str() {
            "Default" => String::new(),
            name => name.to_owned(),
        };
        name_song_channel(song, index, preset);
    }
    loaded
}

/// [`name_channel`] for channel `index` of `song`, whose other channels' names are taken.
pub fn name_song_channel(song: &mut Song, index: usize, preset: String) {
    if index >= song.channels.len() {
        return;
    }
    let (before, rest) = song.channels.split_at_mut(index);
    let (ch, after) = rest.split_first_mut().expect("index is in range");
    let taken = |name: &str| before.iter().chain(after.iter()).any(|c| c.name == name);
    name_channel(ch, preset, &taken);
}

/// An instrument's preset (`preset`, "" for `Default`) is the channel's (in its `CHHD`), and so is its
/// name while it is the automatic one: a preset's name takes the place of a name no one typed (two channels may both
/// be named after one preset), and `Default` gives the writer's base name back to a name that came from the preset it
/// replaces, unless another channel has that name (`taken`): new channels are numbered `<label> N`, not by id. The name
/// then stays, and a save writes it as the custom name.
pub fn name_channel(ch: &mut Channel, preset: String, taken: &dyn Fn(&str) -> bool) {
    let automatic = match preset.as_str() {
        "" => named(ch, &ch.file.preset_name),
        _ => {
            let read = ch.file.names.0.as_ref().map(|(base, _)| base.as_str());
            let autos = [ch.file.preset_name.as_str(), ch.kind.label()];
            autos.into_iter().chain(read).any(|auto| named(ch, auto))
        }
    };
    let name = match preset.as_str() {
        "" => Some(base_name(ch)).filter(|base| !taken(base)),
        name => Some(name.to_owned()),
    };
    if let Some(name) = name.filter(|_| automatic) {
        ch.name = name;
    }
    ch.file.preset_name = preset;
}

/// The Instruments picker's channel name: the preset's name, or `<instrument> <channel id>` for an empty or `Default`
/// one, while the channel's name is an automatic one: its kind's label (`Instrument`, so the first pick renames it),
/// the last preset's, the base name read, or a name this rule gave. The preset's name is the channel's
/// ([`name_channel`]).
pub fn name_instrument_channel(song: &mut Song, index: usize, preset: &str, instrument: &str) {
    let Some(ch) = song.channels.get_mut(index) else {
        return;
    };
    let preset = match preset {
        "Default" => "",
        name => name,
    };
    let given: Vec<String> = (SynthKind::ALL.iter())
        .map(|k| format!("{} {}", k.label(), ch.id))
        .collect();
    let read = ch.file.names.0.as_ref().map(|(base, _)| base.as_str());
    let autos = [ch.kind.label(), ch.file.preset_name.as_str()].into_iter();
    let automatic =
        (autos.chain(read).chain(given.iter().map(String::as_str))).any(|a| named(ch, a));
    if automatic {
        ch.name = match preset {
            "" => format!("{instrument} {}", ch.id),
            name => name.to_owned(),
        };
    }
    ch.file.preset_name = preset.to_owned();
}

/// The base name a save writes (`flm::write`, `CHHD` vstr32 #1): the one read, else `<Kind> <id>`.
fn base_name(ch: &Channel) -> String {
    match &ch.file.names.0 {
        Some((base, _)) => base.clone(),
        None => format!("{} {}", ch.kind.base_label(), ch.id),
    }
}

/// Whether `ch`'s name is `auto`, or `auto` numbered as a new or cloned channel's is (`Synth 2`), and not a custom name
/// the file says the user typed (the `CHHD` custom name, set only on a rename).
// ponytail: nothing records a rename made in this app, so a typed name that matches `auto` counts as automatic.
fn named(ch: &Channel, auto: &str) -> bool {
    let name = ch.name.as_str();
    let unnumbered = (name.rsplit_once(' '))
        .filter(|(_, n)| n.parse::<u32>().is_ok())
        .map_or(name, |(head, _)| head);
    let typed =
        (ch.file.names.0.as_ref()).is_some_and(|(_, custom)| !custom.is_empty() && custom == name);
    !typed && !auto.is_empty() && (auto == name || auto == unnumbered)
}

/// The Modules browser's `Paste` of `clipboard` into `channel`'s rack at `at`: every compatible clipboard module goes
/// in, in clipboard order, as a new module with a fresh id and its copied settings: from the rack's add-module `+`,
/// appended at the bottom; from `Insert above` / `Insert below`, at that position; from `Replace`, in place of that
/// module, which is deleted. Instrument modules go only into a channel whose primary lane is a notes lane (not drum and
/// audio channels); unknown module types are skipped.
///
/// Each module after the first goes below the one before, and the bottom is the bottom for a note effect too (a pick
/// goes up to the note effects instead). With nothing compatible it returns [`Outcome::Nothing`] and the rack is as it
/// was, a `Replace`'s module included: the caller flashes `Cannot paste module`.
pub fn paste(channel: &mut Channel, clipboard: &[ModuleInstance], at: InsertAt) -> Outcome {
    let notes = takes_instruments(channel);
    let rack = &mut channel.rack;
    let mut at = match (at, rack.modules.last()) {
        (InsertAt::End, Some(last)) => InsertAt::Below(last.instance_id),
        _ => at,
    };
    let mut outcome = Outcome::Nothing;
    for module in clipboard {
        if !attaches(module, notes) {
            continue;
        }
        at = InsertAt::Below(paste_module(rack, module, at));
        outcome = Outcome::ChainChanged;
    }
    outcome
}

/// Whether `channel` takes instrument modules: only a channel whose primary lane is a notes lane does (not drum and
/// audio channels), with no limit on how many a rack holds. [`paste`] follows it, and so do the Modules browser's SYNTH
/// rows and a rack preset's load ([`load_rack`]).
pub fn takes_instruments(channel: &Channel) -> bool {
    (channel.lanes.first()).is_some_and(|l| l.kind == LaneKind::Notes)
}

/// What `channel`'s rack takes from the Modules browser: instruments and note effects where it
/// [takes instruments](takes_instruments); note effects where its primary lane is a drum lane (issue #40:
/// its hits pass them); else effects only.
pub fn takes(channel: &Channel) -> Takes {
    match channel.lanes.first().map(|l| l.kind) {
        Some(LaneKind::Notes) => Takes::Instruments,
        Some(LaneKind::Drums) => Takes::NoteEffects,
        _ => Takes::Effects,
    }
}

/// Whether a channel takes `module`, the one routine `Paste` and a rack preset's load share: every module type the app
/// hosts, Honeydew's own and plugin modules too (#149; FL Studio Mobile skips ids above 52), but an instrument, a plugin
/// instrument too ([`is_instrument`]), only where `notes` (the channel [takes instruments](takes_instruments)).
fn attaches(module: &ModuleInstance, notes: bool) -> bool {
    module_spec(module.type_id).is_some() && (notes || !is_instrument(module.type_id))
}

/// A module that works on the notes before the instrument: it has no sound of its own to mix.
fn is_note_effect(type_id: u16) -> bool {
    module_spec(type_id).is_some_and(|s| s.role == Role::NoteEffect)
}

/// Whether module type `type_id` is an instrument: a built-in one or a plugin instrument.
pub(crate) fn is_instrument(type_id: u16) -> bool {
    module_spec(type_id).is_some_and(|s| s.role == Role::Instrument)
}

/// The ≡ menu of a card of module type `type_id`, two columns, every item enabled. An instrument's adds `Set Range`
/// (`Set First Note` on a Slicer) at the foot of the first column, and under it `Set Full Range` while its key range is
/// not `full` (never on a Slicer); a module that takes a key (`keyed`) adds `Sidechain` there.
fn card_menu(minimized: bool, type_id: u16, full: bool, keyed: bool) -> Vec<PopupItem<CardAction>> {
    use CardAction::*;
    let minimize = if minimized { "Maximize" } else { "Minimize" };
    let (set_range, full_range) = match instrument(type_id) {
        Some(SynthKind::Slicer) => (Some((SetRange, 0, 4, "Set First Note")), None),
        Some(_) => (
            Some((SetRange, 0, 4, "Set Range")),
            (!full).then_some((SetFullRange, 0, 5, "Set Full Range")),
        ),
        None if keyed => (Some((Sidechain, 0, 4, "Sidechain")), None),
        None => (None, None),
    };
    [
        (Minimize, 0, 0, minimize),
        (SavePreset, 0, 1, "Save preset"),
        (MoveUp, 0, 2, "Move up"),
        (MoveDown, 0, 3, "Move down"),
        (Copy, 1, 0, "Copy"),
        (InsertAbove, 1, 1, "Insert above"),
        (InsertBelow, 1, 2, "Insert below"),
        (Replace, 1, 3, "Replace"),
        (Delete, 1, 4, "Delete"),
    ]
    .into_iter()
    .chain(set_range)
    .chain(full_range)
    .map(|(action, col, row, label)| PopupItem::new(action, col, row, label))
    .collect()
}

impl CardAction {
    /// The icon of its key on the sheet, and the group it is in: the module itself, its place in the rack, or the rest,
    /// which ends with what takes it away.
    fn on_sheet(self) -> (IconId, usize) {
        use CardAction::*;
        match self {
            SavePreset => (IconId::Download, 0),
            Copy => (IconId::PatternClip, 0),
            Replace => (IconId::Import, 0),
            Minimize => (IconId::Collapse, 0),
            MoveUp => (IconId::Up, 1),
            MoveDown => (IconId::Down, 1),
            InsertAbove | InsertBelow => (IconId::AddLarge, 1),
            SetRange | SetFullRange => (IconId::Piano, 2),
            Sidechain | Modulate => (IconId::Routing, 2),
            ClearTarget => (IconId::Close, 2),
            NewFromSamples => (IconId::AudioClip, 2),
            CopySettings => (IconId::PatternClip, 2),
            PasteSettings => (IconId::Import, 2),
            TogglePages => (IconId::RackTab, 2),
            Delete => (IconId::Close, 2),
        }
    }
}

/// The items of the ≡ menu as the sheet has them: each group under its heading, in the order of [`CardAction::on_sheet`].
fn sheet_groups(items: Vec<PopupItem<CardAction>>) -> Vec<PopupItem<CardAction>> {
    use CardAction::*;
    const ORDER: [CardAction; 4] = [SavePreset, Copy, Replace, Minimize];
    let mut out = Vec::new();
    for (group, name) in ["Module", "Place in the rack", "More"].iter().enumerate() {
        let of = |i: &&PopupItem<CardAction>| i.id.is_some_and(|a| a.on_sheet().1 == group);
        let mut own: Vec<_> = items.iter().filter(of).cloned().collect();
        own.sort_by_key(|i| {
            let at = ORDER.iter().position(|a| Some(*a) == i.id);
            (i.id == Some(Delete), at)
        });
        if own.is_empty() {
            continue;
        }
        out.push(PopupItem::header(0, out.len(), *name));
        for mut item in own {
            (item.col, item.row) = (0, out.len());
            out.push(item);
        }
    }
    out
}

/// The ≡ menu in the app's look: how loud the module is, how much of it is heard and where it stands, over its actions
/// in groups (owner, 29.12.). Returns what the menu says, the common params changed and a slider's touch.
fn card_sheet(
    ui: &Ui,
    cx: &UiCtx,
    id: Id,
    module: &mut ModuleInstance,
    items: Vec<PopupItem<CardAction>>,
    bottom: f32,
) -> (popup::PopupResult<CardAction>, Vec<i32>, Option<Touch>) {
    use crate::ui::{sheet, widgets::gear};
    const LEVELS: [(i32, &str); 3] = [(-1, "GAIN"), (-2, "WET"), (-3, "PANNING")];
    /// A slider's row, and the room under them, in U.
    const ROW: f32 = 1.45;
    const UNDER: f32 = 0.25;
    let m = cx.m;
    let title = module.title().to_owned();
    let head = sheet::Head {
        title: &title,
        ..Default::default()
    };
    // Notes have no level.
    let levels: &[(i32, &str)] = match is_note_effect(module.type_id) {
        true => &[],
        false => &LEVELS,
    };
    let height = match levels.len() {
        0 => 0.0,
        n => ROW * n as f32 + 0.2 + UNDER,
    };
    let (mut changed, mut touch) = (Vec::new(), None);
    let linked = panels::cc_links(ui);
    let instance_id = module.instance_id;
    let above = |ui: &mut Ui, room: Rect| {
        let trough = room.with_max_y(room.bottom() - m.u(UNDER));
        gear::glass(ui.painter(), cx, trough, m.u(0.24));
        let rows = trough.shrink2(vec2(m.u(0.3), m.u(0.1)));
        for (k, &(index, name)) in levels.iter().enumerate() {
            let top = rows.top() + k as f32 * m.u(ROW);
            let row = Rect::from_x_y_ranges(rows.x_range(), top..=top + m.u(ROW));
            let spec = COMMON.iter().find(|c| c.0 == index).expect("common").1;
            let value = module.param_mut(index).expect("a common param");
            let word = row.with_max_x(row.left() + m.u(2.6));
            let track = row.with_min_x(word.right());
            let c = Control {
                menu: ParamMenu::bound(links::has(&linked, instance_id, index)),
                fine_tune: crate::ui::fine_tune::module_param(&spec),
                gear: true,
                ..Control::new(id.with(index), track, "", gear::light(cx), spec.default)
            };
            if widgets::h_slider(ui, cx, &c, value, |v| spec.display_text(v)).changed() {
                changed.push(index);
            }
            let target = AutomationTarget {
                instance_id,
                param: index,
            };
            touch = Touch::new(target, widgets::signal(ui, c.id)).or(touch);
            let quiet = gear::ink(cx, 0.6);
            gear::label(ui.painter(), cx, word, Align2::LEFT_CENTER, name, 8, quiet);
        }
    };
    let items = sheet_groups(items);
    let icon = |a: CardAction| a.on_sheet().0;
    let own = (height, above);
    let r = sheet::actions_under(ui.ctx(), id, &items, head, icon, bottom, cx, own);
    (r, changed, touch)
}

/// A new Snake's Custom page would move its new target `slot` by nothing: that one's Amount is 0 % and every step is at rest. What is
/// still at rest is woken, so that a mapping is heard at once: the Amount to +50 %, the steps to a wave to work on, one
/// rise and fall over the grid.
pub(crate) fn waken_custom(module: &mut ModuleInstance, slot: u8) {
    use honeydew_audio::snake as s;
    if module.type_id != s::SNAKE {
        return;
    }
    let amount = s::AMOUNTS.get(usize::from(slot));
    if let Some(amount) = amount.and_then(|&at| module.params.get_mut(at))
        && (*amount - 0.5).abs() < 1e-3
    {
        *amount = 0.75;
    }
    let Some(steps) = module.params.get_mut(s::CUSTOM..s::CUSTOM + s::CELLS) else {
        return;
    };
    if steps.iter().all(|v| (v - 0.5).abs() < 1e-3) {
        for (i, v) in steps.iter_mut().enumerate() {
            let turn = i as f32 / s::CELLS as f32 * std::f32::consts::TAU;
            *v = 0.5 + 0.4 * turn.sin();
        }
    }
}

/// A Modulator's ≡ menu items after [`card_menu`]'s, under `Sidechain`: `Modulate recent control`, enabled while there
/// is a recent control, and `Clear target`, while it has one. A `controller` plugin's (0.4.9: its output
/// drives the param, `audio_engine::modulation`), which has no `Sidechain`, are `Link recent control` and `Clear
/// target` there.
fn modulator_menu(recent: bool, target: bool, controller: bool) -> [PopupItem<CardAction>; 2] {
    let item = |action, row, label, enabled: bool| PopupItem {
        disabled: !enabled,
        ..PopupItem::new(action, 0, row, label)
    };
    let (row, link) = match controller {
        true => (4, "Link recent control"),
        false => (5, "Modulate recent control"),
    };
    [
        item(CardAction::Modulate, row, link, recent),
        item(CardAction::ClearTarget, row + 1, "Clear target", target),
    ]
}

impl RackPanel {
    /// The MSEG page the card of module `id` of type `type_id` on channel `channel` shows (0 for any other module).
    fn card_page(&self, channel: usize, id: i32, type_id: u16) -> u8 {
        if type_id != honeydew_audio::mseg::MSEG {
            return 0;
        }
        let tab = (self.panels.get(&(channel, id, type_id))).map_or(0, |c| c.state.tab);
        tab.min(honeydew_audio::mseg::PAGES - 1) as u8
    }
}

/// An MSEG's ≡ menu items after [`modulator_menu`]'s: `Copy settings` and `Paste settings`, the latter enabled once
/// something was copied.
fn mseg_settings_menu(pasteable: bool) -> [PopupItem<CardAction>; 2] {
    [
        PopupItem::new(CardAction::CopySettings, 0, 7, "Copy settings"),
        PopupItem {
            disabled: !pasteable,
            ..PopupItem::new(CardAction::PasteSettings, 0, 8, "Paste settings")
        },
    ]
}

/// The params an MSEG page takes from the copied page: all but its own on/off switch (the first) and its colour; whether
/// that changed any.
fn paste_settings(page: &mut [f32], copied: &[f32]) -> bool {
    use honeydew_audio::mseg::COLOR;
    if page.len() != copied.len() || page.len() <= COLOR {
        return false;
    }
    let before = page.to_vec();
    page[1..].copy_from_slice(&copied[1..]);
    page[COLOR] = before[COLOR];
    page != before
}

/// A DW Sampler's ≡ menu item after [`card_menu`]'s, under `Set Range` (and `Set Full Range` while it shows):
/// `New from samples…`, the instrument builder, which picks files with the desktop's dialogs. None elsewhere.
fn builder_item(full: bool) -> Option<PopupItem<CardAction>> {
    let row = if full { 5 } else { 6 };
    let label = "New from samples…";
    let desktop = cfg!(not(any(target_arch = "wasm32", mobile)));
    desktop.then(|| PopupItem::new(CardAction::NewFromSamples, 0, row, label))
}

/// The Modulator `modulator` (an MSEG's page `slot`) of a channel whose targets are `modulations` drives `to` (a channel id and a param), or
/// nothing; whether that changed them.
pub fn retarget(
    modulations: &mut Vec<Modulation>,
    modulator: i32,
    slot: u8,
    to: Option<(i32, AutomationTarget)>,
) -> bool {
    let before = modulations.clone();
    modulations.retain(|m| (m.modulator, m.slot) != (modulator, slot));
    if let Some((channel, target)) = to {
        modulations.push(Modulation {
            modulator,
            slot,
            channel,
            target,
        });
    }
    *modulations != before
}

/// The names of the targets of channel `channel`'s Modulators, by their instance id: `» <channel> · <param>`, for
/// those whose target is still there.
pub fn modulation_names(song: &Song, channel: usize) -> Vec<((i32, u8), String)> {
    let Some(ch) = song.channels.get(channel) else {
        return Vec::new();
    };
    (ch.file.modulations.iter())
        .filter_map(|m| {
            let index = song.channels.iter().position(|c| c.id == m.channel)?;
            let label = song.automation_label(index, m.target)?;
            Some((
                (m.modulator, m.slot),
                format!("» {} · {label}", song.channels[index].name),
            ))
        })
        .collect()
}

/// A ring on a knob: the module param `param` of `instance_id` is modulated by an MSEG of the colour `color` (its
/// Color param), by `amount` (−1…1 of the knob's travel).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ring {
    pub instance_id: i32,
    pub param: usize,
    pub amount: f32,
    pub color: usize,
    /// The MSEG is bipolar: the ring spans both ways round the base.
    pub bipolar: bool,
}

/// The [`Ring::color`] of a Snake's targets: its MOD page's colour, not one of the MSEG's.
const SNAKE_RING: usize = usize::MAX;
/// The [`Ring::color`] of the MOD bar's kinds, from here on.
const MOD_RINGS: usize = 1 << 16;

/// The rings of every MSEG and Snake of the song whose target is a module param on the channel with id `channel_id`: the MSEG's
/// Amount, in the direction of its curve (a negative Amount rings downwards). Channel params have no card to ring.
pub fn rings(song: &Song, channel_id: i32) -> Vec<Ring> {
    use honeydew_audio::{mseg::AMOUNT, snake};
    // The sources of the MOD bar first: a knob they share with an MSEG shows the MSEG's.
    let mut rings: Vec<Ring> = (crate::ui::mod_bar::rings(song, channel_id).into_iter())
        .filter(|(t, ..)| t.instance_id != 0 && t.param >= 0)
        .map(|(t, amount, kind, bipolar)| Ring {
            instance_id: t.instance_id,
            param: t.param as usize,
            amount,
            color: MOD_RINGS + kind as usize,
            bipolar,
        })
        .collect();
    for ch in &song.channels {
        let msegs: Vec<_> = ch
            .rack
            .modules
            .iter()
            .filter(|m| honeydew_audio::mseg::is_mseg_like(m.type_id))
            .collect();
        for m in &ch.file.modulations {
            // A Snake's steps swing its target both ways by the target's own Amount.
            let snake = (ch.rack.get(m.modulator)).filter(|x| x.type_id == snake::SNAKE);
            if let Some(snake) = snake {
                let at = snake::AMOUNTS.get(usize::from(m.slot));
                let amount = at.and_then(|&at| snake.params.get(at)).copied();
                let target = (song.channels.iter())
                    .find(|c| c.id == channel_id)
                    .and_then(|c| c.rack.get(m.target.instance_id));
                let param = usize::try_from(m.target.param).unwrap_or(usize::MAX);
                if m.channel == channel_id
                    && target.is_some_and(|t| crate::panels::shows_ring(t.type_id, param))
                {
                    rings.push(Ring {
                        instance_id: m.target.instance_id,
                        param: m.target.param.max(0) as usize,
                        amount: (2.0 * amount.unwrap_or(0.5) - 1.0).abs(),
                        color: SNAKE_RING,
                        bipolar: true,
                    });
                }
                continue;
            }
            let Some(mseg) = msegs.iter().find(|x| x.instance_id == m.modulator) else {
                continue;
            };
            if m.channel != channel_id || m.target.instance_id == 0 {
                continue;
            }
            // The page's own params; a page that is off modulates nothing and has no ring.
            let page = honeydew_audio::mseg::page(&mseg.params, usize::from(m.slot));
            if page.first().is_none_or(|&on| on < 0.5) {
                continue;
            }
            // 100 % sweeps the whole travel one way when unipolar; a bipolar curve swings half the travel each way
            // ([`honeydew_audio::mseg`]'s Amount).
            let bipolar = (page.get(honeydew_audio::mseg::POLARITY)).is_some_and(|&v| v >= 0.5);
            let full = 2.0 * page.get(AMOUNT).copied().unwrap_or(1.0) - 1.0;
            let amount = if bipolar { 0.5 * full } else { full };
            let color = crate::panels::mseg_color_index(page);
            rings.push(Ring {
                instance_id: m.target.instance_id,
                param: m.target.param.max(0) as usize,
                amount,
                color,
                bipolar,
            });
        }
    }
    rings
}

/// The rings that belong on the card of module `instance_id`, by param, as its knobs draw them, in their MSEG's colour.
fn rings_on_card(
    rings: &[Ring],
    instance_id: i32,
    cx: &UiCtx,
) -> std::collections::HashMap<usize, crate::ui::widgets::Modulation> {
    let colors = &cx.theme.colors;
    (rings.iter())
        .filter(|r| r.instance_id == instance_id)
        .map(|r| {
            let ring = crate::ui::widgets::Modulation {
                amount: r.amount,
                color: match r.color {
                    SNAKE_RING => crate::theme::Accent::Lfo.color(colors),
                    color if color >= MOD_RINGS => {
                        let kind = crate::song::mods::ModKind::ALL[(color - MOD_RINGS) % 9];
                        crate::ui::mod_bar::color(cx, kind)
                    }
                    color => crate::panels::mseg_color(color, colors),
                },
                now: None,
                bipolar: r.bipolar,
            };
            (r.param, ring)
        })
        .collect()
}

/// Whether `module`'s key range is the full 0–127.
fn full_range(module: &ModuleInstance) -> bool {
    (module.file.key_low, module.file.key_high) == (0, 127)
}

/// The key-learn of module `instance_id` on channel `channel` turned on or off, for the engine.
fn learn(channel: usize, instance_id: i32, on: bool) -> SettingChange {
    SettingChange {
        channel,
        instance_id,
        key: KEY_LEARN,
        value: if on { 1.0 } else { 0.0 },
    }
}

/// A channel a send can go to, as the host gives it ([`send_targets`]).
#[derive(Clone, Debug, PartialEq)]
pub struct SendTarget {
    /// Its channel id (`CHHD`@1080), which `SEND`@0 names.
    pub id: i32,
    pub name: String,
    /// `Add Send` offers it: the master or a send channel that sends nothing back to the rack's channel.
    pub offered: bool,
    /// A sidechain of the rack's modules may name it: not the master, and nothing of the rack's channel (its sends and
    /// sidechains) leads to it, which would close a cycle.
    pub key: bool,
    /// Its send bus (`RHED`@8): ≥ 1 on a send channel.
    pub bus: i32,
    /// A path of its sends reaches the master (the master itself does).
    pub to_master: bool,
    /// `Add MIDI Send` offers it: an instrument or drum channel whose MIDI sends, on or off, lead back to the rack's
    /// channel by no path.
    pub midi: bool,
}

/// What channel `channel`'s sends can name: every other channel of `song`, in song order. `Add Send` offers each send
/// channel by its name, and the master too (it can come back after its send was removed, and the menu has no other
/// way); a channel whose sends or sidechains lead back to `channel` is not offered, nor as a sidechain source one that
/// `channel`'s lead to, nor as a MIDI send target one whose MIDI sends lead back to it, so the app never makes a cycle.
pub fn send_targets(song: &Song, channel: usize) -> Vec<SendTarget> {
    let Some(this) = song.channels.get(channel) else {
        return Vec::new();
    };
    // Each sidechain: (its source's id, its module's channel's id).
    let keys: Vec<(i32, i32)> = (song.channels.iter())
        .flat_map(|c| (c.rack.modules.iter()).filter_map(move |m| Some((m.key_source()?, c.id))))
        .collect();
    // Whether a path of sends, with `keyed` of sidechains too, leads from channel id `from` to `to`.
    let reaches = |from: i32, to: i32, keyed: bool| {
        let (mut seen, mut stack) = (Vec::new(), vec![from]);
        while let Some(id) = stack.pop() {
            if id == to {
                return true;
            }
            if seen.contains(&id) {
                continue;
            }
            seen.push(id);
            let c = song.channels.iter().find(|c| c.id == id);
            stack.extend(
                c.into_iter()
                    .flat_map(|c| &c.file.sends)
                    .map(|s| s.target_channel_id),
            );
            let keyed = keys.iter().filter(|&&(source, _)| keyed && source == id);
            stack.extend(keyed.map(|&(_, channel)| channel));
        }
        false
    };
    // Whether a path of MIDI sends leads from channel id `from` to `to`.
    let midi_reaches = |from: i32, to: i32| {
        let (mut seen, mut stack) = (Vec::new(), vec![from]);
        while let Some(id) = stack.pop() {
            if id == to {
                return true;
            }
            if !seen.contains(&id) {
                seen.push(id);
                let c = song.channels.iter().find(|c| c.id == id);
                let sends = c.into_iter().flat_map(|c| &c.file.midi_sends);
                stack.extend(sends.map(|s| s.target_channel_id));
            }
        }
        false
    };
    (song.channels.iter().enumerate())
        .filter(|&(index, _)| index != channel)
        .map(|(index, c)| SendTarget {
            id: c.id,
            name: c.name.clone(),
            offered: (index == 0 || c.kind == ChannelKind::EffectTrack)
                && !reaches(c.id, this.id, true),
            key: index != 0 && !reaches(this.id, c.id, true),
            bus: c.bus_id,
            to_master: reaches(c.id, 0, false),
            midi: c.kind.plays_notes() && !midi_reaches(c.id, this.id),
        })
        .collect()
}

/// Whether `channel` no longer routes to the master: none of its sends goes there, directly or through `targets`.
pub fn disconnected(channel: &Channel, targets: &[SendTarget]) -> bool {
    !(channel.file.sends.iter()).any(|s| {
        s.target_channel_id == 0
            || (targets.iter()).any(|t| t.id == s.target_channel_id && t.to_master)
    })
}

/// `Create FX Channel` from channel `channel`'s rack ([`RackActions::create_send`]): a new send channel at the end of
/// `song`, and channel `channel`'s send `at` goes to it (`at` past the last send: a new send, at the defaults). Returns
/// the new channel's index; `None` once the channel ids are used up, or for no such channel.
pub fn create_send(song: &mut Song, channel: usize, at: usize) -> Option<usize> {
    if channel >= song.channels.len() {
        return None;
    }
    let new = song.insert_channel(song.channels.len(), ChannelKind::EffectTrack)?;
    let id = song.channels[new].id;
    let buses = song.send_buses();
    let ch = &mut song.channels[channel];
    match ch.file.sends.get_mut(at) {
        Some(send) => send.target_channel_id = id,
        None => ch.file.sends.push(SendState {
            target_channel_id: id,
            ..SendState::default()
        }),
    }
    ch.output_bus = output_bus(&ch.file.sends, &buses);
    Some(new)
}

/// An item of the send-target menu.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum SendPick {
    Target(i32),
    Create,
}

/// The items of the rack ≡ menu.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum RackItem {
    LoadDrumset,
    LoadPreset,
    SavePreset,
    CopyRack,
    ClearRack,
    MinimizeAll,
    MaximizeAll,
    /// Switches between free scrolling and snapping to the cards.
    ScrollMode,
}

/// The rack ≡ menu, one column. `Load Drumset` is only there for a drums channel. `Save Rack preset` is disabled
/// while the rack is `empty`: a preset of nothing. `Copy Rack` copies an empty rack too: nothing, which `Paste` then
/// flashes.
fn rack_menu(drums: bool, empty: bool, snap: bool) -> Vec<PopupItem<RackItem>> {
    use RackItem::*;
    [
        (LoadDrumset, "Load Drumset"),
        (LoadPreset, "Load Rack preset"),
        (SavePreset, "Save Rack preset"),
        (CopyRack, "Copy Rack"),
        (ClearRack, "Clear Rack"),
        (MinimizeAll, "Minimize all"),
        (MaximizeAll, "Maximize all"),
        (
            ScrollMode,
            if snap { "Scroll: Snap" } else { "Scroll: Free" },
        ),
    ]
    .into_iter()
    .filter(|&(item, _)| drums || item != LoadDrumset)
    .enumerate()
    .map(|(row, (item, label))| PopupItem {
        disabled: item == SavePreset && empty,
        ..PopupItem::new(item, 0, row, label)
    })
    .collect()
}

/// A param edit, already written to the song: send it to the engine as [`ParamChange::command`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ParamChange {
    /// The channel's index in the song.
    pub channel: usize,
    pub instance_id: i32,
    /// The module param (0 is Enable), or −1, −2, −3 for Post Gain, Mix and Wet Pan.
    pub index: i32,
    pub value: f32,
}

impl ParamChange {
    pub fn command<R>(self) -> AudioCommand<R> {
        AudioCommand::SetParam {
            channel: self.channel,
            instance_id: self.instance_id,
            index: self.index,
            value: self.value,
        }
    }
}

/// A module setting edit (a control without a param, by its panel `#n`): send it to the engine as
/// [`SettingChange::command`], so the setting sounds without a rebuild (engine-notes item 12).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SettingChange {
    /// The channel's index in the song.
    pub channel: usize,
    pub instance_id: i32,
    pub key: u32,
    pub value: f32,
}

impl SettingChange {
    pub fn command<R>(self) -> AudioCommand<R> {
        AudioCommand::SetSetting {
            channel: self.channel,
            instance_id: self.instance_id,
            key: self.key,
            value: self.value,
        }
    }
}

/// What the app must do after a pass of [`RackPanel::show`]. egui may run a frame in several passes: act on every
/// pass's actions.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct RackActions {
    /// Param edits of this pass, in order.
    pub params: Vec<ParamChange>,
    /// MIDI CC moves of this pass (channel params 7 + n, instance 0): a SoundFont Player's SFZ controls. The song keeps
    /// none, so they are no edit: send them to the engine.
    pub ccs: Vec<ParamChange>,
    /// The rack's chain changed (a module moved or was deleted, the rack cleared), or a note-effect edit or an edit of
    /// a setting the engine reads at build ended (note-effect events, the DW Sampler's zones and the Slicer's slices
    /// are prepared ahead of playback): build a new engine from the song and send `ReplaceSong`.
    pub replace_song: bool,
    /// Cards were minimized or maximized: the song changed, with nothing for the audio.
    pub minimized: bool,
    /// What a finger does on a portrait rack's header.
    pub sheet: Option<Sheet>,
    /// The rack menu's `Scroll: Snap / Free` was picked: the view flips the setting.
    pub toggle_scroll_snap: bool,
    /// A card's settings changed its module's `CSTM`: the song changed. The audio gets the edits as
    /// [`Self::setting_changes`].
    pub settings: bool,
    /// Setting edits of this pass (the panel's hook's included), each module's in key order.
    pub setting_changes: Vec<SettingChange>,
    /// Open the Modules browser to insert a module there. Adding the picked module changes the chain: the engine
    /// needs the song again then too.
    pub open_browser: Option<InsertAt>,
    /// A card's `Copy` (its module) or the rack's `Copy Rack` (every module, top to bottom): put these on the app
    /// clipboard in place of what it held, for the browser's `Paste`. Not a song edit.
    pub copy: Option<Vec<ModuleInstance>>,
    /// A card's `Save preset` or the rack's `Save Rack preset`: open the preset dialog on this. Not a song edit.
    pub preset: Option<PresetSource>,
    /// A card's preset button or the rack's `Load Rack preset`: open the preset picker to load into this.
    pub picker: Option<PresetTarget>,
    /// Issue #98 (Honeydew addition): a card's ◀ (−1) or ▶ (1), by instance id: load the previous or next preset of
    /// its module's folder ([`crate::ui::views::preset_picker::step_preset`]).
    pub step_preset: Option<(i32, i32)>,
    /// A SoundFont Player's `Patch` spinner with no patches to list (or the tap on its error): open the SoundFont picker
    /// for the module with this instance id.
    pub soundfont: Option<i32>,
    /// `Custom` picked in a 3x Osc oscillator's Shape menu (the Shape edit itself is in [`Self::params`]), a Slicer's
    /// `LOAD SAMPLE` or a tap on its waveform, or a Lemon plugin's editor asking for a file: open the sample picker for
    /// the module with this instance id.
    pub module_sample: Option<i32>,
    /// The Slicers whose Sensitivity changed, as [`Self::replace_song`] comes: a slice re-detect, which rewrites the
    /// current clip while the module's AUTO flag is on.
    pub redetect: Vec<i32>,
    /// A Slicer's momentary `AUTO` was pressed: rewrite the current clip with its slices now.
    pub auto_clip: Option<i32>,
    /// Slicers whose slice was tapped: (instance id, slice), to play it once so that it can be heard.
    pub audition: Vec<(i32, usize)>,
    /// The close X, the collapse tab or the left margin was tapped: close the rack.
    pub close: bool,
    /// The `INPUT` menu opened: list the input devices into [`RackPanel::inputs`] for it.
    pub list_inputs: bool,
    /// An `INPUT` menu pick: the channel's input from now on (kept by the host).
    pub input: Option<Route>,
    /// A bound control was pressed, or its parameter menu picked `Add automation track`: the recent control.
    pub touch: Option<Touch>,
    /// A card's `Delete` on the module with this instance id, which automation lanes target: it is still there, for the
    /// app to ask `Delete automation?` and delete it on the answer.
    pub ask_delete: Option<i32>,
    /// `Clear Rack` removing modules that automation lanes target: the channel as it leaves it, held back
    /// ([`hold_removal`]) for the app to ask `Delete automation?` first.
    pub ask_remove: Option<Channel>,
    /// `Create FX Channel` in the send-target menu: make a new send channel and point the channel's send at this index
    /// to it, past the last one for a new send ([`create_send`]); a final song edit.
    pub create_send: Option<usize>,
    /// A DW Sampler's `New from samples…`: open the instrument builder for the module with this instance id.
    pub builder: Option<i32>,
    /// Issue #68: a Lemon card's full screen button: show the editor of the module with this instance id full screen.
    pub lemon_full: Option<i32>,
    /// The head's MOD key: the MOD bar comes or goes.
    pub toggle_mods: bool,
}

/// A card's panel state, and its module's `CSTM` blob as the state last matched it: a card is seeded from the blob
/// when it is made and whenever the blob changed under it (an undo or redo
/// that brings its channel back, a pick, a song opened), and its settings edits are stored into it.
#[derive(Clone, Debug)]
struct Card {
    state: PanelState,
    cstm: Option<Vec<u8>>,
}

/// What one card's pass changed ([`RackPanel::card`]).
#[derive(Default)]
struct CardEdits {
    /// The params the user changed.
    changed: Vec<i32>,
    /// The module's `CSTM` changed.
    stored: bool,
    /// Its preset button was clicked.
    presets: bool,
    /// Issue #98: its ◀ (−1) or ▶ (1) was clicked; 0: neither.
    step: i32,
    /// What a SoundFont Player's patch selector asked for.
    press: Option<Press>,
    /// The MIDI CCs a SoundFont Player's SFZ controls sent, as (channel param, value).
    ccs: Vec<(i32, f32)>,
    /// A Slicer asked for a loop ([`slicer::asks_for_loop`]), or a Lemon plugin's editor for a file
    /// ([`lemon_card::wants_file`]).
    sample: bool,
    /// A Slicer's `AUTO` was pressed ([`slicer::auto_pressed`]).
    auto: bool,
    /// A Wavetable Osc took the next or previous file of its folder as its table: a new song for the engine.
    table_changed: bool,
    /// A Slicer's slice data (markers, per-slice settings) changed: the engine reads it at build.
    slices: bool,
    /// The slice of a Slicer that a tap on its waveform selected: it plays once.
    audition: Option<usize>,
    /// The touch of a bound control.
    touch: Option<Touch>,
    /// The settings the engine gets, by key, in key order.
    sent: Vec<(u32, f32)>,
    /// The press on the module-name label: a long one holds the card to reorder it.
    header: gesture::Press,
    /// A double tap on the module-name label.
    double_tap: bool,
    /// Issue #68: a Lemon card's full screen button was clicked.
    full: bool,
}

/// The live setting changes from slice `k`'s settings `old` to `new`: one `(key, value)` per field that differs
/// ([`honeydew_audio::slicer::SliceField`]).
fn slice_changes(
    k: usize,
    old: &honeydew_audio::slicer::SliceSettings,
    new: &honeydew_audio::slicer::SliceSettings,
) -> Vec<(u32, f32)> {
    use honeydew_audio::slicer::SliceField as F;
    use honeydew_audio::slicer::SliceMode;
    let mode = |m: SliceMode| match m {
        SliceMode::Global => 0.0,
        SliceMode::OneShot => 1.0,
        SliceMode::Gate => 2.0,
        SliceMode::Loop => 3.0,
    };
    let pairs = [
        (F::Gain, old.gain, new.gain),
        (F::FadeIn, old.fade_in, new.fade_in),
        (F::FadeOut, old.fade_out, new.fade_out),
        (F::TrimStart, old.trim_start, new.trim_start),
        (F::TrimEnd, old.trim_end, new.trim_end),
        (F::Mode, mode(old.mode), mode(new.mode)),
        (
            F::Reverse,
            f32::from(u8::from(old.reverse)),
            f32::from(u8::from(new.reverse)),
        ),
        (F::Pan, old.pan, new.pan),
        (F::Pitch, old.pitch, new.pitch),
    ];
    (pairs.into_iter())
        .filter(|(_, a, b)| a != b)
        .map(|(field, _, b)| (field.key(k), b))
        .collect()
}

/// [`slice_changes`] for the effects of a Sampler's slice.
fn fx_changes(
    k: usize,
    old: &honeydew_audio::sampler::SliceFx,
    new: &honeydew_audio::sampler::SliceFx,
) -> Vec<(u32, f32)> {
    use honeydew_audio::sampler::FxField as F;
    let pairs = [
        (F::Filter, old.filter, new.filter),
        (F::Roll, f32::from(old.roll), f32::from(new.roll)),
        (F::Bend, old.bend, new.bend),
        (F::Chance, old.chance, new.chance),
    ];
    (pairs.into_iter())
        .filter(|(_, a, b)| a != b)
        .map(|(field, _, b)| (field.key(k), b))
        .collect()
}

/// [`slice_changes`] for a Sampler's zone. The root of the first is a param.
fn zone_changes(
    k: usize,
    old: &honeydew_audio::sampler::Zone,
    new: &honeydew_audio::sampler::Zone,
) -> Vec<(u32, f32)> {
    use honeydew_audio::sampler::ZoneField as F;
    let of = |z: &honeydew_audio::sampler::Zone| {
        [
            (F::Low, f32::from(z.keys[0])),
            (F::High, f32::from(z.keys[1])),
            (F::Fade, f32::from(z.fade)),
            (F::Soft, f32::from(z.hits[0])),
            (F::Hard, f32::from(z.hits[1])),
            (F::Root, f32::from(z.root)),
            (F::Turn, f32::from(z.turn)),
            (F::Tune, z.tune),
            (F::Gain, z.gain),
            (F::Pan, z.pan),
            (F::Filter, z.filter),
            (F::Start, z.start),
        ]
    };
    (of(old).into_iter().zip(of(new)))
        .filter(|((_, a), (_, b))| a != b)
        .map(|(_, (field, b))| (field.key(k), b))
        .collect()
}

/// A card held to reorder it.
#[derive(Clone, Copy, Debug)]
struct Drag {
    /// Its module's instance id.
    id: i32,
    /// Where the press went down (points): the drag starts once the finger is more than 0.5 U from it vertically.
    origin: Pos2,
    /// The drag has started: each move event runs the step rule.
    started: bool,
    /// When it last stepped, and for how long after that the step rule's evaluations are dropped.
    stepped: Option<(f64, f64)>,
}

/// The snapping scroll ([`RackPanel::scroll_snap`]) goes on to the next card once the finger has moved this many units
/// towards it, whatever the card's height (a short pull must work on a tall card as on a low one), and the shown offset
/// glides to the card with a time constant of [`SNAP_GLIDE_SECS`].
const SNAP_TRIGGER_U: f32 = 1.5;
/// The fraction of the gap to the next card that the trigger distance never exceeds (two close cards: half way).
const SNAP_MAX_FRACTION: f32 = 0.5;
/// How much nearer to the card before the finger must come to go back to it than it had to go to leave it
/// (a fraction of the trigger distance).
const SNAP_HYSTERESIS: f32 = 0.4;

/// How far from the card's top the finger rests right after the snap changed the card, as a fraction of the trigger
/// distance (towards the side it came from: a hair of play so that a trembling finger cannot flip the card back).
const SNAP_REBASE: f32 = SNAP_HYSTERESIS;

/// The card of the snapping scroll for a finger at `free`, `index` being the card shown: on to the next one once the finger
/// has moved `trigger` (points) down from this card's top (at most half the gap), back to the one before once it has moved
/// the same distance up from it. Both distances are measured from the *shown* card, never from the far card's top, so a
/// short pull works the same up as down, whatever the heights of the cards around (#up-scroll on tall cards).
fn snap_index(points: &[f32], free: f32, mut index: usize, trigger: f32) -> usize {
    let Some(last) = points.len().checked_sub(1) else {
        return 0;
    };
    index = index.min(last);
    let before = index;
    let reach = |gap: f32| trigger.min(SNAP_MAX_FRACTION * gap);
    let forward = |at: usize| points[at] + reach(points[at + 1] - points[at]);
    let back = |at: usize| points[at] - reach(points[at] - points[at - 1]);
    while index < last && free > forward(index) {
        index += 1;
    }
    if index == before {
        while index > 0 && free < back(index) {
            index -= 1;
        }
    }
    index
}

/// Where the finger's free position is put after the card changed from `before` to `after`: at the new card's top, with
/// [`SNAP_REBASE`] of the trigger distance of play towards the side the finger came from. Without this the free position
/// would stay where the finger is, far from the new card's top whenever a tall card lies between (the up-scroll bug).
fn snap_rebased(points: &[f32], before: usize, after: usize, trigger: f32) -> f32 {
    let top = points[after];
    let play = SNAP_REBASE * trigger;
    if after > before {
        top - play
    } else {
        top + play
    }
}

#[cfg(test)]
mod snap_tests {
    use super::{snap_index, snap_rebased};

    const POINTS: [f32; 4] = [0.0, 100.0, 500.0, 530.0];
    const T: f32 = 20.0;

    #[test]
    fn the_finger_distance_is_the_same_on_a_low_and_a_tall_card() {
        // Card 0 -> 1 is 100 points tall, card 1 -> 2 is 400: both go on after the same 20 points.
        assert_eq!(snap_index(&POINTS, 19.0, 0, T), 0);
        assert_eq!(snap_index(&POINTS, 21.0, 0, T), 1);
        assert_eq!(snap_index(&POINTS, 119.0, 1, T), 1);
        assert_eq!(snap_index(&POINTS, 121.0, 1, T), 2);
        // Two close cards (30 points): at most half the gap.
        assert_eq!(snap_index(&POINTS, 514.0, 2, T), 2);
        assert_eq!(snap_index(&POINTS, 516.0, 2, T), 3);
    }

    /// A portrait rack let go comes to rest at the closest of its three places; a flick goes one place on.
    #[test]
    fn a_sheet_settles_at_one_of_its_places() {
        assert_eq!(super::settle(0.9, 0.0, 0.6), 1.0);
        assert_eq!(super::settle(0.7, 0.1, 0.6), 0.6);
        assert_eq!(super::settle(0.2, 0.0, 0.6), 0.0);
        assert_eq!(super::settle(0.95, -2.0, 0.6), 0.6);
        assert_eq!(super::settle(0.55, -2.0, 0.6), 0.0);
        assert_eq!(super::settle(0.62, 2.0, 0.6), 1.0);
    }

    /// A card taller than the rack rests at each view of it down to its foot, also as the only one; a rack without room for
    /// a card has no such places.
    #[test]
    fn a_tall_card_without_blocks_rests_at_its_foot_too() {
        use eframe::egui::{Rect, pos2};
        let rack = Rect::from_min_max(pos2(0.0, 0.0), pos2(200.0, 300.0));
        let points = |rack: Rect, heights: &[f32]| {
            let second = vec![None; heights.len()];
            super::RackPanel::snap_points(rack, 10.0, 1.0, false, heights, &second, None, 1e4)
        };
        let first = super::flow_sends(rack, 0.0, 10.0, false, &[70.0], None).cards[0].top();
        let view = 300.0 - first;
        let tall = 3.5 * view;
        let at = points(rack, &[tall / 10.0]);
        let want = [0.0, view, 2.0 * view, tall - view];
        assert_eq!(at.len(), want.len());
        assert!(
            (at.iter().zip(want)).all(|(a, w)| (a - w).abs() < 0.01),
            "{at:?}"
        );
        assert_eq!(points(rack, &[8.0]), [0.0]);
        let shut = rack.with_max_y(first - 5.0);
        assert_eq!(points(shut, &[70.0]).len(), 1);
    }

    /// A card with two blocks that is taller than the rack rests at both; one that fits only at its top.
    #[test]
    fn a_tall_card_rests_at_its_second_block_too() {
        use eframe::egui::{Rect, pos2};
        let points = |height: f32| {
            let rack = Rect::from_min_max(pos2(0.0, 0.0), pos2(200.0, height));
            let second = [Some(14.0), None];
            super::RackPanel::snap_points(
                rack,
                10.0,
                1.0,
                false,
                &[27.0, 8.0],
                &second,
                None,
                1000.0,
            )
        };
        assert_eq!(points(180.0)[..2], [0.0, 140.0]);
        assert_eq!(points(180.0).len(), 3);
        assert_eq!(points(400.0).len(), 2);
    }

    #[test]
    fn a_resting_finger_never_flips() {
        // After a change the free position is rebased ([`snap_rebased`]); a finger resting there stays on its card.
        for rest in [21.0, 40.0, 60.0, 90.0] {
            let at = snap_index(&POINTS, rest, 0, T);
            let free = snap_rebased(&POINTS, 0, at, T);
            for _ in 0..5 {
                assert_eq!(snap_index(&POINTS, free, at, T), at, "{rest}");
            }
        }
        // A long pull passes several cards at once, in both directions.
        assert_eq!(snap_index(&POINTS, 530.0, 0, T), 3);
        assert_eq!(snap_index(&POINTS, -5.0, 3, T), 0);
        assert_eq!(snap_index(&[], 10.0, 2, T), 0);
    }

    #[test]
    fn going_back_needs_the_same_short_pull_whatever_the_card_before_is() {
        // Card 2 (top 500) comes after a 400-point card: 21 points up from it are enough, 19 are not.
        assert_eq!(snap_index(&POINTS, 481.0, 2, T), 2);
        assert_eq!(snap_index(&POINTS, 479.0, 2, T), 1);
        // And after the change the finger rests at the card's top with play, so it does not bounce back down.
        let free = snap_rebased(&POINTS, 2, 1, T);
        assert_eq!(snap_index(&POINTS, free, 1, T), 1);
        let free = snap_rebased(&POINTS, 1, 2, T);
        assert_eq!(snap_index(&POINTS, free, 2, T), 2);
    }
}

const SNAP_GLIDE_SECS: f32 = 0.045;
/// The time constant of the glide to a module that a pill or a stepper picked (seconds): about a quarter of a second to
/// arrive, quick enough not to hold up the work and slow enough to follow with the eye.
const NAV_GLIDE_SECS: f32 = 0.055;

/// The rack panel's own state: scrolling, the open menu or dialog, and each card's panel state.
#[derive(Debug, Default)]
pub struct RackPanel {
    /// The channel index last drawn. Instance ids repeat across channels (every instrument is id 2), so another
    /// channel's rack starts afresh: scroll, open menu or dialog. Panel states are kept.
    channel: usize,
    /// How far the content is scrolled up, in points: past either end while a finger pulls it there, a card is held,
    /// or it springs back.
    scroll: f32,
    /// Its scroll controller: the touch, the fling, the spring.
    scroller: Scroller,
    /// SETTINGS `Rack scrolling` is `Snap` (set by the view each frame): the content follows the finger card by card,
    /// each card standing flush under the header, with a haptic tick whenever the next one takes over.
    pub scroll_snap: bool,
    /// While snapping: where the finger has pulled the content (points), which the shown offset [`Self::scroll`] is
    /// the nearest card top to, and the index of that card top (to tick when it changes).
    snap_free: f32,
    snap_index: Option<usize>,
    /// The offset the snapping scroll last wrote to [`Self::scroll`]: another value there is a jump from elsewhere
    /// (a card scrolled into view), which the snapping follows from the nearest card.
    snap_written: f32,
    /// The rack is a portrait window's sheet, whose header drags it ([`Sheet`]): set by the view each frame.
    pub sheet: bool,
    /// It stands in the app's housing.
    housed: bool,
    /// The MOD bar's key was tapped in this pass.
    mods_tapped: bool,
    /// The MOD bar stands under it; `None`: there is no key for it. The host sets it.
    pub mod_bar: Option<bool>,
    /// The rack is on a phone on its side; the host sets it.
    pub on_side: bool,
    /// The housed rack stands on a phone on its side: the column left of its cards, in device px.
    beside: Option<Rect>,
    /// The steppers' moves since the last frame: set by the view.
    pub nav_step: i32,
    /// The module with this instance id is to be brought into sight, as a tap on its name does (the mixer's rows).
    pub nav_go: Option<i32>,
    /// Where a tap on a pill or a stepper sends the content (points), and the module it is for with the offset it rests
    /// at: that module is the active one while the content rests there, which the last cards of a rack (their tops lie
    /// past the end of the scroll) could not be otherwise.
    nav_glide: Option<f32>,
    nav_active: Option<(usize, f32)>,
    /// Where a hand left the names on the strip over the cards.
    strip: strip::Slid,
    /// Each card's panel state (its settings and tab page), by channel index, instance id and module type, so a
    /// reused id of another type starts afresh.
    panels: HashMap<(usize, i32, u16), Card>,
    /// The settings an MSEG's `Copy settings` took (its params), for `Paste settings` on any MSEG.
    mseg_copy: Option<Vec<f32>>,
    /// The open card menu: its card and the point it is centred on.
    card_menu: Option<(i32, Pos2)>,
    /// The open rack menu's centre.
    rack_menu: Option<Pos2>,
    /// The open Mix / Post Gain / Wet Pan dialog: its card and the icon centre it hangs from.
    dialog: Option<(i32, Pos2)>,
    /// The open `INPUT` menu's centre.
    input_menu: Option<Pos2>,
    /// The input devices for the open `INPUT` menu, and the channel's input among them: the host lists them when
    /// [`RackActions::list_inputs`] asks. `None` until then; the menu shows once they are there.
    pub inputs: Option<(Vec<InputDevice>, Option<InputChoice>)>,
    /// The input row's: the `Enable multitrack recording` setting (it shows the arm button), and the 25 ms peaks of the
    /// channel's input, newest first, for the level meter; `None` without an open input. The host sets them each frame.
    pub multitrack: bool,
    pub input_peaks: Option<[f32; METER_RINGS]>,
    /// The `Set middle C to C4` setting: the cards' app octave offset ([`panels::flag::OCTAVE_OFFSET`]). The host sets
    /// it each frame.
    pub middle_c_is_c4: bool,
    /// The frames the input row has been shown since the rack showed this channel ([`input_appear`]), and the last
    /// egui frame (`cumulative_frame_nr`) the rack was shown in: a gap is a rack opened again.
    input_frames: u32,
    shown_frame: u64,
    /// A note effect's param, Lemon Reverb's Room Size (`honeydew_audio::lemon::rebuilds`), or a setting the engine
    /// reads at build ([`settings::rebuilds`]), changed; once the pointer is up the engine needs the song again.
    note_edit: bool,
    /// The Slicers whose rebuild setting (Sensitivity) changed since the last [`RackActions::replace_song`].
    redetect: Vec<i32>,
    /// The pointer is over an overlay: the wheel is not the rack's. The host sets it each frame.
    pub covered: bool,
    /// This frame's module meters, the output snapshot's, or `None` without a running stream: each card posts its
    /// module's meter and analysis for the panel's draws ([`panels::post_feed`]). The host sets it each frame.
    pub meters: Option<Vec<ModuleMeter>>,
    /// The patches of the SoundFonts the SoundFont Players name, as read: the host reads each one the first time a
    /// rack shows it ([`soundfont_player::wire`] shows one it has not read yet as loading).
    pub soundfonts: SoundFonts,
    /// The channels the rack's sends can name: the host sets it each frame ([`send_targets`]).
    pub targets: Vec<SendTarget>,
    /// The recent control, by channel id, for a Modulator's `Modulate recent control`, and the names of the rack's
    /// Modulators' targets ([`modulation_names`]): the host sets them each frame.
    pub recent: Option<(i32, AutomationTarget)>,
    pub modulations: Vec<((i32, u8), String)>,
    /// The instance ids of the rack's MSEGs in rack order (the colour of each is its place), and the rings the MSEGs
    /// of the whole song draw on this channel's knobs ([`rings`]): the host sets them each frame.
    pub rings: Vec<Ring>,
    /// The key-learn of `Set Range` / `Set First Note`: the module's instance id, and the low key once played.
    learning: Option<(i32, Option<u8>)>,
    /// The keys played on the channel since the last pass ([`Self::key_played`]).
    played: Vec<u8>,
    /// The open send-target menu: the send it retargets (`None`: `Add Send`) and its centre.
    send_menu: Option<(Option<usize>, Pos2)>,
    /// The open `Add MIDI Send` menu's centre.
    midi_menu: Option<Pos2>,
    /// The open sidechain menu: its card and its centre ([`Self::key_menu`]).
    key_menu: Option<(i32, Pos2)>,
    /// The open menu of a Snake's modulation target: its card, its centre and, on the second level, the module whose
    /// params it lists (an index of the modules after the Snake, [`Self::snake_menu`]).
    snake_menu: Option<(i32, Pos2, Option<usize>)>,
    /// The MSEG page whose target [`Self::snake_menu`] picks (0 for a Snake).
    snake_slot: u8,
    /// The MSEG whose `Map` button is lit: the next control touched on a card of the channel becomes its target
    /// ([`Self::map_pick`]).
    mapping: Option<(i32, u8)>,
    /// The control touched while [`Self::mapping`]: the card's module and the param.
    map_pick: Option<AutomationTarget>,
    /// The card held to reorder it. Meanwhile every card shows minimized, a view the song does not hold.
    drag: Option<Drag>,
    /// The swap slides by instance id: how far (U) each card is drawn from its laid-out place.
    slides: HashMap<i32, f32>,
    /// The height (U) each card settled at last frame, by instance id: a change of it (minimize, maximize) starts
    /// the ease in [`Self::eased`].
    settled: HashMap<i32, f32>,
    /// The height (U) of each card on its way to a new one, by instance id. A card's content stays visible meanwhile,
    /// laid out at the larger of the two heights and clipped to the card ([`Self::ease_span`]), so it unfolds.
    eased: HashMap<i32, f32>,
    /// How fast (U/s) each easing card's height moves: the spring's velocity.
    eased_speed: HashMap<i32, f32>,
    /// The height (U) the content of an easing card is laid out at: the larger of where the ease began and its target.
    ease_span: HashMap<i32, f32>,
    /// The frame the slides last decayed in.
    slid: u64,
    /// The shown channel's id, for its plugin cards.
    channel_id: i32,
    /// Each plugin card's page and editor error, by channel index and instance id.
    plugin_cards: HashMap<(usize, i32), plugin_card::PluginCard>,
    /// Each built-in Lemon plugin's card: its editor's texture and the pointer's state.
    lemon_cards: HashMap<(usize, i32), lemon_card::LemonCard>,
    /// The card column's width and the U, in device pixels, as last laid out: a Lemon card's height follows its width.
    column: (f32, f32),
    /// In a phone-size window, as last laid out: the SoundFont Player's card height, and whether its controls take two
    /// rows ([`SOUNDFONT_PHONE`]).
    soundfont_phone: Option<(f32, bool)>,
    /// In a portrait phone window, as last laid out: the GMSynth's card is tall, and its tab strips show two pages at
    /// once ([`GMSYNTH_PORTRAIT`], `PanelState::dual_tabs`) unless [`Self::gmsynth_single`].
    gmsynth_portrait: bool,
    /// The GMSynth card's `One page` choice: one page under one strip, in a shorter card ([`GMSYNTH_SINGLE`]).
    gmsynth_single: bool,
    /// The pointer was over a Lemon card's editor last frame: the wheel is the editor's, not the rack's.
    lemon_wheel: bool,
    /// Issue #68: the Lemon card (channel index, instance id) whose editor shows full screen, which drives it: the card
    /// shows its last frame meanwhile.
    pub lemon_full: Option<(usize, i32)>,
    /// The rack tab's centre height in points ([`crate::ui::main_screen::rack_tab_pill`]): a side rack's collapse tab
    /// sits there. The host sets it each frame.
    pub tab_y: f32,
}

impl RackPanel {
    /// Follows the channels to `channel(index)` (`None`: gone) after they moved, so that each keeps its panel states
    /// and the rack drawn keeps its scroll and open menu. A gone channel's panel states go, and so does its rack's
    /// state.
    pub fn rekey(&mut self, channel: &dyn Fn(usize) -> Option<usize>) {
        let panels = std::mem::take(&mut self.panels);
        let panels = (panels.into_iter())
            .filter_map(|((c, id, ty), state)| Some(((channel(c)?, id, ty), state)))
            .collect();
        match channel(self.channel) {
            Some(index) => (self.channel, self.panels) = (index, panels),
            None => {
                *self = Self {
                    panels,
                    ..Self::default()
                }
            }
        }
    }

    /// The host calls it for each live key played (keyboard, pads, MIDI), on the song's channel `channel`; a key on
    /// another channel than the rack's is not its. While a card's `Set Range` learns, the next two keys are the low and
    /// high bounds of its module's key range, in either order; a Slicer's `Set First Note` takes one, as its `ADD1` low
    /// key. The next [`Self::show`] makes the edit.
    pub fn key_played(&mut self, channel: usize, key: u8) {
        if self.learning.is_some() && channel == self.channel {
            self.played.push(key.min(127));
        }
    }

    /// Ends a running key-learn with nothing learnt (the song is going): the setting that turns it off, for the
    /// engine and the screen-only settings `AudioLink` re-sends to each new engine.
    pub fn end_learn(&mut self) -> Option<SettingChange> {
        self.played.clear();
        let (id, _) = self.learning.take()?;
        Some(learn(self.channel, id, false))
    }

    /// What the keyboard panel shows while a key-learn waits.
    pub fn learn_prompt(&self) -> Option<&'static str> {
        match self.learning? {
            (_, None) => Some("Play a note to set the lower range bound..."),
            (_, Some(_)) => Some("Play a note to set the upper range bound..."),
        }
    }

    /// Gives channel `to` a copy of channel `from`'s panel states (a cloned channel's rack), replacing its own. A
    /// Multiband's soloed band stays behind: it is screen-only state that only the source's engine holds, so the
    /// clone's card works it out and sends it on its first pass.
    pub fn copy_panels(&mut self, from: usize, to: usize) {
        self.panels.retain(|&(c, ..), _| c != to);
        let copies: Vec<_> = (self.panels.iter())
            .filter(|&(&(c, ..), _)| c == from)
            .map(|(&(_, id, ty), card)| {
                let mut card = card.clone();
                if ty == MULTIBAND {
                    card.state.settings.remove(&cstm::MULTIBAND_SOLO_BAND);
                }
                ((to, id, ty), card)
            })
            .collect();
        self.panels.extend(copies);
    }

    /// A card's height in U ([`card_height`]). A built-in Lemon plugin's card is as tall as its editor at the card
    /// column's width, its aspect kept.
    fn card_height(&self, module: &ModuleInstance) -> f32 {
        self.eased
            .get(&module.instance_id)
            .copied()
            .unwrap_or_else(|| self.card_target(module))
    }

    /// The height a card settles at: [`Self::card_height`] without the minimize animation.
    fn card_target(&self, module: &ModuleInstance) -> f32 {
        let (column, u) = self.column;
        // A Slicer with a loop grows: the slice controls show under the waveform.
        if module.type_id == slicer::TYPE_ID && !module.minimized && slicer::has_loop(module) {
            return slicer::LOADED_HEIGHT;
        }
        // A Trance Gate with `EXPAND` on has a window taller by several U.
        if module.type_id == honeydew_audio::trance_gate::TRANCE_GATE && !module.minimized {
            let key = (self.channel, module.instance_id, module.type_id);
            let expanded = self
                .panels
                .get(&key)
                .is_some_and(|c| crate::panels::trance_gate_expanded(&c.state));
            return if expanded {
                crate::panels::fx_trance_gate_expanded_height()
            } else {
                crate::panels::fx_trance_gate_height()
            };
        }
        if let (Some((h, _)), soundfont_player::TYPE_ID, false) =
            (self.soundfont_phone, module.type_id, module.minimized)
        {
            return h;
        }
        if self.gmsynth_portrait
            && module.type_id == SynthKind::GmSynth.type_id()
            && !module.minimized
        {
            return if self.gmsynth_single {
                GMSYNTH_SINGLE
            } else {
                GMSYNTH_PORTRAIT
            };
        }
        match lemon_plugin(module) {
            Some(b) if !module.minimized && u > 0.0 => {
                // The body is 4 px narrower than the column and its rect 1 px shorter than its rows ([`content_rect`]).
                let card = self.lemon_cards.get(&(self.channel, module.instance_id));
                let size = lemon_card::shown_size(card, b);
                2.0 + (lemon_card::body_height(size, column - 4.0) + 1.0) / u
            }
            _ => card_height(module),
        }
    }

    /// Eases each card's height toward its target, so that minimizing or maximizing a card does not jump. Done once a
    /// frame before the layout; with `Animation` reduced, or while a card is held (every card shows minimized then),
    /// a change takes effect at once.
    fn ease_heights(
        &mut self,
        ctx: &eframe::egui::Context,
        modules: &[ModuleInstance],
        held: bool,
    ) {
        let mut live = Vec::with_capacity(modules.len());
        let mut moving = false;
        for m in modules {
            live.push(m.instance_id);
            let target = self.card_target(m);
            let before = self.settled.insert(m.instance_id, target);
            if held || !crate::ui::anim::enabled(ctx) {
                self.eased.remove(&m.instance_id);
                self.eased_speed.remove(&m.instance_id);
                self.ease_span.remove(&m.instance_id);
                continue;
            }
            let from = self.eased.get(&m.instance_id).copied().or(before);
            let speed = self.eased_speed.get(&m.instance_id).copied().unwrap_or(0.0);
            let Some(from) = from.filter(|f| (f - target).abs() > 0.01 || speed.abs() > 0.3) else {
                self.eased.remove(&m.instance_id);
                self.eased_speed.remove(&m.instance_id);
                self.ease_span.remove(&m.instance_id);
                continue;
            };
            // A spring with a little weight and a slight overshoot (Material 3 expressive: a spatial spring, damping
            // ratio 0.65, about 4 Hz): the card swings to its height, overshoots a touch and settles.
            // A softer spring than a snap (about 6 Hz, a third of a second to arrive), integrated in short steps so that
            // a slow frame cannot make it jump.
            const OMEGA: f32 = 14.0;
            const ZETA: f32 = 0.7;
            let frame = crate::ui::anim::frame_dt(ctx).min(1.0 / 20.0);
            let reduced = crate::ui::anim::step(ctx, 0.8) >= 1.0;
            let (mut v, mut next) = (speed, from);
            let parts = (frame / (1.0 / 240.0)).ceil().max(1.0) as usize;
            let dt = frame / parts as f32;
            for _ in 0..parts {
                v += (OMEGA * OMEGA * (target - next) - 2.0 * ZETA * OMEGA * v) * dt;
                next = (next + v * dt).max(0.5);
            }
            // What the content is laid out at while the card moves. Folding or unfolding a card (one end is the header
            // alone) keeps the content visible at the larger height, fixed for the whole move: the spring's overshoot
            // must not stretch it, or a panel with flexible rows would breathe and snap at the end. Any other change
            // (EXPAND) lays out at the new height at once, so that the panel does not stretch while the card grows or
            // shrinks, and its end is no jump either.
            if from.min(target) <= CARD_HEADER + 0.5 {
                self.ease_span
                    .entry(m.instance_id)
                    .and_modify(|s| *s = s.max(target))
                    .or_insert(target.max(from));
            } else {
                self.ease_span.insert(m.instance_id, target);
            }
            if reduced || ((next - target).abs() < 0.03 && v.abs() < 0.3) {
                self.eased.remove(&m.instance_id);
                self.eased_speed.remove(&m.instance_id);
                self.ease_span.remove(&m.instance_id);
            } else {
                self.eased.insert(m.instance_id, next);
                self.eased_speed.insert(m.instance_id, v);
                moving = true;
            }
        }
        self.settled.retain(|id, _| live.contains(id));
        self.eased.retain(|id, _| live.contains(id));
        self.eased_speed.retain(|id, _| live.contains(id));
        self.ease_span.retain(|id, _| live.contains(id));
        if moving {
            ctx.request_repaint();
        }
    }

    /// The snap points of the snapping scroll ([`Self::scroll_snap`]): the offsets (points) that put each card flush
    /// under the header, clamped to the end of the rack (`max`), and the second block of each card that has one (`second`,
    /// in U under the card's top) where the whole card does not fit. A taller card without one rests at each view of it down
    /// to its foot, so that all its controls can be reached.
    #[allow(clippy::too_many_arguments)]
    fn snap_points(
        rack: Rect,
        u: f32,
        ppp: f32,
        input: bool,
        heights: &[f32],
        second: &[Option<f32>],
        sends: Option<SendRows>,
        max: f32,
    ) -> Vec<f32> {
        let cards = flow_sends(rack, 0.0, u, input, heights, sends).cards;
        let Some(first) = cards.first().map(|c| c.top()) else {
            return Vec::new();
        };
        let mut points: Vec<f32> = Vec::with_capacity(cards.len());
        for (i, c) in cards.iter().enumerate() {
            let fits = c.height() <= rack.bottom() - first;
            let block = second.get(i).copied().flatten().filter(|_| !fits);
            let tops = [Some(c.top()), block.map(|b| c.top() + b * u)];
            let offset = |top: f32| ((top - first) / ppp).clamp(0.0, max.max(0.0));
            points.extend(tops.into_iter().flatten().map(offset));
            let view = rack.bottom() - first;
            if !fits && block.is_none() && view > u {
                let foot = c.bottom() - view;
                let views = (1..).map(|k| c.top() + k as f32 * view);
                points.extend(views.take_while(|&top| top < foot).map(offset));
                // A sliver that is only the card's rim is no place of its own.
                points.extend((c.height() - view > 0.25 * u).then(|| offset(foot)));
            }
        }
        points.dedup_by(|a, b| (*a - *b).abs() < 0.5);
        points
    }

    /// One frame of the snapping scroll, after the scroller moved `snap_free` (the finger's position): the card
    /// shown (`snap_index`) changes to the next one in the drag's direction once the finger has moved a fixed distance
    /// (`trigger`, points) towards it (a fling does not coast: a lifted finger leaves the content on that card), with a fine haptic tick
    /// for each card. The shown offset glides to the card's top in a fraction of a second, so the jump is seen but
    /// never abrupt. A wheel or key step moves one card (`stepped_from` is the free position it started from).
    fn snap(&mut self, ui: &Ui, points: &[f32], stepped_from: Option<f32>, trigger: f32) {
        if points.is_empty() {
            return;
        }
        let last = points.len() - 1;
        let free = self.snap_free;
        let mut index = self.snap_index.unwrap_or(0).min(last);
        let before = index;
        match stepped_from {
            Some(from) if (free - from).abs() > 0.5 => {
                index = if free > from {
                    (index + 1).min(last)
                } else {
                    index.saturating_sub(1)
                };
            }
            _ => index = snap_index(points, free, index, trigger),
        }
        if index != before && self.scroller.touching() {
            // A card is a long way: the click of a place, not the fine tick of a list.
            crate::haptics::play(ui.ctx(), crate::haptics::Kind::Snap);
            // Count the finger's distance from the new card's top, not from where the finger happens to be.
            self.snap_free = snap_rebased(points, before, index, trigger);
        }
        self.snap_index = Some(index);
        let target = points[index];
        if !self.scroller.touching() {
            // The finger is up: no fling, no spring; the content rests on the card.
            self.scroller.halt();
            self.snap_free = target;
        }
        // Glide: the shown offset closes in on the card's top (about 0.2 s to arrive).
        let dt = ui.input(|i| i.stable_dt).min(0.05);
        let gap = target - self.scroll;
        if gap.abs() < 0.5 {
            self.scroll = target;
        } else {
            self.scroll += gap * (1.0 - (-dt / SNAP_GLIDE_SECS).exp());
            ui.ctx().request_repaint();
        }
        self.snap_written = self.scroll;
    }

    /// The module the rack is on: the one the stepper or pill sent it to while it rests there, else the last one whose top
    /// has reached the top of the view (the last card when the content is at its end).
    fn nav_active_module(&self, tops: &[f32], max: f32) -> usize {
        let Some(last) = tops.len().checked_sub(1) else {
            return 0;
        };
        if let Some((module, at)) = self.nav_active
            && module <= last
            && (self.nav_glide.is_some() || (self.scroll - at).abs() < 1.0)
        {
            return module;
        }
        if max > 0.0 && self.scroll >= max - 0.5 {
            return last;
        }
        tops.iter()
            .rposition(|&t| t <= self.scroll + 1.0)
            .unwrap_or(0)
    }

    /// Sends the content to module `to` (its top, as far as the end of the content allows).
    fn nav_to(&mut self, to: usize, tops: &[f32], max: f32) {
        let Some(&top) = tops.get(to) else {
            return;
        };
        let target = top.clamp(0.0, max.max(0.0));
        self.nav_glide = Some(target);
        self.nav_active = Some((to, target));
    }

    /// Draws the rack of `channel` (the song's channel `index`) in `rect` and returns what the app must do. Edits go
    /// to the channel directly.
    pub fn show(
        &mut self,
        ui: &mut Ui,
        cx: &UiCtx,
        rect: Rect,
        index: usize,
        channel: &mut Channel,
    ) -> RackActions {
        let m = cx.m;
        let (ppp, u) = (m.ppp(), m.u_px());
        let hue = channel_color(channel.hue, cx.theme);
        let ink = hue.to_color32();
        // What the cards lie on.
        let contrast = widgets::gear::floor(cx);
        let px = rect * ppp;
        let whole = Rect::from_min_max(px.min.round(), px.max.round());
        self.housed = housing::state(ui.ctx()).on;
        let housed = self.housed;
        // On a phone on its side the cards have what the column leaves them.
        let column_w = whole.width() - RACK_W * u;
        self.beside = (housed && self.on_side)
            .then(|| whole.with_max_x(whole.left() + column_w.max(1.2 * u).round()));
        let beside = self.beside;
        let rack = beside.map_or(whole, |c| whole.with_min_x(c.right()));
        let rect = rack / ppp;
        let mut actions = RackActions::default();
        // Which control the press that is down began on (a card that slides under a scrolling finger is not it).
        crate::panels::note_press(ui);
        self.channel_id = channel.id;
        // The links of the channel's `CCLK`: its bound controls' `Unlink from MIDI CC`.
        panels::set_cc_links(ui.ctx(), links::links(&channel.file.cc_links));
        let chrome_of = move |rack: Rect| match (housed, beside) {
            (true, Some(column)) => Chrome::standing(rack, column, m),
            (true, None) => Chrome::housed(rack, m),
            (false, _) => Chrome::new(rack, u),
        };
        // What the housing leaves open for the cards.
        let frame = chrome_of(rack);
        let window = Rect::from_x_y_ranges(
            housing::inner(rect, m).x_range(),
            frame.header_bottom / ppp..=(rack.bottom() - frame.foot) / ppp,
        );
        if housed {
            housing::body(ui.painter(), cx, whole / ppp);
            ui.painter().rect_filled(window, 0.0, contrast);
        } else {
            ui.painter().rect_filled(rect, 0.0, contrast);
        }
        let flow_sends = |rack: Rect,
                          scroll: f32,
                          u: f32,
                          input: bool,
                          heights: &[f32],
                          sends: Option<SendRows>| {
            flow_in(&chrome_of(rack), rack, scroll, u, input, heights, sends)
        };
        if self.channel != index {
            // Another channel's rack: a key-learn ends on the channel it was on.
            if let Some((id, _)) = self.learning {
                actions.setting_changes.push(learn(self.channel, id, false));
            }
            // What the host set for this frame stays, and so does a pending note-effect rebuild: a keyboard switch of
            // the current channel mid-drag still builds the edit in once the pointer is up.
            let panels = std::mem::take(&mut self.panels);
            *self = Self {
                channel: index,
                panels,
                note_edit: self.note_edit,
                meters: std::mem::take(&mut self.meters),
                soundfonts: std::mem::take(&mut self.soundfonts),
                targets: std::mem::take(&mut self.targets),
                covered: self.covered,
                multitrack: self.multitrack,
                input_peaks: self.input_peaks,
                middle_c_is_c4: self.middle_c_is_c4,
                nav_step: self.nav_step,
                nav_go: self.nav_go,
                tab_y: self.tab_y,
                housed,
                mod_bar: self.mod_bar,
                on_side: self.on_side,
                beside,
                ..Self::default()
            };
        }
        self.panels.retain(|&(ch, id, ty), _| {
            ch != index || channel.rack.get(id).is_some_and(|m| m.type_id == ty)
        });

        // Scrolling first: the content is placed from the new offset, by the editors' law: the controls get the touch
        // first, as they are on top.
        // While a card is held, every card shows minimized.
        let held = self.drag.map(|d| d.id);
        let chrome = chrome_of(rack);
        let grab_bottom = if self.sheet {
            chrome.header_bottom / ppp
        } else {
            rect.top()
        };
        let column = (rack.right() - chrome.margin).floor() - (rack.left() + chrome.margin).floor();
        self.column = (column, u);
        let screen = ui.ctx().viewport_rect();
        self.soundfont_phone =
            (screen.width().min(screen.height()) * ppp < PHONE_SIDE * u).then(|| {
                match crate::metrics::is_portrait(screen) {
                    true => (SOUNDFONT_PORTRAIT, true),
                    false => (SOUNDFONT_PHONE, false),
                }
            });
        let phone = screen.width().min(screen.height()) * ppp < PHONE_SIDE * u;
        self.gmsynth_portrait = phone && crate::metrics::is_portrait(screen);
        self.ease_heights(ui.ctx(), &channel.rack.modules, held.is_some());
        let heights: Vec<f32> = (channel.rack.modules.iter())
            .map(|m| held.map_or(self.card_height(m), |_| CARD_HEADER))
            .collect();
        let sends = (channel.kind != ChannelKind::Master).then(|| SendRows {
            rows: channel.file.sends.len(),
            disconnected: disconnected(channel, &self.targets),
            midi: (channel.kind.plays_notes()).then_some(channel.file.midi_sends.len()),
        });
        let input = channel.kind == ChannelKind::AudioRecord;
        let end = flow_sends(rack, 0.0, u, input, &heights, sends).bottom;
        // One axis, y in points over the whole rack. Not while a card is held: neither its finger nor the wheel scrolls
        // (the card steps instead), and the offset is not clamped, keeping the card in place as the cards shrink and
        // grow, until the scroller lets go of the touch with the hold and springs back from there.
        let axes = |scroll: f32| {
            let y = Axis {
                pos: f64::from(scroll),
                zoom: 1.0,
                range: [0.0, f64::from((end - rack.top()) / ppp)],
                zoom_range: [1.0; 2],
                view: rect.y_range(),
            };
            [Axis::OFF, y]
        };
        let scroll_id = ui.id().with("rack");
        // The module tops (points from the first) and the module the rack is on: what the steppers and the pills move from.
        let tops: Vec<f32> = {
            let cards = flow_sends(rack, 0.0, u, input, &heights, sends).cards;
            let first = cards.first().map_or(0.0, |c| c.top());
            cards.iter().map(|c| (c.top() - first) / ppp).collect()
        };
        let max_scroll = axes(self.scroll)[Y].max() as f32;
        let active = self.nav_active_module(&tops, max_scroll);
        let step = std::mem::take(&mut self.nav_step);
        if step != 0 && !tops.is_empty() {
            let to = (active as i32 + step).clamp(0, tops.len() as i32 - 1) as usize;
            self.nav_to(to, &tops, max_scroll);
        }
        // A tap on a pill or a stepper glides the content to the module (fast, but seen); a finger on it ends the glide.
        if let Some(target) = self.nav_glide {
            if self.scroller.touching() || held.is_some() {
                self.nav_glide = None;
            } else {
                let dt = ui.input(|i| i.stable_dt).min(0.05);
                let gap = target - self.scroll;
                if gap.abs() < 0.5 {
                    self.scroll = target;
                    self.nav_glide = None;
                } else {
                    self.scroll += gap * (1.0 - (-dt / NAV_GLIDE_SECS).exp());
                    ui.ctx().request_repaint();
                }
                self.scroller.halt();
                self.snap_free = self.scroll;
                self.snap_written = self.scroll;
                self.snap_index = None;
            }
        }
        if held.is_none() && self.nav_glide.is_none() {
            // Over a Lemon card's editor the wheel is the editor's.
            let wheel = if std::mem::take(&mut self.lemon_wheel) {
                Rect::NOTHING
            } else {
                rect
            };
            let zones = Zones {
                // A sheet's header is its handle, not a place to scroll from.
                touch: [Rect::NOTHING, rect.with_min_y(grab_bottom)],
                wheel_scroll: wheel,
                ..Zones::NONE
            };
            // No new touch or wheel under an overlay (an open menu or dialog's backdrop is one), nor in a rack sliding
            // out, which is drawn disabled.
            let opts = scroller::Options {
                covered: self.covered || !ui.is_enabled(),
                follow: false,
            };
            // Snap: the scroller moves a free position with the finger; the card shown follows it ([`Self::snap`]).
            let snapping = self.scroll_snap && self.drag.is_none() && !self.covered;
            let rest = self.scroller.is_idle();
            // Another place was set from outside (a card brought into view): the snapping starts again from there.
            let moved_outside = snapping && (self.scroll - self.snap_written).abs() > 0.01;
            if moved_outside {
                self.snap_index = None;
                self.snap_free = self.scroll;
            }
            let start = if snapping {
                self.snap_free
            } else {
                self.scroll
            };
            let mut axes = axes(start);
            (self.scroller).update(ui, scroll_id, m.u(1.0), &zones, &mut axes, opts);
            let moved = axes[Y].pos as f32;
            if snapping {
                let from = start;
                self.snap_free = moved;
                let second: Vec<Option<f32>> = (channel.rack.modules.iter())
                    .map(|m| match m.type_id {
                        _ if m.minimized => None,
                        honeydew_audio::sting::STING => Some(crate::panels::fx_sting_lower_top()),
                        _ => None,
                    })
                    .collect();
                let points = Self::snap_points(
                    rack,
                    u,
                    ppp,
                    input,
                    &heights,
                    &second,
                    sends,
                    axes[Y].max() as f32,
                );
                if self.snap_index.is_none() {
                    // First frame: the card nearest to the offset.
                    self.snap_index = (0..points.len()).min_by(|&a, &b| {
                        (points[a] - from)
                            .abs()
                            .total_cmp(&(points[b] - from).abs())
                    });
                }
                let stepped =
                    (rest && self.scroller.is_idle() && (moved - from).abs() > 0.5).then_some(from);
                self.snap(ui, &points, stepped, SNAP_TRIGGER_U * u / ppp);
            } else {
                self.scroll = moved;
                self.snap_index = None;
            }
        }
        // Clicks that nothing on the rack takes are the rack's (not a control a few points off, such as the collapse
        // tab). A drag is the scroller's; that none reaches what lies behind is [`crate::ui::leaving::under`]'s.
        ui.interact(rect, ui.id().with("rack clicks"), Sense::click());
        let at = (self.scroll * ppp).round();
        let f = flow_sends(rack, at, u, input, &heights, sends);

        // The scrolling content ends where the first card starts, half a card gap under the header bar: a card scrolled
        // up is gone before it reaches the bar's rounded corners (GitHub #123).
        let outer = ui.clip_rect();
        let header_bottom = chrome_of(rack).header_bottom;
        let top = header_bottom + (card_gap(u) / 2.0).floor();
        ui.set_clip_rect(match housed {
            true => outer.intersect(window),
            false => outer.intersect(rect.with_min_y(top / ppp)),
        });
        let (mut confirmed, mut held_rect) = (None, None);
        // The held card draws last, over a neighbour sliding past it.
        let mut cards: Vec<_> = channel.rack.modules.iter_mut().zip(&f.cards).collect();
        cards.sort_by_key(|(m, _)| held == Some(m.instance_id));
        for (module, card) in cards {
            let id = module.instance_id;
            let slide = self.slides.get(&id).map_or(0.0, |o| o * u);
            let card = card.translate(vec2(0.0, slide)) / ppp;
            // The held card goes on taking its press wherever it is.
            if held != Some(id) && !ui.clip_rect().intersects(card) {
                continue;
            }
            let edits = self.card(
                ui,
                cx,
                card,
                module,
                held.is_some(),
                ink,
                if input { 1 } else { 2 },
            );
            // The name label's gestures: a double tap is the menu's `Minimize` / `Maximize`, a long press holds the
            // card, and its release lets go.
            let header = edits.header;
            if edits.double_tap {
                module.minimized ^= true;
                actions.minimized = true;
                // The card springs open or folds shut: a bounce or a soft click.
                crate::haptics::expand(ui.ctx(), !module.minimized);
            }
            if header.long && header.held {
                let origin = ui.input(|i| i.pointer.press_origin());
                self.drag = Some(Drag {
                    id,
                    origin: origin.unwrap_or(card.center()),
                    started: false,
                    stepped: None,
                });
                confirmed = Some(id);
                crate::haptics::play(ui.ctx(), crate::haptics::Kind::LongPress);
            } else if !header.held && self.drag.is_some_and(|d| d.id == id) {
                self.drag = None;
                // Set down on its place.
                crate::haptics::play(ui.ctx(), crate::haptics::Kind::Confirm);
            }
            if held == Some(id) {
                held_rect = Some(card);
            }
            self.absorb(&mut actions, index, module, edits);
        }
        if let Some(row) = f.input {
            let row = InputRow {
                row: row / ppp,
                rack_width: rect.width(),
                ink,
                contrast,
                monitoring: channel.file.input_monitoring,
                armed: channel.file.record_armed,
                multitrack: self.multitrack,
                peaks: self.input_peaks,
            };
            self.input(ui, cx, &row, channel, &mut actions);
        }
        let add = f.add_module / ppp;
        // What the rack ends in: one plate of the housing from here to the window's foot, from side to side. The keys and
        // the sends are let into it, nothing of them floats (owner, 27.12.).
        let hole = ui.clip_rect();
        let foot = Rect::from_x_y_ranges(
            hole.x_range(),
            add.top() - m.u(0.06)..=hole.bottom().max(add.bottom()) + m.u(1.0),
        );
        widgets::gear::front(ui.painter(), cx, foot, m.u(0.16));
        let id = ui.id().with("add module");
        add_key(
            ui,
            cx,
            add.expand2(vec2(cx.m.u(0.1), 0.0)),
            id,
            "Add Module",
            ink,
        );
        if ui
            .interact(add, ui.id().with("add module"), Sense::click())
            .clicked()
        {
            actions.open_browser = Some(InsertAt::End);
        }
        if let Some(sends) = &f.sends {
            self.sends(ui, cx, sends, index, channel, ink, &mut actions);
        }
        ui.set_clip_rect(outer);
        // The swap slides decay once a drawn frame, by 0.7 each 1/60 s.
        let frame = ui.ctx().cumulative_frame_nr();
        if self.slid != frame {
            self.slid = frame;
            let keep = 1.0 - crate::ui::anim::step(ui.ctx(), 0.7);
            self.slides.retain(|_, o| {
                *o *= keep;
                (*o * u).abs() >= 1.0
            });
        }
        let view = rack.with_min_y(header_bottom);
        self.step(ui, cx, &f, view, held_rect, &mut channel.rack, &mut actions);
        // A hold confirmed: every card shows minimized from the next frame on, and the offset moves by the held card's
        // top shift so that it stays put. Let go: they show as they are again, and the offset follows the held card if
        // its new top leaves [p, p + 0.9·H].
        let modules = &channel.rack.modules;
        let slot = |id| modules.iter().position(|m| m.instance_id == id);
        if let Some(i) = confirmed.and_then(slot) {
            let minimized = vec![CARD_HEADER; modules.len()];
            let top = flow_sends(rack, at, u, input, &minimized, sends).cards[i].top();
            self.scroll += (top - f.cards[i].top()) / ppp;
        }
        if let (Some(id), None) = (held, self.drag) {
            if let Some(i) = slot(id) {
                let shown: Vec<f32> = modules.iter().map(|m| self.card_height(m)).collect();
                let top = flow_sends(rack, at, u, input, &shown, sends).cards[i].top();
                let y = top - view.top();
                if y < at || y > at + 0.9 * view.height() {
                    self.scroll += (top - f.cards[i].top()) / ppp;
                }
            }
            // Out of the held layout's range springs back (the full layout's range holds it: the spring may find
            // nothing to do).
            self.scroller.let_go(&axes(self.scroll));
        }

        let active = self.nav_active_module(&tops, max_scroll);
        actions.sheet = self.sheet_handle(ui, m, rack, tops.len(), active);
        // A module counts as shown when a good part of it, or of the room, is.
        let shown: Vec<bool> = (f.cards.iter())
            .map(|c| {
                let part = c.y_range().intersection(view.y_range()).span();
                part >= 0.4 * c.height().min(view.height())
            })
            .collect();
        if housed {
            if window.bottom() < whole.bottom() / ppp {
                // The sill lies over the cards that go on under it.
                let sill = (whole / ppp).with_min_y(window.bottom());
                housing::body(&ui.painter().with_clip_rect(sill), cx, whole / ppp);
            }
            housing::edges(ui.painter(), cx, whole / ppp, window, false);
        }
        self.mods_tapped = false;
        actions.close = self.chrome(ui, cx, rack, &channel.name, tops.len(), ink, contrast);
        actions.toggle_mods = self.mods_tapped;
        let tabs: Vec<strip::Tab> = (channel.rack.modules.iter().zip(shown))
            .map(|(module, shown)| strip::Tab {
                id: module.instance_id,
                name: match crate::song::plugin::is_plugin(module.type_id) {
                    true => module.title().to_owned(),
                    false => module_name(module.type_id).to_owned(),
                },
                sign: glyph::of(module),
                enabled: module.params.first().is_none_or(|&v| v >= 0.5),
                shown,
            })
            .collect();
        let room = chrome_of(rack).name / ppp;
        let room = match housed {
            true => strip::trough(ui, cx, room, tabs.len()),
            false => room,
        };
        let tapped = if tabs.is_empty() {
            None
        } else {
            strip::show(ui, cx, room, &tabs, active, &self.strip, (ink, housed))
        };
        let go = self.nav_go.take();
        let go = go.and_then(|id| tabs.iter().position(|tab| tab.id == id));
        match tapped.or(go.map(strip::Tap::Go)) {
            Some(strip::Tap::Go(i)) => {
                crate::haptics::fine(ui.ctx());
                self.nav_to(i, &tops, max_scroll);
                // Asked for from the mixer it stands there from the start.
                if tapped.is_none()
                    && let Some(at) = self.nav_glide.take()
                {
                    self.scroll = at;
                    self.scroller.halt();
                    (self.snap_free, self.snap_written, self.snap_index) = (at, at, None);
                    ui.ctx().request_repaint();
                }
            }
            Some(strip::Tap::Fold(i)) => {
                if let Some(module) = channel.rack.modules.get_mut(i) {
                    module.minimized ^= true;
                    actions.minimized = true;
                    crate::haptics::expand(ui.ctx(), !module.minimized);
                }
            }
            Some(strip::Tap::Add) => actions.open_browser = Some(InsertAt::End),
            None => {}
        }
        self.popups(ui, cx, index, channel, &mut actions);
        // A control that took the drag (an Equalizer handle claims it), or a popup open over the rack (a long press's
        // dialog with the finger still down), has the touch: the scroller yields it, as to a held track header, and no
        // scroll, tap or fling comes of it. (A held card's touch the scroller does not see: it lets go of it with the
        // hold.)
        let taken = ui.ctx().dragged_id().is_some_and(|id| id != scroll_id);
        let popup = self.card_menu.is_some()
            || self.rack_menu.is_some()
            || self.dialog.is_some()
            || self.send_menu.is_some()
            || self.midi_menu.is_some()
            || self.key_menu.is_some()
            || self.input_menu.is_some();
        if taken || popup {
            self.scroller.yield_touch();
        }
        self.learn(index, channel, &mut actions);
        self.settle(ui, &mut actions);
        if !self.slides.is_empty() {
            ui.ctx().request_repaint();
        }
        actions
    }

    /// Where a picture of the rack is scrolled to, in points.
    #[cfg(test)]
    pub(crate) fn preview_scroll(&mut self, at: f32) {
        self.scroll = at;
    }

    /// The held card's step rule. Nothing runs until the finger first moves more than 0.5 U vertically from where it
    /// went down; then the rule runs at once and on each move event after, never on a timer, and a run within d of the
    /// last step is dropped. A run reads the card's drawn rect (`held`, points: its layout plus its slide); a step is
    /// the card menu's `Move up` / `Move down`, which slides, and with y′ the card's new top, the offset p moves by
    /// y′ − y when y′ is out of [p, p + 0.9·H] (y′ measured down the viewport `view`, H its height, in px). A release,
    /// a focus loss or a second finger lets go.
    #[allow(clippy::too_many_arguments)]
    fn step(
        &mut self,
        ui: &Ui,
        cx: &UiCtx,
        f: &Flow,
        view: Rect,
        held: Option<Rect>,
        rack: &mut Rack,
        actions: &mut RackActions,
    ) {
        let Some(mut drag) = self.drag else {
            return;
        };
        let (down, cancel, finger, moved, now) = ui.input(|i| {
            let moved = (i.events.iter()).any(|e| matches!(e, Event::PointerMoved(_)));
            let cancel = focus_lost(i) || i.multi_touch().is_some();
            let p = &i.pointer;
            (p.primary_down(), cancel, p.latest_pos(), moved, i.time)
        });
        if !down || cancel {
            self.drag = None;
            crate::haptics::play(ui.ctx(), crate::haptics::Kind::Confirm);
            return;
        }
        // The frame that confirms the hold has no held rect yet.
        let (Some(card), Some(finger)) = (held, finger) else {
            return;
        };
        let (m, ppp) = (cx.m, cx.m.ppp());
        if !drag.started {
            if gesture::vertical(finger - drag.origin) <= m.u(gesture::CALM_U) {
                return;
            }
            drag.started = true;
            self.drag = Some(drag);
        } else if !moved {
            return;
        }
        if drag.stepped.is_some_and(|(t, d)| now - t < d) {
            return;
        }
        let gap = card_gap(m.u_px()) / ppp;
        let Some(action) = drag_step(card.top(), finger.y, m.u(1.0), gap) else {
            return;
        };
        if self.act(rack, drag.id, action) == Outcome::ChainChanged {
            actions.replace_song = true;
            // It slips past its neighbour.
            crate::haptics::play(ui.ctx(), crate::haptics::Kind::Detent);
        }
        // Held, every card is 1.5 U: the new layout is this pass's, slot for slot.
        let Some(i) = rack.index_of(drag.id) else {
            return;
        };
        let top = f.cards[i].top();
        let (p, y) = ((self.scroll * ppp).round(), top - view.top());
        if y < p || y > p + 0.9 * view.height() {
            self.scroll += top / ppp - card.top();
        }
        drag.stepped = Some((now, step_interval(top / ppp, finger.y, m.u(1.0))));
        self.drag = Some(drag);
        ui.ctx().request_repaint();
    }

    /// [`apply`], and the swap slide of a `Move up` / `Move down` that swapped, the menu's and a held card's: the moved
    /// card starts offset toward its old place by its neighbour's shown height (U), the neighbour by the moved card's
    /// the other way.
    fn act(&mut self, rack: &mut Rack, id: i32, action: CardAction) -> Outcome {
        let from = rack.index_of(id);
        let outcome = apply(rack, id, action);
        let swap = matches!(action, CardAction::MoveUp | CardAction::MoveDown);
        if let (true, Outcome::ChainChanged, Some(from), Some(to)) =
            (swap, outcome, from, rack.index_of(id))
        {
            let shown = |m: &ModuleInstance| match self.drag {
                Some(_) => CARD_HEADER,
                None => self.card_height(m),
            };
            let (moved, other) = (&rack.modules[to], &rack.modules[from]);
            let toward = if to < from { 1.0 } else { -1.0 };
            let offsets = [
                (id, toward * shown(other)),
                (other.instance_id, -toward * shown(moved)),
            ];
            self.slides.extend(offsets);
        }
        outcome
    }

    /// The keys played since the last pass, for the running key-learn ([`Self::key_played`]). A learn whose module is
    /// gone just ends: its engine is rebuilt without it.
    fn learn(&mut self, index: usize, channel: &mut Channel, actions: &mut RackActions) {
        for key in std::mem::take(&mut self.played) {
            let Some((id, low)) = self.learning else {
                break;
            };
            let Some(module) = channel.rack.get_mut(id) else {
                self.learning = None;
                break;
            };
            let file = &mut module.file;
            let key = key as i8;
            match low {
                _ if instrument(module.type_id) == Some(SynthKind::Slicer) => file.key_low = key,
                Some(low) => {
                    let low = low as i8;
                    (file.key_low, file.key_high) = (low.min(key), low.max(key));
                }
                None => {
                    self.learning = Some((id, Some(key as u8)));
                    continue;
                }
            }
            self.learning = None;
            actions.setting_changes.push(learn(index, id, false));
            actions.replace_song = true;
        }
    }

    /// The SENDS section in `f`: the header, one row per `SEND` of `channel` (the song's channel `index`) and
    /// `Add Send`, then `Disconnected from MASTER` when it applies. A row's toggle and slider are its Enable Send and
    /// Send Level (channel params 0x1000 / 0x2000 + the target's id), live param edits; its swap icon retargets it and
    /// its X removes it, final edits (the routing changes). A removed send's automation lanes stay, inert until a send
    /// to that channel is back.
    #[allow(clippy::too_many_arguments)]
    fn sends(
        &mut self,
        ui: &mut Ui,
        cx: &UiCtx,
        f: &SendsFlow,
        index: usize,
        channel: &mut Channel,
        ink: Color32,
        actions: &mut RackActions,
    ) {
        let m = cx.m;
        let ppp = m.ppp();
        // It stands on the plate the rack ends in, parted from the key above by a joint.
        let top = f.header.top() / ppp;
        let x = f.header.x_range();
        let x = eframe::egui::Rangef::new(x.min / ppp, x.max / ppp);
        widgets::gear::joint(ui.painter(), cx, x.shrink(m.u(0.3)), top);
        let text = widgets::gear::engraved(cx, 0.9);
        let header = f.header / ppp;
        let (icon, label) = header.split_left_right_at_x(header.left() + header.width() / 10.0);
        draw_icon(ui.painter(), icon, IconId::Routing, text, 1.0, m);
        widgets::text_label(
            ui,
            cx,
            label,
            "SENDS",
            FontSize::Pt10,
            Align2::LEFT_CENTER,
            text,
        );
        let base = ui.id().with("sends");
        let mut remove = None;
        // The rows' params are channel params: their `Unlink from MIDI CC` follows the channel's `CCLK`.
        let linked = links::links(&channel.file.cc_links);
        let menu = |param| ParamMenu::bound(links::has(&linked, 0, param));
        for (i, (send, &row)) in channel.file.sends.iter_mut().zip(&f.rows).enumerate() {
            let [toggle, swap, name, level, x] = send_row(ui, cx, row / ppp);
            let target = send.target_channel_id;
            let id = base.with(i);
            let mut control = |param: i32, value: &mut f32, changed: bool, signal| {
                if changed {
                    actions.params.push(ParamChange {
                        channel: index,
                        instance_id: 0,
                        index: param,
                        value: *value,
                    });
                }
                let target = AutomationTarget {
                    instance_id: 0,
                    param,
                };
                actions.touch = Touch::new(target, signal).or(actions.touch);
            };
            let c = Control {
                menu: menu(0x1000 + target),
                gear: true,
                ..Control::new(id.with("enable"), toggle, "", ink, 1.0)
            };
            let changed =
                widgets::toggle(ui, cx, &c, &mut send.enabled, |_| String::new()).changed();
            control(
                0x1000 + target,
                &mut send.enabled,
                changed,
                widgets::signal(ui, c.id),
            );
            let c = Control {
                menu: menu(0x2000 + target),
                fine_tune: crate::ui::fine_tune::channel_param(0x2000 + target),
                gear: true,
                ..Control::new(id.with("level"), level, "", ink, SEND_UNITY)
            };
            // Honeydew change (#171): the drag bubble reads it as the channel Level.
            let level = |v| crate::params::CHANNEL_PARAMS[0].display_text(v);
            let changed = widgets::h_slider(ui, cx, &c, &mut send.level, level).changed();
            control(
                0x2000 + target,
                &mut send.level,
                changed,
                widgets::signal(ui, c.id),
            );
            if icon_button(
                ui,
                cx,
                id.with("swap"),
                swap,
                IconId::Swap,
                widgets::gear::ink(cx, 0.7),
            ) {
                self.send_menu = Some((Some(i), swap.center()));
            }
            let named = self.targets.iter().find(|t| t.id == target);
            // Without the host's names: the master's, else the name a new send channel gets.
            let fallback = || match target {
                0 => "MASTER".to_owned(),
                id => format!("Effect {id}"),
            };
            let name_text = named.map_or_else(fallback, |t| t.name.clone());
            widgets::text_label(
                ui,
                cx,
                name,
                &name_text,
                FontSize::Pt10,
                Align2::CENTER_CENTER,
                ink,
            );
            if icon_button(
                ui,
                cx,
                id.with("remove"),
                x,
                IconId::Close,
                widgets::gear::ink(cx, 0.6),
            ) {
                remove = Some(i);
            }
        }
        if let Some(i) = remove {
            channel.file.sends.remove(i);
            self.settle_output(channel);
            actions.replace_song = true;
        }
        self.midi_sends(ui, cx, f, channel, ink, actions);
        let add = f.add / ppp;
        add_key(ui, cx, add, base.with("add"), "Add Send", ink);
        if ui.interact(add, base.with("add"), Sense::click()).clicked() {
            self.send_menu = Some((None, add.center()));
        }
        if let Some(add) = f.midi_add.map(|r| r / ppp) {
            add_key(ui, cx, add, base.with("add midi"), "Add MIDI Send", ink);
            if ui
                .interact(add, base.with("add midi"), Sense::click())
                .clicked()
            {
                self.midi_menu = Some(add.center());
            }
        }
        if let Some(row) = f.disconnected {
            let label = "Disconnected from MASTER";
            widgets::text_label(
                ui,
                cx,
                row / ppp,
                label,
                FontSize::Pt10,
                Align2::CENTER_CENTER,
                text,
            );
        }
    }

    /// The MIDI send rows in `f`, one per MIDI send of `channel`: as a send row, its toggle switches it on and off, a
    /// `MIDI` tag stands where the swap icon would, its target's name takes the rest of the room and its X removes it.
    /// Every edit is final: the engine prepares the forwarded notes ahead.
    fn midi_sends(
        &mut self,
        ui: &mut Ui,
        cx: &UiCtx,
        f: &SendsFlow,
        channel: &mut Channel,
        ink: Color32,
        actions: &mut RackActions,
    ) {
        let ppp = cx.m.ppp();
        let base = ui.id().with("midi sends");
        let mut remove = None;
        let sends = channel.file.midi_sends.iter_mut();
        for (i, (send, &row)) in sends.zip(&f.midi_rows).enumerate() {
            let [toggle, tag, name, rest, x] = send_row(ui, cx, row / ppp);
            let id = base.with(i);
            let c = Control {
                gear: true,
                ..Control::new(id.with("enable"), toggle, "", ink, 1.0)
            };
            let mut on = if send.enabled { 1.0 } else { 0.0 };
            if widgets::toggle(ui, cx, &c, &mut on, |_| String::new()).changed() {
                send.enabled = on > 0.5;
                actions.replace_song = true;
            }
            let label = |rect, text: &str| {
                let align = Align2::CENTER_CENTER;
                widgets::text_label(ui, cx, rect, text, FontSize::Pt10, align, ink);
            };
            label(tag, "MIDI");
            let target = send.target_channel_id;
            let named = self.targets.iter().find(|t| t.id == target);
            let fallback = || format!("Channel {target}");
            let name_text = named.map_or_else(fallback, |t| t.name.clone());
            label(name.union(rest), &name_text);
            if icon_button(
                ui,
                cx,
                id.with("remove"),
                x,
                IconId::Close,
                widgets::gear::ink(cx, 0.6),
            ) {
                remove = Some(i);
            }
        }
        if let Some(i) = remove {
            channel.file.midi_sends.remove(i);
            actions.replace_song = true;
        }
    }

    /// The open `Add MIDI Send` menu, one column: the instrument and drum channels it may name ([`SendTarget::midi`])
    /// that the channel does not send to yet, or a dimmed `No channel to send to`. A pick adds a MIDI send, on; a final
    /// edit.
    fn midi_menu(&mut self, ui: &Ui, cx: &UiCtx, channel: &mut Channel, actions: &mut RackActions) {
        let Some(at) = self.midi_menu else {
            return;
        };
        let sends = &channel.file.midi_sends;
        let free = |t: &&SendTarget| t.midi && !sends.iter().any(|s| s.target_channel_id == t.id);
        let mut items: Vec<_> = (self.targets.iter().filter(free).enumerate())
            .map(|(row, t)| PopupItem::new(t.id, 0, row, t.name.clone()))
            .collect();
        if items.is_empty() {
            items.push(PopupItem {
                disabled: true,
                ..PopupItem::new(0, 0, 0, "No channel to send to")
            });
        }
        let ctx = ui.ctx();
        let r = popup::show(
            ctx,
            ui.id().with("midi menu"),
            at,
            ctx.content_rect(),
            &items,
            cx,
        );
        if r.close {
            self.midi_menu = None;
            ctx.request_repaint();
        }
        if let Some(id) = r.selected {
            channel.file.midi_sends.push(MidiSend {
                target_channel_id: id,
                enabled: true,
            });
            actions.replace_song = true;
        }
    }

    /// `channel`'s output bus as its sends now say (`RHED`[12]), by the targets' buses.
    fn settle_output(&self, channel: &mut Channel) {
        let buses: Vec<(i32, i32)> = (self.targets.iter())
            .filter(|t| t.bus >= 1)
            .map(|t| (t.id, t.bus))
            .collect();
        channel.output_bus = output_bus(&channel.file.sends, &buses);
    }

    /// The open send-target menu, one column: the offered targets the channel does not send to yet (for a swap, its own
    /// target shown current), then `Create FX Channel`. A pick adds a send at the defaults, or retargets the swapped
    /// one keeping its Enable and Level; a final edit.
    fn send_menu(&mut self, ui: &Ui, cx: &UiCtx, channel: &mut Channel, actions: &mut RackActions) {
        let Some((swap, at)) = self.send_menu else {
            return;
        };
        let sends = &channel.file.sends;
        let own = swap.and_then(|i| sends.get(i)).map(|s| s.target_channel_id);
        let free = |t: &&SendTarget| {
            t.offered && (Some(t.id) == own || !sends.iter().any(|s| s.target_channel_id == t.id))
        };
        let mut items: Vec<_> = (self.targets.iter().filter(free).enumerate())
            .map(|(row, t)| PopupItem {
                current: Some(t.id) == own,
                ..PopupItem::new(SendPick::Target(t.id), 0, row, t.name.clone())
            })
            .collect();
        items.push(PopupItem::new(
            SendPick::Create,
            0,
            items.len(),
            "Create FX Channel",
        ));
        let ctx = ui.ctx();
        let r = popup::show(
            ctx,
            ui.id().with("send menu"),
            at,
            ctx.content_rect(),
            &items,
            cx,
        );
        if r.close {
            self.send_menu = None;
            ctx.request_repaint();
        }
        let at = swap.unwrap_or(channel.file.sends.len());
        match r.selected {
            Some(SendPick::Create) => actions.create_send = Some(at),
            Some(SendPick::Target(id)) if Some(id) != own => {
                match channel.file.sends.get_mut(at) {
                    Some(send) => send.target_channel_id = id,
                    None => channel.file.sends.push(SendState {
                        target_channel_id: id,
                        ..SendState::default()
                    }),
                }
                self.settle_output(channel);
                actions.replace_song = true;
            }
            _ => {}
        }
    }

    /// The open sidechain menu of a card's module, one column: `Sidechain: Off`, then each channel that may key it
    /// ([`SendTarget::key`]) by name, the current pick shown current. A pick is a final edit, which rebuilds the engine.
    fn key_menu(&mut self, ui: &Ui, cx: &UiCtx, channel: &mut Channel, actions: &mut RackActions) {
        let Some((id, at)) = self.key_menu else {
            return;
        };
        let Some(module) = channel.rack.get_mut(id) else {
            self.key_menu = None;
            return;
        };
        let current = module.sidechain;
        let offered = (self.targets.iter()).filter(|t| t.key || Some(t.id) == current);
        let picks = std::iter::once((None, "Sidechain: Off".to_owned()))
            .chain(offered.map(|t| (Some(t.id), t.name.clone())));
        let items: Vec<_> = (picks.enumerate())
            .map(|(row, (pick, name))| PopupItem {
                current: pick == current,
                ..PopupItem::new(pick, 0, row, name)
            })
            .collect();
        let ctx = ui.ctx();
        let menu = ui.id().with("key menu");
        let r = popup::show(ctx, menu, at, ctx.content_rect(), &items, cx);
        if r.close {
            self.key_menu = None;
            ctx.request_repaint();
        }
        if let Some(pick) = r.selected.filter(|&pick| pick != current) {
            module.sidechain = pick;
            actions.replace_song = true;
        }
    }

    /// Adds what one card's pass changed, `edits` on `module` of the song's channel `index`, to `actions`.
    fn absorb(
        &mut self,
        actions: &mut RackActions,
        index: usize,
        module: &ModuleInstance,
        edits: CardEdits,
    ) {
        actions.settings |= edits.stored;
        actions.touch = edits.touch.or(actions.touch);
        // A setting the engine derives app-thread data from at build rebuilds it once the pointer is up, as a
        // note-effect edit does; the others go out live.
        let (id, type_id) = (module.instance_id, module.type_id);
        let (rebuild, live): (Vec<_>, Vec<_>) =
            (edits.sent.into_iter()).partition(|&(key, _)| settings::rebuilds(type_id, key));
        self.note_edit |= !rebuild.is_empty() || edits.slices;
        // Only a changed Sensitivity re-detects (and so rewrites the clip for AUTO); the slice controls just rebuild.
        let detector = rebuild.iter().any(|&(key, _)| !slicer::is_slice_key(key));
        if type_id == slicer::TYPE_ID && detector && !self.redetect.contains(&id) {
            self.redetect.push(id);
        }
        if edits.auto {
            actions.auto_clip = Some(id);
        }
        if let Some(slice) = edits.audition {
            actions.audition.push((id, slice));
        }
        actions
            .setting_changes
            .extend(live.into_iter().map(|(key, value)| SettingChange {
                channel: index,
                instance_id: id,
                key,
                value,
            }));
        if edits.presets {
            actions.picker = Some(PresetTarget::Module(id));
        }
        if edits.step != 0 {
            actions.step_preset = Some((id, edits.step));
        }
        if edits.full {
            actions.lemon_full = Some(id);
        }
        let ccs = edits.ccs.into_iter().map(|(param, value)| ParamChange {
            channel: index,
            instance_id: 0,
            index: param,
            value,
        });
        actions.ccs.extend(ccs);
        match edits.press {
            Some(Press::Picker) => actions.soundfont = Some(id),
            // Another patch: a final edit, as a picked one is.
            Some(Press::Stepped) => actions.replace_song = true,
            None => {}
        }
        if edits.table_changed {
            actions.replace_song = true;
        }
        if edits.sample || three_osc::custom_picked(module, &edits.changed) {
            actions.module_sample = Some(id);
        }
        self.report(actions, index, module, edits.changed);
    }

    /// A pending note-effect edit, or one of a setting the engine reads at build, asks for a new song once the pointer
    /// is up.
    fn settle(&mut self, ui: &Ui, actions: &mut RackActions) {
        if self.note_edit && !ui.input(|i| i.pointer.any_down()) {
            actions.replace_song = true;
            actions.redetect = std::mem::take(&mut self.redetect);
            self.note_edit = false;
        }
    }

    /// Adds the params `changed` on `module` to `actions`; a note effect's also call for a new song.
    fn report(
        &mut self,
        actions: &mut RackActions,
        channel: usize,
        module: &ModuleInstance,
        changed: Vec<i32>,
    ) {
        let note = module_spec(module.type_id).is_some_and(|s| s.role == Role::NoteEffect);
        for index in changed {
            self.note_edit |= note || honeydew_audio::lemon::rebuilds(module.type_id, index);
            actions.params.push(ParamChange {
                channel,
                instance_id: module.instance_id,
                index,
                value: module.param(index).unwrap_or_default(),
            });
        }
    }

    /// One card in `card` (points): background, header row and, unless minimized (or `minimized`, every card while one
    /// is held), the module panel. `channel_kind` is the panel's flag of that name: 1 on an audio-input channel, 2 on
    /// any other.
    #[allow(clippy::too_many_arguments)]
    fn card(
        &mut self,
        ui: &mut Ui,
        cx: &UiCtx,
        card: Rect,
        module: &mut ModuleInstance,
        minimized: bool,
        ink: Color32,
        channel_kind: usize,
    ) -> CardEdits {
        let (m, colors) = (cx.m, &cx.theme.colors);
        let (ppp, u) = (m.ppp(), m.u_px());
        let (text, fill) = (colors.text.to_color32(), colors.module_fill.to_color32());
        let id = module.instance_id;
        let base = ui.id().with(("rack card", id));
        // One plate, lit from above: header and content are of the same cast.
        let corner = m.u(CARD_CORNER);
        widgets::gear::plate(ui.painter(), cx, card, corner);

        // A plugin module is named after its plugin, and its window is its own (its editor). A built-in Lemon plugin's
        // card shows its editor itself; an installed plugin with an editor window has the pop-out button, the only
        // cards that do, `Some(open)` here.
        let plugin = crate::song::plugin::is_plugin(module.type_id);
        let lemon = lemon_plugin(module);
        let window = match crate::plugins::state(self.channel_id, id) {
            Some(crate::plugins::State::Live(info))
                if lemon.is_none()
                    && info.has_editor
                    && info.stopped.is_none()
                    && info.editor_failed.is_none() =>
            {
                Some(info.editor_open)
            }
            _ => None,
        };
        // Issue #68: a Lemon card showing its editor has the full screen button in that cell.
        let full = lemon.is_some() && crate::plugins::lemon_open(self.channel_id, id).is_some();
        let has_popout = window.is_some() || full;
        let preset = module.file.preset_name.clone();
        // A card of its own window's button has no room for the small slider.
        let wet = !has_popout && !is_note_effect(module.type_id);
        let preset_w =
            preset_width(text_width(ui, &preset, m.font_id(FontSize::Pt10)), m.u(1.0)) + 0.35;
        // The preset's name takes what the module's leaves (the lamp, the icons, the arrows and the slider are 10.2 U).
        let title_w = text_width(ui, module.title(), m.font_id(FontSize::Pt12)) / m.u(1.0);
        let preset_w = preset_w.min((card.width() / m.u(1.0) - 10.2 - title_w).max(2.4));
        let [
            toggle,
            icon,
            name,
            preset_rect,
            menu,
            popout,
            previous,
            next,
            wet_rect,
        ] = header_row(card * ppp, u, preset_w, true, has_popout, wet).map(|r| r / ppp);
        // The module-name label (its cell in the header row) takes the card's own gestures, not the header's buttons.
        let header_id = base.with("header");
        let mut held = ui.interact(name, header_id, Sense::click());
        let header = gesture::press(ui, &mut held, m, gesture::vertical);
        let double_tap = widgets::double_tap(ui, header_id, &held);
        let mut edits = CardEdits {
            header,
            double_tap,
            ..CardEdits::default()
        };

        // Enable, p0. A module without params (an unknown type) shows it on and inert.
        let has_enable = !module.params.is_empty();
        let mut on = 1.0;
        let enable = module.params.first_mut().unwrap_or(&mut on);
        let linked = links::has(&panels::cc_links(ui), id, 0);
        let c = Control {
            disabled: !has_enable,
            menu: ParamMenu::bound(linked),
            ..Control::new(base.with("enable"), toggle, "", ink, 1.0)
        };
        if widgets::lamp(ui, cx, &c, enable).changed() {
            edits.changed.push(0);
        }
        let running = !has_enable || widgets::toggle_on(*enable);
        let target = AutomationTarget {
            instance_id: id,
            param: 0,
        };
        edits.touch = Touch::new(target, widgets::signal(ui, c.id));
        // How much of an effect is heard, or how loud an instrument is: the level popup's Mix or Post Gain, always at hand.
        if wet {
            let (index, name) = match is_instrument(module.type_id) {
                true => (-1, "VOL"),
                false => (-2, "WET"),
            };
            let spec = COMMON.iter().find(|c| c.0 == index).expect("common").1;
            let value = module.param_mut(index).expect("a common param");
            let c = Control {
                menu: ParamMenu::bound(links::has(&panels::cc_links(ui), id, index)),
                fine_tune: crate::ui::fine_tune::module_param(&spec),
                label_color: Some(widgets::gear::ink(cx, 0.62)),
                gear: true,
                ..Control::new(base.with(name), wet_rect, name, ink, spec.default)
            };
            if widgets::h_slider(ui, cx, &c, value, |v| short_value(&spec, v)).changed() {
                edits.changed.push(index);
            }
            let target = AutomationTarget {
                instance_id: id,
                param: index,
            };
            edits.touch = Touch::new(target, widgets::signal(ui, c.id)).or(edits.touch);
        }
        // The header's icon buttons: a `text` icon on a `moduleFill` background, which is invisible on the card. A disc
        // would cut the icon down to fit it (`Button`'s rule), so the background is the rect and the icon a fixed size.
        // Rounded as the card is, so the ≡ (8 px in from its side) stays inside the card's corners.
        let icon_button = |id: Id, rect: Rect, icon: IconId| Button {
            icon: Some(icon),
            icon_scale: HEADER_ICON,
            corner,
            fill_on: Color32::TRANSPARENT,
            fill_off: Color32::TRANSPARENT,
            text_on: text,
            text_off: Some(text),
            ..Button::new(id, rect, "", false, colors)
        };
        let b = Button {
            icon: None,
            ..icon_button(base.with("icon"), icon, module_icon(module.type_id))
        };
        let mut r = widgets::button(ui, cx, &b, true);
        glyph::paint(
            ui.painter(),
            cx,
            (icon, m.u(1.02)),
            glyph::of(module),
            running,
        );
        // The dialog opens on a tap, a long press (mouse or touch) or a secondary click. Issue #68: an
        // instrument's level popup on a tap too, as an effect's.
        let long = gesture::long_press(ui, &mut r, m);
        // In the app's look the levels are in the ≡ menu, and the name and its picture do nothing (owner, 29.12.).
        if crate::ui::sheet::styled(cx) {
        } else if r.clicked_by(eframe::egui::PointerButton::Secondary) || long || r.clicked() {
            self.dialog = Some((id, icon.center()));
        }
        // Truncated, keeping 5 tail characters.
        let label = if plugin {
            module.title()
        } else {
            module_name(module.type_id)
        };
        let (label, font) = (label.to_owned(), m.font_id(FontSize::Pt12));
        // A sidechain's source and a Modulator's target, by name: 10 pt in the channel colour, at the label cell's right
        // 0.5 U short of the preset button, in at most half the cell, or with a target what the title leaves of it.
        let source = (module.key_source())
            .and_then(|id| self.targets.iter().find(|t| t.id == id))
            .map(|source| format!("SC: {}", source.name));
        // An MSEG names the target of the page its card shows (the first one with a target when that has none).
        let page =
            (self.panels.get(&(self.channel, id, module.type_id))).map_or(0, |c| c.state.tab);
        let target = (self.modulations.iter())
            .find(|((k, slot), _)| *k == id && usize::from(*slot) == page)
            .or_else(|| self.modulations.iter().find(|((k, _), _)| *k == id));
        let tags = [source, target.map(|(_, t)| t.clone())];
        let tag = tags.into_iter().flatten().collect::<Vec<_>>().join("   ");
        let name = match (!tag.is_empty()).then_some(tag) {
            Some(tag) => {
                let small = m.font_id(FontSize::Pt10);
                let right = name.right() - m.u(0.5);
                let room = match target {
                    Some(_) => name.width() - text_width(ui, &label, font.clone()) - m.u(1.0),
                    None => 0.0,
                };
                let w = text_width(ui, &tag, small.clone()).min(room.max(name.width() / 2.0));
                let at = name.with_min_x(right - w).with_max_x(right);
                widgets::truncated(ui.painter(), at, Align2::RIGHT_CENTER, &tag, small, ink, 0);
                name.with_max_x(at.left() - m.u(0.25))
            }
            None => name,
        };
        // Smaller before it is cut: a phone's card has little room beside the preset and the level.
        let color = widgets::gear::ink(cx, if running { 1.0 } else { 0.45 });
        let room = name.with_max_x(name.right() - m.u(0.1));
        widgets::gear::label(
            ui.painter(),
            cx,
            room,
            Align2::LEFT_CENTER,
            &label,
            11,
            color,
        );
        preset_window(ui, cx, [previous, preset_rect, next], ink);
        // Honeydew change (#149, 0.5.5): a plugin module's too, over its plugin's presets.
        preset_button(ui, cx, preset_rect, &preset, widgets::gear::ink(cx, 0.85));
        // Issue #98 (Honeydew addition): ◀ and ▶ either side of the name step through its folder's presets.
        for (rect, label, by) in [(previous, "Previous preset", -1), (next, "Next preset", 1)] {
            if ui
                .interact(rect, base.with(label), Sense::click())
                .clicked()
            {
                edits.step = by;
            }
            crate::ui::tooltip::tip(ui, rect, label, None);
        }
        edits.presets = (ui.interact(preset_rect, base.with("preset"), Sense::click())).clicked();
        // The pop-out (icon 11) opens the plugin's own editor window, or brings it to the front; lit as a button is on
        // (`text`, its icon `moduleFill`) while the window is open.
        if let Some(open) = window {
            let b = Button {
                fill_on: text,
                text_on: fill,
                ..icon_button(base.with("popout"), popout, IconId::Detach)
            };
            if widgets::button(ui, cx, &b, open).clicked() {
                // A failure is kept by the host (`Info::editor_failed`) and shown on the card.
                let _ = crate::plugins::show_editor(self.channel_id, id, true);
            }
            crate::ui::tooltip::tip(ui, popout, "Open editor", None);
        }
        if full {
            let b = icon_button(base.with("full screen"), popout, IconId::Expand);
            edits.full = widgets::button(ui, cx, &b, true).clicked();
            crate::ui::tooltip::tip(ui, popout, "Full screen", None);
        }
        let b = icon_button(base.with("menu"), menu, IconId::Menu);
        if widgets::button(ui, cx, &b, true).clicked() {
            self.card_menu = Some((id, menu.center()));
        }

        // A plugin's content waits while its card grows or shrinks (the ease, [`Self::ease_heights`]); a panel's stays
        // visible: laid out at the larger height and clipped to the card, it unfolds with it.
        let easing = self.eased.contains_key(&id);
        let shown = !(module.minimized || minimized || easing);
        let panel_shown = !(module.minimized || minimized);
        if let (true, Some(plugin)) = (shown, lemon) {
            let content = content_rect(card * ppp, self.card_height(module), u) / ppp;
            let state = self.lemon_cards.entry((self.channel, id)).or_default();
            if self.lemon_full == Some((self.channel, id)) {
                lemon_card::paint(ui, content, state);
                return edits;
            }
            let running = lemon_card::show(ui, content, self.channel_id, id, plugin, state, m);
            self.lemon_wheel |= lemon_card::over(state);
            if running {
                edits.sample = lemon_card::wants_file(state);
                return edits;
            }
        }
        if panel_shown && ui_height(module.type_id).is_some() && (shown || !plugin) {
            let laid_out = self
                .ease_span
                .get(&id)
                .copied()
                .unwrap_or_else(|| self.card_height(module));
            let content = content_rect(card * ppp, laid_out, u) / ppp;
            let outer = ui.clip_rect();
            if easing {
                ui.set_clip_rect(outer.intersect(card));
            }
            if plugin {
                let key = (self.channel, id);
                let state = self.plugin_cards.entry(key).or_default();
                let (moved, pressed) =
                    plugin_card::show(ui, cx, content, self.channel_id, module, state, ink);
                edits.changed.extend(moved);
                if let Some(p) = pressed {
                    edits.touch = Some(Touch {
                        target: AutomationTarget {
                            instance_id: id,
                            param: p,
                        },
                        pick: None,
                    });
                }
            } else {
                self.body(ui, cx, content, module, ink, channel_kind, &mut edits);
            }
            ui.set_clip_rect(outer);
        }
        edits
    }

    /// The module panel of built-in module `module` (of the channel [`Self::channel`]) in `content` (points). Adds what
    /// it changed to `edits`. `channel_kind` as for [`Self::card`].
    #[allow(clippy::too_many_arguments)]
    fn body(
        &mut self,
        ui: &mut Ui,
        cx: &UiCtx,
        content: Rect,
        module: &mut ModuleInstance,
        ink: Color32,
        channel_kind: usize,
        edits: &mut CardEdits,
    ) {
        let id = module.instance_id;
        let base = ui.id().with(("rack card", id));
        let Some(panel) = panels::panel_for(module.type_id) else {
            widgets::display_area(ui, cx, content);
            return;
        };
        let key = (self.channel, id, module.type_id);
        let fresh = !self.panels.contains_key(&key);
        let card = self.panels.entry(key).or_insert_with(|| Card {
            state: PanelState::new(panel),
            cstm: None,
        });
        if fresh || card.cstm != module.file.custom_data {
            cstm::seed(module, &mut card.state);
            card.cstm.clone_from(&module.file.custom_data);
        }
        let state = &mut card.state;
        // Left absent (0): `constructing` (SuperSaw), which an updated card never sets. The SoundFont
        // Player's wiring sets `loading`, the Slicer's `sample_loaded`.
        state.flags.insert(panels::flag::CHANNEL_KIND, channel_kind);
        let offset = usize::from(self.middle_c_is_c4);
        state.flags.insert(panels::flag::OCTAVE_OFFSET, offset);
        let soundfont = module.type_id == soundfont_player::TYPE_ID;
        if soundfont {
            edits.ccs = soundfont_player::wire(module, state, &self.soundfonts);
            let two_rows = self.soundfont_phone.is_some_and(|s| s.1);
            state
                .flags
                .insert(soundfont_player::TWO_ROWS, usize::from(two_rows));
        }
        if module.type_id == SynthKind::GmSynth.type_id() {
            // Two pages at once while the card is tall: switching it on shows a second page under the shown one, and
            // the two strips never show the same page.
            let dual = self.gmsynth_portrait && !self.gmsynth_single;
            if dual && state.tab2.is_none_or(|t| t == state.tab) {
                state.tab2 = Some(usize::from(state.tab == 0));
            }
            state.dual_tabs = dual;
        }
        if module.type_id == three_osc::TYPE_ID {
            three_osc::wire(module, state);
        }
        if module.type_id == slicer::TYPE_ID {
            slicer::wire(module, state);
        }
        // The rings on this card's knobs.
        state.rings = rings_on_card(&self.rings, id, cx);
        let before = (state.settings.clone(), state.tab);
        // The module's meter for the panel's draws, silence when the audio has none for it; none without
        // a running stream, so the draws rest and stop polling.
        let key = ModuleKey {
            channel: self.channel,
            instance_id: id,
        };
        let feed = (self.meters.as_ref()).map(|meters| {
            let meter = meters.iter().find(|m| m.key == key);
            meter.map_or((MeterSnapshot::default(), &[][..]), |m| {
                (m.value, &m.analysis[..])
            })
        });
        panels::post_feed(ui, id, feed);
        // A Note Echo's `Stop` is enabled while echoes are pending.
        if module.type_id == NOTE_ECHO {
            let slab = feed.map(|(_, slab)| slab);
            let pending = slab.and_then(honeydew_audio::analysis::note_echo) == Some(true);
            state
                .flags
                .insert(panels::flag::PENDING, usize::from(pending));
        }
        // A Snake's Custom page names the param it modulates, when the panel has the room for it (its target is in
        // `modulations`, as `» channel · Param : Module`).
        if matches!(
            module.type_id,
            honeydew_audio::snake::SNAKE
                | honeydew_audio::mseg::MSEG
                | honeydew_audio::mseg::RANDOM
        ) {
            let name_of = |slot: u8| {
                (self.modulations.iter().find(|(k, _)| *k == (id, slot)))
                    .and_then(|(_, tag)| tag.rsplit(" · ").next())
                    .and_then(|param| param.split(" : ").next())
                    .map(str::to_owned)
            };
            for slot in 0..honeydew_audio::snake::TARGETS {
                let tag = (self.modulations.iter()).find(|(k, _)| *k == (id, slot as u8));
                let text = panels::snake_target_text(slot);
                match tag.and_then(|(_, tag)| tag.rsplit(" · ").next()) {
                    Some(name) => state.texts.insert(text, name.to_owned()),
                    None => state.texts.remove(&text),
                };
            }
            let waits = self.mapping.filter(|m| m.0 == id);
            let waits = waits.map_or(0, |(_, slot)| usize::from(slot) + 1);
            state.flags.insert(panels::flag::SNAKE_MAPPING, waits);
            if waits > 0 {
                ui.ctx()
                    .request_repaint_after(std::time::Duration::from_millis(100));
            }
            // An MSEG's `Dest` dropdown of each page shows its page's target.
            for page in 0..honeydew_audio::mseg::PAGES {
                let dest = panels::mseg_dest(page);
                match name_of(page as u8) {
                    Some(name) => state.texts.insert(dest, name),
                    None => state.texts.remove(&dest),
                };
            }
        }
        // The `Map` button of an MSEG is lit (blinking) while it waits for a control.
        let is_mseg = honeydew_audio::mseg::is_mseg_like(module.type_id);
        if is_mseg {
            for page in 0..honeydew_audio::mseg::PAGES {
                let waiting = self.mapping == Some((id, page as u8));
                let blink = waiting && (ui.input(|i| i.time) * 2.5).fract() < 0.5;
                state
                    .settings
                    .insert(panels::mseg_map(page), f32::from(u8::from(blink)));
                if waiting {
                    ui.ctx()
                        .request_repaint_after(std::time::Duration::from_millis(100));
                }
            }
        }
        let shown = panels::show(ui, cx, panel, module, state, content, ink);
        for page in (0..honeydew_audio::mseg::PAGES).filter(|_| is_mseg) {
            if shown.settings.contains(&panels::mseg_map(page)) {
                crate::haptics::fine(ui.ctx());
                let own = Some((id, page as u8));
                self.mapping = (self.mapping != own).then_some((id, page as u8));
            }
        }
        // A control touched while an MSEG waits for its target.
        if let (Some(p), true) = (shown.pressed.or(shown.pick.map(|(p, _)| p)), !is_mseg)
            && self.mapping.is_some_and(|(source, _)| source != id)
        {
            self.map_pick = Some(AutomationTarget {
                instance_id: id,
                param: p as i32,
            });
        }
        if module.type_id == honeydew_audio::snake::SNAKE
            && let Some(slot) = state.flags.remove(panels::flag::SNAKE_TARGET)
        {
            let slot = slot.saturating_sub(1) as u8;
            (self.snake_menu, self.snake_slot) = (Some((id, content.center(), None)), slot);
        }
        if let Some(slot) = state.flags.remove(panels::flag::SNAKE_MAP) {
            let own = Some((id, slot.saturating_sub(1) as u8));
            self.mapping = if self.mapping == own { None } else { own };
        }
        if is_mseg {
            let page = (0..honeydew_audio::mseg::PAGES)
                .find(|&k| shown.settings.contains(&panels::mseg_dest(k)));
            if let Some(page) = page {
                (self.snake_menu, self.snake_slot) =
                    (Some((id, content.center(), None)), page as u8);
            }
        }
        let pressed = shown.pressed.map(|p| (p, None));
        let picked = shown.pick.map(|(p, pick)| (p, Some(pick)));
        if let Some((p, pick)) = picked.or(pressed) {
            edits.touch = Some(Touch {
                target: AutomationTarget {
                    instance_id: id,
                    param: p as i32,
                },
                pick,
            });
        }
        // A user edit stores the settings and page, with what the panel's hook set (Pitcher 2's Scale
        // after a note edit). A hook's own correction (the Tuner's Input off) stays in the card until then.
        let edited = !shown.settings.is_empty() || !shown.params.is_empty();
        let moved = state.settings != before.0 || state.tab != before.1;
        (edits.changed).extend(shown.params.into_iter().map(|p| p as i32));
        if edited && moved && cstm::store(module, state) {
            card.cstm.clone_from(&module.file.custom_data);
            edits.stored = true;
        }
        // A Slicer's waveform and slice controls write the module's `HDSl` chunk themselves (the settings do not own
        // it): a blob that changed behind the card's copy is a stored edit, and the engine reads it at its next build.
        if plays_slices(module.type_id) && card.cstm != module.file.custom_data {
            // What changed goes to the running engine live, so that a slice that sounds goes on: a marker that moved, and
            // each field of a slice's settings. Only a change of the slices themselves (their number, or the markers
            // taking over from the detector) builds a new engine, when the pointer is up.
            let old = card
                .cstm
                .as_deref()
                .map(SliceData::read)
                .unwrap_or_default();
            let now = SliceData::read(module.file.custom_data.as_deref().unwrap_or_default());
            if now.manual {
                for (k, &start) in now.markers.iter().enumerate() {
                    if old.markers.get(k) != Some(&start) {
                        let key = honeydew_audio::slicer::LIVE_START + k as u32;
                        edits.sent.push((key, start as f32));
                    }
                }
            }
            let slices = now.settings.len().max(old.settings.len());
            for k in 0..slices.min(honeydew_audio::slicer::MAX_SLICES) {
                edits
                    .sent
                    .extend(slice_changes(k, &old.settings_of(k), &now.settings_of(k)));
                if module.type_id == SAMPLER {
                    edits
                        .sent
                        .extend(fx_changes(k, &old.fx_of(k), &now.fx_of(k)));
                }
            }
            let zones = |blob: &Option<Vec<u8>>| {
                let blob = blob.as_deref().filter(|_| module.type_id == SAMPLER);
                blob.map(KeyZones::read).unwrap_or_default()
            };
            let (zones_were, zones_are) = (zones(&card.cstm), zones(&module.file.custom_data));
            for k in 0..zones_are.count() {
                if let (Some(old), Some(new)) = (zones_were.get(k), zones_are.get(k)) {
                    edits.sent.extend(zone_changes(k, old, new));
                }
            }
            let sounds = |zones: &KeyZones| -> Vec<_> {
                zones.more.iter().map(|(path, _)| path.clone()).collect()
            };
            // A Sampler's window keeps the Sensitivity in the blob itself, too.
            let sense = |blob: &Option<Vec<u8>>| {
                (blob.as_deref()).map_or(0, |b| cstm::slicer_sensitivity(b).to_bits())
            };
            let structural = now.markers.len() != old.markers.len()
                || now.manual != old.manual
                || sounds(&zones_were) != sounds(&zones_are)
                || module.type_id == SAMPLER
                    && !now.manual
                    && sense(&card.cstm) != sense(&module.file.custom_data);
            card.cstm.clone_from(&module.file.custom_data);
            edits.stored = true;
            edits.slices = structural;
        }
        // The engine gets what a build would read: the settings a user edit just stored in the blob (the
        // hook's among them: the Pitcher's notes after a Scale change), and a Multiband's soloed band, UI
        // state. Not a card's seeding (the new engine reads that blob), a hook's correction nothing
        // stored (the Tuner's Input off), nor a setting a hook adds on the card's first pass, except a
        // screen-only one: no build reads it, so a card that starts without it (a clone's,
        // [`Self::copy_panels`]) sends it as its hook sets it.
        let stored = edits.stored;
        let screen_only = |k: u32| settings::screen_only(module.type_id, k);
        let settings = state.settings.iter().map(|(&k, &v)| (k, v));
        edits.sent.extend(settings.filter(|&(k, v)| {
            let changed = before.0.get(&k).map_or(screen_only(k), |&b| b != v);
            (stored || screen_only(k)) && changed
        }));
        edits.sent.sort_by_key(|&(key, _)| key);
        // `Custom` in a GM Synth oscillator's menu: the sample picker opens for that oscillator's wavetable file.
        if let Some(osc) = shown.table_pick {
            module.file.table_target = osc as u8;
            edits.sample = true;
        }
        // The Wavetable Osc's die: a table of its own making.
        if std::mem::take(&mut state.table_random) {
            let now = ui.input(|i| i.time).to_bits();
            let seed = now.wrapping_mul(0x9e37_79b9_7f4a_7c15) ^ module.instance_id as u64;
            edits.table_changed |= crate::ui::views::sample_picker::random_table(module, seed);
        }
        // The Wavetable Osc's arrows: the next or previous table of the folder.
        if let Some(step) = state.table_step.take() {
            if crate::ui::views::sample_picker::step_table(self.channel, module, step) {
                edits.table_changed = true;
            } else {
                module.file.table_target = 0;
                edits.sample = true;
            }
        }
        // A library file dragged over a Wavetable Osc's card is dropped as its table.
        if module.type_id == honeydew_audio::wavetable_osc::WAVETABLE_OSC {
            let window =
                crate::panels::fx_wavetable_osc_picture(module, state, content, cx.m.u(1.0))
                    .unwrap_or(content);
            crate::ui::file_drag::wavetable_card(
                ui,
                cx,
                (self.channel, module.instance_id),
                (content, window),
            );
        }
        // The other instruments that play a file (DW Sampler, 3x Osc) take a dragged one too.
        if matches!(module.type_id, 1 | 39) {
            crate::ui::file_drag::slicer_card(
                ui,
                cx,
                (self.channel, module.instance_id),
                (content, content),
            );
        }
        if module.type_id == SAMPLER {
            edits.sample |= state.flags.remove(crate::panels::SAMPLER_LOAD).is_some();
            edits.audition = slicer::take_audition(state);
            if let Some(way) = state.flags.remove(crate::panels::SAMPLER_STEP)
                && let Some(from) = crate::audio_engine::slicer::loop_path(module)
            {
                let place = crate::ui::file_drag::Place::Slicer {
                    channel: self.channel,
                    instance_id: module.instance_id,
                };
                let by = if way == 0 { -1 } else { 1 };
                crate::ui::file_drag::step(
                    ui.ctx(),
                    crate::ui::file_drag::Step { from, by, place },
                );
            }
            let u = cx.m.u(1.0);
            let window = crate::panels::sampler_window(module, state, content, u);
            crate::ui::file_drag::slicer_card(
                ui,
                cx,
                (self.channel, module.instance_id),
                (content, window.unwrap_or(content)),
            );
        }
        if module.type_id == slicer::TYPE_ID {
            let (id, u) = (base.with("loop"), cx.m.u(1.0));
            let asked = slicer::asks_for_loop(ui, id, module, state, content, u, &shown.settings);
            edits.sample = asked;
            edits.auto = slicer::auto_pressed(state, &shown.settings);
            edits.audition = slicer::take_audition(state);
            // A library file dragged over the card is dropped as its loop.
            let window = slicer::drop_window(module, state, content, u).unwrap_or(content);
            crate::ui::file_drag::slicer_card(
                ui,
                cx,
                (self.channel, module.instance_id),
                (content, window),
            );
        }
        if soundfont {
            let fonts = &self.soundfonts;
            edits.press =
                soundfont_player::press(module, state, &shown.settings, fonts).or_else(|| {
                    let id = base.with("soundfont error");
                    soundfont_player::error_tap(ui, id, content, state)
                });
            let moves = soundfont_player::cc_moves(module, state, &shown.settings, fonts);
            edits.ccs.extend(moves);
        }
    }

    /// The finger on a portrait rack's header: drawn under the header's buttons, which keep their taps.
    /// A drag that starts along the bar slides the names on it instead ([`strip`]), in every rack.
    fn sheet_handle(
        &mut self,
        ui: &Ui,
        m: &Metrics,
        rack: Rect,
        modules: usize,
        active: usize,
    ) -> Option<Sheet> {
        if self.covered {
            return None;
        }
        let (chrome, bar) = match (self.housed, self.beside) {
            (true, Some(column)) => {
                let c = Chrome::standing(rack, column, m);
                (c, c.name / m.ppp())
            }
            (true, None) => {
                let c = Chrome::housed(rack, m);
                // The rim is taken as well, and a little of what is over it.
                let top = rack.top() - 0.3 * m.u_px();
                let bar = rack.with_min_y(top).with_max_y(c.header_bottom);
                (c, bar / m.ppp())
            }
            (false, _) => {
                let c = Chrome::new(rack, m.u_px());
                let bar = c.bar / m.ppp();
                (c, bar)
            }
        };
        let handle = ui.interact(bar, ui.id().with("rack sheet"), Sense::click_and_drag());
        match self.strip.glide(crate::ui::anim::step(ui.ctx(), 0.7)) {
            (true, _) => ui.ctx().request_repaint(),
            (_, true) => crate::haptics::step(ui.ctx(), true),
            _ => {}
        }
        if handle.drag_started() {
            let way = handle.total_drag_delta().unwrap_or_default();
            self.strip.along = way.x.abs() > way.y.abs() || self.beside.is_some();
        }
        if self.strip.along && (handle.dragged() || handle.drag_stopped()) {
            let area = chrome.name / m.ppp();
            let ctx = ui.ctx();
            let down = self.beside.is_some();
            let along = |v: Vec2| if down { v.y } else { v.x };
            let dx = along(handle.drag_delta());
            let (name, end) = self.strip.slide(area, m, modules, active, dx);
            if name || end {
                crate::haptics::step(ctx, end);
            }
            if handle.drag_stopped() {
                let speed = along(ui.input(|i| i.pointer.velocity()));
                self.strip.let_go(area, m, modules, active, speed);
                ctx.request_repaint();
            }
            return None;
        }
        // Beside its column it is taken by its rim alone, and pulled down it goes.
        let handle = match self.beside {
            Some(column) => {
                let whole = rack.union(column) / m.ppp();
                let rim = whole.with_max_y(whole.top() + m.u(0.7));
                ui.interact(rim, ui.id().with("rack rim"), Sense::click_and_drag())
            }
            None if !self.sheet => return None,
            None => handle,
        };
        if handle.drag_stopped() {
            let speed = ui.input(|i| i.pointer.velocity().y);
            return Some(Sheet::Release(speed));
        }
        if handle.dragged() {
            // egui only starts a drag after a few points: they count too, so that the header stays under the finger.
            let travel = match handle.drag_started() {
                true => handle.total_drag_delta().unwrap_or_default(),
                false => handle.drag_delta(),
            };
            return Some(Sheet::Drag(travel.y));
        }
        handle.double_clicked().then_some(Sheet::Double)
    }

    /// The head in the housing beside the modules' names: the trough with the key of the MOD bar, the rack's menu and `⌄`,
    /// which closes it, where an editor has its own two keys.
    fn housed_head(&mut self, ui: &mut Ui, cx: &UiCtx, c: &Chrome, ink: Color32) -> bool {
        use widgets::gear;
        let (m, ppp) = (cx.m, cx.m.ppp());
        let (menu, close) = (c.menu / ppp, c.close.unwrap_or(c.menu) / ppp);
        let mods = c.mods.map_or(menu, |r| r / ppp);
        let seat = match self.beside {
            Some(_) => mods.union(close),
            None => mods.union(close).expand(m.u(0.04)),
        };
        gear::glass(ui.painter(), cx, seat, m.u(0.24));
        if let Some(on) = self.mod_bar {
            let id = ui.id().with("rack mod bar");
            let response = crate::ui::focus::interact(ui, mods, id, Sense::click());
            crate::ui::tooltip::tip(ui, mods, "What moves knobs by itself", None);
            crate::haptics::pressed(ui.ctx(), &response, crate::haptics::Kind::Key);
            let light = gear::light(cx);
            gear::key_face(ui, cx, &response, mods, (on, light));
            let word = gear::key_ink(cx, on.then_some(light), 0.9);
            let at = Align2::CENTER_CENTER;
            gear::label(ui.painter(), cx, mods, at, "MOD", 9, word);
            self.mods_tapped = response.clicked();
        }
        let key = |rect: Rect, id: &str, icon: IconId, tip: &'static str| {
            let id = ui.id().with(id);
            let response = crate::ui::focus::interact(ui, rect, id, Sense::click());
            crate::ui::tooltip::tip(ui, rect, tip, None);
            crate::haptics::pressed(ui.ctx(), &response, crate::haptics::Kind::Key);
            gear::key_face(ui, cx, &response, rect, (false, ink));
            draw_icon(ui.painter(), rect, icon, gear::ink(cx, 0.9), 0.66, m);
            response.clicked()
        };
        if key(menu, "rack menu button", IconId::Menu, "Rack menu") {
            self.rack_menu = Some(menu.center());
        }
        key(close, "rack close", IconId::ChevronDown, "Close the rack")
    }

    /// The fixed chrome over the content ([`Chrome`]): the header bar with the rack ≡, the channel name and, full
    /// screen, the close X; a side rack's shadow, edge line and collapse tab. `rack` is in device pixels. Returns
    /// whether the X, the collapse tab or the left margin was tapped: the rack closes.
    #[allow(clippy::too_many_arguments)]
    fn chrome(
        &mut self,
        ui: &mut Ui,
        cx: &UiCtx,
        rack: Rect,
        name: &str,
        modules: usize,
        ink: Color32,
        contrast: Color32,
    ) -> bool {
        let m = cx.m;
        let (ppp, u) = (m.ppp(), m.u_px());
        if self.housed {
            let c = match self.beside {
                Some(column) => Chrome::standing(rack, column, m),
                None => Chrome::housed(rack, m),
            };
            return self.housed_head(ui, cx, &c, ink);
        }
        let c = Chrome::new(rack, u);
        let px = |r: Rect| r / ppp;
        let painter = ui.painter().clone();
        // The strip's dark bed over the whole width; the modules' names go on it ([`strip`]), the channel's when there are
        // none.
        let bed = Rect::from_x_y_ranges(rack.x_range(), c.bar.top()..=c.header_bottom);
        strip::bed(&painter, cx, px(bed), ink);
        if modules == 0 {
            let color = widgets::gear::ink(cx, 0.8);
            let name_at = px(c.name);
            widgets::gear::label(
                &painter,
                cx,
                name_at,
                Align2::CENTER_CENTER,
                name,
                11,
                color,
            );
        }
        if self.sheet {
            // The handle's grip, over the name.
            let bar = px(c.bar);
            let grip = Rect::from_center_size(
                pos2(bar.center().x, bar.top() + m.u(0.2)),
                vec2(m.u(1.7), m.u(0.1)),
            );
            painter.rect_filled(grip, grip.height() / 2.0, widgets::gear::ink(cx, 0.3));
        }
        // The ≡: the rack menu.
        let menu = ui.interact(px(c.menu), ui.id().with("rack menu button"), Sense::click());
        draw_icon(
            &painter,
            px(c.menu),
            IconId::Menu,
            widgets::gear::ink(cx, 0.8),
            HEADER_BUTTON_ICON,
            m,
        );
        if menu.clicked() {
            self.rack_menu = Some(px(c.menu).center());
        }
        let mut close = false;
        // Full screen: the close X, on a disc of the bar's colour that lights under the mouse.
        if let Some(x) = c.close.map(px) {
            let response = ui.interact(x, ui.id().with("rack close"), Sense::click());
            if widgets::hovered(ui, &response) {
                let lit = widgets::gear::ink(cx, 0.12);
                painter.circle_filled(x.center(), CLOSE_DISC * x.width().min(x.height()), lit);
            }
            let color = widgets::gear::ink(cx, 0.8);
            draw_icon(&painter, x, IconId::Close, color, HEADER_BUTTON_ICON, m);
            close |= response.clicked();
        }
        // A side rack: a shadow over the view on its left and a t-wide channel-colour line at its edge, and the
        // collapse tab.
        if let Some(tab) = (!c.full).then(|| px(collapse_tab(rack, u, self.tab_y * ppp))) {
            let (left, t) = (rack.left() / ppp, m.t());
            let line = Rect::from_x_y_ranges(left - t..=left, rect_y(rack, ppp));
            painter.rect_filled(line, 0.0, ink);
            let shadow =
                Rect::from_x_y_ranges(line.left() - m.u(SHADOW)..=line.left(), line.y_range());
            let dark = Color32::from_black_alpha((SHADOW_ALPHA * 255.0) as u8);
            let mut mesh = Mesh::default();
            let corners = [
                (shadow.left_top(), Color32::TRANSPARENT),
                (shadow.right_top(), dark),
                (shadow.right_bottom(), dark),
                (shadow.left_bottom(), Color32::TRANSPARENT),
            ];
            for (at, color) in corners {
                mesh.colored_vertex(at, color);
            }
            mesh.add_triangle(0, 1, 2);
            mesh.add_triangle(0, 2, 3);
            painter
                .with_clip_rect(ui.ctx().content_rect())
                .add(Shape::mesh(mesh));
            let response = ui.interact(tab, ui.id().with("rack collapse"), Sense::click());
            let grown = if widgets::hovered(ui, &response) {
                1.05
            } else {
                1.0
            };
            let pill = Rect::from_center_size(tab.center(), tab.size() * grown);
            // The ring: a channel-colour pill 2 px larger on every side, under the pill's own full-size fill.
            let ring = pill.expand(COLLAPSE_RING_PX / ppp);
            painter.rect_filled(ring, ring.width() / 2.0, ink);
            painter.rect_filled(pill, pill.width() / 2.0, contrast);
            // Icon 10, the small `›`.
            draw_icon(&painter, pill, IconId::Collapse, ink, COLLAPSE_ICON, m);
            close |= response.clicked();
        }
        // A tap in the left margin, under the header, closes the rack too.
        let margin = Rect::from_x_y_ranges(
            rack.left()..=rack.left() + c.margin,
            c.header_bottom..=rack.bottom(),
        );
        close |= ui
            .interact(px(margin), ui.id().with("rack margin"), Sense::click())
            .clicked();
        close
    }

    /// The menu that picks what a Snake's Custom page modulates: first `Clear target` and the modules after the Snake in
    /// the rack, then, for the module picked, its params (as [`crate::ui::targets::target_modules`] lists them). A pick sets the
    /// Snake's `Modulation` ([`retarget`]) on this channel.
    fn snake_menu(
        &mut self,
        ui: &Ui,
        cx: &UiCtx,
        channel: &mut Channel,
        actions: &mut RackActions,
    ) {
        let Some((id, at, level)) = self.snake_menu else {
            return;
        };
        let Some(position) = channel
            .rack
            .modules
            .iter()
            .position(|m| m.instance_id == id)
        else {
            self.snake_menu = None;
            return;
        };
        // A Snake modulates the modules after it; an MSEG may take any module of the channel.
        let any = honeydew_audio::mseg::is_mseg_like(channel.rack.modules[position].type_id);
        let after = |instance_id: i32| {
            (channel.rack.modules.iter())
                .position(|m| m.instance_id == instance_id)
                .is_some_and(|p| any || p > position)
        };
        let modules: Vec<_> = crate::ui::targets::target_modules(channel)
            .into_iter()
            .filter(|g| g.params.first().is_some_and(|(t, _)| after(t.instance_id)))
            .collect();
        let level = level.filter(|&m| m < modules.len());
        const PER_COLUMN: usize = 9;
        const CLEAR: usize = usize::MAX;
        const BACK: usize = usize::MAX - 1;
        const MODULE: usize = 1 << 20;
        let slot = self.snake_slot;
        let current = (channel.file.modulations.iter())
            .find(|m| (m.modulator, m.slot) == (id, slot))
            .map(|m| m.target);
        let mut items = Vec::new();
        match level {
            None => {
                items.push(PopupItem::new(CLEAR, 0, 0, "Clear target"));
                for (i, module) in modules.iter().enumerate() {
                    let slot = i + 1;
                    items.push(PopupItem {
                        current: current
                            .is_some_and(|t| module.params.iter().any(|(o, _)| *o == t)),
                        keep_open: true,
                        ..PopupItem::new(
                            MODULE + i,
                            slot / PER_COLUMN,
                            slot % PER_COLUMN,
                            format!("{}  \u{203a}", module.title),
                        )
                    });
                }
            }
            Some(m) => {
                items.push(PopupItem {
                    keep_open: true,
                    ..PopupItem::new(BACK, 0, 0, format!("\u{2039}  {}", modules[m].title))
                });
                for (i, (t, name)) in modules[m].params.iter().enumerate() {
                    let slot = i + 1;
                    items.push(PopupItem {
                        current: current == Some(*t),
                        ..PopupItem::new(i, slot / PER_COLUMN, slot % PER_COLUMN, name.clone())
                    });
                }
            }
        }
        let ctx = ui.ctx();
        let result = popup::show(
            ctx,
            ui.id().with(("snake menu", id, level)),
            at,
            ctx.content_rect(),
            &items,
            cx,
        );
        let mut close = result.close;
        match result.selected {
            Some(CLEAR) => {
                actions.replace_song |= retarget(&mut channel.file.modulations, id, slot, None);
                close = true;
            }
            Some(BACK) => self.snake_menu = Some((id, at, None)),
            Some(i) if i >= MODULE => {
                self.snake_menu = Some((id, at, Some(i - MODULE)));
                ctx.request_repaint();
            }
            Some(i) => {
                if let Some((target, _)) = level.and_then(|m| modules[m].params.get(i)) {
                    let to = Some((channel.id, *target));
                    actions.replace_song |= retarget(&mut channel.file.modulations, id, slot, to);
                    if let Some(snake) = channel.rack.get_mut(id) {
                        waken_custom(snake, slot);
                    }
                }
                close = true;
            }
            None => {}
        }
        if close {
            self.snake_menu = None;
            ctx.request_repaint();
        }
    }

    /// The open card menu, rack menu or dialog, and what picking from them does.
    fn popups(
        &mut self,
        ui: &Ui,
        cx: &UiCtx,
        index: usize,
        channel: &mut Channel,
        actions: &mut RackActions,
    ) {
        self.send_menu(ui, cx, channel, actions);
        self.midi_menu(ui, cx, channel, actions);
        self.key_menu(ui, cx, channel, actions);
        self.snake_menu(ui, cx, channel, actions);
        // `Map`: the control touched while it waited is the MSEG's target (module params of this channel; the MSEG's
        // own controls and a second tap on `Map` end it instead).
        if let (Some((mseg, slot)), Some(target)) = (self.mapping, self.map_pick.take())
            && channel.rack.get(target.instance_id).is_some()
            && target.instance_id != mseg
        {
            let to = Some((channel.id, target));
            actions.replace_song |= retarget(&mut channel.file.modulations, mseg, slot, to);
            if let Some(source) = channel.rack.get_mut(mseg) {
                waken_custom(source, slot);
            }
            crate::haptics::strong(ui.ctx());
            self.mapping = None;
        }
        let ctx = ui.ctx();
        let screen = ctx.content_rect();
        if let Some((id, at)) = self.card_menu {
            let Some(module) = channel.rack.get(id) else {
                self.card_menu = None;
                return;
            };
            let keyed = module.takes_key();
            let mut items = card_menu(module.minimized, module.type_id, full_range(module), keyed);
            let plugin = module.file.plugin.as_deref();
            let controller = plugin.is_some_and(crate::plugins::builtin::controller);
            let mseg = honeydew_audio::mseg::is_mseg_like(module.type_id);
            if module.type_id == honeydew_audio::modulator::MODULATOR || mseg || controller {
                // An MSEG's menu acts on the page its card shows.
                let slot = self.card_page(index, id, module.type_id);
                let target = self.modulations.iter().any(|(m, _)| *m == (id, slot));
                items.extend(modulator_menu(self.recent.is_some(), target, controller));
            }
            if mseg {
                items.extend(mseg_settings_menu(self.mseg_copy.is_some()));
            }
            if instrument(module.type_id) == Some(SynthKind::DwSampler) {
                items.extend(builder_item(full_range(module)));
            }
            if instrument(module.type_id) == Some(SynthKind::GmSynth) && self.gmsynth_portrait {
                let label = if self.gmsynth_single {
                    "Two pages"
                } else {
                    "One page"
                };
                items.push(PopupItem::new(CardAction::TogglePages, 1, 5, label));
            }
            let menu_id = ui.id().with(("rack card menu", id));
            let r = if crate::ui::sheet::styled(cx) {
                let module = channel.rack.get_mut(id).expect("it was there above");
                let bottom = ui.clip_rect().bottom().min(screen.bottom());
                let (r, changed, touch) = card_sheet(ui, cx, menu_id, module, items, bottom);
                actions.touch = touch.or(actions.touch);
                self.report(actions, index, module, changed);
                // As in the dialog: fine tuning takes over.
                if touch.is_some_and(|t| t.pick == Some(CtrlAction::FineTune)) {
                    self.card_menu = None;
                    ctx.request_repaint();
                }
                r
            } else {
                popup::show(ctx, menu_id, at, screen, &items, cx)
            };
            if r.close {
                self.card_menu = None;
                ctx.request_repaint();
            }
            let automated =
                (channel.lanes.iter()).any(|l| l.target.is_some_and(|t| t.instance_id == id));
            let selected = match r.selected {
                Some(CardAction::Delete) if automated => {
                    actions.ask_delete = Some(id);
                    None
                }
                selected => selected,
            };
            if selected == Some(CardAction::Sidechain) {
                self.key_menu = Some((id, at));
            }
            if selected == Some(CardAction::NewFromSamples) {
                actions.builder = Some(id);
            }
            if selected == Some(CardAction::CopySettings) {
                // The page the card shows.
                let page = usize::from(self.card_page(index, id, honeydew_audio::mseg::MSEG));
                self.mseg_copy = (channel.rack.get(id))
                    .map(|m| honeydew_audio::mseg::page(&m.params, page).to_vec());
            }
            if selected == Some(CardAction::PasteSettings)
                && let Some(copied) = self.mseg_copy.as_deref()
            {
                // Into the page the card shows, all but its switch, its colour and its target: the copy's destination
                // is not taken over, and this page's is cleared, so that two MSEGs never fight over a param.
                let page = usize::from(self.card_page(index, id, honeydew_audio::mseg::MSEG));
                let base = honeydew_audio::mseg::page_base(page);
                let changed = (channel.rack.get_mut(id)).is_some_and(|m| {
                    let end = (base + honeydew_audio::mseg::PARAMS).min(m.params.len());
                    paste_settings(&mut m.params[base..end], copied)
                });
                let cleared = retarget(&mut channel.file.modulations, id, page as u8, None);
                actions.replace_song |= changed || cleared;
            }
            if selected == Some(CardAction::TogglePages) {
                self.gmsynth_single ^= true;
                ctx.request_repaint();
            }
            let to = match selected {
                Some(CardAction::Modulate) => Some(self.recent),
                Some(CardAction::ClearTarget) => Some(None),
                _ => None,
            };
            if let Some(to) = to {
                let slot = self.card_page(index, id, channel.rack.get(id).map_or(0, |m| m.type_id));
                actions.replace_song |= retarget(&mut channel.file.modulations, id, slot, to);
            }
            if selected == Some(CardAction::SetRange) {
                // One key-learn at a time: another card's ends.
                if let Some((other, _)) = self.learning.replace((id, None)) {
                    actions.setting_changes.push(learn(index, other, false));
                }
                self.played.clear();
                actions.setting_changes.push(learn(index, id, true));
            }
            match selected.map(|action| self.act(&mut channel.rack, id, action)) {
                Some(Outcome::ChainChanged) => actions.replace_song = true,
                Some(Outcome::Browse(at)) => actions.open_browser = Some(at),
                Some(Outcome::Minimized) => actions.minimized = true,
                Some(Outcome::Copied) => {
                    actions.copy = channel.rack.get(id).cloned().map(|m| vec![m])
                }
                Some(Outcome::SavePreset) => {
                    actions.preset = channel.rack.get(id).cloned().map(PresetSource::Module)
                }
                _ => {}
            }
        }
        if let Some(at) = self.input_menu {
            // Shown once the host has listed the devices, after the frame that opened it.
            let close = match &self.inputs {
                None => {
                    ctx.request_repaint();
                    false
                }
                Some((devices, current)) => {
                    let items = input_items(devices, *current);
                    let r = popup::show(ctx, ui.id().with("input menu"), at, screen, &items, cx);
                    // `<no input>` and the device rows pick nothing.
                    if let Some(Some(choice)) = r.selected {
                        actions.input = Route::picked(choice, devices);
                    }
                    r.close
                }
            };
            if close {
                (self.input_menu, self.inputs) = (None, None);
                ctx.request_repaint();
            }
        }
        if let Some(at) = self.rack_menu {
            let drums = channel.kind == ChannelKind::Drums;
            let r = popup::show(
                ctx,
                ui.id().with("rack menu"),
                at,
                screen,
                &rack_menu(drums, channel.rack.modules.is_empty(), self.scroll_snap),
                cx,
            );
            if r.close {
                self.rack_menu = None;
                ctx.request_repaint();
            }
            match r.selected {
                Some(item @ (RackItem::MinimizeAll | RackItem::MaximizeAll)) => {
                    for module in &mut channel.rack.modules {
                        module.minimized = item == RackItem::MinimizeAll;
                    }
                    actions.minimized = true;
                }
                Some(RackItem::ScrollMode) => actions.toggle_scroll_snap = true,
                Some(RackItem::ClearRack) => {
                    let before = channel.clone();
                    if clear(&mut channel.rack) == Outcome::ChainChanged {
                        actions.ask_remove = hold_removal(channel, before);
                        actions.replace_song |= actions.ask_remove.is_none();
                    }
                }
                Some(RackItem::LoadPreset) => actions.picker = Some(PresetTarget::RackReplace),
                Some(RackItem::LoadDrumset) => actions.picker = Some(PresetTarget::Drumset),
                Some(RackItem::CopyRack) => actions.copy = Some(channel.rack.modules.clone()),
                Some(RackItem::SavePreset) => {
                    actions.preset = Some(PresetSource::Rack {
                        name: channel.name.clone(),
                        modules: channel.rack.modules.clone(),
                    });
                }
                _ => {}
            }
        }
        if let Some((id, at)) = self.dialog {
            let Some(module) = channel.rack.get_mut(id) else {
                self.dialog = None;
                return;
            };
            let (changed, close, touch) =
                common_dialog(ui, cx, ui.id().with(("rack dialog", id)), at, module);
            actions.touch = touch.or(actions.touch);
            self.report(actions, index, module, changed);
            // A slider's `Fine tune control` hands over to the fine tune dialog, which opens over the screen: this one
            // closes, or it would stay live above that dialog's dim.
            let fine_tune = touch.is_some_and(|t| t.pick == Some(CtrlAction::FineTune));
            if close || fine_tune {
                self.dialog = None;
                ctx.request_repaint();
            }
        }
    }
}

/// The header row's items in card `card` (device pixels, as `u`): enable toggle, icon, name, preset button, ≡, with
/// `popout` the pop-out button left of the ≡, and with `steps` the ◀ and ▶ cells either side of the preset button
/// (#98), [`STEP_W`] wide (else [`Rect::NOTHING`]). `preset_w` is the preset button's width in U.
fn header_row(
    card: Rect,
    u: f32,
    preset_w: f32,
    steps: bool,
    popout: bool,
    wet: bool,
) -> [Rect; 9] {
    let (px8, px4) = (8.0 / u, 4.0 / u);
    let fixed = |id, w| Node::leaf(id).w(Size::U(w)).margins(px8, 0.0, px8, 0.0);
    let step = |id| steps.then(|| fixed(id, STEP_W));
    // The small slider's room is partly the lamp's and the icon's.
    let (lamp, icon) = if wet { (1.1, 1.3) } else { (1.5, 1.5) };
    let row = Node::hstack(
        [
            fixed(0, lamp),
            fixed(1, icon),
            Node::leaf(2).margins(px4, 0.0, px4, 0.25),
        ]
        .into_iter()
        .chain(step(6))
        .chain([fixed(3, preset_w)])
        .chain(step(7))
        .chain(wet.then(|| Node::leaf(8).w(Size::U(WET_W))))
        .chain(popout.then(|| fixed(5, 1.5)))
        .chain([fixed(4, 1.5)]),
    );
    let rects = layout::layout(&row, card.with_max_y(card.top() + CARD_HEADER * u), u);
    std::array::from_fn(|i| layout::rect_of(&rects, i as u32).unwrap_or(Rect::NOTHING))
}

/// The small level slider's cell in U, the header's whole height.
const WET_W: f32 = 2.7;

/// A common param's value without its unit, for the header's small slider.
fn short_value(spec: &ParamSpec, v: f32) -> String {
    let text = spec.display_text(v);
    let number = text.split(' ').next().unwrap_or(&text);
    number.trim_end_matches('%').to_owned()
}

/// The ◀ and ▶ cells' width beside the preset button, in U (#98).
const STEP_W: f32 = 1.0;

/// The preset button's width in U for a name `text` wide: the text width / U + 0.4, at most 4.5, leaving the ▶ to
/// its own cell (#98). `text` and `u` in the same unit.
fn preset_width(text: f32, u: f32) -> f32 {
    (text / u + 0.4).min(4.5)
}

/// The preset's window: a display with the arrows that step through them in it, in the channel's `ink`.
fn preset_window(ui: &Ui, cx: &UiCtx, at: [Rect; 3], ink: Color32) {
    use widgets::gear;
    let (m, p) = (cx.m, ui.painter());
    let [left, name, right] = at;
    let mid = name.center().y;
    let row = Rect::from_x_y_ranges(
        left.left()..=right.right(),
        mid - m.u(0.58)..=mid + m.u(0.58),
    );
    gear::glass(p, cx, row, m.u(0.14));
    panels::arrow(p, cx, row.with_max_x(name.left()).center(), -1.0, ink);
    panels::arrow(p, cx, row.with_min_x(name.right()).center(), 1.0, ink);
}

fn text_width(ui: &Ui, text: &str, font: FontId) -> f32 {
    ui.painter()
        .layout_no_wrap(text.to_owned(), font, Color32::PLACEHOLDER)
        .size()
        .x
}

/// The preset button: the name left-aligned 0.2 U in, 10 pt, truncated with an end ellipsis, ending 0.2 U in (its arrows
/// are the window's, [`preset_window`]).
fn preset_button(ui: &Ui, cx: &UiCtx, rect: Rect, name: &str, color: Color32) {
    let m = cx.m;
    let text = Rect::from_x_y_ranges(
        rect.left() + m.u(0.2)..=rect.right() - m.u(0.2),
        rect.y_range(),
    );
    let font = m.font_id(FontSize::Pt10);
    widgets::truncated(
        ui.painter(),
        text,
        Align2::CENTER_CENTER,
        name,
        font,
        color,
        0,
    );
}

/// The module settings dialog's title in its row: 12 pt, centred, its bottom on the row's, truncated keeping 5 tail
/// characters.
fn dialog_title(painter: &Painter, cx: &UiCtx, row: Rect, title: &str, color: Color32) {
    let font = cx.m.font_id(FontSize::Pt12);
    widgets::truncated(painter, row, Align2::CENTER_BOTTOM, title, font, color, 5);
}

// The input row's imports, kept next to its code.
use crate::recording::input::{InputChoice, InputDevice, input_menu};
use crate::recording::routing::Route;

/// The level meter's rings around the mic button: one per 25 ms peak of the input's history.
pub const METER_RINGS: usize = 48;
/// The input row fades in over this many frames (its opacity, so the cards below keep their places).
pub const INPUT_APPEAR_FRAMES: u32 = 12;
/// The meter's alpha while monitoring, and otherwise (faint: that alpha at the 30 % disabled alpha).
const METER_ALPHA: f32 = 0.5;
const METER_FAINT: f32 = 0.15;
/// How often a shown meter asks for a frame: once per peak window.
const METER_REPAINT: std::time::Duration = std::time::Duration::from_millis(25);

/// The level meter's alpha of ring `k` (0 the newest 25 ms window) at its window's peak `peak` (linear): f^(5/3)·(1 −
/// k/48)², f = (20·log10(peak) + 60)/66, held to [0, 1] (−60 dB and below draws nothing, +6 dB is whole).
pub fn meter_alpha(peak: f32, k: usize) -> f32 {
    let f = (20.0 * peak.log10() + 60.0) / 66.0;
    // NaN (no peak) is nothing too.
    let f = if f > 0.0 { f.min(1.0) } else { 0.0 };
    f.powf(5.0 / 3.0) * (1.0 - k as f32 / METER_RINGS as f32).powi(2)
}

/// The radius of ring `k` around a mic button of radius `r` in a rack `rack_width` wide: r + (k/48)·0.4·rack width.
pub fn meter_radius(r: f32, k: usize, rack_width: f32) -> f32 {
    r + k as f32 / METER_RINGS as f32 * 0.4 * rack_width
}

/// The input row's opacity on the `frames`-th frame it is shown (from 1): frames/12, whole from the 12th on.
pub fn input_appear(frames: u32) -> f32 {
    frames.min(INPUT_APPEAR_FRAMES) as f32 / INPUT_APPEAR_FRAMES as f32
}

/// The `INPUT` menu ([`input_menu`]) over `devices`, with `current`, the channel's input, marked.
pub fn input_items(
    devices: &[InputDevice],
    current: Option<InputChoice>,
) -> Vec<PopupItem<Option<InputChoice>>> {
    let mut items = input_menu(devices);
    for item in &mut items {
        item.current = current.is_some() && item.id == Some(current);
    }
    items
}

/// What the audio-input row draws: its rect and the rack's width (points), the channel colour and the contrast colour,
/// the channel's CHHD monitor and arm flags, the multitrack setting and the input's peaks.
struct InputRow {
    row: Rect,
    rack_width: f32,
    ink: Color32,
    contrast: Color32,
    monitoring: bool,
    armed: bool,
    multitrack: bool,
    peaks: Option<[f32; METER_RINGS]>,
}

/// What was clicked in the audio-input row.
#[derive(Default)]
struct InputClicks {
    monitor: bool,
    arm: bool,
    /// `INPUT`: the menu opens here.
    menu: Option<Pos2>,
}

impl RackPanel {
    /// The audio-input row of `channel` ([`input_row`]), faded in over its first frames ([`input_appear`]): the mic
    /// button toggles its input monitoring (CHHD@1056) and the arm button its record arm (CHHD@1060), each a final song
    /// edit (one undo step, a new engine); `INPUT` opens the menu and asks the host for the devices.
    fn input(
        &mut self,
        ui: &mut Ui,
        cx: &UiCtx,
        row: &InputRow,
        channel: &mut Channel,
        actions: &mut RackActions,
    ) {
        let ctx = ui.ctx().clone();
        let frame = ctx.cumulative_frame_nr();
        if frame > self.shown_frame + 1 {
            self.input_frames = 0;
        }
        self.shown_frame = frame;
        self.input_frames = self.input_frames.saturating_add(1);
        let appear = input_appear(self.input_frames);
        if appear < 1.0 {
            ctx.request_repaint();
        }
        if row.peaks.is_some() {
            ctx.request_repaint_after(METER_REPAINT);
        }
        let opacity = ui.opacity();
        ui.multiply_opacity(appear);
        let clicks = input_row(ui, cx, row);
        ui.set_opacity(opacity);
        let file = &mut channel.file;
        if clicks.monitor {
            file.input_monitoring = !file.input_monitoring;
        }
        if clicks.arm {
            file.record_armed = !file.record_armed;
        }
        actions.replace_song |= clicks.monitor || clicks.arm;
        if let Some(at) = clicks.menu {
            (self.input_menu, self.inputs) = (Some(at), None);
            actions.list_inputs = true;
        }
    }
}

/// The audio-input row in `r.row`:
/// - the mic button, a 2 U icon button (icon 22) centred in the upper half: the icon buttons' light disc with a
///   `moduleFill` icon, or while monitoring a channel-colour disc with a contrast-colour icon;
/// - around it the level meter, clipped to the row: [`METER_RINGS`] concentric filled circles in the channel colour,
///   the oldest outermost, at [`meter_radius`] and [`meter_alpha`] times 0.5 while monitoring, faint otherwise;
/// - with multitrack on, the arm button (icon 5, 2 U, the mic button's look) at the upper half's right end;
/// - `INPUT` (12 pt, `text`) centred in the lower half, which opens the `INPUT` menu.
fn input_row(ui: &mut Ui, cx: &UiCtx, r: &InputRow) -> InputClicks {
    let (m, colors) = (cx.m, &cx.theme.colors);
    let (top, bottom) = r.row.split_top_bottom_at_fraction(0.5);
    let size = Vec2::splat(m.u(INPUT_BUTTON));
    let mic = Rect::from_center_size(top.center(), size);
    if let Some(peaks) = &r.peaks {
        let base = if r.monitoring {
            METER_ALPHA
        } else {
            METER_FAINT
        };
        let painter = ui.painter().with_clip_rect(r.row);
        let radius = ICON_DISC * 0.5 * mic.height();
        for (k, &peak) in peaks.iter().enumerate().rev() {
            let alpha = base * meter_alpha(peak, k);
            if alpha > 0.0 {
                let ring = meter_radius(radius, k, r.rack_width);
                painter.circle_filled(mic.center(), ring, r.ink.gamma_multiply(alpha));
            }
        }
    }
    let mut toggle = |id: &str, rect: Rect, icon: IconId, on: bool| {
        let b = Button {
            icon: Some(icon),
            shape: ICON_DISC,
            fill_on: r.ink,
            text_on: r.contrast,
            fill_off: colors.text.to_color32(),
            text_off: Some(colors.module_fill.to_color32()),
            ..Button::new(ui.id().with(id), rect, "", true, colors)
        };
        widgets::button(ui, cx, &b, on).clicked()
    };
    let monitor = toggle("record", mic, IconId::AudioRecord, r.monitoring);
    let arm = r.multitrack && {
        let arm = Rect::from_min_size(pos2(top.right() - size.x, top.top()), size);
        toggle("arm", arm, IconId::Record, r.armed)
    };
    let text = colors.text.to_color32();
    widgets::text_label(
        ui,
        cx,
        bottom,
        "INPUT",
        FontSize::Pt12,
        Align2::CENTER_CENTER,
        text,
    );
    let menu = ui.interact(bottom, ui.id().with("input"), Sense::click());
    InputClicks {
        monitor,
        arm,
        menu: menu.clicked().then(|| bottom.center()),
    }
}

/// A key of the rack that adds something, in `row` (`Add Module`, `Add Send`): a metal cap in a trough, with a plus in `ink` and `text` engraved.
fn add_key(ui: &Ui, cx: &UiCtx, row: Rect, id: Id, text: &str, ink: Color32) {
    let m = cx.m;
    let painter = ui.painter();
    let trough = row.shrink2(vec2(m.u(0.25), m.u(0.14)));
    widgets::gear::glass(painter, cx, trough, m.u(0.22));
    let down = (ui.ctx().read_response(id)).is_some_and(|r| r.is_pointer_button_down_on());
    widgets::gear::seated(painter, cx, trough.shrink(m.u(0.09)), down);
    let word = widgets::gear::engraved(cx, 0.9);
    let galley = painter.layout_no_wrap(text.to_owned(), m.font_id(FontSize::Pt10), word);
    let arm = m.u(0.22);
    let left = row.center().x - (2.0 * arm + m.u(0.4) + galley.size().x) / 2.0;
    let c = pos2(left + arm, row.center().y);
    let stroke = Stroke::new(m.t(), ink);
    painter.line_segment([c - vec2(arm, 0.0), c + vec2(arm, 0.0)], stroke);
    painter.line_segment([c - vec2(0.0, arm), c + vec2(0.0, arm)], stroke);
    let at = pos2(c.x + arm + m.u(0.4), c.y - galley.size().y / 2.0);
    painter.galley(at, galley, word);
}

/// A send row in `row`: the joint over it, and the rects of its pill toggle (1.5 U), swap icon (2 U),
/// target name and level slider (flex 1 each) and remove icon (2 U).
fn send_row(ui: &Ui, cx: &UiCtx, row: Rect) -> [Rect; 5] {
    let m = cx.m;
    let ppp = m.ppp();
    // The joint that parts it from what stands above.
    widgets::gear::joint(ui.painter(), cx, row.x_range().shrink(m.u(0.3)), row.top());
    let items = Node::hstack([
        Node::leaf(0).w(Size::U(1.5)),
        Node::leaf(1).w(Size::U(2.0)),
        Node::leaf(2),
        Node::leaf(3),
        Node::leaf(4).w(Size::U(2.0)),
    ]);
    let inner = row.shrink2(vec2(m.u(0.2), 0.0));
    let rects = layout::layout(&items, inner * ppp, m.u_px());
    std::array::from_fn(|i| layout::rect_of(&rects, i as u32).expect("shown") / ppp)
}

/// A send row's icon button: a small metal key with `icon` in `ink`. Whether it was clicked.
fn icon_button(ui: &mut Ui, cx: &UiCtx, id: Id, rect: Rect, icon: IconId, ink: Color32) -> bool {
    let trough = rect.shrink2(vec2(cx.m.u(0.25), cx.m.u(0.26)));
    widgets::gear::glass(ui.painter(), cx, trough, cx.m.u(0.18));
    let down = (ui.ctx().read_response(id)).is_some_and(|r| r.is_pointer_button_down_on());
    widgets::gear::seated(ui.painter(), cx, trough.shrink(cx.m.u(0.07)), down);
    draw_icon(ui.painter(), rect, icon, ink, SEND_ICON, cx.m);
    ui.interact(rect, id, Sense::click()).clicked()
}

/// Where the Mix / Post Gain / Wet Pan dialog goes, in points: 10 U × 8 U with its top-left corner at the icon centre
/// `at`, moved up as far as its bottom would leave `screen`, on whole pixels.
pub fn level_popup_rect(at: Pos2, screen: Rect, m: &Metrics) -> Rect {
    let size = DIALOG * m.u(1.0);
    let min = pos2(
        m.round_px(at.x),
        m.round_px(at.y.min(screen.bottom() - size.y)),
    );
    Rect::from_min_size(min, size)
}

/// The Mix / Post Gain / Wet Pan dialog: 10 U × 8 U with its top-left corner at `at`, moved up to stay on screen. Inset
/// 0.25 U, rows weighted 1 : 5 : 5 : 5: the module name (12 pt), then the `Wet Pan`, `Mix` and `Post Gain` sliders with
/// value text, all in `text`. The fill is `menuFill`. Modal like the popups: a click outside it or Escape closes it,
/// drawing no dialog (and on Escape no backdrop) in that frame. Returns the common params changed, whether to close and
/// a slider's touch.
fn common_dialog(
    ui: &Ui,
    cx: &UiCtx,
    id: Id,
    at: Pos2,
    module: &mut ModuleInstance,
) -> (Vec<i32>, bool, Option<Touch>) {
    let (m, colors) = (cx.m, &cx.theme.colors);
    let (ppp, u) = (m.ppp(), m.u_px());
    let ctx = ui.ctx();
    let screen = ctx.content_rect();
    let rect = level_popup_rect(at, screen, m);

    // Closing draws nothing. Escape returns before the backdrop: egui hit-tests a frame against the last one's
    // widgets, so a backdrop drawn now would take a press in the next frame.
    if crate::ui::close_pressed(ctx) {
        return (Vec::new(), true, None);
    }
    // Below the dialog, above the screens: it takes every click outside the dialog.
    let backdrop = crate::ui::backdrop(ctx, id);
    if backdrop.clicked() || backdrop.secondary_clicked() {
        return (Vec::new(), true, None);
    }

    let instance_id = module.instance_id;
    let (changed, touch) = Area::new(id)
        .order(Order::Foreground)
        .fixed_pos(rect.min)
        .constrain(false)
        .fade_in(false)
        .show(ctx, |ui| {
            // As large as the dialog, so it swallows the clicks between the sliders.
            ui.allocate_exact_size(rect.size(), Sense::hover());
            ui.painter()
                .rect_filled(rect, 0.0, colors.menu_fill.to_color32());
            let text = colors.text.to_color32();
            let column = Node::vstack(
                [1.0, 5.0, 5.0, 5.0]
                    .into_iter()
                    .zip(0..)
                    .map(|(w, i)| Node::leaf(i).h(Size::Flex(w))),
            );
            let content = (rect * ppp).shrink((DIALOG_INSET * u).round());
            let rows = layout::layout(&column, content, u);
            let row = |i: u32| layout::rect_of(&rows, i).expect("shown") / ppp;
            // The 12 pt title is taller than its row; it may spill over the dialog's padding, not out of it.
            // A plugin module by its plugin's name, as its card.
            dialog_title(&ui.painter_at(rect), cx, row(0), module.title(), text);
            let (mut changed, mut touch) = (Vec::new(), None);
            let linked = panels::cc_links(ui);
            for (&(index, spec), i) in COMMON.iter().zip(1..) {
                let value = module.param_mut(index).expect("a common param");
                let c = Control {
                    value_text: true,
                    menu: ParamMenu::bound(links::has(&linked, instance_id, index)),
                    fine_tune: crate::ui::fine_tune::module_param(&spec),
                    ..Control::new(id.with(index), row(i), spec.name, text, spec.default)
                };
                if widgets::h_slider(ui, cx, &c, value, |v| spec.display_text(v)).changed() {
                    changed.push(index);
                }
                let target = AutomationTarget {
                    instance_id,
                    param: index,
                };
                touch = Touch::new(target, widgets::signal(ui, c.id)).or(touch);
            }
            (changed, touch)
        })
        .inner;
    (changed, false, touch)
}
