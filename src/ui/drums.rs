//! The Drums channel: the pads ([`pads`]) and the pad editor strips, one per drum row, over a channel's [`DrumKit`].
//!
//! Both views are self-contained: the caller owns the kit and a [`DrumsState`], picks the rect, and acts on the
//! returned [`DrumsAction`]s (play a pad, send a changed slot param to the audio side). The geometry is pure
//! ([`strip_rect`], [`place_strip`]) and in device pixels, like the layout engine.
//!
//! Strips draw with the widget kits: Mute as the mixer's inverted no-label pill (dot up while audible) and the
//! sliders, and their own strip looks: knobs captioned in a left column ([`widgets::strip_knob`]), `Solo`, `REV` and
//! `Poly` as discs ([`widgets::disc_toggle`]) and the icon 21 button as a hidden disc under a `text` icon. Their header
//! cells are left to the host: the step view's row headers fill them, two lines that follow the drum mixer strip's own
//! rule ([`header_names`]). The names shown are [`row_lines`] on a row header. Text is plain,
//! drawn in full and never clipped, except those header lines and the pad names, which shrink to fit.

use std::collections::HashMap;

use eframe::egui::ecolor::Hsva;
use eframe::egui::{
    Align2, Color32, Id, Painter, Pos2, Rangef, Rect, Sense, Shape, Stroke, StrokeKind, Ui, pos2,
    vec2,
};
use honeydew_audio::drums as engine;
use honeydew_audio::sample_edit::speed_semitones;

use crate::icons::IconId;
use crate::metrics::{FontSize, Metrics};
use crate::midi::{CcLink, links};
use crate::params::{DRUM_SLOT_PARAMS, ParamKind};
use crate::song::{AutomationTarget, ChannelKind, DrumKit, SamplerSlot, Song};
use crate::theme::{Tint, matte_swatch};
use crate::ui::ctrl_menu::Touch;
use crate::ui::fine_tune;
use crate::ui::layout::{self, Node, Size};
use crate::ui::modules_browser;
use crate::ui::popup::{self, PopupItem};
use crate::ui::sample_tags::{Tag, tag_of};
use crate::ui::widgets::{self, Button, Control, ParamMenu, Pill};
use crate::ui::{Finger, UiCtx, fingers, focus_lost};

#[cfg(test)]
mod tests;

mod pads;
#[cfg(test)]
pub use pads::pad_centre;
pub use pads::{PAD_COUNT, pad_slot, show_pads};

/// A drum row header's two lines: the custom pad name (`MAIN`@1051, "" = none) alone, else the sample file's parent
/// folder ([`SamplerSlot::pad_name`]) over its name without extension (`MAIN`@12). Every row header's names come from
/// here; the first is [`SamplerSlot::display_name`].
pub fn row_lines(slot: &SamplerSlot) -> (&str, &str) {
    let sample = match slot.file.custom_pad_name.as_str() {
        "" => slot.name.as_str(),
        _ => "",
    };
    (slot.display_name(), sample)
}

/// What kind of drum `slot` is: by its folder (`Closed Hat`), else by the sample's own name.
fn lane_tag(slot: &SamplerSlot) -> Option<Tag> {
    tag_of(slot.pad_name()).or_else(|| tag_of(&slot.name))
}

/// The one line of a drum lane's header: its custom name, else its kind in a word. A folder that names a kind says it
/// best (`Closed Hat`); a sample from any other folder gets the kind its own name tells, so that no long file or folder
/// name stands there.
pub fn lane_title(slot: &SamplerSlot) -> &str {
    match (slot.file.custom_pad_name.as_str(), slot.pad_name()) {
        ("", folder) if tag_of(folder).is_some() => folder,
        ("", folder) => tag_of(&slot.name).map_or(folder, |tag| tag.label()),
        (custom, _) => custom,
    }
}

/// How many colours a lane picks from: the app's sixteen, each in three tones.
pub const LANE_COLORS: usize = 48;

/// The lane colour number `k`, as a song keeps it: the sixteen plain, then lighter, then deeper.
pub fn lane_shade(k: usize) -> [u8; 3] {
    let base = Tint::ALL[k % 16].base().to_color32();
    let to = match k / 16 {
        0 => return [base.r(), base.g(), base.b()],
        1 => crate::ui::widgets::gear::mix(base, Color32::WHITE, 0.26),
        _ => crate::ui::widgets::gear::mix(base, Color32::BLACK, 0.3),
    };
    [to.r(), to.g(), to.b()]
}

/// The lane colour `rgb` as the theme's palette has it. One that older songs brought from outside the palette is matte
/// too.
pub fn lane_look([r, g, b]: [u8; 3]) -> Color32 {
    let own = (0..LANE_COLORS).any(|k| lane_shade(k) == [r, g, b]);
    let color = Color32::from_rgb(r, g, b);
    crate::ui::widgets::gear::in_palette(if own { color } else { matte(color) })
}

/// The colour of the drum lane of slot `row`: the one it was given, else its kind's, as the browser's categories have it.
/// A second lane of the same kind takes another tone of it, a third the next; a lane of no known kind the next hue
/// round the circle.
pub fn lane_color(kit: &DrumKit, row: usize) -> Color32 {
    let Some(slot) = kit.slots.get(row) else {
        return Color32::GRAY;
    };
    if let Some(rgb) = slot.file.lane_color {
        return lane_look(rgb);
    }
    let tag = lane_tag(slot);
    let before = (kit.slots[..row].iter())
        .filter(|s| s.file.lane_color.is_none() && lane_tag(s) == tag)
        .count() as f32;
    let hsva = match tag {
        Some(tag) => {
            let base = Hsva::from(modules_browser::tag_tint(tag).base().to_color32());
            Hsva {
                h: (base.h + 0.045 * before).fract(),
                s: (base.s + 0.12 * (before % 3.0)).min(1.0),
                v: base.v * (1.0 - 0.1 * (before % 3.0)),
                a: 1.0,
            }
        }
        None => {
            // A little deeper than the kinds' own, so that none of them is taken for one.
            let base = Hsva::from(matte_swatch(before as usize + 1).base().to_color32());
            Hsva {
                v: 0.9 * base.v,
                ..base
            }
        }
    };
    crate::ui::widgets::gear::in_palette(Color32::from(hsva))
}

/// A lane's colour as the drum grid and the pads show it: matte as the app's own colours ([`crate::theme::channel_color`]),
/// so that many of them stand side by side quietly. A colour that is matte already stays as it is, but for a little light.
pub fn calm(color: Color32) -> Color32 {
    // The one bright palette is bright on purpose.
    match crate::ui::widgets::gear::is_neon() {
        true => color,
        false => matte(color),
    }
}

fn matte(color: Color32) -> Color32 {
    /// How far a matte colour's strongest and weakest parts lie apart.
    const MATTE: f32 = 104.0;
    let [r, g, b, _] = color.to_array().map(f32::from);
    let far = r.max(g).max(b) - r.min(g).min(b);
    let keep = (MATTE / far.max(1.0)).min(1.0);
    let grey = 0.3 * r + 0.59 * g + 0.11 * b;
    let light = 0.94 * (176.0 / r.max(g).max(b).max(1.0)).clamp(0.86, 1.0);
    let part = |c: f32| {
        ((grey + (c - grey) * keep) * light)
            .round()
            .clamp(0.0, 255.0) as u8
    };
    Color32::from_rgb(part(r), part(g), part(b))
}

/// The page every strip shows; the drum editor switches it for all of them at once.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum StripPage {
    #[default]
    Mix,
    Pitch,
    Envelope,
    Options,
}

impl StripPage {
    pub const ALL: [Self; 4] = [Self::Mix, Self::Pitch, Self::Envelope, Self::Options];
}

/// A strip control, named after its caption or its slot param.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Ctl {
    Mute,
    Solo,
    Pan,
    Level,
    /// The icon button (icon 21).
    Sample,
    Rev,
    Pitch,
    Stretch,
    Start,
    Atk,
    Dec,
    Sus,
    Rel,
    Hold,
    Cut,
    Poly,
    Shift,
    Aux,
}

#[derive(Clone, Copy, Debug)]
enum Kind {
    /// Pill toggle without a label.
    Pill,
    /// A disc with a word ([`widgets::disc_toggle`]): k, and the word's size. Bound to its slot param, or (`REV`,
    /// `Poly`) to a `MAIN` flag.
    Disc(f32, FontSize),
    HSlider,
    /// The icon 21 button: a `moduleFill` disc, k = 0.9, under a `text` icon.
    Icon,
    /// Strip knob ([`widgets::strip_knob`]) with its value text law, `None` for no text.
    Knob(Option<fn(f32) -> String>),
    /// A text button that opens a menu.
    Menu,
}

/// One control of a page: what it is, its caption, its slot param, and its flex weight and right margin (U) in
/// the page row.
struct Spec {
    ctl: Ctl,
    kind: Kind,
    label: &'static str,
    param: Option<usize>,
    flex: f32,
    mr: f32,
}

const fn spec(
    ctl: Ctl,
    kind: Kind,
    label: &'static str,
    param: Option<usize>,
    flex: f32,
    mr: f32,
) -> Spec {
    Spec {
        ctl,
        kind,
        label,
        param,
        flex,
        mr,
    }
}

/// The knobs' right margin, in U.
const KNOB_MR: f32 = 0.25;
/// What a double click or `Reset` sets the strip's Level slider to.
const LEVEL_RESET: f32 = 0.90909;

/// `Solo` and `REV`: k 0.9, 8 pt; `Poly`: k 0.8, 10 pt.
const SOLO_REV: Kind = Kind::Disc(0.9, FontSize::Pt8);
const POLY: Kind = Kind::Disc(0.8, FontSize::Pt10);

const MIX: [Spec; 4] = [
    spec(Ctl::Mute, Kind::Pill, "", Some(3), 1.0, 0.0),
    spec(Ctl::Solo, SOLO_REV, "Solo", Some(4), 1.0, 0.0),
    spec(Ctl::Pan, Kind::HSlider, "", Some(1), 2.0, 0.0),
    spec(Ctl::Level, Kind::HSlider, "", Some(0), 4.0, 0.0),
];
const PITCH: [Spec; 5] = [
    spec(Ctl::Sample, Kind::Icon, "", None, 1.0, 0.0),
    spec(Ctl::Rev, SOLO_REV, "REV", None, 1.0, 0.0),
    spec(
        Ctl::Pitch,
        Kind::Knob(Some(pitch_text)),
        "Pitch",
        Some(2),
        2.0,
        KNOB_MR,
    ),
    spec(
        Ctl::Stretch,
        Kind::Knob(Some(stretch_text)),
        "Stretch",
        None,
        2.0,
        KNOB_MR,
    ),
    spec(
        Ctl::Start,
        Kind::Knob(Some(start_text)),
        "Start",
        Some(10),
        2.0,
        KNOB_MR,
    ),
];
const ENVELOPE: [Spec; 4] = [
    spec(Ctl::Atk, Kind::Knob(None), "ATK", Some(6), 1.0, KNOB_MR),
    spec(Ctl::Dec, Kind::Knob(None), "DEC", Some(7), 1.0, KNOB_MR),
    spec(Ctl::Sus, Kind::Knob(None), "SUS", Some(8), 1.0, KNOB_MR),
    spec(Ctl::Rel, Kind::Knob(None), "REL", Some(9), 1.0, KNOB_MR),
];
const OPTIONS: [Spec; 5] = [
    spec(Ctl::Hold, Kind::HSlider, "Hold", Some(5), 2.0, 0.0),
    spec(Ctl::Cut, Kind::Menu, "Cut...", None, 1.0, 0.0),
    spec(Ctl::Poly, POLY, "Poly", None, 1.0, 0.0),
    spec(
        Ctl::Shift,
        Kind::Knob(Some(shift_text)),
        "Shift",
        None,
        2.0,
        0.0,
    ),
    spec(Ctl::Aux, Kind::Menu, "AUX", None, 1.2, 0.0),
];

fn page_specs(page: StripPage) -> &'static [Spec] {
    match page {
        StripPage::Mix => &MIX,
        StripPage::Pitch => &PITCH,
        StripPage::Envelope => &ENVELOPE,
        StripPage::Options => &OPTIONS,
    }
}

/// `Pitch`'s text: the slot's Speed step trunc(48v − 24) by the audio's fused law, a plain integer.
pub fn pitch_text(v: f32) -> String {
    speed_semitones(v).to_string()
}

/// `Start`'s text: the slot's own law.
fn start_text(v: f32) -> String {
    DRUM_SLOT_PARAMS[10].display_text(v)
}

/// `Stretch` at `v`: the `STR1` ratio 2^(2v − 1), 0.5 … 2.
pub fn stretch_ratio(v: f32) -> f64 {
    (2.0 * f64::from(v) - 1.0).exp2()
}

/// Where `Stretch` sits for a stored ratio: log2(ratio)/2 + 0.5, held to the knob's ends; at rest when not a number.
pub fn stretch_value(ratio: f64) -> f32 {
    let v = (ratio.log2() / 2.0 + 0.5) as f32;
    if v.is_nan() { 0.5 } else { v.clamp(0.0, 1.0) }
}

/// `Stretch`'s text: the ratio, `%.2f`.
pub fn stretch_text(v: f32) -> String {
    format!("{:.2}", stretch_ratio(v))
}

/// `Shift` at `v`: its step k = trunc(64v − 32), an offset of k/128 beat (±32 ticks). The centre step is twice as wide.
pub fn shift_step(v: f32) -> i32 {
    (64.0 * v - 32.0).trunc() as i32
}

/// `Shift`'s text: trunc(offset × 400), percent of a sixteenth, −100 … 100.
pub fn shift_text(v: f32) -> String {
    ((f64::from(shift_step(v)) / 128.0 * 400.0).trunc() as i32).to_string()
}

/// The `Cut...` menu, by `SamplerSlot::cut_group`.
pub const CUT_ITEMS: [&str; 4] = ["No cut group", "Cut group A", "Cut group B", "Cut group C"];

/// Strip `row` of `rows` stacked in `area` (points): pitch = area height / rows, each strip one device pixel
/// shorter.
pub fn strip_rect(area: Rect, rows: usize, row: usize, ppp: f32) -> Rect {
    let pitch = area.height() / rows.max(1) as f32;
    Rect::from_min_size(
        pos2(area.left(), area.top() + pitch * row as f32),
        vec2(area.width(), pitch - 1.0 / ppp),
    )
}

/// The leaf id of the strip's header cell; controls are numbered by their place on the page.
const HEADER: u32 = u32::MAX;

/// Lays a strip out (device pixels, `u` per U): a 3 U header cell, then a layer holding the four pages, of which
/// only `page` shows, as a row 0.75 × the strip height. Returns the header's rect and each control's.
pub fn place_strip(page: StripPage, strip: Rect, u: f32) -> (Rect, Vec<(Ctl, Rect)>) {
    let pages = StripPage::ALL.map(|p| {
        let leaves = page_specs(p)
            .iter()
            .enumerate()
            .map(|(i, s)| Node::leaf(i as u32).w(Size::Flex(s.flex)).mr(s.mr));
        Node::hstack(leaves)
            .h(Size::Percent(75.0))
            .visible(p == page)
    });
    let root = Node::hstack([Node::leaf(HEADER).w(Size::U(3.0)), Node::layer(pages)]);
    let rects = layout::layout(&root, strip, u);
    let header = layout::rect_of(&rects, HEADER).unwrap_or(Rect::NOTHING);
    let specs = page_specs(page);
    let controls = rects
        .into_iter()
        .filter(|&(id, _)| id != HEADER)
        .map(|(id, r)| (specs[id as usize].ctl, r))
        .collect();
    (header, controls)
}

/// What the drums views keep between frames. The caller keeps one per Drums channel.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DrumsState {
    /// The page every strip shows.
    pub page: StripPage,
    /// The fingers on the pads. A finger holds its pad until it lifts or picks the pad up. When the
    /// pad view stops being drawn while pads are held (the view is closed or switched mid-press), no `PadUp` comes:
    /// the caller sends `PadUp` for the pads held itself and clears them.
    pub fingers: Vec<PadFinger>,
    /// The page of pads that shows, and where the slide to it is.
    pub pad_page: usize,
    pub pad_slide: f32,
    /// A held `Stretch` or `Shift` knob's value, by slot and control, until the finger lifts and the slot takes it
    /// ([`held_knob`]).
    pub settings: HashMap<(usize, Ctl), f32>,
    /// A strip control bound to a slot param was pressed, or picked an item of its parameter menu (instance −slot
    /// id): the app's recent control. The host takes it.
    pub touch: Option<Touch>,
    /// Per slot, its output's peak L = max(left, right) this frame, from the engine's slot meters; the host sets it.
    /// Empty, or a slot past its end, is silent.
    pub peaks: Vec<f32>,
    /// The song's send channels (id, name), for the `AUX` menu: the host sets it each frame ([`send_channels`]).
    pub sends: Vec<(i32, String)>,
    /// The open `Cut...` or `AUX` popup: its slot, its control and its centre. The host closes it with the view.
    pub menu: Option<(usize, Ctl, Pos2)>,
    /// The controls being drawn are the lower block's ([`show_sample`]), not a strip's.
    gear: bool,
}

/// A peak `l` (linear) on the app's meter scale, −60 … +6 dB over 0 … 1: (20·log10 l + 60)/66, 0 below l = 0.001 (the
/// pad glow's base, 0.30303·log10 L + 0.90909).
pub fn meter_level(l: f32) -> f32 {
    if l < 0.001 {
        return 0.0;
    }
    ((20.0 * l.log10() + 60.0) / 66.0).clamp(0.0, 1.0)
}

/// A finger on the pads: the pad it went down on, where it is and where it went down (points), and, once it has
/// picked its pad up, how far the pad has shrunk (f, from 0 toward 1).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PadFinger {
    pub id: u64,
    pub pad: usize,
    pub at: Pos2,
    origin: Pos2,
    /// When it went down, in input time.
    since: f64,
    pub lifted: Option<f32>,
}

/// What happened in a drums view this frame.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DrumsAction {
    /// The pointer went down on the pad: play it.
    PadDown(usize),
    /// The press on the pad ended.
    PadUp(usize),
    /// A picked-up pad was dropped on another: swap the two pads' `PADS` entries ([`pad_slot`]), one undo step.
    Swap(usize, usize),
    /// Slot param `param` of slot `slot` changed in the kit: send it on.
    Param { slot: usize, param: usize },
    /// The bend of the slot's envelope stage `stage` changed (0 attack, 1 decay, 2 release): send it on.
    Curve { slot: usize, stage: usize },
    /// The slot's cut group changed.
    CutGroup(usize),
    /// The slot's send target (`LINk`@10) changed in the kit: a final song edit (the routing changes).
    SendTarget(usize),
    /// The slot's `AUX` picked `Create FX Channel`: the host makes a send channel the slot targets
    /// ([`create_pad_send`]).
    CreateFxChannel(usize),
    /// The slot's icon 21 button: make its row current and open the pad sample picker on it (its `Load Sample`).
    LoadSample(usize),
    /// `REV` flipped the slot's reverse (`MAIN`@1036) in the kit: send it on, nothing to re-render.
    Reverse(usize),
    /// `Poly` flipped the slot's overlap (`MAIN`@1050) in the kit: send it on.
    Poly(usize),
    /// `Shift` changed the slot's beat offset step (`MAIN`@1037, @1045) in the kit: its hits move at the next build.
    Shift(usize),
    /// `Stretch` changed the slot's `STR1` ratio and mode in the kit: re-import its sample.
    Stretch(usize),
}

/// The two lines of a drum row's header (as on the drum mixer strip and the step sequencer's row headers), left-aligned
/// 2 hairlines into `header` and at most its width less 7 hairlines. The pad name is shrunk from 12 pt (truncated at
/// 6 pt, keeping 5 tail characters) and centred on the header; the sample name is truncated at 6 pt, keeping 5, 0.5 U
/// lower, and not drawn when "" ([`row_lines`] with a custom name).
pub fn header_names(
    painter: &Painter,
    m: &Metrics,
    header: Rect,
    pad: &str,
    sample: &str,
    color: Color32,
) {
    let t = m.t();
    let left = header.left() + 2.0 * t;
    let line = Rect::from_x_y_ranges(
        left..=left + (header.width() - 7.0 * t).max(0.0),
        header.y_range(),
    );
    widgets::shrink(painter, m, line, Align2::LEFT_CENTER, pad, 12, color);
    if sample.is_empty() {
        return;
    }
    let below = line.translate(vec2(0.0, m.u(0.5)));
    let font = m.font_id(FontSize::Pt6);
    widgets::truncated(painter, below, Align2::LEFT_CENTER, sample, font, color, 5);
}

/// The pad editor strips in `rect` (points), one per slot of `kit`, all on `state.page`. Each keeps its header cell's
/// room empty, for the host's row header. Controls bound to a slot param edit it in the kit and report it, and their
/// press or parameter menu pick goes to [`DrumsState::touch`]; `links` are the channel's MIDI CC links (its `CCLK`),
/// which enable a linked param's `Unlink from MIDI CC`.
pub fn show_strips(
    ui: &mut Ui,
    cx: &UiCtx,
    rect: Rect,
    kit: &mut DrumKit,
    state: &mut DrumsState,
    channel: Color32,
    links: &[CcLink],
) -> Vec<DrumsAction> {
    let m = cx.m;
    let ppp = m.ppp();
    let base = ui.id().with("drum strips");
    let rows = kit.slots.len();
    let mut actions = Vec::new();
    for (row, slot) in kit.slots.iter_mut().enumerate() {
        let strip = strip_rect(rect, rows, row, ppp);
        let (_, controls) = place_strip(state.page, strip * ppp, m.u_px());
        let instance_id = -(slot.file.id as i32);
        for (spec, (_, r)) in page_specs(state.page).iter().zip(controls) {
            let id = base.with((row, spec.ctl));
            let rect = r / ppp;
            let menu = match spec.param {
                Some(p) => ParamMenu::bound(links::has(links, instance_id, p as i32)),
                None => ParamMenu::Unbound,
            };
            if let Some(action) = control(ui, cx, spec, id, rect, menu, row, slot, state, channel) {
                actions.push(action);
            }
            if let Some(param) = spec.param {
                let target = AutomationTarget {
                    instance_id,
                    param: param as i32,
                };
                if let Some(touch) = Touch::new(target, widgets::signal(ui, id)) {
                    state.touch = Some(touch);
                }
            }
        }
    }
    actions
}

/// The selected row's sound on the drum editor's lower block: the sample with its envelope drawn over it, whose points are
/// taken hold of (`START`, `ATK`, `DEC`, `SUS`, `REL`), the knobs, and the keys. The same controls as the strips' four
/// pages have, for slot `row` of `kit` in `rect` (points); `draw_wave` paints the sample into its window.
#[allow(clippy::too_many_arguments)]
pub fn show_sample(
    ui: &mut Ui,
    cx: &UiCtx,
    rect: Rect,
    kit: &mut DrumKit,
    row: usize,
    state: &mut DrumsState,
    channel: Color32,
    links: &[CcLink],
    time: WaveTime,
    draw_wave: impl FnOnce(&Painter, Rect, Rangef, &SamplerSlot, &dyn Fn(f32) -> [f32; 2]),
) -> Vec<DrumsAction> {
    let m = cx.m;
    let Some(slot) = kit.slots.get_mut(row) else {
        return Vec::new();
    };
    let base = ui.id().with(("drum sample", slot.file.id));
    let instance_id = -(slot.file.id as i32);
    let area = rect.shrink2(vec2(m.u(0.25), m.u(0.15)));
    // The knobs and the keys keep their size whatever is left: the picture over them gives way.
    let (keys_h, knobs_h) = (m.u(1.6), m.u(3.4));
    let keys = area.with_min_y(area.bottom() - keys_h);
    let knobs = Rect::from_x_y_ranges(
        area.x_range(),
        keys.top() - m.u(0.1) - knobs_h..=keys.top() - m.u(0.1),
    );
    let window = area.with_max_y(knobs.top() - m.u(0.15));
    let inner = window.shrink2(vec2(m.u(0.5), m.u(0.45)));
    let draw = |painter: &Painter, span, slot: &SamplerSlot, look: &dyn Fn(f32) -> [f32; 2]| {
        draw_wave(painter, inner, span, slot, look);
    };
    let picture = base.with("envelope");
    let mut actions = Vec::new();
    // The picture fades well before it is too low to work in.
    let seen = ((window.height() / m.u(1.0) - 1.1) / 1.1).clamp(0.0, 1.0);
    if seen > 0.0 {
        let opacity = ui.opacity();
        ui.multiply_opacity(seen * seen * (3.0 - 2.0 * seen));
        widgets::gear::glass(ui.painter(), cx, window, m.u(0.24));
        actions = envelope(
            ui, cx, inner, picture, row, slot, state, channel, time, draw,
        );
        ui.set_opacity(opacity);
    }

    const KNOBS: [Spec; 6] = [
        spec(Ctl::Level, Kind::Knob(None), "LEVEL", Some(0), 1.0, 0.0),
        spec(Ctl::Pan, Kind::Knob(None), "PAN", Some(1), 1.0, 0.0),
        spec(
            Ctl::Pitch,
            Kind::Knob(Some(pitch_text)),
            "PITCH",
            Some(2),
            1.0,
            0.0,
        ),
        spec(
            Ctl::Stretch,
            Kind::Knob(Some(stretch_text)),
            "STRETCH",
            None,
            1.0,
            0.0,
        ),
        spec(
            Ctl::Shift,
            Kind::Knob(Some(shift_text)),
            "SHIFT",
            None,
            1.0,
            0.0,
        ),
        spec(Ctl::Hold, Kind::Knob(None), "HOLD", Some(5), 1.0, 0.0),
    ];
    const KEYS: [Spec; 7] = [
        spec(Ctl::Sample, Kind::Icon, "LOAD", None, 1.0, 0.0),
        spec(
            Ctl::Mute,
            Kind::Disc(1.0, FontSize::Pt10),
            "M",
            Some(3),
            1.0,
            0.0,
        ),
        spec(
            Ctl::Solo,
            Kind::Disc(1.0, FontSize::Pt10),
            "S",
            Some(4),
            1.0,
            0.0,
        ),
        spec(
            Ctl::Poly,
            Kind::Disc(1.0, FontSize::Pt10),
            "POLY",
            None,
            1.0,
            0.0,
        ),
        spec(
            Ctl::Rev,
            Kind::Disc(1.0, FontSize::Pt10),
            "REV",
            None,
            1.0,
            0.0,
        ),
        spec(Ctl::Cut, Kind::Menu, "CUT", None, 1.0, 0.0),
        spec(Ctl::Aux, Kind::Menu, "AUX", None, 1.0, 0.0),
    ];
    let knob_cells = widgets::gear::key_rects(knobs, &[1.0; 6]);
    let key_cells = widgets::gear::key_rects(keys, &[1.0; 7]);
    state.gear = true;
    let specs = KNOBS
        .iter()
        .zip(knob_cells)
        .chain(KEYS.iter().zip(key_cells));
    for (spec, rect) in specs {
        let id = base.with(spec.ctl);
        if spec.ctl == Ctl::Hold
            && let Some(done) = bend_knob(ui, cx, picture, rect, row, slot, channel)
        {
            actions.extend(done);
            continue;
        }
        let menu = match spec.param {
            Some(p) => ParamMenu::bound(links::has(links, instance_id, p as i32)),
            None => ParamMenu::Unbound,
        };
        let action = control(ui, cx, spec, id, rect, menu, row, slot, state, channel);
        actions.extend(action);
        if let Some(param) = spec.param {
            let target = AutomationTarget {
                instance_id,
                param: param as i32,
            };
            if let Some(touch) = Touch::new(target, widgets::signal(ui, id)) {
                state.touch = Some(touch);
            }
        }
    }
    state.gear = false;
    actions
}

/// How a time reads in the sample window's corner.
fn time_text(seconds: f64) -> String {
    match seconds.abs() {
        s if s < 0.01 => format!("{:.1} ms", 1000.0 * seconds),
        s if s < 1.0 => format!("{:.0} ms", 1000.0 * seconds),
        _ => format!("{seconds:.2} s"),
    }
}

/// What the sample window shows beside the slot: how long its sample is at its own pitch and length (`window`, the whole
/// width), how long the stretched one the pad plays is (`played`, before its pitch), and how many seconds ago the newest
/// hit that still sounds was (0: none).
#[derive(Clone, Copy, Debug)]
pub struct WaveTime {
    pub window: f64,
    pub played: f64,
    pub age: f32,
}

/// The five points of the sample window: what the corner calls each, and its param.
const POINTS: [(&str, usize); 5] = [
    ("START", 10),
    ("ATTACK", 6),
    ("DECAY", 7),
    ("SUSTAIN", 8),
    ("RELEASE", 9),
];
/// How long, in seconds, the last point let go of stays named and `HOLD` stays its stage's `CURVE`.
const POINT_LINGER: f64 = 1.5;
/// The least way between two points, in U: they may stand side by side, never on each other.
const POINT_GAP: f32 = 0.62;

/// The stage whose bend point `k` sets (`SlotFileState::curves`).
fn bend_of(k: usize) -> Option<usize> {
    match k {
        1 => Some(0),
        2 => Some(1),
        4 => Some(2),
        _ => None,
    }
}

/// The envelope as the sample window draws it over `area`, along real time from the hit: only its own params move it. The
/// pitch, the stretch and the shift move the wave under it.
#[derive(Clone, Copy, Debug)]
struct Curve {
    area: Rect,
    /// Points of the picture per second.
    per_second: f32,
    times: [f32; 3],
    curves: [f32; 3],
    sustain: f32,
    /// The hit, and where the release starts. Without a Hold that is when the key is let go, which no picture can know:
    /// it is shown near the end, past the decay.
    hit: f32,
    release: f32,
    gap: f32,
}

impl Curve {
    fn new(area: Rect, slot: &SamplerSlot, time: WaveTime, m: &Metrics) -> Self {
        let v = |k: usize| slot.params[k].clamp(0.0, 1.0);
        let gap = m.u(POINT_GAP);
        let per_second = (f64::from(area.width()) / time.window) as f32;
        let start = engine::sample_start_seconds(v(10)).max(0.0) / time.window;
        let hit = area.left() + (start as f32).min(0.9) * area.width();
        let times = [
            engine::attack_seconds(v(6)),
            engine::fall_seconds(v(7)),
            engine::fall_seconds(v(9)),
        ];
        let latest = area.right() - gap;
        let release = match v(5) {
            0.0 => {
                let decayed = hit + (times[0] + times[1]) * per_second;
                (area.left() + 0.8 * area.width()).max(decayed + gap)
            }
            hold => hit + (f64::from(hold) * time.played) as f32 * per_second,
        };
        Self {
            area,
            per_second,
            times,
            curves: slot.file.curves,
            sustain: v(8),
            hit,
            release: release.min(latest).max(hit),
            gap,
        }
    }

    fn y(&self, level: f32) -> f32 {
        self.area.bottom() - level * self.area.height()
    }

    /// The level at `x`.
    fn level(&self, x: f32) -> f32 {
        let at = |x: f32| (x - self.hit) / self.per_second;
        engine::envelope_level(
            at(x),
            self.times,
            self.curves,
            self.sustain,
            at(self.release),
        )
    }

    /// The furthest the attack's and the decay's points go: past it their times go on out of the picture.
    fn latest(&self) -> [f32; 2] {
        let decay = (self.release - self.gap).max(self.hit + self.gap);
        [(decay - self.gap).max(self.hit), decay]
    }

    /// Where the points stand: on the line, each with a place of its own. One that would stand on the one before it (a
    /// stage of no time) moves beside it, so that it can always be taken again.
    fn points(&self) -> [Pos2; 5] {
        let (y, latest) = (|level| self.y(level), self.latest());
        let beside = |p: Pos2, before: Pos2| {
            let (dy, way) = (p.y - before.y, self.gap);
            let dx = (way * way - dy * dy).max(0.0).sqrt();
            pos2(p.x.max(before.x + dx), p.y)
        };
        let attack = pos2(
            (self.hit + self.times[0] * self.per_second).min(latest[0]),
            y(1.0),
        );
        let decay = pos2(
            (self.hit + (self.times[0] + self.times[1]) * self.per_second).min(latest[1]),
            y(self.sustain),
        );
        let decay = beside(decay, attack);
        // One of no time drops at the peak, where the line is at both levels.
        let on_line = match self.times[1] * self.per_second < 1.0 {
            true => self.sustain,
            false => self.level(decay.x).max(self.sustain),
        };
        let sustain = beside(pos2(self.release, y(self.level(self.release))), decay);
        let end = self.release + self.times[2] * self.per_second;
        let end = match end <= self.area.right() {
            true => pos2(end, y(0.0)),
            // It goes on past the picture: the point stands where the line leaves it.
            false => pos2(self.area.right(), y(self.level(self.area.right()))),
        };
        [
            pos2(self.hit, y(0.0)),
            attack,
            pos2(decay.x, y(on_line)),
            sustain,
            beside(end, sustain),
        ]
    }

    /// The line from the hit to the right edge: every stage's ends exactly, the rest `step` apart.
    fn line(&self, step: f32) -> Vec<Pos2> {
        let mut path = vec![pos2(self.hit, self.y(0.0))];
        let peak = self.hit + self.times[0] * self.per_second;
        let right = self.area.right();
        let ends = [self.hit, peak.min(self.release), self.release, right];
        for pair in ends.windows(2) {
            let (from, to) = (pair[0].min(right), pair[1].min(right));
            let n = ((to - from) / step).ceil().max(1.0) as usize;
            // Just past a corner the next stage has begun.
            let at = |i: usize| (from + (to - from) * i as f32 / n as f32).max(from + 1e-3);
            path.extend((0..=n).map(at).map(|x| pos2(x, self.y(self.level(x)))));
        }
        path
    }
}

/// What the sample window keeps of the finger on it.
#[derive(Clone, Copy, Debug, Default)]
struct Grab {
    /// The point it moves, and where on the time line that is: past the picture's edges it goes no further.
    point: usize,
    x: f32,
    /// How far it has gone sideways: the sustain's point starts to move the Hold only once that is meant.
    aside: f32,
}

/// Where the sample plays: no line over the picture, the bar of the sound there is the light one (owner, 25. and 26.12.).
#[derive(Clone, Copy)]
pub(crate) struct Played {
    /// Where the sound is.
    x: f32,
    /// How bright the light is: it fades out where the sound ended.
    strength: f32,
}

/// How far the light reaches ahead of the sound and how far it trails behind it, in U; how long, in seconds, it takes to
/// fade once the sound is over.
const PLAYED_REACH: [f32; 2] = [0.2, 0.75];
const PLAYED_FADE: f64 = 0.3;

impl Played {
    /// The light of the window `id` whose newest hit is `age` seconds old (0: nothing sounds), `at` the place of an age.
    pub(crate) fn now(ui: &Ui, id: Id, age: f32, at: impl Fn(f32) -> f32) -> Option<Self> {
        let (id, now) = (id.with("played"), ui.input(|i| i.time));
        if age > 0.0 {
            ui.data_mut(|d| d.insert_temp(id, (age, now)));
            ui.ctx().request_repaint();
            return Some(Self {
                x: at(age),
                strength: 1.0,
            });
        }
        let (last, seen) = ui.data(|d| d.get_temp::<(f32, f64)>(id))?;
        let since = now - seen;
        if !(0.0..PLAYED_FADE).contains(&since) {
            ui.data_mut(|d| d.remove::<(f32, f64)>(id));
            return None;
        }
        ui.ctx().request_repaint();
        let left = 1.0 - (since / PLAYED_FADE) as f32;
        Some(Self {
            x: at(last + since as f32),
            strength: left * left,
        })
    }

    /// How brightly the sample glows at `x`, 0 … 1.
    pub(crate) fn light(self, x: f32, m: &Metrics) -> f32 {
        let behind = self.x - x;
        let reach = m.u(PLAYED_REACH[usize::from(behind > 0.0)]);
        let near = (1.0 - behind.abs() / reach).max(0.0);
        // Full where the sound is, and soft where it was.
        self.strength * near * near.sqrt()
    }
}

/// The point last taken in the window `id` and how strongly it still shows, 0 … 1: all the way while it (or its `CURVE`)
/// is held and for [`POINT_LINGER`] after.
fn recent_point(ui: &Ui, id: Id) -> Option<(usize, f32)> {
    let (point, at) = ui.data(|d| d.get_temp::<(usize, f64)>(id.with("recent")))?;
    let left = at + POINT_LINGER - ui.input(|i| i.time);
    let on = ui
        .ctx()
        .animate_bool_with_time(id.with("lit"), left > 0.0, 0.12);
    if left > 0.0 {
        let wait = std::time::Duration::from_secs_f64(left);
        ui.ctx().request_repaint_after(wait);
    }
    (on > 0.0).then_some((point, on))
}

/// Point `k` of the window `id` was touched just now.
fn touch_point(ui: &Ui, id: Id, k: usize) {
    let now = ui.input(|i| i.time);
    ui.data_mut(|d| d.insert_temp(id.with("recent"), (k, now)));
}

/// What the window's corner says of point `k`.
fn point_text(k: usize, slot: &SamplerSlot, times: [f32; 3]) -> String {
    let value = match k {
        0 => time_text(engine::sample_start_seconds(slot.params[10])),
        3 => format!("{:.0} %", 100.0 * slot.params[8]),
        4 => time_text(times[2].into()),
        k => time_text(times[k - 1].into()),
    };
    format!("{} {value}", POINTS[k].0)
}

/// The sample in its window `area` with the envelope over it: `draw` draws the sample over the span it is given, lit as the
/// envelope lets it through. The finger takes the point nearest to it, wherever in the window it lands, and moves it by
/// its own way; the decay's and the sustain's points share the level, and the sustain's moves the Hold sideways.
#[allow(clippy::too_many_arguments)]
fn envelope(
    ui: &mut Ui,
    cx: &UiCtx,
    area: Rect,
    id: Id,
    row: usize,
    slot: &mut SamplerSlot,
    state: &mut DrumsState,
    ink: Color32,
    time: WaveTime,
    draw: impl FnOnce(&Painter, Rangef, &SamplerSlot, &dyn Fn(f32) -> [f32; 2]),
) -> Vec<DrumsAction> {
    let m = cx.m;
    let mut actions = Vec::new();
    let reach = area.expand2(vec2(m.u(0.5), m.u(0.45)));
    let response = ui.interact(reach, id, Sense::drag());
    let held_id = id.with("held");
    if response.drag_started()
        && let Some(at) = ui.input(|i| i.pointer.press_origin())
    {
        let curve = Curve::new(area, slot, time, m);
        let points = curve.points();
        let near = (0..points.len())
            .min_by(|&a, &b| {
                let far = |k: usize| (points[k] - at).length_sq();
                far(a).total_cmp(&far(b))
            })
            .unwrap_or(0);
        let x = match near {
            1 => curve.hit + curve.times[0] * curve.per_second,
            2 => curve.hit + (curve.times[0] + curve.times[1]) * curve.per_second,
            4 => curve.release + curve.times[2] * curve.per_second,
            k => points[k].x,
        };
        let grab = Grab {
            point: near,
            x,
            aside: 0.0,
        };
        ui.data_mut(|d| d.insert_temp(held_id, grab));
        crate::haptics::fine(ui.ctx());
        let target = AutomationTarget {
            instance_id: -(slot.file.id as i32),
            param: POINTS[near].1 as i32,
        };
        let pressed = widgets::Signal {
            pressed: true,
            ..Default::default()
        };
        state.touch = Touch::new(target, pressed).or(state.touch);
    }
    let held = (response.dragged())
        .then(|| ui.data(|d| d.get_temp::<Grab>(held_id)))
        .flatten();
    let delta = response.drag_delta();
    if let Some(mut grab) = held {
        let k = grab.point;
        touch_point(ui, id, k);
        let curve = Curve::new(area, slot, time, m);
        let old = slot.params;
        let mut set = |param: usize, value: f32| {
            let value = value.clamp(0.0, 1.0);
            if slot.params[param] != value {
                // An end of the way is felt.
                if value == 0.0 || value == 1.0 {
                    crate::haptics::fine(ui.ctx());
                }
                slot.params[param] = value;
                actions.push(DrumsAction::Param { slot: row, param });
            }
        };
        if delta.x != 0.0 {
            // A time from where its stage begins. At the last place a point can stand it is the longest there is.
            let mut time_to = |from: f32, last: f32, value: fn(f32) -> f32| {
                grab.x = (grab.x.min(last) + delta.x).clamp(from, last.max(from));
                match grab.x >= last {
                    true => 1.0,
                    false => value((grab.x - from) / curve.per_second),
                }
            };
            let peak = curve.hit + curve.times[0] * curve.per_second;
            // Without a Hold the release keeps out of the decay's way; with one it stands.
            let decay_last = match old[5] == 0.0 {
                true => area.right() - 2.0 * curve.gap,
                false => curve.latest()[1],
            };
            match k {
                0 => {
                    let by = f64::from(delta.x / area.width()) * time.window;
                    let was = engine::sample_start_seconds(old[10]);
                    // It stops where the sample begins (owner, 25.12.): before that it only made the pad late. A song
                    // that starts there keeps it until it is moved, and then only comes nearer.
                    let to = (was + by).max(was.min(0.0));
                    if to == 0.0 && was > 0.0 {
                        crate::haptics::fine(ui.ctx());
                    }
                    set(10, engine::sample_start_value(to));
                }
                1 => {
                    let last = decay_last - curve.gap;
                    set(6, time_to(curve.hit, last, engine::attack_value));
                }
                2 => set(7, time_to(peak, decay_last, engine::fall_value)),
                4 => {
                    let last = area.right();
                    set(9, time_to(curve.release, last, engine::fall_value));
                }
                _ => {
                    grab.aside += delta.x;
                    if grab.aside.abs() > m.u(0.7) {
                        grab.aside = f32::INFINITY;
                        let last = area.right() - curve.gap;
                        grab.x = (grab.x + delta.x).clamp(curve.hit, last.max(curve.hit));
                        let seconds = f64::from((grab.x - curve.hit) / curve.per_second);
                        // Never quite 0: that is no Hold at all.
                        set(5, (seconds / time.played).max(0.002) as f32);
                    }
                }
            }
            ui.data_mut(|d| d.insert_temp(held_id, grab));
        }
        if matches!(k, 2 | 3) && delta.y != 0.0 {
            set(8, old[8] - delta.y / area.height());
        }
    }

    let curve = Curve::new(area, slot, time, m);
    let points = curve.points();
    let painter = ui.painter_at(reach);
    // The time, in steps of 1, 2 or 5: about eight across.
    let rough = time.window / 6.0;
    let tens = 10.0f64.powf(rough.log10().floor());
    let round = [1.0, 2.0, 5.0, 10.0].map(|k| k * tens);
    let step = round.into_iter().find(|&s| s >= rough).unwrap_or(rough);
    let faint = Stroke::new(1.0 / m.ppp(), widgets::gear::ink(cx, 0.09));
    for i in 1..=(time.window / step) as usize {
        let x = area.left() + (i as f64 * step) as f32 * curve.per_second;
        painter.vline(x, area.y_range(), faint);
    }
    // The sample starts to play at the hit, where its Start is: a pitch and a stretch pull its two sides from there.
    let speed = 2.0f64.powf(f64::from(speed_semitones(slot.params[2])) / 12.0);
    let start = engine::sample_start_seconds(slot.params[10]);
    let first = curve.hit - (start / speed) as f32 * curve.per_second;
    let long = (time.played / speed) as f32 * curve.per_second;
    let played = Played::now(ui, id, time.age, |age| curve.hit + age * curve.per_second);
    draw(&painter, Rangef::new(first, first + long), slot, &|share| {
        let x = area.left() + share * area.width();
        [curve.level(x), played.map_or(0.0, |p| p.light(x, m))]
    });
    let white = widgets::gear::ink(cx, 0.95);
    let line = curve.line((area.width() / 160.0).max(0.5));
    let mut fill = eframe::egui::Mesh::default();
    let veil = widgets::gear::ink(cx, 0.07);
    for (i, p) in line.iter().enumerate() {
        fill.colored_vertex(*p, veil);
        fill.colored_vertex(pos2(p.x, area.bottom()), veil);
        if let Some(b) = (2 * i as u32).checked_sub(2) {
            fill.add_triangle(b, b + 1, b + 2);
            fill.add_triangle(b + 1, b + 2, b + 3);
        }
    }
    painter.add(fill);
    painter.add(widgets::gear::wire(line, m.t() * 0.8, white));
    // A release of no time stands beside its place: a dotted line leads to it.
    if points[4].x > curve.release + 0.5 && curve.times[2] * curve.per_second < 1.0 {
        let from = pos2(curve.release, points[4].y);
        let (way, dash) = (points[4].x - from.x, m.u(0.1));
        let dot = |i: usize| {
            let x = from.x + 2.0 * i as f32 * dash;
            let ends = vec![pos2(x, from.y), pos2((x + dash).min(points[4].x), from.y)];
            widgets::gear::wire(ends, m.t() * 0.6, widgets::gear::ink(cx, 0.45))
        };
        painter.extend((0..(0.5 * way / dash).ceil() as usize).map(dot));
    }
    let recent = recent_point(ui, id);
    let lit = |k: usize| recent.filter(|r| r.0 == k).map_or(0.0, |r| r.1);
    // The start's own handle, under the picture where no point is.
    let (x, w, low) = (points[0].x, m.u(0.3), reach.bottom());
    let top = area.bottom() + m.u(0.03);
    let handle = vec![
        pos2(x, top),
        pos2(x + w, top + m.u(0.15)),
        pos2(x + w, low),
        pos2(x - w, low),
        pos2(x - w, top + m.u(0.15)),
    ];
    let edge = Stroke::new(m.t() * 0.7 * lit(0), white);
    painter.add(Shape::convex_polygon(handle, ink, edge));
    for (k, &point) in points.iter().enumerate().skip(1) {
        let on = lit(k);
        let r = m.u(0.25 + 0.05 * on);
        let floor = widgets::gear::floor(cx);
        painter.circle_filled(point, r + m.u(0.3) * on, ink.gamma_multiply(0.3 * on));
        let (inside, rim) = (
            widgets::gear::mix(floor, ink, on),
            widgets::gear::mix(ink, cx.theme.colors.text.to_color32(), on),
        );
        painter.circle(point, r, inside, Stroke::new(m.t() * 0.8, rim));
    }
    if let Some((k, on)) = recent {
        let mut text = point_text(k, slot, curve.times);
        if k == 3 && slot.params[5] > 0.0 {
            text = format!("HOLD {:.0} %   {text}", 100.0 * slot.params[5]);
        }
        let place = Rect::from_min_max(
            pos2(area.center().x, reach.top() + m.u(0.1)),
            pos2(area.right() + m.u(0.2), reach.top() + m.u(0.75)),
        );
        let color = ink.gamma_multiply(on);
        widgets::gear::label(&painter, cx, place, Align2::RIGHT_CENTER, &text, 8, color);
    }
    actions
}

/// `HOLD` turned into the bend of the stage last touched, in the sixth knob's cell `rect`: a lit frame says that it is
/// not its own self now. `None` where it stays `HOLD`.
fn bend_knob(
    ui: &mut Ui,
    cx: &UiCtx,
    window: Id,
    rect: Rect,
    row: usize,
    slot: &mut SamplerSlot,
    ink: Color32,
) -> Option<Option<DrumsAction>> {
    let (point, on) = recent_point(ui, window)?;
    let stage = bend_of(point)?;
    let m = cx.m;
    let frame = rect.shrink(m.u(0.06));
    let painter = ui.painter();
    painter.rect_filled(frame, m.u(0.2), widgets::gear::floor(cx).gamma_multiply(on));
    let edge = Stroke::new(m.t() * 0.6, ink.gamma_multiply(on));
    painter.rect_stroke(frame, m.u(0.2), edge, StrokeKind::Inside);
    let id = window.with(("bend", stage));
    let c = Control {
        gear: true,
        label_color: Some(widgets::gear::ink(cx, 0.75)),
        ..Control::new(id, rect, "CURVE", ink, engine::CURVE)
    };
    let text = |v: f32| match (200.0 * v - 100.0).round() {
        0.0 => "0".to_owned(),
        k => format!("{k:+.0}"),
    };
    let value = &mut slot.file.curves[stage];
    let response = widgets::knob(ui, cx, &shown_below(c), value, text);
    if response.is_pointer_button_down_on() || response.changed() {
        touch_point(ui, window, point);
    }
    Some(
        response
            .changed()
            .then_some(DrumsAction::Curve { slot: row, stage }),
    )
}

/// Draws one strip control of slot `row`, with its parameter menu `menu`, and returns what it did.
#[allow(clippy::too_many_arguments)]
fn control(
    ui: &mut Ui,
    cx: &UiCtx,
    spec: &Spec,
    id: Id,
    rect: Rect,
    menu: ParamMenu,
    row: usize,
    slot: &mut SamplerSlot,
    state: &mut DrumsState,
    channel: Color32,
) -> Option<DrumsAction> {
    let colors = &cx.theme.colors;
    let pspec = spec.param.map(|p| DRUM_SLOT_PARAMS[p]);
    // Unbound knobs rest at the middle: both are ± adjustments.
    let default = pspec.map_or(0.5, |p| p.default);
    // The strip's own resets: Level 0.90909, not the 0.8531 a new slot stores; `REL` 0, not its default 1.
    let reset = match spec.ctl {
        Ctl::Level => LEVEL_RESET,
        Ctl::Rel => 0.0,
        _ => default,
    };
    let c = Control {
        menu,
        fine_tune: spec.param.is_some_and(|p| fine_tune::pad_param(p as i32)),
        gear: state.gear,
        label_color: state.gear.then(|| widgets::gear::ink(cx, 0.75)),
        ..Control::new(id, rect, spec.label, channel, reset)
    };
    let changed = match (spec.kind, spec.param) {
        // Mute, the only pill: inverted as the mixer's, dot up while audible.
        (Kind::Pill, Some(p)) => {
            let pill = Pill {
                label_right: true,
                inverted: true,
                ..Pill::default()
            };
            let value = &mut slot.params[p];
            widgets::pill_toggle(ui, cx, &c, pill, value, |_| String::new()).changed()
        }
        (Kind::Disc(_, _), param) if state.gear => {
            let value = match (param, spec.ctl) {
                (Some(p), _) => slot.params[p],
                (None, Ctl::Rev) => f32::from(u8::from(slot.file.reverse)),
                (None, _) => f32::from(u8::from(slot.file.overlapping_voices)),
            };
            let mut v = value;
            let changed = widgets::text_toggle(ui, cx, &c, &mut v).changed();
            match (changed, param, spec.ctl) {
                (false, ..) => return None,
                (true, Some(p), _) => slot.params[p] = v,
                (true, None, Ctl::Rev) => {
                    slot.file.reverse = v > 0.0;
                    return Some(DrumsAction::Reverse(row));
                }
                (true, None, _) => {
                    slot.file.overlapping_voices = v > 0.0;
                    return Some(DrumsAction::Poly(row));
                }
            }
            true
        }
        (Kind::Disc(k, font), param) => {
            let c = Control {
                label_font: font,
                ..c
            };
            let Some(p) = param else {
                return flag(ui, cx, &c, k, row, slot, spec.ctl);
            };
            widgets::disc_toggle(ui, cx, &c, k, &mut slot.params[p]).changed()
        }
        (Kind::HSlider, Some(p)) => {
            let value = &mut slot.params[p];
            // Honeydew change (#171): its value text, for the drag bubble.
            let text = |v| pspec.map_or_else(String::new, |s| s.display_text(v));
            widgets::h_slider(ui, cx, &c, value, text).changed()
        }
        (Kind::Knob(text), Some(p)) => {
            let steps = match pspec.map(|p| p.kind) {
                Some(ParamKind::Continuous { display }) => display.step_count(),
                _ => None,
            };
            // Honeydew change (#171): a knob with no text of its own shows its param's in the drag bubble only.
            let ring_text = text.is_some();
            let c = Control {
                steps,
                ring_text,
                ..c
            };
            // `Start` drags at half the knob law.
            let s = if spec.ctl == Ctl::Start { 0.5 } else { 1.0 };
            let param = |v| pspec.map_or_else(String::new, |s| s.display_text(v));
            let text = |v| text.map_or_else(|| param(v), |text| text(v));
            if state.gear {
                widgets::knob(ui, cx, &shown_below(c), &mut slot.params[p], text).changed()
            } else {
                widgets::strip_knob(ui, cx, &c, &mut slot.params[p], s, text).changed()
            }
        }
        (Kind::Knob(_), None) => return held_knob(ui, cx, &c, spec.ctl, row, slot, state),
        (Kind::Icon, _) if state.gear => {
            let clicked = widgets::text_button(ui, cx, &c).clicked();
            return clicked.then_some(DrumsAction::LoadSample(row));
        }
        (Kind::Icon, _) => {
            let b = Button {
                icon: Some(IconId::AudioClip),
                shape: 0.9,
                fill_off: colors.module_fill.to_color32(),
                ..Button::new(id, rect, "", true, colors)
            };
            // No on state: every tap acts.
            let clicked = widgets::button(ui, cx, &b, false).clicked();
            return clicked.then_some(DrumsAction::LoadSample(row));
        }
        // Not the menu button (used once, by 3x Osc): a text button with a fixed caption that opens a list.
        (Kind::Menu, _) => {
            // Text buttons are 10 pt.
            let text = Control {
                label_font: match state.gear {
                    true => c.label_font,
                    false => FontSize::Pt10,
                },
                ..c
            };
            // The lower block's say what is picked.
            let picked = match (state.gear, spec.ctl) {
                (false, _) => None,
                (true, Ctl::Cut) => Some(match slot.cut_group {
                    0 => "CUT -".to_owned(),
                    g => format!("CUT {}", char::from(b'@' + g.min(26))),
                }),
                (true, _) => (state.sends.iter())
                    .find(|s| s.0 == slot.file.send_target)
                    .map(|s| s.1.clone()),
            };
            let text = match &picked {
                Some(label) => Control { label, ..text },
                None => text,
            };
            let clicked = widgets::text_button(ui, cx, &text).clicked();
            if clicked {
                state.menu = Some((row, spec.ctl, rect.center()));
            }
            let at = (state.menu)
                .filter(|&(r, ctl, _)| (r, ctl) == (row, spec.ctl))
                .map(|m| m.2)?;
            let (picked, close) = if spec.ctl == Ctl::Aux {
                aux_pick(ui, cx, id.with("menu"), at, slot, &state.sends, row)
            } else {
                let (picked, close) = cut_menu(ui, cx, id.with("menu"), at, slot);
                (picked.then_some(DrumsAction::CutGroup(row)), close)
            };
            if close {
                state.menu = None;
            }
            return picked;
        }
        (Kind::Pill | Kind::HSlider, None) => false,
    };
    changed
        .then_some(spec.param)
        .flatten()
        .map(|param| DrumsAction::Param { slot: row, param })
}

/// A knob of the lower block: its value under it.
fn shown_below(c: Control) -> Control {
    Control {
        value_text: true,
        bipolar: c.default == 0.5,
        ..c
    }
}

/// `REV` or `Poly` (`ctl`): a disc over the slot's `MAIN` reverse or overlap flag. A flip is reported for the
/// host to send on.
fn flag(
    ui: &mut Ui,
    cx: &UiCtx,
    c: &Control,
    k: f32,
    row: usize,
    slot: &mut SamplerSlot,
    ctl: Ctl,
) -> Option<DrumsAction> {
    let (flag, action) = match ctl {
        Ctl::Rev => (&mut slot.file.reverse, DrumsAction::Reverse(row)),
        _ => (&mut slot.file.overlapping_voices, DrumsAction::Poly(row)),
    };
    let mut v = f32::from(u8::from(*flag));
    if !widgets::disc_toggle(ui, cx, c, k, &mut v).changed() {
        return None;
    }
    *flag = v > 0.0;
    Some(action)
}

/// `Stretch` or `Shift` (`ctl`, on slot `row`): a knob over a slot field. While a finger holds it, only the knob and
/// its text follow: the value waits in [`DrumsState::settings`]. When it lifts, or at once for a change with no finger
/// on it (a key, `Reset`), the slot takes it, but only when its step changes:
/// - `Stretch`: the `STR1` ratio 2^(2v − 1) ([`stretch_ratio`]), mode 1 exactly when the ratio is not 1: a re-import.
/// - `Shift`: the beat offset k/128 (`MAIN`@1037, k = [`shift_step`]) with v as its control value (@1045).
fn held_knob(
    ui: &mut Ui,
    cx: &UiCtx,
    c: &Control,
    ctl: Ctl,
    row: usize,
    slot: &mut SamplerSlot,
    state: &mut DrumsState,
) -> Option<DrumsAction> {
    let stretch = ctl == Ctl::Stretch;
    let (key, text) = ((row, ctl), if stretch { stretch_text } else { shift_text });
    let file = &mut slot.file;
    let held = state.settings.remove(&key);
    let mut v = held.unwrap_or(if stretch {
        stretch_value(file.stretch_ratio)
    } else {
        file.beat_offset_control
    });
    let response = match state.gear {
        true => widgets::knob(ui, cx, &shown_below(*c), &mut v, text),
        false => widgets::strip_knob(ui, cx, c, &mut v, 1.0, text),
    };
    if held.is_none() && !response.changed() {
        return None;
    }
    if response.is_pointer_button_down_on() {
        state.settings.insert(key, v);
        return None;
    }
    if stretch {
        let ratio = stretch_ratio(v);
        if ratio == file.stretch_ratio {
            return None;
        }
        (file.stretch_ratio, file.stretch_mode) = (ratio, u8::from(ratio != 1.0));
        return Some(DrumsAction::Stretch(row));
    }
    let k = f64::from(shift_step(v));
    if k == file.beat_offset * 128.0 {
        return None;
    }
    (file.beat_offset, file.beat_offset_control) = (k / 128.0, v);
    Some(DrumsAction::Shift(row))
}

/// The song's send channels as the `AUX` menu lists them: (channel id, name), in song order.
pub fn send_channels(song: &Song) -> Vec<(i32, String)> {
    (song.channels.iter())
        .filter(|c| c.kind == ChannelKind::EffectTrack)
        .map(|c| (c.id, c.name.clone()))
        .collect()
}

/// `Create FX Channel` from slot `slot` of channel `channel`'s kit ([`DrumsAction::CreateFxChannel`]): a new send
/// channel at the end of `song`, which the slot targets. Returns its index; `None` for no such slot, or once the
/// channel ids are used up.
pub fn create_pad_send(song: &mut Song, channel: usize, slot: usize) -> Option<usize> {
    let kit = song.channels.get(channel)?.drum_kit.as_ref()?;
    kit.slots.get(slot)?;
    let new = song.insert_channel(song.channels.len(), ChannelKind::EffectTrack)?;
    let id = song.channels[new].id;
    let kit = song.channels[channel].drum_kit.as_mut()?;
    kit.slots[slot].file.send_target = id;
    Some(new)
}

/// What the `AUX` menu picks: a target id (−1 `Default`), or `Create FX Channel`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum AuxPick {
    Target(i32),
    Create,
}

/// The pad Send menu for a pad targeting `target`: `Default` (−1, through the drum channel), each send channel of
/// `sends` by name (its id), then `Create FX Channel`; the current target highlighted. Master and regular
/// channels are not offered.
fn aux_menu(target: i32, sends: &[(i32, String)]) -> Vec<PopupItem<AuxPick>> {
    let targets = std::iter::once((-1, "Default".to_owned())).chain(sends.iter().cloned());
    let mut items: Vec<_> = targets
        .enumerate()
        .map(|(row, (id, name))| PopupItem {
            current: id == target,
            ..PopupItem::new(AuxPick::Target(id), 0, row, name)
        })
        .collect();
    items.push(PopupItem::new(
        AuxPick::Create,
        0,
        items.len(),
        "Create FX Channel",
    ));
    items
}

/// The `AUX` popup of slot `row`, centred on `at`. A picked target is written to the slot; `Create FX Channel` is left
/// to the host. Returns that, and whether the popup closes.
fn aux_pick(
    ui: &Ui,
    cx: &UiCtx,
    id: Id,
    at: Pos2,
    slot: &mut SamplerSlot,
    sends: &[(i32, String)],
    row: usize,
) -> (Option<DrumsAction>, bool) {
    let items = aux_menu(slot.file.send_target, sends);
    let ctx = ui.ctx();
    let result = popup::show(ctx, id, at, ctx.content_rect(), &items, cx);
    let picked = match result.selected {
        Some(AuxPick::Create) => Some(DrumsAction::CreateFxChannel(row)),
        Some(AuxPick::Target(id)) if id != slot.file.send_target => {
            slot.file.send_target = id;
            Some(DrumsAction::SendTarget(row))
        }
        _ => None,
    };
    (picked, result.close)
}

/// The `Cut...` popup centred on `at`. No item is current: the menu is never synced from the slot (the row header's
/// badge shows the group). Returns whether a new group was picked, and whether the popup closes.
fn cut_menu(ui: &Ui, cx: &UiCtx, id: Id, at: Pos2, slot: &mut SamplerSlot) -> (bool, bool) {
    let current = usize::from(slot.cut_group);
    let items: Vec<_> = (CUT_ITEMS.iter().enumerate())
        .map(|(i, &label)| PopupItem::new(i, 0, i, label))
        .collect();
    let ctx = ui.ctx();
    let result = popup::show(ctx, id, at, ctx.content_rect(), &items, cx);
    let picked = match result.selected {
        Some(i) if i != current => {
            slot.cut_group = i as u8;
            true
        }
        _ => false,
    };
    (picked, result.close)
}
