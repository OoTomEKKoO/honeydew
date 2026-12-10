//! The playlist's header column, the mini mixer when expanded: one header row per track row, drawn in theme roles. A
//! primary row is `moduleFill`, a sub-track row `controlFill`, each followed by the 1 px `background` gap; the current
//! channel's rows are drawn last.
//!
//! - **Icon cell** (primary and master rows): the left 2 U at full row height. Only the current channel's is filled
//!   with the channel colour (its fill grows with the header's press), its icon in `moduleFill`; every other icon is
//!   in the channel colour on the row. While the column is not fully expanded the cell's right edge holds two vertical
//!   level meters, and a channel whose sub-tracks are hidden shows a down triangle at its bottom.
//! - **Expanded** (c = 1 exactly, no fade): a horizontal stack over the row: header (flex) | mute 1.5 U | `Solo` 1.5 U
//!   | pan 2.75 U | level 6 U + a 0.25 U right margin. The master has no mute or `Solo`: `Unsolo All` takes their 3 U
//!   (1.25 U tall at most, centred), so its pan and level line up with the others'. A sub-track row is header (flex) |
//!   slider 8.75 U + 0.25 U. Behind the stack the row's name (8 pt, right and top, channel colour, middle-truncated
//!   keeping 5 characters).
//! - **Collapsed** (a collapsed track's thin row, #83, at c = 1): the name, vertically centred. A primary row keeps its
//!   mute and `Solo` in their places, mini (#100), the mute a flat pill; the name starts past them.
//! - **Bindings** (the mixer strip's): level param 0 (reset 0.85312), pan 1 (reset 0.5), mute 2 (the inverted pill: dot
//!   up in the channel colour while audible), `Solo` 3 (two-state tap, then smart solo: [`mixer::smart_solo`]);
//!   `Unsolo All` is [`mixer::unsolo_all`]; the sliders take the drag law of
//!   [`widgets::h_slider`]. A sub-track's slider shows only on an automation lane of a module param (instance ≠ 0), in
//!   `menuFill`, bound to that param with its reset value.
//!
//! The armed-record dot keeps its place and takes the icon's ink (the channel colour, `moduleFill` on the current
//! cell); the sub-tracks triangle and the current sub-track's triangle show collapsed too (they are neither controls
//! nor labels); the expanded meters are two thin vertical bars at the level knob's right edge (as the collapsed cell's, the left peak first).

use eframe::egui::{Align2, Color32, Id, Rect, Shape, Stroke, Ui, UiBuilder, pos2, vec2};
use honeydew_audio::device::ModuleMeter;

use crate::icons::{draw_icon, icon_edge};
use crate::metrics::{FontSize, Metrics};
use crate::midi::links;
use crate::params::CHANNEL_PARAMS;
use crate::song::{AutomationTarget, ChannelKind, LaneKind, Song};
use crate::theme::channel_color;
use crate::ui::UiCtx;
use crate::ui::ctrl_menu::Touch;
use crate::ui::layout::{Node, NodeId, Size, layout};
use crate::ui::main_screen::{TrackRow, armed_dot};
use crate::ui::mixer;
use crate::ui::widgets::{self, Button, Control, ParamMenu, Pill, toggle_on};

/// The leaves of a row. The strip controls' ids are their channel param indices.
pub const LEVEL: NodeId = 0;
pub const PAN: NodeId = 1;
pub const MUTE: NodeId = 2;
pub const SOLO: NodeId = 3;
/// The header: the icon cell and the header's touch area.
pub const HEADER: NodeId = 4;
/// A sub-track row's automation slider.
pub const SLIDER: NodeId = 5;
/// The master row's `Unsolo All`.
pub const UNSOLO: NodeId = 6;
/// A primary row's scrubber: the module and parameter whose automation shows, dragged up and down to change it.
pub const SCRUB: NodeId = 7;

// Sizes in U.
/// The icon cell's width, which is also the collapsed column's.
pub const CELL_W: f32 = 2.0;
/// The line for the name at the top of an open column's coloured cell, and its inset from the cell's sides (U).
const NAME_BAND: f32 = 0.65;
const NAME_INSET: f32 = 0.1;
const MUTE_W: f32 = 1.5;
/// The right column of a primary row (pan over the scrubber; on the master pan over `Unsolo All`), in U.
const RIGHT_W: f32 = 3.0;
/// Pan and level are knobs (Tag 4), as wide as the row is tall (2 U at least, 3 U at most): the expanded column is
/// [`expanded_u`] wide, 9.25 U for the default rows instead of the sliders' 13.5 U.
const KNOB_W: [f32; 2] = [1.5, 2.25];
/// How much of an expanded row's height a knob's dial gives up (U): the dials were far too big (feedback on package 8), and
/// they stand at the row's middle (feedback on package 9).
const LABEL_BAND: f32 = 0.85;
const SUB_SLIDER_W: f32 = 4.0;
/// The expanded column's fixed parts: the header's cell, mute, `Solo` and the level's right margin, in U.
const FIXED_U: f32 = CELL_W + MUTE_W + RIGHT_W + END_MARGIN;

/// The width of a pan or level knob in a row `row_u` U tall: as tall as the row below the name band, within [`KNOB_W`].
pub fn knob_w(row_u: f32) -> f32 {
    (row_u - LABEL_BAND).clamp(KNOB_W[0], KNOB_W[1])
}

/// The expanded header column's width in U for rows `row_u` U tall: the fixed parts and two knobs.
pub fn expanded_u(row_u: f32) -> f32 {
    // The level knob is the biggest control: it takes what the stack leaves, which grows with the row.
    FIXED_U + knob_w(row_u) + 0.75
}
/// `Unsolo All`'s height at most.
const UNSOLO_H: f32 = 1.25;
/// The level slider's (and the sub-track slider's) right margin.
const END_MARGIN: f32 = 0.25;
/// The name label's inset from the row's left and right edges (and t from its top and bottom).
const LABEL_INSET: f32 = 0.5;
/// The current sub-track's triangle: its height's half and its depth.
const CURRENT_TRIANGLE: f32 = 0.4;
/// The disc behind the mute pill and the `Solo` text: its radius as a share of min(w, h), and its growth when pressed.
const DISC_SHARE: f32 = 0.4;
const PRESSED_GROWTH: f32 = 1.05;

/// What a header row is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RowKind {
    /// A channel's first track.
    Primary,
    /// The master's first track: no mute or `Solo`.
    Master,
    /// Any later track of a channel.
    Sub,
}

impl RowKind {
    pub fn of(song: &Song, row: &TrackRow) -> Self {
        match (row.lane, song.channels[row.channel].kind) {
            (0, ChannelKind::Master) => Self::Master,
            (0, _) => Self::Primary,
            _ => Self::Sub,
        }
    }
}

/// The parts of a header row in `row` (points; its width the column's, its height the row's less the 1 px gap):
/// [`HEADER`] alone unless `expanded` (c = 1), then the expanded stack. Solved in device pixels by the stack rules and
/// returned in points.
pub fn parts(kind: RowKind, row: Rect, expanded: bool, m: &Metrics) -> Vec<(NodeId, Rect)> {
    let fixed = |id, w| Node::leaf(id).w(Size::U(w)).visible(expanded);
    // The header's own part: its cell while expanded, the whole row otherwise.
    let header = |w: f32| match expanded {
        true => Node::leaf(HEADER).w(Size::U(w)),
        false => Node::leaf(HEADER),
    };
    // The right column's scrubber is a little over a U tall on a short row, 1.5 U on a tall one.
    let scrub_h = (row.height() / m.u(1.0) * 0.4).clamp(0.9, 1.5);
    let tree = match kind {
        RowKind::Sub => Node::hstack([
            Node::leaf(HEADER),
            fixed(SLIDER, SUB_SLIDER_W).mr(END_MARGIN),
        ]),
        // Icon cell | mute over `Solo` | level (what is left, the biggest) | pan over the scrubber.
        RowKind::Primary => Node::hstack([
            header(CELL_W),
            Node::vstack([
                Node::leaf(MUTE).visible(expanded),
                Node::leaf(SOLO).visible(expanded),
            ])
            .w(Size::U(MUTE_W))
            .visible(expanded),
            Node::leaf(LEVEL).visible(expanded),
            Node::vstack([
                Node::leaf(PAN).visible(expanded),
                Node::leaf(SCRUB)
                    .h(Size::U(scrub_h))
                    .visible(expanded)
                    .mb(0.1),
            ])
            .w(Size::U(RIGHT_W))
            .mr(END_MARGIN)
            .visible(expanded),
        ]),
        // The master has no mute, `Solo` or scrubber: `Unsolo All` stands where the scrubber does.
        RowKind::Master => Node::hstack([
            header(CELL_W + MUTE_W),
            Node::leaf(LEVEL).visible(expanded),
            Node::vstack([
                Node::leaf(PAN).visible(expanded),
                Node::leaf(UNSOLO)
                    .h(Size::U(scrub_h))
                    .visible(expanded)
                    .mb(0.1),
            ])
            .w(Size::U(RIGHT_W))
            .mr(END_MARGIN)
            .visible(expanded),
        ]),
    };
    let ppp = m.ppp();
    (layout(&tree, row * ppp, m.u_px()).into_iter())
        .map(|(id, r)| (id, r / ppp))
        .collect()
}

/// The header's touch area in `row` ([`parts`]): the whole row while collapsed or animating; at c = 1 the header's own
/// part (1.5 U on a primary row and the master's, 4.5 U on a sub-track's).
pub fn header_rect(kind: RowKind, row: Rect, expanded: bool, m: &Metrics) -> Rect {
    (parts(kind, row, expanded, m).into_iter())
        .find(|p| p.0 == HEADER)
        .map_or(row, |p| p.1)
}

/// A level meter's value for peak `p`: clamp(((20·log10 p + 60)/66)^1.6667, 0, 1), and 0 at or below 0.001.
pub fn meter(p: f32) -> f32 {
    if p.is_nan() || p <= 0.001 {
        return 0.0;
    }
    ((20.0 * p.log10() + 60.0) / 66.0)
        .max(0.0)
        .powf(1.6667)
        .min(1.0)
}

/// The column's state for one frame.
#[derive(Clone, Copy, Debug)]
pub struct Column<'a> {
    /// The column's left edge and width (1.5 U + 12c U), in points.
    pub left: f32,
    pub width: f32,
    /// c = 1: the controls and labels show.
    pub expanded: bool,
    /// The current track, (channel, lane): its channel's cell is filled and its rows drawn last.
    pub current: (usize, usize),
    /// The current cell's vertical scale, from the header's press feedback (1 at rest).
    pub press: f32,
    /// Multitrack recording is on: an armed Audio Record channel shows its dot.
    pub multitrack: bool,
    /// This frame's meters (the channel strip's are instance 0), if the audio runs.
    pub meters: Option<&'a [ModuleMeter]>,
    /// Each channel's active automation target (what its scrubber shows), by channel index.
    pub active: &'a [Option<AutomationTarget>],
}

/// What the column's controls did this frame.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Output {
    /// The params the user changed, already written to the song: (channel, target, value). The host sends each as
    /// `SetParam`, a param edit.
    pub changes: Vec<(usize, AutomationTarget, f32)>,
    /// A bound control's press or parameter-menu pick, for the app's recent control.
    pub touch: Option<(usize, Touch)>,
    /// A scrubber dragged to another target: (channel, target).
    pub scrub: Option<(usize, AutomationTarget)>,
    /// A scrubber tapped (shows or hides its automation over the clips) or held (opens the channel's lanes).
    pub scrub_tap: Option<usize>,
    pub scrub_hold: Option<usize>,
}

/// Draws the header rows `rows` (each with its top edge; `row_h` points each, the last pixel the gap) of `col`,
/// clipped to `clip`, and runs their controls on `song`'s params.
pub fn show(
    ui: &mut Ui,
    cx: &UiCtx,
    song: &mut Song,
    rows: &[(TrackRow, f32)],
    row_h: f32,
    col: &Column,
    clip: Rect,
) -> Output {
    let (m, c) = (cx.m, &cx.theme.colors);
    let mut ui = ui.new_child(UiBuilder::new().max_rect(clip));
    ui.set_clip_rect(clip.intersect(ui.clip_rect()));
    let mut out = Output::default();
    let soloed = mixer::any_soloed(song);
    let mut unsolo = false;
    let current = col.current.0;
    // The current channel's rows last, on top of the others.
    let order = (rows.iter().filter(|r| r.0.channel != current))
        .chain(rows.iter().filter(|r| r.0.channel == current));
    for &(row, top) in order {
        let rect = Rect::from_x_y_ranges(
            col.left..=col.left + col.width,
            top..=top + row_h * row.rows() - 1.0 / m.ppp(),
        );
        let kind = RowKind::of(song, &row);
        let ink = channel_color(song.channels[row.channel].hue, cx.theme).to_color32();
        let painter = ui.painter().clone();
        let fill = match kind {
            RowKind::Sub => c.control_fill,
            _ => c.module_fill,
        };
        // Flat in both states: the rounded closed cell did not look good (Tag 4, feedback on package 8).
        let round = 0.0;
        painter.rect_filled(rect, round, fill.to_color32());
        let is_current = row.channel == current;
        let peaks = meter_peaks(col.meters, row.channel);
        if kind == RowKind::Sub {
            if (row.channel, row.lane) == col.current {
                let (x, y, d) = (rect.left(), rect.center().y, m.u(CURRENT_TRIANGLE));
                let points = vec![pos2(x, y - d), pos2(x + d, y), pos2(x, y + d)];
                let menu_fill = c.menu_fill.to_color32();
                painter.add(Shape::convex_polygon(points, menu_fill, Stroke::NONE));
            }
        } else {
            let cell = rect.with_max_x(rect.left() + m.u(CELL_W));
            let icon_ink = if is_current {
                let grown = vec2(cell.width(), cell.height() * col.press);
                painter.rect_filled(Rect::from_center_size(cell.center(), grown), round, ink);
                c.module_fill.to_color32()
            } else {
                ink
            };
            // Smaller on a collapsed track's thin row (#83), and smaller still in the closed column (Tag 4: the symbols say
            // little); the whole cell is the icon's room again.
            // Once the column is open, the name takes a line at the top of the coloured cell and the icon the room below it (Tag 4,
            // package 11 feedback: the coloured part stays small).
            let open = col.expanded && !row.collapsed;
            let room = if open {
                cell.with_min_y(cell.top() + m.u(NAME_BAND))
            } else {
                cell
            };
            let scale = (room.height() / icon_edge(1.0, m)).min(ICON_SCALE);
            draw_icon(&painter, room, row.icon, icon_ink, scale, m);
            if open {
                let ch = &song.channels[row.channel];
                let line = cell
                    .with_max_y(cell.top() + m.u(NAME_BAND))
                    .shrink2(vec2(m.u(NAME_INSET), 0.0));
                let font = m.font_id(FontSize::Pt8);
                let name = display_name(&ch.name, ch.kind);
                widgets::truncated(
                    &painter,
                    line,
                    Align2::CENTER_CENTER,
                    name,
                    font,
                    icon_ink,
                    5,
                );
            }
            if col.multitrack && row.armed {
                let (center, radius) = armed_dot(cell, m);
                painter.circle_filled(center, radius, icon_ink);
            }
            let ch = &song.channels[row.channel];
            if ch.lanes.len() > 1 && ch.zipped {
                painter.add(subtracks_triangle(cell, icon_ink, m));
            }
            if !col.expanded {
                for bar in collapsed_meters(cell, peaks, m) {
                    painter.rect_filled(bar, 0.0, icon_ink);
                }
            }
        }
        if !col.expanded {
            continue;
        }
        let ch = &song.channels[row.channel];
        let name = match kind {
            RowKind::Sub => ch.lanes[row.lane].label.as_str(),
            _ => display_name(&ch.name, ch.kind),
        };
        let mut label = rect.shrink2(vec2(m.u(LABEL_INSET), m.t()));
        let font = m.font_id(FontSize::Pt8);
        let placed = parts(kind, rect, true, m);
        if row.collapsed {
            // A collapsed track's thin row keeps mute and `Solo` side by side after the icon cell (they do not stack: no room).
            let mini: Vec<_> = if kind == RowKind::Primary {
                let at = |x: f32| {
                    Rect::from_x_y_ranges(
                        rect.left() + m.u(x)..=rect.left() + m.u(x + MUTE_W),
                        rect.y_range(),
                    )
                };
                vec![(MUTE, at(CELL_W)), (SOLO, at(CELL_W + MUTE_W))]
            } else {
                Vec::new()
            };
            if let Some(&(_, solo)) = mini.last() {
                label.min.x = solo.right() + m.u(LABEL_INSET);
            }
            widgets::truncated(&painter, label, Align2::RIGHT_CENTER, name, font, ink, 5);
            strip(&mut ui, cx, song, row, &mini, ink, peaks, &mut out);
            continue;
        }
        // A sub-track's name stands at the left of its row, in the app's text colour, up to its slider; a primary row's is in
        // its coloured cell (above).
        if kind == RowKind::Sub {
            label.min.x = rect.left() + m.u(CURRENT_TRIANGLE) + m.u(LABEL_INSET);
            if let Some(x) = placed.iter().find(|p| p.0 == SLIDER).map(|p| p.1.left()) {
                label.max.x = (x - m.u(LABEL_INSET)).max(label.min.x);
            }
            widgets::truncated(
                &painter,
                label,
                Align2::LEFT_TOP,
                name,
                font,
                c.text.to_color32(),
                5,
            );
        }
        if kind == RowKind::Sub {
            sub_slider(&mut ui, cx, song, row, &placed, ink, &mut out);
        } else {
            strip(&mut ui, cx, song, row, &placed, ink, peaks, &mut out);
            if kind == RowKind::Primary {
                let active = col.active.get(row.channel).copied().flatten();
                let list_x = col.left + col.width;
                scrubber(
                    &mut ui, cx, song, row, &placed, ink, active, list_x, &mut out,
                );
            }
        }
        if let Some(&(_, r)) = placed.iter().find(|p| p.0 == UNSOLO) {
            let r =
                Rect::from_center_size(r.center(), vec2(r.width(), r.height().min(m.u(UNSOLO_H))));
            let id = control_id(row.channel, UNSOLO);
            unsolo |= mixer::unsolo_button(&mut ui, cx, id, r, soloed);
        }
    }
    let solo = |t: &AutomationTarget| t.instance_id == 0 && t.param == 3;
    let solo_taps: Vec<usize> = (out.changes.iter())
        .filter(|c| solo(&c.1))
        .map(|c| c.0)
        .collect();
    let target = AutomationTarget {
        instance_id: 0,
        param: 3,
    };
    for x in solo_taps {
        let more = mixer::smart_solo(song, x).into_iter();
        out.changes.extend(more.map(|(c, v)| (c, target, v)));
    }
    if unsolo {
        let cleared = mixer::unsolo_all(song).into_iter();
        out.changes.extend(cleared.map(|c| (c, target, 0.0)));
    }
    out
}

/// The row's name at c = 1: the channel's name, or its kind's default (`MASTER`, `AUX` for a send, else `CHANNEL`).
fn display_name(name: &str, kind: ChannelKind) -> &str {
    match (name, kind) {
        ("", ChannelKind::Master) => "MASTER",
        ("", ChannelKind::EffectTrack) => "AUX",
        ("", _) => "CHANNEL",
        (name, _) => name,
    }
}

/// The channel strip's (instance 0) left and right peaks this frame: none without meters.
pub(crate) fn meter_peaks(meters: Option<&[ModuleMeter]>, channel: usize) -> [f32; 2] {
    let found = (meters.into_iter().flatten())
        .find(|mm| mm.key.channel == channel && mm.key.instance_id == 0);
    found.map_or([0.0; 2], |mm| [mm.value.peak_left, mm.value.peak_right])
}

/// The collapsed meters of `cell`: [`vertical_meters`] from top + 8t to bottom − 8t.
fn collapsed_meters(cell: Rect, peaks: [f32; 2], m: &Metrics) -> Vec<Rect> {
    let t = m.t();
    vertical_meters(cell.shrink2(vec2(0.0, 8.0 * t)), peaks, t)
}

/// Two meter bars t wide at `span`'s right edge (x = right − 3t and right − 2t, the left peak first), each filled from
/// its bottom up its height by its meter value. Empty bars are left out.
pub(crate) fn vertical_meters(span: Rect, peaks: [f32; 2], t: f32) -> Vec<Rect> {
    let (top, bottom) = (span.top(), span.bottom());
    (peaks.into_iter().enumerate())
        .filter(|&(_, p)| meter(p) > 0.0)
        .map(|(i, p)| {
            let x = span.right() - (3.0 - i as f32) * t;
            let y = bottom - (bottom - top).max(0.0) * meter(p);
            Rect::from_x_y_ranges(x..=x + t, y..=bottom)
        })
        .collect()
}

/// The icon's largest scale in the closed column (the symbols say little, Tag 4).
const ICON_SCALE: f32 = 0.72;

/// The down triangle in `cell` while the channel's sub-tracks are hidden: base from (cx − 2t, bottom − 4t) to
/// (cx + 2t, bottom − 4t), apex at (cx, bottom − 2t).
fn subtracks_triangle(cell: Rect, color: Color32, m: &Metrics) -> Shape {
    let (x, b, t) = (cell.center().x, cell.bottom(), m.t());
    let points = vec![
        pos2(x - 2.0 * t, b - 4.0 * t),
        pos2(x + 2.0 * t, b - 4.0 * t),
        pos2(x, b - 2.0 * t),
    ];
    Shape::convex_polygon(points, color, Stroke::NONE)
}

/// The part of a knob's row part `r` that holds its dial: as tall as the row less the name band (the size the owner found
/// right), centred at the row's middle.
fn dial_room(r: Rect, m: &Metrics) -> Rect {
    let band = m.u(LABEL_BAND).min(r.height() * 0.5);
    Rect::from_center_size(r.center(), vec2(r.width(), r.height() - band))
}

/// The primary button is down on a press that began in `rect`.
fn held(ui: &Ui, rect: Rect) -> bool {
    ui.input(|i| {
        let p = &i.pointer;
        p.primary_down() && p.press_origin().is_some_and(|o| rect.contains(o))
    })
}

/// The id of `channel`'s control `leaf`.
fn control_id(channel: usize, leaf: NodeId) -> Id {
    Id::new("mini_mixer").with((channel, leaf))
}

/// Mute, `Solo`, pan, level and the level meters of a primary or master row, bound to its channel's strip params; a
/// collapsed row's mute is the flat pill.
#[allow(clippy::too_many_arguments)]
fn strip(
    ui: &mut Ui,
    cx: &UiCtx,
    song: &mut Song,
    row: TrackRow,
    placed: &[(NodeId, Rect)],
    ink: Color32,
    peaks: [f32; 2],
    out: &mut Output,
) {
    let (m, c) = (cx.m, &cx.theme.colors);
    let channel = row.channel;
    let ch = &mut song.channels[channel];
    let linked = links::links(&ch.file.cc_links);
    let params = &mut ch.params.0;
    for &(leaf, r) in placed.iter().filter(|p| p.0 <= SOLO) {
        let id = control_id(channel, leaf);
        let menu = ParamMenu::bound(links::has(&linked, 0, leaf as i32));
        let control = |default| Control {
            menu,
            ..Control::new(id, r, "", ink, default)
        };
        let none = |_| String::new();
        let grow = if held(ui, r) { PRESSED_GROWTH } else { 1.0 };
        // The knobs' captions in the value fields' grey capitals (as the Wavetable card's OCT, SEM ...), over the dial.
        if (leaf == PAN || leaf == LEVEL) && !row.collapsed && r.height() > m.u(1.9) {
            let caption = if leaf == PAN { "PAN" } else { "VOL" };
            let band = r.with_max_y(r.top() + m.u(LABEL_BAND));
            let ink = c.text.to_color32().gamma_multiply(0.75);
            ui.painter().text(
                band.center_bottom(),
                Align2::CENTER_BOTTOM,
                caption,
                m.font_id(FontSize::Pt8),
                ink,
            );
        }
        let changed = match leaf {
            MUTE => {
                // An invisible `moduleFill` disc behind the pill, which shows only pressed (× 1.15, radius × 1.05).
                let disc = DISC_SHARE * r.width().min(r.height()) * grow;
                let fill = c.module_fill.to_color32();
                let fill = if grow > 1.0 {
                    widgets::pressed(fill)
                } else {
                    fill
                };
                ui.painter().circle_filled(r.center(), disc, fill);
                let inverted = Pill {
                    inverted: true,
                    flat: row.collapsed,
                    ..Pill::default()
                };
                widgets::pill_toggle(ui, cx, &control(0.0), inverted, &mut params[2], none)
                    .changed()
            }
            SOLO => {
                let on = toggle_on(params[3]);
                let b = Button {
                    font: FontSize::Pt8,
                    shape: 2.0 * DISC_SHARE * grow,
                    fill_off: c.module_fill.to_color32(),
                    text_on: c.module_fill.to_color32(),
                    menu,
                    ..Button::new(id, r, "Solo", true, c)
                };
                let clicked = widgets::button(ui, cx, &b, on).clicked();
                if clicked {
                    params[3] = if on { 0.0 } else { 1.0 };
                }
                clicked
            }
            // Honeydew change (#171): their value texts, for the drag bubble.
            PAN => {
                let pan = |v| CHANNEL_PARAMS[1].display_text(v);
                let control = Control {
                    rect: dial_room(r, m),
                    ..control(0.5)
                };
                widgets::knob(ui, cx, &control, &mut params[1], pan).changed()
            }
            _ => {
                // The level meters stand at the knob's right edge, thin, the left peak left of the right one.
                let room = dial_room(r, m);
                for bar in vertical_meters(room.shrink2(vec2(0.0, m.u(0.2))), peaks, m.t()) {
                    ui.painter().rect_filled(bar, 0.0, ink);
                }
                let level = |v| CHANNEL_PARAMS[0].display_text(v);
                let control = Control {
                    rect: room,
                    ..control(widgets::UNITY)
                };
                widgets::knob(ui, cx, &control, &mut params[0], level).changed()
            }
        };
        let target = AutomationTarget {
            instance_id: 0,
            param: leaf as i32,
        };
        if changed {
            out.changes.push((channel, target, params[leaf as usize]));
        }
        if let Some(touch) = Touch::new(target, widgets::signal(ui, id)) {
            out.touch = Some((channel, touch));
        }
    }
}

/// The targets a channel's scrubber can pick, in rack order: (module title, target, parameter name).
fn scrub_items(ch: &crate::song::Channel) -> Vec<(String, AutomationTarget, String)> {
    let mut items = Vec::new();
    for module in crate::ui::targets::target_modules(ch) {
        for (target, name) in module.params {
            items.push((module.title.clone(), target, name));
        }
    }
    items
}

/// `text` cut to about `max` characters: first its vowels go (from the end, never the first letter), then the rest is cut.
pub(crate) fn abbreviate(text: &str, max: usize) -> String {
    let mut chars: Vec<char> = text.chars().collect();
    let mut i = chars.len();
    while chars.len() > max && i > 1 {
        i -= 1;
        if "aeiouAEIOU".contains(chars[i]) {
            chars.remove(i);
        }
    }
    if chars.len() > max {
        chars.truncate(max.saturating_sub(1));
        chars.push('…');
    }
    chars.into_iter().collect()
}

/// The scrubber: a slim field (the Wavetable value fields' look) with the active target's module over its parameter in
/// grey, abbreviated to fit. A tap shows or hides the automation over the clips, a hold opens the channel's lanes, a
/// vertical drag runs through the channel's parameters (a floating list shows where) and changes only which one is active.
#[allow(clippy::too_many_arguments)]
fn scrubber(
    ui: &mut Ui,
    cx: &UiCtx,
    song: &Song,
    row: TrackRow,
    placed: &[(NodeId, Rect)],
    ink: Color32,
    active: Option<AutomationTarget>,
    list_x: f32,
    out: &mut Output,
) {
    let (m, c) = (cx.m, &cx.theme.colors);
    let Some(&(_, r)) = placed.iter().find(|p| p.0 == SCRUB) else {
        return;
    };
    let items = scrub_items(&song.channels[row.channel]);
    let id = Id::new("mini_mixer_scrub").with(row.channel);
    let resp = ui.interact(r, id, eframe::egui::Sense::click_and_drag());
    let index = active.and_then(|t| items.iter().position(|i| i.1 == t));
    // The drag: where it began, then a step per 1.1 U of travel (up = on to the next).
    let start_key = id.with("start");
    if resp.drag_started() {
        let at = index.unwrap_or(0) as i64;
        ui.data_mut(|d| d.insert_temp(start_key, at));
    }
    let mut shown = index;
    if resp.dragged()
        && !items.is_empty()
        && let (Some(start), Some(now), Some(origin)) = (
            ui.data(|d| d.get_temp::<i64>(start_key)),
            ui.input(|i| i.pointer.interact_pos()),
            ui.input(|i| i.pointer.press_origin()),
        )
    {
        let steps = ((origin.y - now.y) / m.u(1.1)).round() as i64;
        let to = (start + steps).clamp(0, items.len() as i64 - 1) as usize;
        shown = Some(to);
        if index != Some(to) {
            out.scrub = Some((row.channel, items[to].1));
        }
    } else if resp.clicked() {
        out.scrub_tap = Some(row.channel);
    }
    // A hold (no drag) for half a second opens the lanes, once per press.
    let hold_key = id.with("hold");
    let down = resp.is_pointer_button_down_on() && !resp.dragged();
    let fired = ui.data(|d| d.get_temp::<bool>(hold_key)).unwrap_or(false);
    if down {
        let since = ui.input(|i| i.time - i.pointer.press_start_time().unwrap_or(i.time));
        if since > 0.5 && !fired {
            out.scrub_hold = Some(row.channel);
            ui.data_mut(|d| d.insert_temp(hold_key, true));
        }
    } else if fired && !resp.is_pointer_button_down_on() {
        ui.data_mut(|d| d.insert_temp(hold_key, false));
    }
    // The field.
    let painter = ui.painter();
    painter.rect_filled(r, m.u(0.25), c.control_fill.to_color32());
    if resp.dragged() || resp.is_pointer_button_down_on() {
        let stroke = Stroke::new(m.t(), ink);
        painter.rect_stroke(r, m.u(0.25), stroke, eframe::egui::StrokeKind::Inside);
    }
    let muted = c.text.to_color32().gamma_multiply(0.6);
    let strong = c.text.to_color32().gamma_multiply(0.85);
    let (module, param) = match shown.and_then(|i| items.get(i)) {
        Some(item) => (item.0.as_str(), item.2.as_str()),
        None => ("AUTOMATION", "—"),
    };
    let font = m.font_id(FontSize::Pt8);
    // Characters that fit: the field's width over about 0.55 of the font's size.
    let fit = ((r.width() - m.u(0.4)) / (font.size * 0.55))
        .floor()
        .max(3.0) as usize;
    let x = r.left() + m.u(0.25);
    let (top, bottom) = (r.top() + r.height() * 0.3, r.top() + r.height() * 0.72);
    let module = abbreviate(&module.to_uppercase(), fit);
    painter.text(
        pos2(x, top),
        Align2::LEFT_CENTER,
        module,
        font.clone(),
        muted,
    );
    painter.text(
        pos2(x, bottom),
        Align2::LEFT_CENTER,
        abbreviate(param, fit),
        font,
        strong,
    );
    // The floating list while dragging: a rounded card over the timeline, the active item in the middle.
    if resp.dragged()
        && let Some(at) = shown
    {
        let layer = eframe::egui::LayerId::new(
            eframe::egui::Order::Tooltip,
            Id::new("mini_mixer_scrub_list"),
        );
        let p = ui.ctx().layer_painter(layer);
        let (row_h, w) = (m.u(1.3), m.u(7.0));
        let (lo, hi) = (at.saturating_sub(2), (at + 2).min(items.len() - 1));
        let card = Rect::from_min_size(
            pos2(
                list_x + m.u(0.3),
                r.center().y - (at - lo) as f32 * row_h - row_h / 2.0,
            ),
            vec2(w, (hi - lo + 1) as f32 * row_h),
        );
        p.rect_filled(card.expand(m.u(0.3)), m.u(0.6), c.menu_fill.to_color32());
        for (i, item) in items.iter().enumerate().take(hi + 1).skip(lo) {
            let line = Rect::from_min_size(
                pos2(card.left(), card.top() + (i - lo) as f32 * row_h),
                vec2(w, row_h),
            );
            if i == at {
                p.rect_filled(line, m.u(0.4), c.control_fill.to_color32());
            }
            let text = format!("{} · {}", item.0, item.2);
            let ink = if i == at {
                ink
            } else {
                c.text.to_color32().gamma_multiply(0.8)
            };
            p.text(
                pos2(line.left() + m.u(0.5), line.center().y),
                Align2::LEFT_CENTER,
                abbreviate(&text, 28),
                m.font_id(FontSize::Pt10),
                ink,
            );
        }
    }
}

/// A sub-track row's slider: only on an automation lane of a module param (instance ≠ 0), drawn with a `menuFill` track
/// and thumb rim, showing the param's live value and setting it, reset to the param's reset value.
fn sub_slider(
    ui: &mut Ui,
    cx: &UiCtx,
    song: &mut Song,
    row: TrackRow,
    placed: &[(NodeId, Rect)],
    ink: Color32,
    out: &mut Output,
) {
    let ch = &mut song.channels[row.channel];
    let lane = &ch.lanes[row.lane];
    let Some(target) = lane
        .target
        .filter(|t| lane.kind == LaneKind::Automation && t.instance_id != 0)
    else {
        return;
    };
    let Some(&(_, r)) = placed.iter().find(|p| p.0 == SLIDER) else {
        return;
    };
    let Some(spec) = crate::app::auto_record::spec(ch, target) else {
        return;
    };
    let linked = links::links(&ch.file.cc_links);
    let Some(value) = ch.param_mut(target) else {
        return;
    };
    let id = Id::new("mini_mixer").with((row.channel, row.lane, SLIDER));
    let control = Control {
        menu: ParamMenu::bound(links::has(&linked, target.instance_id, target.param)),
        ..Control::new(id, r, "", ink, spec.reset)
    };
    // The slider's track and thumb rim are `controlFill`: lend it `menuFill` in that role.
    // ponytail: a theme clone per drawn sub-track slider; a slider colour option if it ever shows in a profile.
    let mut theme = cx.theme.clone();
    theme.colors.control_fill = theme.colors.menu_fill;
    let menu_cx = UiCtx {
        theme: &theme,
        m: cx.m,
    };
    if widgets::h_slider(ui, &menu_cx, &control, value, |v| spec.display_text(v)).changed() {
        out.changes.push((row.channel, target, *value));
        if let Some(module) = ch.rack.get_mut(target.instance_id) {
            crate::panels::couple_param(module, target.param);
        }
    }
    if let Some(touch) = Touch::new(target, widgets::signal(ui, id)) {
        out.touch = Some((row.channel, touch));
    }
}

#[cfg(test)]
mod tests;
