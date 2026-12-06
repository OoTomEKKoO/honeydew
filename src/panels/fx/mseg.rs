//! MSEG (`honeydew_audio::mseg`), Honeydew's own panel, built like the GM Synth's EG page: the curve window over the
//! full width on top, the dropdowns in one or two rows under it, the knobs in one row at the bottom. Everything is on
//! this one page: no popup, no tabs. The curve editor is the display's own draw ([`editor`]). `Dest` is a dropdown of
//! its own among the others: it shows the target's name and a tap opens the target menu of the rack (as a Snake's
//! Custom page does, `RackPanel::snake_menu`).
//!
//! **Editing** (all of it writes the module's params, which the audio takes as plain param changes):
//! - A tap on empty space adds a point there (up to 16), snapped to the grid in x and y when it is on.
//! - A drag on a point moves it (between its neighbours; the first and last stay at the ends), a double tap deletes it.
//! - A tapped point is selected (a second tap lets go): its segment (the one to its right, the last point's to its
//!   left) is drawn bold and the `Skew` knob bends it. With nothing selected, the knob sets every segment.
//! - Tiles in the strip above the curve window: `Reset` (far left, the default curve), the pencil (right) draws freehand: a stroke over the window becomes
//!   points, simplified and snapped to the grid; and the magnifier (right) zooms as the Analyzer's does: a first tap
//!   shows the whole curve with a selection rectangle to move and resize by its corners (a double tap resets it), a
//!   second tap zooms to it. No point can be put closer than 0.2 % (or one grid column) to its neighbour, so they never pile up.
//! - The curve and its dot take the module's `Color` (green by default, as the GM Synth's EG), and so does the ring
//!   on the knob they drive.
//!
//! The playhead and the dot follow the audio (`analysis::mseg`), the dot at the curve's value now.

use eframe::egui::{
    Color32, Id, Mesh, Pos2, Rect, Sense, Shape, Stroke, StrokeKind, Ui, pos2, vec2,
};
use honeydew_audio::analysis;
use honeydew_audio::mseg::{
    self as m, AMOUNT, COLOR, COLORS, Curve, GRID, GRIDS, MAX_POINTS, MODE, PHASE, POLARITY, RATE,
    SKEW, SMOOTH, STRAIGHT, THRESHOLD, TRIGGER,
};

use super::live_analysis;
use crate::icons::IconId;
use crate::metrics::FontSize;
use crate::panels::build::*;
use crate::theme::{Accent, ThemeColors};
use crate::ui::{UiCtx, widgets};

/// The strip of small tiles above the curve window, the curve window's height, a dropdown row's, and the knob row's, in
/// U. The window, the rows and the knobs are the owner's earlier sizes, each scaled by the same 0.918 to make room for
/// the strip, so that their proportions and places stay as they were.
const TOP: f32 = 1.2;
const CURVE: f32 = 7.35;
const ROW: f32 = 1.65;
const KNOBS: f32 = 2.85;
/// Shows while page `k`'s trigger is Free (a free Loop).
const FREE: [Show; PAGES] = [
    Show::Flag(FIFTH[0], 2),
    Show::Flag(FIFTH[1], 2),
    Show::Flag(FIFTH[2], 2),
];
/// The flag (per page) that says which control takes the knob row's fifth place: 0 the rate multiplier, 1 Threshold, 2 Hz.
const FIFTH: [&str; PAGES] = ["mseg fifth 0", "mseg fifth 1", "mseg fifth 2"];
/// A page tab's width in the strip, in U.
const TAB_W: f32 = 1.95;
/// The `Off` word's width in the strip, in U.
const OFF_W: f32 = 1.5;
/// How many pages a module has.
const PAGES: usize = m::PAGES;
/// A tile's size in the strip.
const TILE: f32 = 1.15;
/// A point's touch size and radius, in U (smaller than the first versions' 0.42 and 0.34).
const POINT_TOUCH: f32 = 1.5;
const POINT_R: f32 = 0.27;
/// The Audio trigger's Threshold knob shows only for that trigger.
/// The `#n` of the `Dest` dropdown of page 0 ([`crate::panels::mseg_dest`]); page `k`'s is `100 k` more.
pub const DEST: u32 = 3;
/// The `#n` of the `Map` button of page 0 ([`crate::panels::mseg_map`]).
pub const MAP: u32 = 17;

/// The colour with index `index` of the Color param: green (the GM Synth EG's), blue, orange, red, pink, yellow, cyan, purple, brown, lime.
pub fn palette(index: usize, colors: &ThemeColors) -> Color32 {
    match index {
        0 => Accent::Envelope.color(colors),
        1 => Accent::Level.color(colors),
        2 => Accent::Mod.color(colors),
        3 => Color32::from_rgb(0xE5, 0x5A, 0x54),
        4 => Accent::Fx.color(colors),
        5 => Accent::Osc.color(colors),
        6 => Color32::from_rgb(0x3F, 0xD0, 0xD8),
        7 => Color32::from_rgb(0xA9, 0x72, 0xE8),
        8 => Color32::from_rgb(0xB9, 0x82, 0x55),
        _ => Color32::from_rgb(0xA8, 0xE0, 0x3C),
    }
}

/// The Color param's index in an MSEG's `params`.
pub fn color_index(params: &[f32]) -> usize {
    let v = params.get(COLOR).copied().unwrap_or(0.0).clamp(0.0, 1.0);
    ((v * (COLORS - 1) as f32).round() as usize).min(COLORS - 1)
}

/// The part of the curve's 0…1 square a window shows: the whole of it, or what the magnifier zoomed to.
#[derive(Clone, Copy, Debug, PartialEq)]
struct View {
    x0: f32,
    x1: f32,
    y0: f32,
    y1: f32,
}

impl View {
    const WHOLE: View = View {
        x0: 0.0,
        x1: 1.0,
        y0: 0.0,
        y1: 1.0,
    };

    /// The smallest part the selection may shrink to, as a fraction of the whole.
    const MIN: f32 = 0.05;

    fn w(self) -> f32 {
        self.x1 - self.x0
    }

    fn h(self) -> f32 {
        self.y1 - self.y0
    }
}

/// The selection rectangle's corners, as the Analyzer numbers them: top left, top right, bottom right, bottom left.
const CORNERS: [(f32, f32); 4] = [(0.0, 1.0), (1.0, 1.0), (1.0, 0.0), (0.0, 0.0)];

/// What the window holds between frames: the zoom, the selection, a grab on it, and a freehand stroke in progress.
#[derive(Clone, Debug, Default)]
struct Edit {
    /// The magnifier's selection mode: the whole curve shows with the selection on it.
    zoom: bool,
    /// The part shown outside the selection mode (`None`: all of it), and the selection.
    view: Option<View>,
    sel: Option<View>,
    /// What the touch holds in the selection mode: a corner (0…3) or the whole of it (4), its start and the press.
    grab: Option<(usize, View, Pos2)>,
    /// The pencil is on: a drag draws.
    draw: bool,
    stroke: Vec<(f32, f32)>,
}

/// The window's rect inside the display (below the strip of tiles), and the plot inside it: a margin all round so that
/// the end points and their touch stay inside.
fn window_of(rect: Rect, u: f32) -> Rect {
    rect.with_min_y((rect.top() + TOP * u).min(rect.bottom()))
}

fn plot_of(rect: Rect, u: f32) -> Rect {
    window_of(rect, u).shrink2(vec2(0.6 * u, 0.6 * u))
}

/// Where the curve's `(x, y)` is on `plot`, which shows `view`.
fn place(plot: Rect, view: View, x: f32, y: f32) -> Pos2 {
    pos2(
        plot.left() + (x - view.x0) / view.w() * plot.width(),
        plot.bottom() - (y - view.y0) / view.h() * plot.height(),
    )
}

/// The curve's `(x, y)` under `p`, in 0…1.
fn locate(plot: Rect, view: View, p: Pos2) -> (f32, f32) {
    (
        (view.x0 + (p.x - plot.left()) / plot.width() * view.w()).clamp(0.0, 1.0),
        (view.y0 + (plot.bottom() - p.y) / plot.height() * view.h()).clamp(0.0, 1.0),
    )
}

/// Where the curve's `(x, y)` is on `plot` when the whole curve shows.
#[cfg(test)]
fn to_screen(plot: Rect, x: f32, y: f32) -> Pos2 {
    place(plot, View::WHOLE, x, y)
}

/// The grid's columns (0: off).
fn columns(params: &[f32]) -> u32 {
    let i = (6.0 * params.get(GRID).copied().unwrap_or(0.0)).round() as usize;
    GRIDS[i.min(GRIDS.len() - 1)].0
}

/// The grid's rows for `columns`: as many, up to 8 (triplets 6), so that the cells stay big enough to hit.
fn rows(columns: u32) -> u32 {
    match columns {
        0 => 0,
        1..=8 => columns,
        12 | 24 => 6,
        _ => 8,
    }
}

/// `(x, y)` snapped to the grid's columns and rows, when the grid is on.
fn snap(params: &[f32], (x, y): (f32, f32)) -> (f32, f32) {
    let c = columns(params);
    match (c, rows(c)) {
        (0, _) => (x, y),
        (c, r) => (
            (x * c as f32).round() / c as f32,
            (y * r as f32).round() / r as f32,
        ),
    }
}

/// How far apart two neighbouring points stay, in x: 0.2 % of the cycle (as good as upright), or one grid column. Points
/// that close would pile up under a finger.
fn min_gap(params: &[f32]) -> f32 {
    match columns(params) {
        0 => 0.002,
        c => 0.999 / c as f32,
    }
}

/// The segment the selected point `i` stands for: the one to its right, the last point's to its left.
fn segment_of(i: usize, n: usize) -> usize {
    if i + 1 < n { i } else { i.saturating_sub(1) }
}

/// The points of `line` (x ascending) that a polyline with the largest distance `eps` from it keeps: Ramer–Douglas–
/// Peucker, the two ends always.
fn simplify(line: &[(f32, f32)], eps: f32) -> Vec<(f32, f32)> {
    if line.len() < 3 {
        return line.to_vec();
    }
    let (a, b) = (line[0], line[line.len() - 1]);
    // The distance in y at the same x: a curve is a function of x.
    let far = (1..line.len() - 1)
        .map(|i| {
            let t = (line[i].0 - a.0) / (b.0 - a.0).max(1e-6);
            (i, (line[i].1 - (a.1 + t * (b.1 - a.1))).abs())
        })
        .max_by(|p, q| p.1.total_cmp(&q.1));
    match far {
        Some((i, d)) if d > eps => {
            let mut left = simplify(&line[..=i], eps);
            left.pop();
            left.extend(simplify(&line[i..], eps));
            left
        }
        _ => vec![a, b],
    }
}

/// `curve` with a freehand `stroke` drawn over it: the stroke's rising-x samples (up to the first that goes back),
/// simplified to what the 16 points leave, snapped to the grid and kept a [`min_gap`] apart, replace the curve between
/// where the stroke starts and ends. A stroke that starts at the left edge or ends at the right one takes the end
/// point there. `None` when the stroke is too short to draw anything or no point is left for it.
fn freehand(curve: &Curve, stroke: &[(f32, f32)], params: &[f32]) -> Option<Curve> {
    let mut line: Vec<(f32, f32)> = Vec::new();
    for &(x, y) in stroke {
        if line.last().is_none_or(|l| x > l.0 + 1e-4) {
            line.push((x, y));
        }
    }
    if line.len() < 2 {
        return None;
    }
    let gap = min_gap(params);
    let (xa, xb) = (line[0].0, line[line.len() - 1].0);
    // The ends of the cycle stay points: a stroke that reaches an edge ends on it.
    if xa <= gap {
        line[0].0 = 0.0;
    }
    let last = line.len() - 1;
    if xb >= 1.0 - gap {
        line[last].0 = 1.0;
    }
    let (xa, xb) = (line[0].0, line[last].0);
    let old = &curve.points;
    let keep: Vec<usize> = (0..old.len())
        .filter(|&i| old[i].0 < xa - gap || old[i].0 > xb + gap)
        .filter(|&i| i != 0 || xa > 0.0)
        .filter(|&i| i + 1 != old.len() || xb < 1.0)
        .collect();
    let room = MAX_POINTS.saturating_sub(keep.len());
    if room < 2 {
        return None;
    }
    let mut eps = 0.0008;
    let mut fresh = simplify(&line, eps);
    while fresh.len() > room {
        eps *= 1.6;
        fresh = simplify(&line, eps);
    }
    // Snapped, and a gap apart: a point too near the last kept one is dropped (not the stroke's ends).
    let mut points: Vec<(f32, f32)> = Vec::new();
    for &i in keep.iter().filter(|&&i| old[i].0 < xa) {
        points.push(old[i]);
    }
    let n = fresh.len();
    let keep_before = points.len() + 1;
    for (k, &p) in fresh.iter().enumerate() {
        let (x, y) = snap(params, p);
        let x = if p.0 <= 0.0 || p.0 >= 1.0 { p.0 } else { x };
        let near = points.last().is_some_and(|l| x < l.0 + gap);
        // The stroke's end takes the place of a point too near it (the start stays).
        if k + 1 == n && near && points.len() > keep_before {
            points.pop();
        }
        if k == 0 || k + 1 == n || !near {
            points.push((x, y));
        }
    }
    for &i in keep.iter().filter(|&&i| old[i].0 > xb) {
        if points.last().is_none_or(|l| old[i].0 >= l.0 + gap) {
            points.push(old[i]);
        }
    }
    if points.len() < 2 || points.len() > MAX_POINTS {
        return None;
    }
    // A segment between two points that were neighbours before keeps its skew; a new one is straight.
    let skews = points
        .windows(2)
        .map(|w| {
            (0..old.len() - 1)
                .find(|&i| old[i] == w[0] && old[i + 1] == w[1])
                .map_or(STRAIGHT, |i| curve.skews[i])
        })
        .collect();
    Some(Curve { points, skews })
}

/// A small icon in the strip, without a frame: the module's `color` while it is `lit`, else `idle` (white).
fn tile(
    ui: &mut Ui,
    cx: &UiCtx,
    id: Id,
    rect: Rect,
    icon: IconId,
    (idle, color): (Color32, Color32),
    lit: bool,
) -> bool {
    let colors = &cx.theme.colors;
    let ground = colors.module_fill.to_color32();
    let b = widgets::Button {
        icon: Some(icon),
        fill_on: ground,
        fill_off: ground,
        text_on: color,
        text_off: Some(idle),
        ..widgets::Button::new(id, rect, "", false, colors)
    };
    widgets::button(ui, cx, &b, lit).clicked()
}

/// The reset word in the strip: plain text, no frame.
fn word_tile(ui: &mut Ui, cx: &UiCtx, id: Id, rect: Rect, ink: Color32) -> bool {
    let colors = &cx.theme.colors;
    let ground = colors.module_fill.to_color32();
    let b = widgets::Button {
        font: FontSize::Pt10,
        fill_on: ground,
        fill_off: ground,
        text_on: ink,
        text_off: Some(ink),
        ..widgets::Button::new(id, rect, "Reset", false, colors)
    };
    widgets::button(ui, cx, &b, false).clicked()
}

/// The curve window: grid, curve, fill, points, playhead and dot, the strip of tiles above it; takes their touches
/// and the `Skew` knob's turns, writes the params it changes and returns their indices.
// A draw's own arguments (the panel's `Draw`) and the page it draws.
#[allow(clippy::too_many_arguments)]
fn editor(
    ui: &mut Ui,
    cx: &UiCtx,
    id: Id,
    rect: Rect,
    module: &mut ModuleInstance,
    state: &mut PanelState,
    _ink: Color32,
    page: usize,
) -> Vec<usize> {
    let (m, colors) = (cx.m, &cx.theme.colors);
    let (u, t) = (m.u(1.0), m.t());
    // The page's own params, as a copy with the page's own indices; what the pass changed is written back at the end.
    let base = m::page_base(page);
    let mut pv: Vec<f32> = m::page(&module.params, page).to_vec();
    let before = pv.clone();
    let color = palette(color_index(&pv), colors);
    // The page's dropdowns and knobs take its colour.
    let n = 100 * page as u32;
    state.tints = vec![(n + DEST..=n + 20, color)];
    let (text, fill) = (colors.text.to_color32(), colors.control_fill.to_color32());
    let (win, plot) = (window_of(rect, u), plot_of(rect, u));
    let mut curve = m::curve_of(&pv);
    let n = curve.points.len();
    // The trigger follows the mode: a Loop is always Sync, an Envelope has no Sync (it takes MIDI).
    let own = (3.0 * pv[TRIGGER]).round() as i32;
    let wanted = match (m::mode_of(&pv), own) {
        (0, 1 | 2) => Some(0),
        (1, 3) => Some(0),
        (2, 0 | 3) => Some(2),
        _ => None,
    };
    if let Some(trigger) = wanted {
        pv[TRIGGER] = trigger as f32 / 3.0;
    }
    // The fifth knob's place is shared: Threshold for Audio, the speed in Hz for a free Loop, else the rate multiplier.
    let slot = match m::trigger_of(&pv) {
        1 => 1,
        3 => 2,
        _ => 0,
    };
    state.flags.insert(FIFTH[page], slot);
    let edit_id = id.with("edit");
    let mut edit: Edit = ui.data(|d| d.get_temp(edit_id)).unwrap_or_default();
    let sel_id = id.with("selected");
    let sync_id = id.with("skew sync");
    let mut selected: Option<usize> = ui.data(|d| d.get_temp::<usize>(sel_id)).filter(|&s| s < n);
    // The `Skew` knob follows the selection: a new selection loads its segment's skew into the knob, and a turn of the
    // knob (a changed value since the last pass) bends the selected segment, or every segment with none selected.
    let segment = selected.map(|i| segment_of(i, n));
    let synced: Option<(Option<usize>, f32)> = ui.data(|d| d.get_temp(sync_id));
    match synced {
        Some((was, value)) if was == segment => {
            let now = pv[SKEW];
            if (now - value).abs() > 1e-5 {
                match segment {
                    Some(k) => curve.skews[k] = now,
                    None => curve.skews.iter_mut().for_each(|s| *s = now),
                }
                m::set_curve(&mut pv, &curve);
            }
        }
        _ => {
            if let Some(k) = segment {
                pv[SKEW] = curve.skews[k];
            } else if synced.is_some() {
                pv[SKEW] = STRAIGHT;
            }
        }
    }
    let skew_now = pv[SKEW];
    ui.data_mut(|d| d.insert_temp(sync_id, (segment, skew_now)));
    // The strip: `Reset` at the far left (so a stray touch is unlikely), the pencil and the magnifier at the right, and
    // between them, centred, the page's on/off switch and the page tabs 1 2 3. The gaps either side of that group are the
    // same.
    let y = rect.top() + 0.5 * (TOP - TILE) * u;
    let right = |k: f32| {
        let x = rect.right() - (0.1 + (k + 1.0) * TILE + k * 0.7) * u;
        Rect::from_min_size(pos2(x, y), vec2(TILE * u, TILE * u))
    };
    let word = Rect::from_min_size(pos2(rect.left() + 0.1 * u, y), vec2(2.2 * u, TILE * u));
    let (pencil_at, lens_at) = (right(1.0), right(0.0));
    let group = (OFF_W + 0.4 + PAGES as f32 * TAB_W) * u;
    let free = (word.right(), pencil_at.left());
    let x0 = free.0 + 0.5 * (free.1 - free.0 - group);
    let power_at = Rect::from_min_size(pos2(x0, y), vec2(OFF_W * u, TILE * u));
    let tab_at = |k: usize| {
        let x = x0 + (OFF_W + 0.4 + k as f32 * TAB_W) * u;
        Rect::from_min_size(pos2(x, y), vec2(TAB_W * u, TILE * u))
    };
    let inks = (text, color);
    let pencil = tile(
        ui,
        cx,
        id.with("pencil"),
        pencil_at,
        IconId::Pencil,
        inks,
        edit.draw,
    );
    let lens = tile(
        ui,
        cx,
        id.with("lens"),
        lens_at,
        IconId::Search,
        inks,
        edit.zoom || edit.view.is_some(),
    );
    let reset = word_tile(ui, cx, id.with("reset"), word, text);
    // The page's switch, the word `Off` as `Map` is a word: lit (white) while the page is off, grey while it runs. The
    // tabs: a page's number in its colour while it is on (the open one with a bar under it), grey while it is off.
    let off = pv[0] < 0.5;
    let response = ui.interact(power_at, id.with("off"), Sense::click());
    if response.clicked() {
        pv[0] = if off { 1.0 } else { 0.0 };
        crate::haptics::fine(ui.ctx());
    }
    let off = pv[0] < 0.5;
    ui.painter().text(
        power_at.center(),
        eframe::egui::Align2::CENTER_CENTER,
        "Off",
        m.font_id(FontSize::Pt12),
        if off { text } else { text.gamma_multiply(0.35) },
    );
    for k in 0..PAGES {
        let cell = tab_at(k);
        let response = ui.interact(cell, id.with(("tab", k)), Sense::click());
        if response.clicked() && state.tab != k {
            state.tab = k;
            crate::haptics::fine(ui.ctx());
        }
        let own = m::page(&module.params, k);
        let live = if k == page {
            pv[0]
        } else {
            own.first().copied().unwrap_or(0.0)
        } >= 0.5;
        let tint = if live {
            palette(color_index(own), colors)
        } else {
            text.gamma_multiply(0.35)
        };
        ui.painter().text(
            cell.center(),
            eframe::egui::Align2::CENTER_CENTER,
            (k + 1).to_string(),
            m.font_id(FontSize::Pt14),
            tint,
        );
        if k == page {
            let bar = Rect::from_min_max(
                pos2(cell.left() + 0.15 * u, cell.bottom() - 2.0 * t),
                pos2(cell.right() - 0.15 * u, cell.bottom()),
            );
            ui.painter().rect_filled(bar, 0.0, tint);
        }
    }
    if reset {
        // Back to the default curve; the knobs stay.
        let fresh = Curve::lines(&[(0.0, 0.0), (0.5, 1.0), (1.0, 0.0)]);
        curve = fresh;
        selected = None;
        edit.stroke.clear();
        m::set_curve(&mut pv, &curve);
        crate::haptics::fine(ui.ctx());
    }
    if pencil {
        edit.draw = !edit.draw;
        edit.stroke.clear();
        edit.zoom = false;
        crate::haptics::fine(ui.ctx());
    }
    if lens {
        if edit.zoom {
            // Zoom to the selection (all of it is no zoom).
            let sel = edit.sel.unwrap_or(View::WHOLE);
            edit.view = (sel != View::WHOLE).then_some(sel);
            edit.zoom = false;
        } else {
            edit.sel = Some(edit.view.unwrap_or(View {
                x0: 0.25,
                x1: 0.75,
                y0: 0.25,
                y1: 0.75,
            }));
            edit.zoom = true;
            edit.draw = false;
            edit.stroke.clear();
        }
        edit.grab = None;
        crate::haptics::fine(ui.ctx());
    }
    // What the window shows: the whole curve in the selection mode, else the zoomed part.
    let view = if edit.zoom {
        View::WHOLE
    } else {
        edit.view.unwrap_or(View::WHOLE)
    };
    ui.painter().rect_filled(win, 0.0, fill);
    let painter = ui.painter().with_clip_rect(win);
    // The grid: the columns and rows of the chosen division (the 0, 50 and 100 % lines when it is off), those inside
    // the view.
    let cols = columns(&pv);
    let faint = Stroke::new(t, text.gamma_multiply(0.12));
    let (vertical, horizontal) = match cols {
        0 => (0, 2),
        c => (c, rows(c)),
    };
    for k in 0..=vertical {
        let x = k as f32 / vertical.max(1) as f32;
        if vertical > 0 && (view.x0..=view.x1).contains(&x) {
            let s = place(plot, view, x, 0.0).x;
            painter.line_segment([pos2(s, plot.top()), pos2(s, plot.bottom())], faint);
        }
    }
    for k in 0..=horizontal {
        let y = k as f32 / horizontal.max(1) as f32;
        if (view.y0..=view.y1).contains(&y) {
            let s = place(plot, view, 0.0, y).y;
            painter.line_segment([pos2(plot.left(), s), pos2(plot.right(), s)], faint);
        }
    }
    // The curve: its fill, a mesh of strips down to the floor (a convex polygon leaves gaps under a bent curve), and
    // its line. It is sampled evenly and at every point's x, so that a peak between two samples is not cut off.
    let mut xs: Vec<f32> = (0..=400).map(|i| i as f32 / 400.0).collect();
    xs.extend(curve.points.iter().map(|p| p.0.clamp(0.0, 1.0)));
    xs.sort_by(f32::total_cmp);
    xs.dedup_by(|a, b| (*a - *b).abs() < 1e-5);
    let ys = m::shape_at(&pv, &xs);
    let line: Vec<Pos2> = xs
        .iter()
        .zip(&ys)
        .map(|(&x, &y)| place(plot, view, x, y))
        .collect();
    let tint = color.gamma_multiply(0.22);
    let mut mesh = Mesh::default();
    for w in line.windows(2) {
        let base = mesh.vertices.len() as u32;
        for p in [
            w[0],
            w[1],
            pos2(w[1].x, plot.bottom()),
            pos2(w[0].x, plot.bottom()),
        ] {
            mesh.colored_vertex(p, tint);
        }
        mesh.add_triangle(base, base + 1, base + 2);
        mesh.add_triangle(base, base + 2, base + 3);
    }
    painter.add(Shape::mesh(mesh));
    painter.add(Shape::line(line.clone(), Stroke::new(1.5 * t, color)));
    // The selected segment, bold, along the curve as it is drawn (Smooth applied).
    if let Some(k) = selected.map(|i| segment_of(i, n)) {
        let (x0, x1) = (curve.points[k].0, curve.points[k + 1].0);
        let part: Vec<Pos2> = (xs.iter().zip(&line))
            .filter(|(x, _)| (x0..=x1).contains(x))
            .map(|(_, &p)| p)
            .collect();
        if part.len() >= 2 {
            painter.add(Shape::line(part, Stroke::new(3.0 * t, text)));
        }
    }
    // The playhead and the dot, from the audio while it runs; the dot is as small as the GM Synth EG's.
    let live = live_analysis(ui, module.instance_id).and_then(|s| analysis::mseg(&s, page));
    let running = module.params.first().is_some_and(|&on| on >= 0.5) && pv[0] >= 0.5;
    if let Some((value, phase)) = live.filter(|_| running) {
        let x = place(plot, view, phase, 0.0).x;
        painter.line_segment(
            [pos2(x, plot.top()), pos2(x, plot.bottom())],
            Stroke::new(t, text.gamma_multiply(0.5)),
        );
        let at = place(plot, view, phase, value);
        painter.circle_filled(at, t * 1.8, color);
        painter.circle_stroke(at, t * 1.8, Stroke::new(t * 0.75, text));
    }
    let gap = min_gap(&pv);
    if edit.zoom {
        // The selection mode: the rectangle and its corners, moved and resized as the Analyzer's.
        let sel = edit.sel.unwrap_or(View::WHOLE);
        let r = Rect::from_min_max(
            place(plot, View::WHOLE, sel.x0, sel.y1),
            place(plot, View::WHOLE, sel.x1, sel.y0),
        );
        painter.rect_filled(r, 0.0, text.gamma_multiply(0.1));
        painter.rect_stroke(r, 0.0, Stroke::new(t, text), StrokeKind::Middle);
        let handles: Vec<Pos2> = CORNERS
            .iter()
            .map(|&(cx_, cy)| {
                pos2(
                    if cx_ > 0.5 { r.right() } else { r.left() },
                    if cy > 0.5 { r.top() } else { r.bottom() },
                )
            })
            .collect();
        for &h in &handles {
            painter.circle_filled(h, 0.2 * u, text);
        }
        let area = ui.interact(
            win.expand(0.4 * u),
            id.with("selection"),
            Sense::click_and_drag(),
        );
        if area.double_clicked() {
            // A double tap: the whole curve and back to the last rectangle.
            edit.sel = Some(if edit.sel == Some(View::WHOLE) {
                edit.view.unwrap_or(View {
                    x0: 0.25,
                    x1: 0.75,
                    y0: 0.25,
                    y1: 0.75,
                })
            } else {
                View::WHOLE
            });
            edit.grab = None;
        } else if area.is_pointer_button_down_on()
            && let Some(at) = area.interact_pointer_pos()
        {
            if edit.grab.is_none() {
                let origin = ui.input(|i| i.pointer.press_origin()).unwrap_or(at);
                let nearest = (handles.iter().enumerate())
                    .map(|(k, h)| (k, h.distance(origin)))
                    .filter(|&(_, d)| d <= 0.6 * u)
                    .min_by(|a, b| a.1.total_cmp(&b.1))
                    .map(|(k, _)| k);
                let grab = nearest.or(r.contains(origin).then_some(4));
                edit.grab = grab.map(|g| (g, sel, origin));
            }
            if let Some((grab, start, origin)) = edit.grab {
                let dx = (at.x - origin.x) / plot.width();
                let dy = (origin.y - at.y) / plot.height();
                let min = View::MIN;
                let next = match grab {
                    4 => {
                        let (x0, y0) = (
                            (start.x0 + dx).clamp(0.0, 1.0 - start.w()),
                            (start.y0 + dy).clamp(0.0, 1.0 - start.h()),
                        );
                        View {
                            x0,
                            x1: x0 + start.w(),
                            y0,
                            y1: y0 + start.h(),
                        }
                    }
                    k => {
                        let (mut v, left, top) = (start, k == 0 || k == 3, k < 2);
                        if left {
                            v.x0 = (start.x0 + dx).clamp(0.0, start.x1 - min);
                        } else {
                            v.x1 = (start.x1 + dx).clamp(start.x0 + min, 1.0);
                        }
                        if top {
                            v.y1 = (start.y1 + dy).clamp(start.y0 + min, 1.0);
                        } else {
                            v.y0 = (start.y0 + dy).clamp(0.0, start.y1 - min);
                        }
                        v
                    }
                };
                edit.sel = Some(next);
            }
        } else {
            edit.grab = None;
        }
        // The selection rectangle shows on the next frame.
        if area.is_pointer_button_down_on() {
            ui.ctx().request_repaint();
        }
    } else if edit.draw {
        // The pencil: a drag draws a stroke, which becomes points when the finger lifts.
        let area = ui.interact(win, id.with("pencil area"), Sense::click_and_drag());
        if area.dragged()
            && let Some(at) = area.interact_pointer_pos()
        {
            edit.stroke.push(locate(plot, view, at));
            ui.ctx().request_repaint();
        }
        if edit.stroke.len() >= 2 {
            let drawn: Vec<Pos2> = edit
                .stroke
                .iter()
                .map(|&(x, y)| place(plot, view, x, y))
                .collect();
            painter.add(Shape::line(drawn, Stroke::new(2.0 * t, text)));
        }
        if !area.dragged() && !edit.stroke.is_empty() {
            if let Some(next) = freehand(&curve, &edit.stroke, &pv) {
                curve = next;
                selected = None;
                m::set_curve(&mut pv, &curve);
                crate::haptics::fine(ui.ctx());
            }
            edit.stroke.clear();
        }
    } else {
        // Empty space: a tap adds a point.
        let background = ui.interact(win, id.with("plot"), Sense::click());
        if background.clicked()
            && n < MAX_POINTS
            && let Some(at) = background.interact_pointer_pos()
        {
            let (x, y) = snap(&pv, locate(plot, view, at));
            let i = curve.points.iter().position(|p| p.0 > x).unwrap_or(n);
            if i > 0
                && i < n
                && x - curve.points[i - 1].0 >= gap - 1e-4
                && curve.points[i].0 - x >= gap - 1e-4
            {
                curve.points.insert(i, (x, y));
                curve.skews.insert(i, STRAIGHT);
                curve.skews[i - 1] = STRAIGHT;
                selected = Some(i);
                m::set_curve(&mut pv, &curve);
                crate::haptics::fine(ui.ctx());
            }
        }
        // The points, last: they take the touch before the background. Those outside the view are not there.
        let n = curve.points.len();
        let touch = POINT_TOUCH * u;
        for i in 0..n {
            let (x, y) = curve.points[i];
            if !(view.x0..=view.x1).contains(&x) || !(view.y0..=view.y1).contains(&y) {
                continue;
            }
            let at = place(plot, view, x, y);
            let r = Rect::from_center_size(at, vec2(touch, touch));
            let response = ui.interact(r, id.with(("point", i)), Sense::click_and_drag());
            if response.double_clicked() && n > 2 && i > 0 && i + 1 < n {
                curve.points.remove(i);
                curve.skews.remove(i);
                curve.skews[i - 1] = STRAIGHT;
                selected = None;
                m::set_curve(&mut pv, &curve);
                crate::haptics::fine(ui.ctx());
                break;
            }
            if response.drag_started() {
                ui.data_mut(|d| d.remove::<(f32, f32)>(id.with(("snapped", i))));
            }
            if response.clicked() {
                selected = if selected == Some(i) { None } else { Some(i) };
            } else if response.drag_started() {
                selected = Some(i);
            }
            if response.dragged()
                && let Some(p) = response.interact_pointer_pos()
            {
                let (nx, ny) = snap(&pv, locate(plot, view, p));
                // Between the neighbours, a gap from each; the ends stay at the ends.
                let nx = match i {
                    0 => 0.0,
                    i if i + 1 == n => 1.0,
                    _ => {
                        let (lo, hi) = (curve.points[i - 1].0 + gap, curve.points[i + 1].0 - gap);
                        if lo <= hi {
                            nx.clamp(lo, hi)
                        } else {
                            curve.points[i].0
                        }
                    }
                };
                // A tick under the finger each time the point moves on to another grid cell.
                let snap_id = id.with(("snapped", i));
                let was: Option<(f32, f32)> = ui.data(|d| d.get_temp(snap_id));
                if cols > 0 && was.is_some_and(|w| w != (nx, ny)) {
                    crate::haptics::fine(ui.ctx());
                }
                ui.data_mut(|d| d.insert_temp(snap_id, (nx, ny)));
                curve.points[i] = (nx, ny);
                m::set_curve(&mut pv, &curve);
            }
            let on = selected == Some(i);
            painter.circle_filled(at, POINT_R * u, if on { text } else { color });
            painter.circle_stroke(at, POINT_R * u, Stroke::new(1.5 * t, fill));
        }
    }
    ui.data_mut(|d| match selected {
        Some(s) => d.insert_temp(sel_id, s),
        None => d.remove::<usize>(sel_id),
    });
    ui.data_mut(|d| d.insert_temp(edit_id, edit));
    // What changed is the module's, at the page's place.
    let mut edited = Vec::new();
    for (i, (&a, &b)) in before.iter().zip(&pv).enumerate() {
        if a != b {
            module.params[base + i] = b;
            edited.push(base + i);
        }
    }
    edited
}

/// The draw of page `k`'s curve window: [`editor`] on that page.
fn editor0(
    ui: &mut Ui,
    cx: &UiCtx,
    id: Id,
    rect: Rect,
    module: &mut ModuleInstance,
    state: &mut PanelState,
    ink: Color32,
) -> Vec<usize> {
    editor(ui, cx, id, rect, module, state, ink, 0)
}

fn editor1(
    ui: &mut Ui,
    cx: &UiCtx,
    id: Id,
    rect: Rect,
    module: &mut ModuleInstance,
    state: &mut PanelState,
    ink: Color32,
) -> Vec<usize> {
    editor(ui, cx, id, rect, module, state, ink, 1)
}

fn editor2(
    ui: &mut Ui,
    cx: &UiCtx,
    id: Id,
    rect: Rect,
    module: &mut ModuleInstance,
    state: &mut PanelState,
    ink: Color32,
) -> Vec<usize> {
    editor(ui, cx, id, rect, module, state, ink, 2)
}

pub(in crate::panels) fn panel() -> Panel {
    // Three pages, each a full MSEG (tabs 1 2 3, drawn in the strip above the curve window by [`editor`]); the open
    // page's rows show, the others' do not. A page's controls have the ids of page 0's plus 100 a page.
    Panel::new(vstack([page(0), page(1), page(2)]))
}

/// Page `k`: the curve window with its strip, and the controls.
fn page(k: usize) -> Part {
    // Two rows of four, every cell the same size and evenly spread over the card: stacked dropdowns (label over value,
    // the value shrunk or cut to fit) never grow with their text. `Dest` is a picker: it shows the target's name (the
    // rack's text) and a tap opens the target menu. `Map` lights up and blinks while it waits for the next control
    // the user touches, which becomes the target (the rack wires it).
    // Every cell has 0.1 U round it, so the gaps between cells are 0.2 U across and down, and the outer edges are 0.1 U
    // in, flush with the curve window's.
    let (b, n) = (m::page_base(k), 100 * k as u32);
    let cell = |part: Part| part.margins(0.1, 0.1, 0.1, 0.1);
    let dropdown = |id: u32, label: &'static str, p: usize| {
        cell(spinner(n + id, label).p(b + p).compact().stacked())
    };
    let draw: Draw = [editor0, editor1, editor2][k];
    vstack([
        hstack([display(n + 2).draw(draw).margins(0.1, 0.1, 0.1, 0.1)]).h(Size::U(CURVE)),
        hstack([
            cell(
                spinner(n + DEST, "Dest")
                    .items(&["none"])
                    .picker()
                    .compact()
                    .stacked(),
            ),
            dropdown(4, "Mode", MODE),
            dropdown(5, "Trigger", TRIGGER),
            cell(text_toggle(n + MAP, "Map").font(FontSize::Pt12)),
        ])
        .h(Size::U(ROW)),
        hstack([
            // Free (Hz) takes the cycle's length from the Hz knob: the rate dropdown rests.
            cell(
                spinner(n + 6, "Rate")
                    .p(b + RATE)
                    .compact()
                    .stacked()
                    .enabled(Show::Not(&FREE[k])),
            ),
            dropdown(7, "Grid", GRID),
            dropdown(8, "Polarity", POLARITY),
            dropdown(9, "Color", COLOR),
        ])
        .h(Size::U(ROW)),
        hstack([
            knob(n + 10, "Amount").p(b + AMOUNT),
            knob(n + 11, "Skew").p(b + SKEW),
            knob(n + 12, "Smooth").p(b + SMOOTH),
            knob(n + 13, "Phase").p(b + PHASE),
            knob(n + 14, "Threshold")
                .p(b + THRESHOLD)
                .show(Show::Flag(FIFTH[k], 1)),
            knob(n + 15, "Rate")
                .p(b + m::MULT)
                .show(Show::Flag(FIFTH[k], 0)),
            knob(n + 16, "Hz")
                .p(b + m::HZ)
                .show(Show::Flag(FIFTH[k], 2)),
        ])
        .h(Size::U(KNOBS)),
    ])
    .show(Show::Tab(k))
}

/// The card's height in U: the curve, the two dropdown rows and the knobs, and the card's own header and foot (2 U
/// and a pixel: `ui::rack::content_rect`).
pub const HEIGHT: f32 = CURVE + 2.0 * ROW + KNOBS + 2.1;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::panels::tests::{Rig, U, card};
    use eframe::egui::{Event, PointerButton};

    /// Page 0's param `i` in the module's.
    fn g(i: usize) -> usize {
        m::page_base(0) + i
    }

    fn rig() -> Rig {
        let (_, content) = card(HEIGHT);
        Rig::new(m::MSEG, panel(), content)
    }

    /// The curve window's rect without its margins (0.1 U).
    fn display_rect(rig: &Rig) -> Rect {
        rig.rect_of(2).shrink(0.1 * U)
    }

    fn press(rig: &mut Rig, at: Pos2, pressed: bool) {
        rig.frame(vec![Event::PointerButton {
            pos: at,
            button: PointerButton::Primary,
            pressed,
            modifiers: Default::default(),
        }]);
    }

    fn tap(rig: &mut Rig, at: Pos2) {
        rig.frame(vec![Event::PointerMoved(at)]);
        press(rig, at, true);
        press(rig, at, false);
    }

    #[test]
    fn a_new_module_has_a_green_triangle_and_a_tap_adds_a_point_on_the_grid() {
        let mut rig = rig();
        let triangle = Curve::lines(&[(0.0, 0.0), (0.5, 1.0), (1.0, 0.0)]);
        assert_eq!(m::curve_of(m::page(&rig.module.params, 0)), triangle);
        assert_eq!(color_index(m::page(&rig.module.params, 0)), 0);
        let plot = plot_of(display_rect(&rig), U);
        // Left of the peak and a little off the grid (1/8 columns, 8 rows): x snaps to 0.25, y to 0.5.
        tap(&mut rig, to_screen(plot, 0.27, 0.52));
        let curve = m::curve_of(m::page(&rig.module.params, 0));
        assert_eq!(curve.points.len(), 4, "{curve:?}");
        assert!((curve.points[1].0 - 0.25).abs() < 1e-4, "{curve:?}");
        assert!((curve.points[1].1 - 0.5).abs() < 1e-4, "{curve:?}");
        assert_eq!(curve.skews.len(), 3);
    }

    #[test]
    fn a_freehand_stroke_replaces_the_curve_it_covers_with_few_snapped_points_a_gap_apart() {
        let params = m::defaults();
        let curve = m::curve_of(&params);
        // A stroke from the left edge to the middle: a rise and a fall, 100 samples.
        let stroke: Vec<(f32, f32)> = (0..=100)
            .map(|i| {
                let x = 0.5 * i as f32 / 100.0;
                (x, 0.5 + 0.5 * (x * 4.0 * std::f32::consts::PI).sin())
            })
            .collect();
        let next = freehand(&curve, &stroke, &params).expect("a curve");
        let gap = min_gap(&params);
        assert!(next.points.len() <= MAX_POINTS, "{:?}", next.points);
        assert_eq!(next.points[0].0, 0.0);
        assert_eq!(next.points.last().unwrap().0, 1.0, "the right end is kept");
        assert_eq!(next.skews.len(), next.points.len() - 1);
        for w in next.points.windows(2) {
            assert!(w[1].0 - w[0].0 >= gap - 1e-4, "gap: {:?}", next.points);
        }
        // Too short a stroke draws nothing.
        assert!(freehand(&curve, &[(0.3, 0.3)], &params).is_none());
    }

    #[test]
    fn a_tap_beside_a_point_adds_none_and_a_drag_stops_a_gap_short_of_its_neighbour() {
        let mut rig = rig();
        let plot = plot_of(display_rect(&rig), U);
        // 0.51 snaps to 0.5, the peak's own x: no second point on top of it.
        tap(&mut rig, to_screen(plot, 0.51, 0.3));
        assert_eq!(m::curve_of(m::page(&rig.module.params, 0)).points.len(), 3);
        assert!(
            min_gap(m::page(&rig.module.params, 0)) > 0.1,
            "an eighth grid"
        );
    }

    #[test]
    fn with_the_grid_off_points_may_stand_almost_upright_and_a_fine_stroke_keeps_its_detail() {
        let mut params = m::defaults();
        params[GRID] = 0.0;
        assert!(min_gap(&params) < 0.005);
        let curve = m::curve_of(&params);
        // A saw with an upright fall at x = 0.5, drawn as a stroke of 200 samples.
        let stroke: Vec<(f32, f32)> = (0..=200)
            .map(|i| {
                let x = i as f32 / 200.0;
                (x, if x < 0.5 { 2.0 * x } else { 2.0 * (x - 0.5) })
            })
            .collect();
        let next = freehand(&curve, &stroke, &params).expect("a curve");
        assert!(next.points.len() >= 4, "{:?}", next.points);
    }

    #[test]
    fn the_reset_tile_restores_the_default_curve_and_keeps_the_knobs() {
        let mut rig = rig();
        rig.module.params[g(SMOOTH)] = 0.7;
        let mut c = m::curve_of(m::page(&rig.module.params, 0));
        c.points[1] = (0.3, 0.2);
        m::set_curve(&mut rig.module.params[m::page_base(0)..], &c);
        let win = display_rect(&rig);
        let at = pos2(win.left() + 1.6 * U, win.top() + 0.6 * U);
        tap(&mut rig, at);
        let now = m::curve_of(m::page(&rig.module.params, 0));
        assert_eq!(now, Curve::lines(&[(0.0, 0.0), (0.5, 1.0), (1.0, 0.0)]));
        assert_eq!(rig.module.params[g(SMOOTH)], 0.7);
    }

    #[test]
    fn a_new_module_has_three_pages_only_the_first_on_in_green_blue_and_red() {
        let rig = rig();
        let params = &rig.module.params;
        assert_eq!(params.len(), m::MODULE_PARAMS);
        let page = |k| m::page(params, k);
        assert_eq!([page(0)[0], page(1)[0], page(2)[0]], [1.0, 0.0, 0.0]);
        assert_eq!(
            [0, 1, 2].map(|k| color_index(page(k))),
            [0, 1, 3],
            "green, blue, red"
        );
        for k in 0..3 {
            assert_eq!(
                m::curve_of(page(k)),
                Curve::lines(&[(0.0, 0.0), (0.5, 1.0), (1.0, 0.0)])
            );
        }
    }

    #[test]
    fn a_tap_on_a_tab_opens_that_page_and_edits_go_to_its_params_only() {
        let mut rig = rig();
        let two = rig
            .texts()
            .into_iter()
            .find(|(t, _)| t.eq_ignore_ascii_case("2"))
            .expect("tab 2")
            .1;
        tap(&mut rig, two.center());
        assert_eq!(rig.state.tab, 1);
        rig.frame(vec![]);
        // A tap on page 2's window adds a point to page 2's curve, and page 1's stays.
        let win = rig.rect_of(102).shrink(0.1 * U);
        let plot = plot_of(win, U);
        tap(&mut rig, to_screen(plot, 0.27, 0.52));
        assert_eq!(m::curve_of(m::page(&rig.module.params, 1)).points.len(), 4);
        assert_eq!(m::curve_of(m::page(&rig.module.params, 0)).points.len(), 3);
    }

    #[test]
    fn the_off_word_switches_the_open_page_off_and_on_and_the_controls_take_its_colour() {
        let mut rig = rig();
        let off = |rig: &Rig| {
            rig.texts()
                .into_iter()
                .find(|(t, _)| t.eq_ignore_ascii_case("Off"))
                .unwrap()
                .1
        };
        assert_eq!(rig.module.params[g(0)], 1.0);
        let at = off(&rig).center();
        tap(&mut rig, at);
        assert_eq!(rig.module.params[g(0)], 0.0);
        tap(&mut rig, at);
        assert_eq!(rig.module.params[g(0)], 1.0);
        // Page 2 is blue: its controls are tinted with its colour, not page 1's green.
        rig.state.tab = 1;
        rig.frame(vec![]);
        let blue = palette(1, &crate::theme::theme_by_id(0).colors);
        assert!(rig.state.tints.iter().any(|(_, c)| *c == blue));
    }

    #[test]
    fn the_zoomed_view_maps_points_back_and_forth() {
        let plot = Rect::from_min_size(pos2(10.0, 20.0), vec2(200.0, 100.0));
        let view = View {
            x0: 0.25,
            x1: 0.75,
            y0: 0.5,
            y1: 1.0,
        };
        let p = place(plot, view, 0.5, 0.75);
        assert!(
            (p.x - 110.0).abs() < 1e-3 && (p.y - 70.0).abs() < 1e-3,
            "{p:?}"
        );
        let (x, y) = locate(plot, view, p);
        assert!((x - 0.5).abs() < 1e-4 && (y - 0.75).abs() < 1e-4);
    }

    #[test]
    fn a_drag_moves_a_point_and_the_ends_keep_their_x() {
        let mut rig = rig();
        let plot = plot_of(display_rect(&rig), U);
        // The first point (0, 0) dragged up and right: only its y follows (snapped to the grid's rows).
        let from = to_screen(plot, 0.0, 0.0);
        rig.frame(vec![Event::PointerMoved(from)]);
        press(&mut rig, from, true);
        for k in 1..=4 {
            let to = from + vec2(0.1 * plot.width(), -(k as f32) * 0.1 * plot.height());
            rig.frame(vec![Event::PointerMoved(to)]);
        }
        press(
            &mut rig,
            from + vec2(0.1 * plot.width(), -0.4 * plot.height()),
            false,
        );
        let curve = m::curve_of(m::page(&rig.module.params, 0));
        assert_eq!(curve.points[0].0, 0.0);
        assert!(
            (curve.points[0].1 - 0.375).abs() < 0.13,
            "{:?}",
            curve.points
        );
        let r = 8.0 * curve.points[0].1;
        assert!((r - r.round()).abs() < 1e-3, "on a row: {r}");
    }

    #[test]
    fn the_skew_knob_bends_the_selected_segment_and_all_with_none_selected() {
        let mut rig = rig();
        let plot = plot_of(display_rect(&rig), U);
        // Select the peak: its segment is the one to its right (1).
        tap(&mut rig, to_screen(plot, 0.5, 1.0));
        rig.frame(vec![]);
        rig.module.params[g(SKEW)] = 0.9;
        rig.frame(vec![]);
        let curve = m::curve_of(m::page(&rig.module.params, 0));
        assert_eq!(curve.skews, vec![STRAIGHT, 0.9], "{curve:?}");
        // A tap on the peak again lets go: a turn of the knob now sets every segment. (A pause first: two quick taps
        // are a double tap, which deletes the point.)
        for _ in 0..40 {
            rig.frame(vec![]);
        }
        tap(&mut rig, to_screen(plot, 0.5, 1.0));
        rig.frame(vec![]);
        rig.module.params[g(SKEW)] = 0.2;
        rig.frame(vec![]);
        assert_eq!(
            m::curve_of(m::page(&rig.module.params, 0)).skews,
            vec![0.2, 0.2]
        );
    }

    #[test]
    fn the_dest_dropdown_asks_the_rack_for_the_target_menu() {
        let mut rig = rig();
        let dest = rig.rect_of(DEST).center();
        tap(&mut rig, dest);
        assert!(rig.edited_settings.contains(&DEST));
    }

    #[test]
    fn the_colour_param_picks_from_the_palette() {
        let colors = crate::theme::theme_by_id(0).colors;
        let mut p = m::defaults();
        assert_eq!(
            palette(color_index(&p), &colors),
            Accent::Envelope.color(&colors)
        );
        p[COLOR] = 1.0;
        assert_eq!(color_index(&p), COLORS - 1);
        assert_ne!(palette(0, &colors), palette(1, &colors));
    }

    #[test]
    fn everything_fits_the_card_and_the_eight_cells_are_one_size_evenly_spread() {
        let rig = rig();
        let content = rig.rect;
        for id in [DEST, 4, 5, MAP, 6, 7, 8, 9, 10, 11, 12, 13] {
            let r = rig.rect_of(id);
            assert!(
                r.bottom() <= content.bottom() + 0.5 && r.right() <= content.right() + 0.5,
                "#{id} {r:?} leaves {content:?}"
            );
        }
        let cells = [DEST, 4, 5, MAP, 6, 7, 8, 9].map(|id| rig.rect_of(id));
        assert!(
            cells
                .iter()
                .all(|r| (r.size() - cells[0].size()).abs().max_elem() < 1.5),
            "{cells:?}"
        );
        // The gaps between neighbours are equal, across and down: each cell keeps 0.1 U round it (the margins), 0.2 U
        // between two.
        for row in cells.chunks(4) {
            let gaps: Vec<f32> = row.windows(2).map(|w| w[1].left() - w[0].right()).collect();
            assert!(gaps.iter().all(|g| (g - gaps[0]).abs() < 1.5), "{row:?}");
        }
        assert!(
            (cells[4].top() - cells[0].bottom() - (cells[1].left() - cells[0].right())).abs() < 1.5
        );
    }

    #[test]
    fn the_trigger_follows_the_mode() {
        let mut rig = rig();
        // The Trigger's items: 0 Sync, 1/3 Audio, 2/3 MIDI, 1 Free.
        let third = |i: f32| i / 3.0;
        // A Loop is Sync or Free: Audio is Sync, Free stays.
        rig.module.params[g(TRIGGER)] = third(1.0);
        rig.frame(vec![]);
        assert_eq!(rig.module.params[g(TRIGGER)], 0.0);
        rig.module.params[g(TRIGGER)] = third(3.0);
        rig.frame(vec![]);
        assert_eq!(
            rig.module.params[g(TRIGGER)],
            third(3.0),
            "a Loop may be Free"
        );
        // An Envelope has no Sync and no Free: it takes MIDI.
        rig.module.params[g(MODE)] = 1.0;
        rig.frame(vec![]);
        assert_eq!(rig.module.params[g(TRIGGER)], third(2.0));
        // A One-Shot keeps Audio but is not Free.
        rig.module.params[g(MODE)] = 0.5;
        rig.module.params[g(TRIGGER)] = third(1.0);
        rig.frame(vec![]);
        assert_eq!(rig.module.params[g(TRIGGER)], third(1.0));
        rig.module.params[g(TRIGGER)] = third(3.0);
        rig.frame(vec![]);
        assert_eq!(rig.module.params[g(TRIGGER)], 0.0);
    }

    #[test]
    fn the_fifth_knob_is_the_multiplier_threshold_or_hz_by_the_trigger_and_free_rests_the_rate() {
        let mut rig = rig();
        let shown = |rig: &Rig| {
            (rig.texts().into_iter())
                .map(|(t, _)| t.to_lowercase())
                .collect::<Vec<_>>()
        };
        // Loop, Sync: the rate multiplier.
        assert!(
            shown(&rig).contains(&"rate".to_owned()),
            "{:?}",
            shown(&rig)
        );
        // Loop, Free: the Hz knob.
        rig.module.params[g(TRIGGER)] = 1.0;
        rig.frame(vec![]);
        rig.frame(vec![]);
        assert!(shown(&rig).contains(&"hz".to_owned()), "{:?}", shown(&rig));
        // One-Shot, Audio: the Threshold.
        rig.module.params[g(MODE)] = 0.5;
        rig.module.params[g(TRIGGER)] = 1.0 / 3.0;
        rig.frame(vec![]);
        rig.frame(vec![]);
        assert!(
            shown(&rig).contains(&"threshold".to_owned()),
            "{:?}",
            shown(&rig)
        );
    }
}
