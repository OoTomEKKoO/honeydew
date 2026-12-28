//! The playlist's track heads, one per track row: a head is a small channel strip of the studio gear.
//!
//! - **Open** (the column [`OPEN_W`] wide): the track's colour bar at the left edge; on the upper line its icon, its name
//!   and the PAN knob; on the lower one M, S and the level, whose slot has the running level in it. The master has
//!   `Unsolo All` where the others have M and S. A sub-track has its name over its automation slider (only on a lane of a
//!   module param, instance ≠ 0, with that param's reset value).
//! - **Closed** ([`CELL_W`]): the colour bar, the icon and the running level in two rows of small lights at the foot.
//! - Between the two the icon glides from its closed place to its open one while the rest fades in ([`Column::open`]).
//! - **A collapsed track's thin row** (#83), open: M, S (#100) and the name.
//! - The current track's head is lighter and lit by its colour bar; its icon grows with the header's press. The current
//!   sub-track has a triangle. A red dot over the level stays 2 s after a peak reached full scale.
//! - A muted track's icon and name are dim. A channel whose sub-tracks are hidden shows a down triangle under its icon, an
//!   armed one its dot, a group's header its fold arrow ([`fold_rect`]).
//! - **Bindings** (the mixer strip's): level param 0 (reset 0.85312), pan 1 (reset 0.5), mute 2, `Solo` 3 (then smart
//!   solo: [`mixer::smart_solo`]); `Unsolo All` is [`mixer::unsolo_all`].

use eframe::egui::{
    self, Align2, Color32, Id, Rect, Sense, Shape, Stroke, Ui, UiBuilder, pos2, vec2,
};
use honeydew_audio::device::ModuleMeter;

use crate::icons::{draw_icon, icon_edge};
use crate::metrics::Metrics;
use crate::midi::links;
use crate::params::CHANNEL_PARAMS;
use crate::song::{AutomationTarget, ChannelKind, LaneKind, Song};
use crate::theme::{Accent, channel_color};
use crate::ui::UiCtx;
use crate::ui::ctrl_menu::Touch;
use crate::ui::focus;
use crate::ui::layout::NodeId;
use crate::ui::main_screen::{GroupRole, TrackRow, armed_dot};
use crate::ui::mixer;
use crate::ui::widgets::{self, Control, ParamMenu, gear, toggle_on};

/// The leaves of a row. The strip controls' ids are their channel param indices.
pub const LEVEL: NodeId = 0;
pub const PAN: NodeId = 1;
pub const MUTE: NodeId = 2;
pub const SOLO: NodeId = 3;
/// A sub-track row's automation slider.
pub const SLIDER: NodeId = 5;
/// The master row's `Unsolo All`.
pub const UNSOLO: NodeId = 6;

// Sizes in U.
/// The icon cell's width, which is also the collapsed column's.
pub const CELL_W: f32 = 2.0;
/// The open column's width.
pub const OPEN_W: f32 = 5.2;
/// The track's colour bar at the head's left edge, and a group member's bracket before it.
const BAR_W: f32 = 0.2;
/// A track group's members' bracket bar width and its closing cap's width.
const BRACKET_W: f32 = 0.32;
/// The two lines of an open head are at most this tall together: on a taller row they stay together at its middle.
const LINES_H: f32 = 2.7;
/// The upper line's share of them.
const UPPER: f32 = 0.5;
/// Where the open head's parts start and end: the icon's middle, the name, M, S, the level.
const ICON_X: f32 = 0.78;
const NAME_X: f32 = 1.36;
const KEYS_X: f32 = 0.24;
const KEY_W: f32 = 0.92;
const LEVEL_X: f32 = 2.14;
const PAN_W: f32 = 1.3;
const END: f32 = 0.08;
/// A sub-track's name and slider start here.
const SUB_X: f32 = 0.6;
/// An automation lane's window, closed and open: its width and height.
const SIGN: [[f32; 2]; 2] = [[1.36, 0.82], [1.26, 0.76]];
/// How big the icon is, closed and open.
const ICON_SCALE: [f32; 2] = [0.72, 0.58];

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

/// The parts of an open head in `row` (points; its width the open column's, its height the row's less the 1 px gap): the
/// controls by their touch areas, which leave no gap between them. A `collapsed` track's thin row has only M and S.
pub fn parts(kind: RowKind, row: Rect, collapsed: bool, m: &Metrics) -> Vec<(NodeId, Rect)> {
    let x = |u: f32| row.left() + m.u(u);
    let (upper, lower) = lines(row, m);
    let end = row.right() - m.u(END);
    let at = |x0: f32, x1: f32, y: egui::Rangef| Rect::from_x_y_ranges(x0..=x1, y);
    let keys = |y| {
        [
            (MUTE, at(x(KEYS_X), x(KEYS_X + KEY_W), y)),
            (SOLO, at(x(KEYS_X + KEY_W), x(KEYS_X + 2.0 * KEY_W), y)),
        ]
    };
    let pan = (PAN, at(end - m.u(PAN_W), end, upper.y_range()));
    let level = (LEVEL, at(x(LEVEL_X), end, lower.y_range()));
    match (kind, collapsed) {
        (RowKind::Primary, true) => keys(row.y_range()).to_vec(),
        (_, true) => Vec::new(),
        (RowKind::Primary, false) => [&keys(lower.y_range())[..], &[pan, level]].concat(),
        (RowKind::Master, false) => {
            let unsolo = at(x(KEYS_X), x(KEYS_X + 2.0 * KEY_W), lower.y_range());
            vec![(UNSOLO, unsolo), pan, level]
        }
        (RowKind::Sub, false) => vec![(SLIDER, at(x(SUB_X), end, lower.y_range()))],
    }
}

/// The two lines of an open head in `row`.
fn lines(row: Rect, m: &Metrics) -> (Rect, Rect) {
    let h = row.height().min(m.u(LINES_H));
    let both = Rect::from_center_size(row.center(), vec2(row.width(), h));
    both.split_top_bottom_at_fraction(UPPER)
}

/// Where a group header's fold arrow is and takes its taps, in its head `row`: the closed cell's upper right corner, clear of the level at its foot,
/// `open` the end of the name's line.
pub fn fold_rect(row: Rect, open: bool, m: &Metrics) -> Rect {
    let d = m.u(FOLD_U);
    if open && row.width() > m.u(CELL_W) + d {
        let (upper, _) = lines(row, m);
        let right = row.right() - m.u(END + PAN_W);
        // Clear of the pan, and a little lower than the line, on the knob's own middle.
        let y = upper.translate(vec2(0.0, m.u(0.05))).y_range();
        return Rect::from_x_y_ranges(right - m.u(0.98)..=right - m.u(0.2), y);
    }
    let right = row.right().min(row.left() + m.u(CELL_W));
    Rect::from_min_max(
        pos2(right - d, row.top()),
        pos2(right, row.bottom().min(row.top() + d)),
    )
}

/// The fold arrow's tap area in the closed cell, square.
const FOLD_U: f32 = 1.1;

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
    /// The column's left edge and width, in points.
    pub left: f32,
    pub width: f32,
    /// How far it is open: 0 closed, 1 open.
    pub open: f32,
    /// The current track, (channel, lane): its channel's head is lit and its rows drawn last.
    pub current: (usize, usize),
    /// The current head's icon scale, from the header's press feedback (1 at rest).
    pub press: f32,
    /// Multitrack recording is on: an armed Audio Record channel shows its dot.
    pub multitrack: bool,
    /// This frame's meters (the channel strip's are instance 0), if the audio runs.
    pub meters: Option<&'a [ModuleMeter]>,
}

/// What the column's controls did this frame.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Output {
    /// The params the user changed, already written to the song: (channel, target, value). The host sends each as
    /// `SetParam`, a param edit.
    pub changes: Vec<(usize, AutomationTarget, f32)>,
    /// A bound control's press or parameter-menu pick, for the app's recent control.
    pub touch: Option<(usize, Touch)>,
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
    let m = cx.m;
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
        let is_current = match kind {
            RowKind::Sub => (row.channel, row.lane) == col.current,
            _ => row.channel == current,
        };
        let bar_x = rect.left()
            + match row.group {
                GroupRole::Member { .. } => m.u(BRACKET_W),
                _ => 0.0,
            };
        let bar = Rect::from_x_y_ranges(bar_x..=bar_x + m.u(BAR_W), rect.y_range());
        if kind == RowKind::Sub {
            // Sunk under its channel's plate, whose edge throws a shadow on it, and tied to it by the colour bar.
            let (top, bottom) = if is_current {
                (-0.06, 0.0)
            } else {
                (-0.2, -0.12)
            };
            let (top, bottom) = (gear::shade(cx, top), gear::shade(cx, bottom));
            gear::slab(&painter, rect, 0.0, top, bottom);
            let shadow = rect.with_max_y(rect.top() + m.u(0.09));
            painter.rect_filled(shadow, 0.0, Color32::from_black_alpha(60));
        } else {
            let (top, bottom) = if is_current {
                (0.18, 0.08)
            } else {
                (0.07, -0.02)
            };
            gear::slab(
                &painter,
                rect,
                0.0,
                gear::shade(cx, top),
                gear::shade(cx, bottom),
            );
        }
        if kind != RowKind::Sub {
            // A plate of the housing's metal: its grain, the light on its upper edge, the joint to the next one.
            gear::grain(&painter, rect);
            let x = egui::Rangef::new(bar_x, rect.right());
            gear::sheen(
                &painter,
                x,
                rect.top(),
                0.6 * m.t(),
                if is_current { 110 } else { 70 },
            );
            let foot = rect.with_min_y(rect.bottom() - 0.7 * m.t());
            painter.rect_filled(foot, 0.0, gear::shade(cx, -0.62));
        }
        // The track's label, a small coloured tag that hangs on the plate; a lane's is quieter.
        let own = if kind == RowKind::Sub { 0.55 } else { 1.0 };
        tag(
            &painter,
            cx,
            bar,
            gear::mix(gear::shade(cx, -0.1), ink, own),
        );
        // A track group (Tag 15): what its members' rows stand in beside its bus.
        let group_ink = channel_color(row.group_hue, cx.theme).to_color32();
        if let GroupRole::Member { last } = row.group {
            let tail = last
                && (rows.iter().filter(|r| r.0.channel == row.channel))
                    .map(|r| r.0.lane)
                    .max()
                    == Some(row.lane);
            let first = kind != RowKind::Sub
                && rows.iter().any(|r| {
                    matches!(r.0.group, GroupRole::Header { .. }) && {
                        let end = r.1 + row_h * r.0.rows();
                        (end - rect.top()).abs() < 2.0
                    }
                });
            group_side(&painter, cx, rect, (group_ink, first, tail), kind);
        }
        // All a member's row holds stands in its own plate, beside the frame.
        let rect = match row.group {
            GroupRole::Member { .. } => rect.with_min_x(rect.left() + m.u(BRACKET_W)),
            _ => rect,
        };
        // The open head's place, whatever the column shows of it yet.
        let head = rect.with_max_x(col.left + m.u(OPEN_W));
        let (upper, _) = lines(head, m);
        let placed = parts(kind, head, row.collapsed, m);
        let ch = &song.channels[row.channel];
        let muted = kind == RowKind::Primary && toggle_on(ch.params.0[MUTE as usize]);
        let dim = if muted { 0.45 } else { 1.0 };
        let peaks = meter_peaks(col.meters, row.channel);
        if kind == RowKind::Sub {
            let lane = &ch.lanes[row.lane];
            let closed = rect
                .with_min_x(bar.right())
                .with_max_x(col.left + m.u(CELL_W));
            let thin = row.collapsed;
            // Closed, the name of what it moves stands under its sign.
            let foot = if thin { 0.0 } else { m.u(0.5) };
            let closed_at = closed.center() - vec2(0.0, foot / 2.0);
            let open_at = match lane.kind {
                LaneKind::Automation => {
                    let x = rect.left() + m.u(KEYS_X + 0.06 + SIGN[1][0] / 2.0);
                    pos2(x, sign_line(lane, head, m).center().y)
                }
                _ => pos2(rect.left() + m.u(ICON_X), upper.center().y),
            };
            let at = match thin {
                true => closed_at,
                false => closed_at.lerp(open_at, col.open),
            };
            let shown = if thin { 1.0 - col.open } else { 1.0 };
            let mut painter = painter.clone();
            painter.multiply_opacity(shown);
            if lane.kind == LaneKind::Automation {
                let size = |i: usize| vec2(m.u(SIGN[i][0]), m.u(SIGN[i][1]));
                let size = size(0) + (size(1) - size(0)) * col.open;
                let high = size.y.min(closed.height() - m.u(0.12)).max(0.0);
                let window = Rect::from_center_size(at, vec2(size.x, high));
                lane_sign(&painter, cx, window, ink, is_current);
            } else {
                let edge = icon_edge(1.0, m);
                let room = Rect::from_center_size(at, vec2(edge, edge));
                let fit = ((closed.height() - foot) / edge).min(ICON_SCALE[1]);
                draw_icon(&painter, room, row.icon, ink.gamma_multiply(0.8), fit, m);
            }
            if !thin && col.open < 1.0 && closed.height() > m.u(1.35) {
                painter.multiply_opacity(1.0 - col.open);
                let label = lane.label.split(" : ").next().unwrap_or_default();
                let y = closed.center().y + m.u(0.52);
                let room = Rect::from_x_y_ranges(
                    closed.x_range().shrink(m.u(0.1)),
                    y - m.u(0.25)..=y + m.u(0.25),
                );
                let tone = gear::ink(cx, if is_current { 0.95 } else { 0.7 });
                gear::label(&painter, cx, room, Align2::CENTER_CENTER, label, 7, tone);
            }
        } else {
            // The icon, on its way from the middle of the closed cell to the head of the name's line.
            let closed = rect
                .with_min_x(bar.right())
                .with_max_x(col.left + m.u(CELL_W));
            let thin = row.collapsed;
            let foot = if thin { 0.0 } else { m.u(0.44) };
            let closed_at = closed.center() - vec2(0.0, foot / 2.0);
            let open_at = pos2(rect.left() + m.u(ICON_X), upper.center().y);
            let at = if thin {
                closed_at
            } else {
                closed_at.lerp(open_at, col.open)
            };
            let edge = icon_edge(1.0, m);
            let fit = ((closed.height() - foot) / edge).min(ICON_SCALE[0]);
            let scale = if thin {
                fit
            } else {
                egui::lerp(fit..=ICON_SCALE[1], col.open)
            };
            let room = Rect::from_center_size(at, vec2(edge, edge));
            let press = if is_current { col.press } else { 1.0 };
            // A thin row's M and S take the icon's place.
            let icon_ink = match thin {
                true => ink.gamma_multiply(1.0 - col.open),
                false => ink.gamma_multiply(dim),
            };
            draw_icon(&painter, room, row.icon, icon_ink, scale * press, m);
            let cell = match col.open > 0.5 && !thin {
                true => Rect::from_center_size(open_at, vec2(m.u(1.1), upper.height())),
                false => closed,
            };
            if let GroupRole::Header { folded, .. } = row.group {
                let open = col.open > 0.5 && !thin;
                let area = fold_rect(rect, open, m);
                // In the closed cell right in its corner, beside the sign.
                let at = match open {
                    true => area,
                    false => Rect::from_center_size(
                        pos2(
                            area.right() - m.u(0.37),
                            area.top() + m.u(0.38).min(area.height() / 2.0),
                        ),
                        egui::Vec2::ZERO,
                    ),
                };
                let edge = m.u(if open { 0.72 } else { 0.6 });
                let seat = Rect::from_center_size(at.center(), vec2(edge, edge));
                gear::glass(&painter, cx, seat, m.u(0.16));
                painter.add(fold_arrow(at, folded, gear::ink(cx, 0.92), m));
            }
            if col.multitrack && row.armed {
                let (center, radius) = armed_dot(cell, m);
                painter.circle_filled(center, radius, ink);
            }
            if ch.lanes.len() > 1 && ch.zipped {
                painter.add(subtracks_triangle(cell, ink, m));
            }
            // The running level at the closed cell's foot; the open head's runs in its fader.
            if col.open < 1.0 && !thin {
                let mut painter = painter.clone();
                painter.multiply_opacity(1.0 - col.open);
                gear::lamps(&painter, cx, foot_meters(closed, m), peaks.map(meter), ink);
            }
            if col.open <= 0.5 || thin {
                clip_light(&ui, foot_meters(closed, m), peaks, row.channel, m);
            }
        }
        if col.open <= 0.0 {
            continue;
        }
        // Everything only an open head has fades in with it.
        ui.scope(|ui| {
            ui.multiply_opacity(col.open);
            let painter = ui.painter().clone();
            let ch = &song.channels[row.channel];
            let name = match kind {
                RowKind::Sub => ch.lanes[row.lane].label.as_str(),
                _ => display_name(&ch.name, ch.kind),
            };
            let strength = if is_current { 1.0 } else { 0.78 };
            let tone = gear::ink(cx, strength * dim);
            let part = |id| placed.iter().find(|p| p.0 == id).map(|p| p.1);
            if row.collapsed {
                let x = part(SOLO).map_or(rect.left() + m.u(NAME_X), |r| r.right() + m.u(0.16));
                let room = head.with_min_x(x).with_max_x(head.right() - m.u(0.2));
                gear::label(&painter, cx, room, Align2::LEFT_CENTER, name, 8, tone);
            } else if kind == RowKind::Sub {
                let lane = &ch.lanes[row.lane];
                let auto = lane.kind == LaneKind::Automation;
                let (x, y) = match auto {
                    true => (
                        KEYS_X + SIGN[1][0] + 0.2,
                        sign_line(lane, head, m).y_range(),
                    ),
                    false => (NAME_X + 0.06, upper.y_range()),
                };
                let room = Rect::from_x_y_ranges(rect.left() + m.u(x)..=head.right() - m.u(0.2), y);
                // An automation lane's name is `<Param> : <Module>`: the param first, its module dim below it. One that
                // moves the track itself (its volume, its pan) names the track there (owner).
                let of_track = || auto.then(|| (name, display_name(&ch.name, ch.kind)));
                match name.split_once(" : ").or_else(of_track) {
                    Some((param, module)) => {
                        let (first, second) = room.split_top_bottom_at_fraction(0.52);
                        gear::label(&painter, cx, first, Align2::LEFT_CENTER, param, 8, tone);
                        let quiet = gear::ink(cx, 0.45);
                        gear::label(&painter, cx, second, Align2::LEFT_CENTER, module, 7, quiet);
                    }
                    None => gear::label(&painter, cx, room, Align2::LEFT_CENTER, name, 8, tone),
                }
            } else {
                let end = match row.group {
                    GroupRole::Header { .. } => fold_rect(head, true, m).left(),
                    _ => part(PAN).map_or(head.right(), |r| r.left()),
                };
                let room = Rect::from_x_y_ranges(rect.left() + m.u(NAME_X)..=end, upper.y_range());
                gear::label(&painter, cx, room, Align2::LEFT_CENTER, name, 9, tone);
            }
            if kind == RowKind::Sub {
                sub_slider(ui, cx, song, row, &placed, ink, &mut out);
            } else {
                strip(ui, cx, song, row, &placed, (ink, peaks), &mut out);
                if let Some(r) = part(LEVEL).filter(|_| col.open > 0.5 && !row.collapsed) {
                    let trough = gear::level_parts(r, true, m).0;
                    clip_light(ui, trough, peaks, row.channel, m);
                }
            }
            if let Some(r) = part(UNSOLO) {
                let id = control_id(row.channel, UNSOLO);
                unsolo |= unsolo_key(ui, cx, id, r, soloed);
            }
        });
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

/// The trough of the running level at the closed `cell`'s foot ([`gear::lamps`]).
fn foot_meters(cell: Rect, m: &Metrics) -> Rect {
    let bottom = cell.bottom() - m.u(0.16);
    Rect::from_x_y_ranges(
        cell.left() + m.u(0.2)..=cell.right() - m.u(0.2),
        bottom - m.u(0.32)..=bottom,
    )
}

/// How long (s) the clip light stays red after a peak reached full scale: long enough to see, gone as soon as the level is
/// down (owner, 27.12.).
const CLIP_HOLD_S: f64 = 0.35;

/// The clip light, the last of the lights in the `trough` of a level: red for [`CLIP_HOLD_S`] after either peak reached full scale, else not drawn (the level
/// alone shows no clipping).
fn clip_light(ui: &Ui, trough: Rect, peaks: [f32; 2], channel: usize, m: &Metrics) {
    let now = ui.input(|i| i.time);
    let id = Id::new("meter_clip").with(channel);
    if peaks.iter().any(|&p| p >= 0.999) {
        ui.ctx().data_mut(|d| d.insert_temp(id, now));
    }
    let clipped_at: Option<f64> = ui.ctx().data(|d| d.get_temp(id));
    if clipped_at.is_some_and(|c| now - c < CLIP_HOLD_S) {
        ui.ctx()
            .request_repaint_after(std::time::Duration::from_millis(60));
        let red = crate::theme::RECORD_MATTE.to_color32();
        let light = trough.with_min_x(trough.right() - m.u(0.13));
        ui.painter().rect_filled(light, 0.0, red);
    }
}

/// A track's colour in its slot `bar` at the plate's left edge: one quiet, flat mark, no body of its own (owner, 28.12.).
fn tag(painter: &egui::Painter, cx: &UiCtx, bar: Rect, ink: Color32) {
    let m = cx.m;
    let mark = |w: f32, from: f32, to: f32, x: f32| {
        let y = bar.top() + from * bar.height()..=bar.top() + to * bar.height();
        Rect::from_x_y_ranges(bar.left() + m.u(x)..=bar.left() + m.u(x + w), y)
    };
    match look_of_tags() {
        // A fine line at the very edge, as tall as the plate.
        1 => painter.rect_filled(mark(0.09, 0.0, 1.0, 0.0), 0.0, ink),
        // A short line let into the metal.
        2 => {
            let r = mark(0.09, 0.3, 0.7, 0.07);
            painter.rect_filled(r.expand(0.5 * m.t()), m.u(0.05), gear::shade(cx, -0.6));
            painter.rect_filled(r, m.u(0.045), ink)
        }
        // None: the sign's own colour says it.
        _ => return,
    };
}

#[cfg(test)]
thread_local! {
    /// The idea of a group's side that is drawn, for the pictures the owner chooses from.
    pub(crate) static GROUPS: std::cell::Cell<u8> = const { std::cell::Cell::new(1) };
    /// As [`GROUPS`], for a track's colour.
    pub(crate) static TAGS: std::cell::Cell<u8> = const { std::cell::Cell::new(1) };
}

fn look_of_tags() -> u8 {
    #[cfg(test)]
    return TAGS.get();
    #[cfg(not(test))]
    1
}

fn idea() -> u8 {
    #[cfg(test)]
    return GROUPS.get();
    #[cfg(not(test))]
    1
}

/// What stands left of a group member's plate in its row `rect`: its group's colour, whether it is the first and the last.
fn group_side(
    painter: &egui::Painter,
    cx: &UiCtx,
    rect: Rect,
    (ink, first, tail): (Color32, bool, bool),
    kind: RowKind,
) {
    let (m, t) = (cx.m, cx.m.t());
    let px = 1.0 / m.ppp();
    let side = Rect::from_x_y_ranges(
        rect.left()..=rect.left() + m.u(BRACKET_W),
        rect.top() - px..=rect.bottom() + px,
    );
    match idea() {
        // A step: the members stand deeper than their bus, whose plate throws its shadow on them.
        1 => {
            painter.rect_filled(side, 0.0, gear::shade(cx, -0.62));
            let wall = side.with_min_x(side.right() - 0.7 * t);
            painter.rect_filled(wall, 0.0, gear::shade(cx, 0.24));
            if first {
                for k in 1..=5 {
                    let h = m.u(0.07) * k as f32;
                    let under = rect.with_max_y(rect.top() + h);
                    painter.rect_filled(under, 0.0, Color32::from_black_alpha(34));
                }
            }
            if tail {
                let lip = side.with_min_y(side.bottom() - t);
                painter.rect_filled(lip, 0.0, gear::shade(cx, 0.2));
            }
        }
        // A cable: from the bus down, with a plug into each member.
        2 => {
            painter.rect_filled(side, 0.0, gear::shade(cx, -0.5));
            let x = side.left() + 0.42 * side.width();
            let y = rect.center().y;
            let w = m.u(0.085);
            let end = if tail { y } else { side.bottom() };
            let down = Rect::from_x_y_ranges(x - w / 2.0..=x + w / 2.0, side.top()..=end + w / 2.0);
            let dark = gear::mix(ink, Color32::BLACK, 0.4);
            painter.rect_filled(
                down.translate(vec2(0.6 * t, 0.0)),
                0.0,
                Color32::from_black_alpha(120),
            );
            gear::wash(painter, down, ink, dark);
            if kind != RowKind::Sub {
                let to = Rect::from_x_y_ranges(x..=side.right(), y - w / 2.0..=y + w / 2.0);
                gear::slab(painter, to, 0.0, ink, dark);
                let plug =
                    Rect::from_center_size(pos2(side.right(), y), vec2(m.u(0.12), m.u(0.36)));
                gear::slab(
                    painter,
                    plug,
                    m.u(0.04),
                    gear::shade(cx, 0.5),
                    gear::shade(cx, 0.05),
                );
            }
        }
        // A rack rail: a strip of bare metal with a screw at each member.
        3 => {
            gear::wash(painter, side, gear::shade(cx, 0.36), gear::shade(cx, 0.08));
            let edge = side.with_min_x(side.right() - 0.7 * t);
            painter.rect_filled(edge, 0.0, gear::shade(cx, -0.7));
            if kind != RowKind::Sub {
                let at = pos2(side.center().x, rect.center().y);
                let r = m.u(0.105);
                let head = Rect::from_center_size(at, vec2(2.0 * r, 2.0 * r));
                painter.circle_filled(at, r + 0.8 * t, gear::shade(cx, -0.5));
                gear::slab(
                    painter,
                    head,
                    r,
                    gear::shade(cx, 0.62),
                    gear::shade(cx, 0.12),
                );
                let d = 0.6 * r;
                let slit = Stroke::new(0.8 * t, gear::shade(cx, -0.7));
                painter.line_segment([at - vec2(d, d), at + vec2(d, d)], slit);
            }
            let foot = side.with_min_y(side.bottom() - 0.8 * t);
            painter.rect_filled(foot, 0.0, gear::shade(cx, if tail { -0.7 } else { -0.2 }));
        }
        // One long label of the bus over all its members.
        _ => {
            painter.rect_filled(side, 0.0, gear::shade(cx, -0.45));
            let cut = m.u(0.2);
            let top = if first {
                side.top() + 0.4 * cut
            } else {
                side.top() - cut
            };
            let low = if tail {
                side.bottom() - cut
            } else {
                side.bottom() + cut
            };
            let x = side.center().x;
            let r = Rect::from_x_y_ranges(x - m.u(0.075)..=x + m.u(0.075), top..=low);
            let over = painter.with_clip_rect(painter.clip_rect().intersect(side));
            let (a, b) = (
                gear::mix(ink, Color32::WHITE, 0.1),
                gear::mix(ink, Color32::BLACK, 0.3),
            );
            over.rect_filled(
                r.translate(vec2(0.6 * t, 0.5 * t)),
                m.u(0.07),
                Color32::from_black_alpha(130),
            );
            over.rect_filled(r, m.u(0.07), b);
            over.rect_filled(r.with_max_x(r.right() - 0.8 * t), m.u(0.07), a);
        }
    }
}

/// A group header's fold chevron, small, in the middle of `at` ([`fold_rect`]): pointing right while the group is folded,
/// else down.
fn fold_arrow(at: Rect, folded: bool, color: Color32, m: &Metrics) -> Shape {
    let d = m.u(0.16);
    let c = at.center();
    let points = if folded {
        vec![
            pos2(c.x - d * 0.5, c.y - d),
            pos2(c.x - d * 0.5, c.y + d),
            pos2(c.x + d * 0.7, c.y),
        ]
    } else {
        vec![
            pos2(c.x - d, c.y - d * 0.5),
            pos2(c.x + d, c.y - d * 0.5),
            pos2(c.x, c.y + d * 0.7),
        ]
    };
    Shape::convex_polygon(points, color, Stroke::NONE)
}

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

/// The id of `channel`'s control `leaf`.
fn control_id(channel: usize, leaf: NodeId) -> Id {
    Id::new("mini_mixer").with((channel, leaf))
}

/// The master's key that takes every solo off, in the place of M and S.
fn unsolo_key(ui: &mut Ui, cx: &UiCtx, id: Id, r: Rect, enabled: bool) -> bool {
    let m = cx.m;
    let sense = if enabled {
        Sense::click()
    } else {
        Sense::hover()
    };
    let response = focus::interact(ui, r, id, sense);
    crate::ui::tooltip::tip(ui, r, "Unsolo All", None);
    let face = key_face(r, m);
    gear::glass(ui.painter(), cx, face, m.u(0.18));
    let light = Accent::Osc.color(&cx.theme.colors);
    if enabled {
        gear::raised(ui.painter(), cx, face.shrink(m.u(0.05)), None);
    }
    let color = if enabled { light } else { gear::ink(cx, 0.35) };
    let room = face.shrink2(vec2(m.u(0.1), 0.0));
    gear::label(
        ui.painter(),
        cx,
        room,
        Align2::CENTER_CENTER,
        "UNSOLO",
        8,
        color,
    );
    let clicked = response.clicked();
    if clicked {
        crate::haptics::fine(ui.ctx());
    }
    clicked
}

/// The key drawn in the touch area `r` of M, S or `Unsolo All`.
fn key_face(r: Rect, m: &Metrics) -> Rect {
    // The plate goes on under it: its lower edge shows whole (owner, 28.12.).
    let h = (r.height() - m.u(0.16)).min(m.u(0.9));
    let at = pos2(r.center().x, r.center().y - m.u(0.05));
    Rect::from_center_size(at, vec2(r.width() - m.u(0.08), h))
}

/// Mute, `Solo`, pan and level of a primary or master head, bound to its channel's strip params.
#[allow(clippy::too_many_arguments)]
fn strip(
    ui: &mut Ui,
    cx: &UiCtx,
    song: &mut Song,
    row: TrackRow,
    placed: &[(NodeId, Rect)],
    (ink, peaks): (Color32, [f32; 2]),
    out: &mut Output,
) {
    let (m, colors) = (cx.m, &cx.theme.colors);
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
        let changed = match leaf {
            MUTE | SOLO => {
                let key = match leaf {
                    MUTE => ("M", Accent::Osc.color(colors)),
                    _ => ("S", Accent::Filter.color(colors)),
                };
                let value = &mut params[leaf as usize];
                gear::switch_key(ui, cx, &control(0.0), key_face(r, m), key, value).changed()
            }
            // Honeydew change (#171): their value texts, for the drag bubble.
            PAN => {
                let pan = |v| CHANNEL_PARAMS[1].display_text(v);
                let control = Control {
                    gear: true,
                    bipolar: true,
                    ..control(0.5)
                };
                widgets::knob(ui, cx, &control, &mut params[1], pan).changed()
            }
            _ => {
                let level = |v| CHANNEL_PARAMS[0].display_text(v);
                let c = control(widgets::UNITY);
                let peaks = Some(peaks.map(meter));
                gear::level(ui, cx, &c, &mut params[0], level, peaks).changed()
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

/// The sign of an automation lane (owner: seen at a glance): a small dark window with a lit curve, as the
/// lane's clips show theirs.
fn lane_sign(painter: &egui::Painter, cx: &UiCtx, r: Rect, ink: Color32, on: bool) {
    let m = cx.m;
    if r.height() < m.u(0.3) {
        return;
    }
    painter.rect_filled(r.expand(m.t() * 0.6), m.u(0.16), gear::shade(cx, 0.2));
    gear::glass(painter, cx, r, m.u(0.14));
    let light = if on {
        gear::mix(ink, Color32::WHITE, 0.35)
    } else {
        ink
    };
    let room = r.shrink2(vec2(r.width() * 0.15, r.height() * 0.26));
    let at = |x: f32| {
        let v = (1.0 - (x * std::f32::consts::PI).cos()) / 2.0;
        pos2(
            egui::lerp(room.x_range(), x),
            egui::lerp(room.bottom()..=room.top(), v),
        )
    };
    for i in 0..9 {
        let p = at((i as f32 + 0.5) / 9.0);
        let bar = Rect::from_x_y_ranges(
            p.x - m.u(0.02)..=p.x + m.u(0.02),
            p.y..=r.bottom() - m.u(0.08),
        );
        painter.rect_filled(bar, 0.0, ink.gamma_multiply(0.42));
    }
    let line: Vec<_> = (0..=16).map(|i| at(i as f32 / 16.0)).collect();
    painter.add(Shape::line(line, Stroke::new(m.u(0.06), light)));
}

/// Where an open automation lane's sign and its two lines of text stand: over its slider, or without one in the middle of the
/// head, not at its top (owner).
fn sign_line(lane: &crate::song::Lane, head: Rect, m: &Metrics) -> Rect {
    let slides = lane.target.is_some_and(|t| t.instance_id != 0);
    let (upper, _) = lines(head, m);
    let h = m.u(1.0).min(head.height());
    match slides {
        true => {
            let at = upper.center() + vec2(0.0, m.u(0.06));
            Rect::from_center_size(at, vec2(upper.width(), h.min(m.u(0.94))))
        }
        false => Rect::from_center_size(head.center(), vec2(head.width(), h)),
    }
}

/// A sub-track head's slider: only on an automation lane of a module param (instance ≠ 0), showing the param's live value
/// and setting it, reset to the param's reset value.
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
    let text = |v| spec.display_text(v);
    if gear::level(ui, cx, &control, value, text, None).changed() {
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
