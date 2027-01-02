//! The playlist / clip-editor split: the playlist, a gap, then the bottom clip editor under its colour band. The clip
//! editors (piano roll, drum, automation and audio editors) open under the playlist, not over it; the mixer still
//! replaces both.
//!
//! - The playlist gets the view's height × the split fraction f (the window has no top margin here). A 4 px
//!   `background` gap follows. The clip editor gets the rest, at least 3 U (the editor's floor wins on a short view):
//!   first a band t tall in the current channel's colour ([`band`]), then the editor itself.
//! - The editors may fill the window. A playlist shorter than its ruler is snapped to 0, with no gap under it: the
//!   band is then the coloured line at the window's top, and the app does not draw the playlist (nothing of it takes
//!   touches or the focus over the editor).
//! - Editors open fully expanded, or on half the view when the app has `half_open` set (the app does; Tag 4, [`OPEN_SPLIT`]:
//!   the playlist keeps the top half, the editor fits its content into the other). Every opening from the playlist (or the
//!   mixer) goes there, whatever the ribbon left; a ribbon drag resizes it by hand, a switch between editors keeps the split.
//! - f moves toward its target with the rack's law (half the way a frame at 60 fps), snapping within 1/height px.
//! - Opening an editor animates f from 1 to 0. Closing the editor puts f back to 1 at once.
//! - While f moves, the editor is laid out at its settled size and slides up under the playlist, shown (clipped) only
//!   in the rest of the view: so the piano roll centres its notes, and every editor its rows, for the size it keeps.
//! - While an editor shows, a 0.5 U shadow lies over the playlist's bottom edge, clipped to the playlist ([`shadow`]).
//!
//! The close ribbon on the band serves every bottom editor ([`ribbon`]): a tap closes the editor, a vertical drag
//! resizes the split, and (PR #87) a sideways drag moves the ribbon along the band, out of the way of the editor's
//! tabs (its place is kept in `Settings`).

use eframe::egui::{Color32, Id, Painter, Rect, Sense, Ui, pos2, vec2};

use crate::icons::{IconId, draw_icon};
use crate::metrics::Metrics;
use crate::theme::Rgba;
use crate::ui::buttons::gradient;
use crate::ui::main_screen::CLEAR_U;
use crate::ui::timeline::ruler_h;
use crate::ui::{UiCtx, step_seq, widgets};

/// The clip editor's minimum height, in U.
const MIN_U: f32 = 3.0;
/// The least an editor in the housing works in with the playlist over it, and the most its height changes in one frame
/// while its block opens, in U ([`Split::fit_housed`]).
const HOUSED_MIN_U: f32 = 9.0;
const HOUSED_STEP_U: f32 = 3.0;
/// The height everything opens at in the housing, in U: one module of the standard height with the rack's head over it
/// (owner, build 4); and the next place it snaps to, two of them or one double module.
pub const ONE_U: f32 = 15.85;
pub const TWO_U: f32 = 29.55;
/// An editor pulled below this share of the least it works in closes as it is let go.
const CLOSES: f32 = 0.6;
/// The gap between them, in device px.
const GAP_PX: f32 = 4.0;
/// The close ribbon: its size and bottom corners' radius, in U; how far its touch area reaches past it left, right and
/// below; its right edge's place, left of the logo (from the screen's right edge) or in from the editor's.
const RIBBON: [f32; 2] = [1.5, 1.3];
const RIBBON_R: f32 = 0.3;
const RIBBON_REACH: f32 = 0.3;
const RIBBON_LOGO: f32 = 4.4;
const RIBBON_EDGE: f32 = 1.8;
/// An editor whose top is this far below the view's (in U) has the menu key's height over it: its ribbon goes on to
/// the edge, over the first figure's way.
const RIBBON_CLEAR: [f32; 2] = [1.5, 3.0];
/// How near its own height an editor that is pulled is held, and lets go again, in U ([`magnet`]).
const MAGNET_U: [f32; 2] = [0.6, 1.5];
/// How far in from the editor area's left edge a sideways drag keeps the ribbon, in U: its touch area 0.25 U clear of
/// the ruler row's top-left cell, the editors' Snap (1.5 U) or the step sequencer's SWING (3 U; #114).
const RIBBON_INSET: f32 = step_seq::HEADER_W + CLEAR_U + RIBBON_REACH;
/// A ribbon drag's playlist floor, in U; the rubber band's give past either floor; a last move longer than this many
/// U is a flick, which counts ten times.
pub const PLAYLIST_MIN_U: f32 = 2.5;
const RUBBER: f32 = 0.1;
const FLICK_U: f32 = 0.25;
/// The shadow over the playlist's bottom edge: its height in U and its alpha at the edge.
const SHADOW_U: f32 = 0.5;
const SHADOW_ALPHA: f32 = 0.18;

/// The split fraction `f` and its `target`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Split {
    pub f: f32,
    pub target: f32,
}

/// The share of the view the playlist keeps when an editor opens on half the view ([`crate::ui::main_screen::MainScreen::half_open`]):
/// half, so that both can be seen and the editor's content (notes, curve) is fitted into its half. A ribbon drag
/// resizes it by hand, and a switch between editors keeps it.
pub const OPEN_SPLIT: f32 = 0.5;

/// The context flag the app sets each frame (`half_open`): a freshly opened editor fits its content into its view.
pub fn fit_content_id() -> Id {
    Id::new("fit_editor_content")
}

/// Closed: the playlist alone, the next opening going to 0 (module docs).
impl Default for Split {
    fn default() -> Self {
        Self {
            f: 1.0,
            target: 0.0,
        }
    }
}

/// The share of the room between the head and the transport the half open rack has, with no keys open, and the most an
/// editor in the housing takes as it opens (its block folded).
pub const HOME_SHARE: f32 = 0.705;

impl Split {
    /// [`Self::layout`] for an editor in the housing: no band and no gap, its frame stands on the playlist. Lower than
    /// `least` nothing in it is squeezed any more: it goes down behind the transport as one piece.
    pub fn housed(&self, view: Rect, (least, home): (f32, f32), m: &Metrics) -> (Rect, Rect, Rect) {
        let top = |f: f32| m.round_px(view.top() + f * view.height());
        let shown = view.with_min_y(top(self.f));
        // Up to `home`, the height it opens at, it comes in whole; between its places it is as high as it stands now, as
        // under a hand: laid out for the place it heads for, its foot would jump there at once.
        let settled = view.bottom() - top(self.target);
        let least = m.round_px(least.min(view.height()));
        let tall = shown.height().max(settled.min(m.round_px(home))).max(least);
        let editor = shown.with_max_y(shown.top() + tall);
        // The playlist goes on behind the frame's round corners.
        let under = (shown.top() + m.u(0.5)).min(view.bottom());
        let playlist = match self.f <= 0.0 {
            true => view.with_max_y(view.top()),
            false => view.with_max_y(under),
        };
        (playlist, editor, shown)
    }

    /// The view got another height, from `was` points to `now`: the editor keeps its own, and the song over it gives way.
    pub fn keep(&mut self, was: f32, now: f32) {
        if was <= 0.0 || now <= 0.0 || was == now {
            return;
        }
        for f in [&mut self.f, &mut self.target] {
            if *f > 0.0 && *f < 1.0 {
                *f = ((*f * was + now - was) / now).clamp(0.0, 1.0);
            }
        }
    }

    /// Heads for an editor in the housing `h` points tall ([`Self::fit`]); at once while its block `moves`, which pushes
    /// it up with it.
    pub fn fit_housed(&mut self, h: f32, moves: bool, view: Rect, m: &Metrics) {
        // It never fills the view for want of a little room: the playlist keeps its least height, and the editor has the
        // rest while that is enough to work in.
        let least = m.u(PLAYLIST_MIN_U);
        // One that needs no more than a few rows (a new kit's) stays that low.
        let rest = (view.height() - h).max(least);
        let (was, settled) = (self.target, self.f == self.target);
        self.target = match view.height() - least >= m.u(HOUSED_MIN_U) {
            true => rest / view.height(),
            false => 0.0,
        };
        if settled && (moves || (self.target - was).abs() * view.height() < m.u(HOUSED_STEP_U)) {
            self.f = self.target;
        }
    }

    /// One frame of the split while a clip `editor` shows or not, in a view `height_px` device pixels tall. Returns
    /// whether it is still moving. With none it is the default, so the next opening goes to 0 (editors open fully
    /// expanded).
    pub fn step(&mut self, editor: bool, height_px: f32, step: f32) -> bool {
        if !editor {
            *self = Self::default();
            return false;
        }
        self.f = crate::ui::rack::slide(self.f, self.target, height_px, step);
        self.f != self.target
    }

    /// Heads for an editor `h` points tall in `view`: the playlist has the rest, or nothing where that is too low.
    pub fn fit(&mut self, h: f32, view: Rect, m: &Metrics) {
        let rest = view.height() - h - m.t() - GAP_PX / m.ppp();
        self.target = match rest >= m.u(PLAYLIST_MIN_U) {
            true => rest / view.height(),
            false => 0.0,
        };
    }

    /// The split of an editor that fills the view, as far on its way there as this one is on its own.
    pub fn whole(&self) -> Self {
        let way = 1.0 - self.target;
        let f = if way > 0.0 {
            (self.f - self.target) / way
        } else {
            0.0
        };
        Self {
            f: f.clamp(0.0, 1.0),
            target: 0.0,
        }
    }

    /// This frame's rects in the view `view`: the playlist at f; the clip editor at the target's size, moved down to
    /// the rest of the view; and that rest, the part of the editor shown. The editor and its shown part start below
    /// the colour band, t tall at the top of the rest ([`band`]).
    pub fn layout(&self, view: Rect, m: &Metrics) -> (Rect, Rect, Rect) {
        let (playlist, shown) = split_rects(view, self.f, m);
        let settled = split_rects(view, self.target, m).1;
        let editor = settled.translate(vec2(0.0, shown.top() - settled.top()));
        let below = |r: Rect| r.with_min_y((r.top() + m.t()).min(r.bottom()));
        (playlist, below(editor), below(shown))
    }
}

/// Where `raw` is held by the place `home`: on it while near, and free again a little further out, without a jump.
pub fn magnet(raw: f32, home: f32, m: &Metrics) -> f32 {
    let [near, far] = MAGNET_U.map(|r| m.u(r));
    let off = raw - home;
    match off.abs() {
        d if d >= far => raw,
        d if d <= near => home,
        d => home + off.signum() * (d - near) * far / (far - near),
    }
}

/// Whether a pull let go at `raw` ends on `home` ([`magnet`]).
pub fn held(raw: f32, home: f32, m: &Metrics) -> bool {
    (raw - home).abs() < m.u(MAGNET_U[1])
}

/// The colour band over the editor that starts at `editor_top`: t tall, across `view`'s width, right above it, in
/// `color` (the current channel's, `menuFill` without one). Not interactive.
pub fn band(painter: &Painter, view: Rect, editor_top: f32, color: Color32, m: &Metrics) {
    let band = Rect::from_x_y_ranges(view.x_range(), editor_top - m.t()..=editor_top);
    painter.rect_filled(band, 0.0, color);
}

/// The shadow over the bottom edge of the `playlist` while an editor shows: black from α 0 to 0.18 down its last 0.5 U,
/// clipped to the playlist.
pub fn shadow(painter: &Painter, playlist: Rect, m: &Metrics) {
    if playlist.height() <= 0.0 {
        return;
    }
    let top = (playlist.bottom() - m.u(SHADOW_U)).max(playlist.top());
    let rect = Rect::from_x_y_ranges(playlist.x_range(), top..=playlist.bottom());
    let edge = Color32::from_black_alpha((SHADOW_ALPHA * 255.0).round() as u8);
    let painter = painter.with_clip_rect(painter.clip_rect().intersect(playlist));
    gradient(&painter, rect, Color32::TRANSPARENT, edge);
}

/// Where an editor's top strip ends, clear of the close ribbon's touch area ([`ribbon`]) in the editor area `view` on a
/// window whose right edge is `screen_right`: the touch area's left edge, its reach left of the ribbon (the drum mixer's
/// page tabs end there, GitHub #71), with the ribbon `shift` U along the band from its home
/// (`Settings::editor_ribbon_shift`), kept as [`ribbon`] keeps it.
pub fn ribbon_room(view: Rect, screen_right: f32, shift: f32, m: &Metrics) -> f32 {
    let home = ribbon_x(view, view.top(), screen_right, m);
    let (lo, hi) = ribbon_shifts(view, home, m);
    m.floor_px(home + m.u(shift.max(lo).min(hi))) - m.u(RIBBON_REACH)
}

/// How far, in U from its home, a sideways drag may move the close ribbon in the editor area `view`: in to
/// [`RIBBON_INSET`] from the band's left edge, and no further right than home, which already sits next to the logo.
/// Keep a shift in it with `max` then `min` rather than `clamp`: a view too narrow for the ribbon's home (a small
/// window) leaves lo above hi, and `f32::clamp` panics on that.
fn ribbon_shifts(view: Rect, home: f32, m: &Metrics) -> (f32, f32) {
    ((view.left() + m.u(RIBBON_INSET) - home) / m.u(1.0), 0.0)
}

/// The close ribbon's home left edge, on a device pixel: 1.8 U in from `view`'s right, and at a height with the menu key
/// left of it (4.4 U in from the window's right); between the two on the way down.
fn ribbon_x(view: Rect, editor_top: f32, screen_right: f32, m: &Metrics) -> f32 {
    let outer = view.right() - m.u(RIBBON_EDGE);
    let inner = (screen_right - m.u(RIBBON_LOGO)).min(outer);
    let [from, to] = RIBBON_CLEAR.map(|r| m.u(r));
    let way = ((editor_top - view.top() - from) / (to - from)).clamp(0.0, 1.0);
    m.floor_px(inner + (outer - inner) * way)
}

/// A ribbon press, between frames: the playlist's height at the press and the ribbon's place then, whether the touch
/// has left its calm zone and which way it went (sideways moves the ribbon, up and down resizes the split), the
/// finger's height for the playlist (unclamped) and its last move, in points.
#[derive(Clone, Copy, Debug)]
struct Grab {
    from: f32,
    shift: f32,
    moved: bool,
    sideways: bool,
    dragging: bool,
    raw: f32,
    last: f32,
}

/// What a pull feels as the edge falls into its place (`now` and not `was`) and as it comes loose again.
pub(crate) fn snapped(ui: &Ui, was: bool, now: bool) {
    match (was, now) {
        (false, true) => crate::haptics::play(ui.ctx(), crate::haptics::Kind::Snap),
        (true, false) => crate::haptics::play(ui.ctx(), crate::haptics::Kind::Detent),
        _ => {}
    }
}

/// The places an editor in the housing snaps to in `view` ([`pull`]), as shares: `home`, the height it opens at (its
/// block's `page` stands under that), then one module's height and two.
pub fn places(home: f32, page: f32, view: Rect, m: &Metrics) -> Vec<f32> {
    places_by([home + page, m.u(ONE_U), m.u(TWO_U)], view, m)
}

/// [`places`] for these heights, in points.
pub fn places_by(heights: [f32; 3], view: Rect, m: &Metrics) -> Vec<f32> {
    let h = view.height();
    let mut out: Vec<f32> = Vec::new();
    for tall in heights {
        let rest = h - tall;
        // One that stands nearly where another does would only stutter.
        let near = |f: &f32| (f * h - rest).abs() < m.u(MAGNET_U[1] * 1.5);
        if rest >= m.u(PLAYLIST_MIN_U) && !out.iter().any(near) {
            out.push(rest / h);
        }
    }
    out
}

/// Where a pull of `raw` stands between the `places` (points): held by the nearest one ([`magnet`]).
pub fn among(raw: f32, places: &[f32], m: &Metrics) -> f32 {
    let near = |a: &&f32, b: &&f32| (*a - raw).abs().total_cmp(&(*b - raw).abs());
    let nearest = places.iter().min_by(near);
    nearest.map_or(raw, |&at| magnet(raw, at, m))
}

/// The widget of the handle over the editor ([`pull`]).
pub(crate) fn rim_id() -> Id {
    Id::new("editor_rim")
}

/// The housing's rim over the editor at `editor_top` in `view` as the handle that pulls it: the playlist's height follows
/// the finger, held a little at each of the `places` ([`places`]). A flick goes on to the next one in its direction, and
/// past the last one to the whole view or away; let go slowly it stays where it is, on a place near it, or closes when it
/// is well below the `least` it works in. Returns whether it closes and whether a finger holds it.
pub fn pull(
    ui: &mut Ui,
    split: &mut Split,
    places: (&[f32], f32),
    (view, editor_top): (Rect, f32),
    cx: &UiCtx,
) -> (bool, bool) {
    let rim = crate::ui::housing::rim(view.with_min_y(editor_top), cx.m);
    pull_by(ui, (rim_id(), rim), split, places, view, cx)
}

/// [`pull`] for whatever stands in the housing over the transport, taken by `rim`, the widget `id`.
pub fn pull_by(
    ui: &mut Ui,
    (id, rim): (Id, Rect),
    split: &mut Split,
    (places, least): (&[f32], f32),
    view: Rect,
    cx: &UiCtx,
) -> (bool, bool) {
    let m = cx.m;
    let response = ui.interact(rim, id, Sense::drag());
    let h = view.height();
    if h <= 0.0 {
        return (false, false);
    }
    if response.drag_started() {
        crate::haptics::play(ui.ctx(), crate::haptics::Kind::DragStart);
        let from = split.f * h;
        ui.data_mut(|d| d.insert_temp(id, (from, 0.0_f32, from)));
    }
    let Some((raw, last, from)) = ui.data(|d| d.get_temp::<(f32, f32, f32)>(id)) else {
        return (false, false);
    };
    // In points down from the view's top.
    let tops: Vec<f32> = places.iter().map(|f| f * h).collect();
    let dy = response.drag_delta().y;
    let raw = raw + dy;
    let last = if response.dragged() && dy != 0.0 {
        dy
    } else {
        last
    };
    if response.dragged() {
        ui.data_mut(|d| d.insert_temp(id, (raw, last, from)));
        let shown = among(raw.clamp(0.0, h - m.u(1.0)), &tops, m);
        let on = |at: f32| tops.iter().any(|t| (t - at).abs() < 0.01);
        // A click as it falls in, a tick as it comes loose.
        snapped(ui, on(split.f * h), on(shown));
        let f = shown / h;
        *split = Split { f, target: f };
        return (false, true);
    }
    ui.data_mut(|d| d.remove::<(f32, f32, f32)>(id));
    let low = (h - least.min(h)).max(0.0);
    let flicked = last.abs() > m.u(FLICK_U);
    let lowest = tops.iter().copied().fold(0.0, f32::max);
    let end = match flicked {
        true if last < 0.0 => (tops.iter().copied())
            .filter(|t| *t < raw - 1.0)
            .fold(0.0, f32::max),
        // A flick from high up stops at its own height, unless it went well past it; one from there closes it.
        true if raw >= lowest - 1.0
            && (from >= lowest - 1.0 || raw > lowest + m.u(MAGNET_U[1])) =>
        {
            return (true, false);
        }
        true => (tops.iter().copied())
            .filter(|t| *t > raw + 1.0)
            .fold(f32::INFINITY, f32::min)
            .min(lowest),
        false if h - raw < CLOSES * least.min(h) => return (true, false),
        false => match tops.iter().find(|&&at| held(raw, at, m)) {
            Some(&at) => at,
            None if raw < m.u(PLAYLIST_MIN_U) => 0.0,
            None => raw.min(low),
        },
    };
    split.target = end / h;
    // It falls into its place with a click of its own, unless it stood there already.
    let falls = tops.contains(&end) && (split.f - split.target).abs() * h > 0.5;
    let kind = match falls {
        true => crate::haptics::Kind::Snap,
        false => crate::haptics::Kind::DragEnd,
    };
    crate::haptics::play(ui.ctx(), kind);
    ui.ctx().request_repaint();
    (false, false)
}

/// The close ribbon of the bottom editors, under the colour band over the editor at `editor_top` in `view` (the editor
/// area, left of the rack), `screen_right` the window's right edge, in the channel colour `fill`:
/// - 1.5 U × 1.3 U from the band's bottom, its left edge at min(screen right − 4.4 U, view right − 1.8 U) (just left
///   of the logo at full width) moved by `shift` U along the band; square top corners and 0.3 U bottom ones; icon 87
///   (down chevron) in the best-contrasting theme colour of the fill; hovered, the fill × 1.25. Its touch area reaches
///   0.3 U past it left, right and below.
/// - A tap (no move past 0.5 U) returns true: the host closes the editor (the playlist alone, the clip kept, no undo
///   step).
/// - The first axis past the calm zone decides what a drag does. More sideways than up and down moves the ribbon along
///   the band, kept between 3.55 U in from the editor area's left edge (clear of the ruler row's top-left cell, #114)
///   and its home by the logo, and writes its place to `shift`, which the host keeps in `Settings`. More up and down moves the split: the
///   playlist's height at the press plus the drag, with a rubber band (× 0.1) below the 2.5 U playlist floor and past
///   the 3 U editor floor. The last move counts ten times when over 0.25 U (a flick). Let go below the playlist floor
///   the editor fills the view (f = 0); past the editor floor it closes (returns true); else the split stays there.
///
/// `fit`: the split's f at which the editor has the height that fits it, where a pull is held a little ([`magnet`]).
#[allow(clippy::too_many_arguments)]
pub fn ribbon(
    ui: &mut Ui,
    split: &mut Split,
    fit: Option<f32>,
    (view, editor_top): (Rect, f32),
    screen_right: f32,
    color: Rgba,
    shift: &mut f32,
    cx: &UiCtx,
) -> bool {
    let (c, m) = (&cx.theme.colors, cx.m);
    let size = vec2(m.u(RIBBON[0]), m.u(RIBBON[1]));
    let base = ribbon_x(view, editor_top, screen_right, m);
    // Where the ribbon opens, and how far a drag may take it. Only a drag writes the place: a narrow window (or a
    // rotation) shows it clamped and keeps it.
    let (lo_shift, hi_shift) = ribbon_shifts(view, base, m);
    let shown = shift.max(lo_shift).min(hi_shift);
    let left = base + m.u(shown);
    let rect = Rect::from_min_size(pos2(m.floor_px(left), editor_top), size);
    let reach = m.u(RIBBON_REACH);
    let touch = Rect::from_min_max(rect.min - vec2(reach, 0.0), rect.max + vec2(reach, reach));
    let id = Id::new("editor_close");
    let response = crate::ui::focus::interact(ui, touch, id, Sense::click_and_drag());
    let h = view.height();
    let (gap, lo) = (GAP_PX / m.ppp(), m.u(PLAYLIST_MIN_U));
    let hi = (h - gap - m.u(MIN_U)).max(lo);
    let mut closed = false;
    let grab = ui.data(|d| d.get_temp::<Grab>(id));
    if response.drag_started() {
        let from = split_rects(view, split.f, m).0.height();
        let grab = Grab {
            from,
            shift: shown,
            moved: false,
            sideways: false,
            dragging: false,
            raw: from,
            last: 0.0,
        };
        ui.data_mut(|d| d.insert_temp(id, grab));
    } else if let Some(mut grab) = grab {
        if response.dragged() {
            let total = response.total_drag_delta().unwrap_or_default();
            let calm = m.u(crate::ui::gesture::CALM_U);
            if !grab.moved && total.length() > calm {
                grab.moved = true;
                grab.sideways = total.x.abs() > total.y.abs();
            }
            if grab.sideways {
                // Sideways: the ribbon moves along the band, and the split stays where it was.
                *shift = (grab.shift + total.x / m.u(1.0))
                    .max(lo_shift)
                    .min(hi_shift);
            } else {
                grab.dragging |= total.y.abs() > calm;
                if grab.dragging && h > 0.0 {
                    grab.last = grab.from + total.y - grab.raw;
                    grab.raw = grab.from + total.y;
                    let mut shown = rubber(grab.raw, lo, hi);
                    if let Some(home) = fit.map(|f| f * h) {
                        let (was, on) = (split.f * h == home, magnet(shown, home, m));
                        snapped(ui, was, on == home);
                        shown = on;
                    }
                    *split = Split {
                        f: shown / h,
                        target: shown / h,
                    };
                }
            }
            ui.data_mut(|d| d.insert_temp(id, grab));
        }
        if response.drag_stopped() {
            ui.data_mut(|d| d.remove::<Grab>(id));
            if !grab.moved {
                closed = true;
            } else if grab.dragging && h > 0.0 {
                let flick = if grab.last.abs() > m.u(FLICK_U) {
                    9.0 * grab.last
                } else {
                    0.0
                };
                let end = grab.raw + flick;
                if end < lo {
                    // Slides the rest of the way (the split's own easing) instead of jumping to the full view.
                    *split = Split {
                        f: split.f,
                        target: 0.0,
                    };
                } else if end > hi {
                    closed = true;
                } else if let Some(home) = fit.filter(|f| held(end, f * h, m)) {
                    *split = Split {
                        f: split.f,
                        target: home,
                    };
                } else {
                    *split = Split {
                        f: end / h,
                        target: end / h,
                    };
                }
            }
        }
    }
    closed |= response.clicked();

    // A raised key like the menu's, its light in the channel's colour.
    let key = rect.shrink2(vec2(0.0, m.u(0.08)));
    let r = m.u(RIBBON_R);
    widgets::gear::glass(ui.painter(), cx, key, r);
    let down = response.is_pointer_button_down_on();
    let face = key.shrink(m.u(if down { 0.09 } else { 0.05 }));
    widgets::gear::raised(ui.painter(), cx, face, None);
    let ink = match widgets::hovered(ui, &response) {
        true => color,
        false => c.text,
    };
    crate::ui::tooltip::tip(ui, rect, "Close/Resize editor", Some("close"));
    draw_icon(
        ui.painter(),
        rect,
        IconId::ChevronDown,
        ink.to_color32(),
        1.0,
        m,
    );
    closed
}

/// The playlist height `raw` a drag asks for, shown with the rubber band past `lo` and `hi`.
fn rubber(raw: f32, lo: f32, hi: f32) -> f32 {
    if raw < lo {
        // Below the playlist floor the playlist keeps following the finger down to nothing (no stop at the floor, no jump
        // on release): a release there slides the editor to the full view.
        raw.max(0.0)
    } else if raw > hi {
        hi + (raw - hi) * RUBBER
    } else {
        raw
    }
}

/// The playlist's and the clip editor's rects in the view `view` at split fraction `f` (module docs). The playlist's
/// bottom is on a whole device pixel. A playlist shorter than its ruler is none, with no gap: so nothing of it lies over
/// the editor.
pub fn split_rects(view: Rect, f: f32, m: &Metrics) -> (Rect, Rect) {
    let (h, gap) = (view.height(), GAP_PX / m.ppp());
    let top = (h * f).min(h - gap - m.u(MIN_U)).max(0.0);
    let top = if top < ruler_h(m) { 0.0 } else { top };
    let y = m.round_px(view.top() + top);
    let gap = if y > view.top() { gap } else { 0.0 };
    (
        view.with_max_y(y),
        view.with_min_y((y + gap).min(view.bottom())),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui::{Event, PointerButton, Pos2, Rangef, pos2, vec2};

    use crate::metrics::DEFAULT_UI_SCALE;
    use crate::ui::offscreen::Offscreen;

    /// The rig's view at ppp 1 (U = 32): the content area above the transport, 1170 × 349.
    const VIEW: Rect = Rect::from_min_max(pos2(0.0, 0.0), pos2(1170.0, 349.0));

    fn metrics(ppp: f32) -> Metrics {
        Metrics::from_pixels_per_point(ppp, DEFAULT_UI_SCALE)
    }

    /// At f = 0 the playlist is none and the editor fills the view; under its ruler the playlist is none; past it, a
    /// 4 px gap follows it and the editor takes the rest, at least 3 U.
    #[test]
    fn the_playlist_takes_f_then_a_4_px_gap_and_the_editor_the_rest_at_ppp_1_and_2() {
        for ppp in [1.0, 2.0] {
            let m = metrics(ppp);
            let (playlist, editor) = split_rects(VIEW, 0.0, &m);
            assert_eq!((playlist.height(), editor), (0.0, VIEW), "ppp {ppp}");
            let ruler = ruler_h(&m);
            let (playlist, editor) = split_rects(VIEW, (ruler - 1.0) / 349.0, &m);
            assert_eq!((playlist.height(), editor), (0.0, VIEW), "ppp {ppp}");
            let (playlist, editor) = split_rects(VIEW, (ruler + 1.0) / 349.0, &m);
            assert_eq!(playlist.height(), m.round_px(ruler + 1.0), "ppp {ppp}");
            assert_eq!(editor.top() - playlist.bottom(), 4.0 / ppp, "ppp {ppp}");
            assert_eq!(editor.bottom(), VIEW.bottom(), "ppp {ppp}");
            assert_eq!(
                (playlist.x_range(), editor.x_range()),
                (VIEW.x_range(), VIEW.x_range())
            );
            // Half way: h·f, on a whole device pixel.
            let (playlist, _) = split_rects(VIEW, 0.5, &m);
            assert_eq!(playlist.bottom(), (174.5 * ppp).round() / ppp, "ppp {ppp}");
            // f = 1: the editor keeps its 3 U.
            let (playlist, editor) = split_rects(VIEW, 1.0, &m);
            assert_eq!(editor.height(), 3.0 * m.u(1.0), "ppp {ppp}");
            assert_eq!(playlist.bottom() + 4.0 / ppp, editor.top(), "ppp {ppp}");
        }
    }

    #[test]
    fn on_a_short_view_the_editor_keeps_its_3_u_and_the_playlist_gives_way() {
        let m = metrics(1.0);
        let short = Rect::from_min_size(pos2(0.0, 0.0), eframe::egui::vec2(400.0, 160.0));
        let (playlist, editor) = split_rects(short, 1.0, &m);
        assert_eq!(editor.height(), 96.0);
        assert_eq!(playlist.height(), 160.0 - 96.0 - 4.0);
        let tiny = Rect::from_min_size(pos2(0.0, 0.0), eframe::egui::vec2(400.0, 50.0));
        // No room for the playlist: the editor fills the view, with no gap.
        let (playlist, editor) = split_rects(tiny, 1.0, &m);
        assert_eq!((playlist.height(), editor.height()), (0.0, 50.0));
    }

    /// The ribbon under the band: a tap closes; a vertical drag moves the split by the finger, with a rubber band past
    /// the floors; let go below the 2.5 U playlist floor the editor fills the view, past the 3 U editor floor it closes,
    /// and a last move over 0.25 U counts ten times.
    #[test]
    fn the_ribbon_closes_on_a_tap_and_its_drag_resizes_with_a_rubber_band_and_flicks() {
        let m = metrics(1.0);
        let ribbon_at = |split: Split| {
            let top = split.layout(VIEW, &m).1.top();
            pos2(ribbon_x(VIEW, top, 1170.0, &m) + 24.0, top + 20.0)
        };
        // One gesture from `split`, through `ys` (finger y, from the press), on the rig: (closed, the split after).
        let run_to = |fit: Option<f32>, split: Split, ys: &[f32]| {
            let (mut rig, mut split, mut closed) = (Offscreen::new(), split, false);
            let mut shift = 0.0;
            let from = ribbon_at(split);
            let mut frame = |rig: &mut Offscreen, split: &mut Split, events: Vec<Event>| {
                rig.frame(events, &mut |ui, cx| {
                    let top = split.layout(VIEW, &m).1.top();
                    let red = Rgba::rgb(1.0, 0.0, 0.0);
                    closed |= ribbon(ui, split, fit, (VIEW, top), 1170.0, red, &mut shift, cx);
                });
            };
            let button = |pos: Pos2, pressed| Event::PointerButton {
                pos,
                button: PointerButton::Primary,
                pressed,
                modifiers: Default::default(),
            };
            frame(&mut rig, &mut split, vec![Event::PointerMoved(from)]);
            frame(&mut rig, &mut split, vec![button(from, true)]);
            for &dy in ys {
                frame(
                    &mut rig,
                    &mut split,
                    vec![Event::PointerMoved(from + vec2(0.0, dy))],
                );
            }
            let end = from + vec2(0.0, ys.last().copied().unwrap_or(0.0));
            frame(&mut rig, &mut split, vec![button(end, false)]);
            (closed, split)
        };
        let run = |split: Split, ys: &[f32]| run_to(None, split, ys);
        let at = |f: f32| Split { f, target: f };
        // A tap, and a press that wandered 12 points sideways or 15 down, closes.
        assert!(run(at(0.5), &[]).0);
        assert!(run(at(0.5), &[15.0]).0);
        // Down 120 points (slowly: no flick): the playlist grows by them; only 60 is within its floor, so it goes back.
        let slow = |to: usize| (1..=to).map(|i| 5.0 * i as f32).collect::<Vec<_>>();
        let (closed, split) = run(at(0.0), &slow(24));
        assert!(!closed);
        assert!((split.f * 349.0 - 120.0).abs() < 1e-3, "{split:?}");
        // A shorter pull (60 points, under the floor) is followed too, and let go it slides back to the full view.
        let (closed, split) = run(at(0.0), &slow(12));
        assert!(!closed);
        assert_eq!(split.target, 0.0);
        assert!((split.f * 349.0 - 60.0).abs() < 1e-3, "{split:?}");
        // From 100 points, up 70 slowly: the playlist follows the finger below its 80-point floor too (no stop there), and
        // let go there the editor slides on to the full view: the target is 0, the split not yet (no jump).
        let up: Vec<f32> = (1..=14).map(|i| -5.0 * i as f32).collect();
        let (closed, split) = run(at(100.0 / 349.0), &up);
        assert!(!closed);
        assert_eq!(split.target, 0.0);
        assert!(split.f > 0.0 && split.f < 100.0 / 349.0, "{split:?}");
        // Down past the editor's 3 U floor (349 − 4 − 96 = 249 points): it closes.
        let down: Vec<f32> = (1..=40).map(|i| 5.0 * i as f32).collect();
        assert!(run(at(100.0 / 349.0), &down).0);
        // A flick: a last move of 10 points counts ten times, so 100 + 40 + 90 = 230 points.
        let (closed, split) = run(at(100.0 / 349.0), &[10.0, 20.0, 30.0, 40.0]);
        assert!(!closed);
        assert!((split.f * 349.0 - 230.0).abs() < 1e-3, "{split:?}");
        // The height that fits (a playlist of 150 points) holds a pull that comes near it, and only that.
        let home = Some(150.0 / 349.0);
        for (to, want) in [(20, None), (27, home), (30, home), (33, home), (40, None)] {
            let (closed, split) = run_to(home, at(0.0), &slow(to));
            assert!(!closed);
            let want = want.unwrap_or(5.0 * to as f32 / 349.0);
            assert!((split.target - want).abs() < 1e-4, "{to}: {split:?}");
        }
    }

    /// A pull is on the fitting height while near it, and gets back to the finger without a jump.
    #[test]
    fn the_magnet_holds_near_its_place_and_lets_go_smoothly() {
        let m = metrics(1.0);
        let at = |raw: f32| magnet(raw, 200.0, &m);
        assert_eq!((at(200.0), at(208.0), at(192.0)), (200.0, 200.0, 200.0));
        assert_eq!((at(260.0), at(140.0)), (260.0, 140.0));
        let mut last = at(140.0);
        for i in 1..1200 {
            let now = at(140.0 + 0.1 * i as f32);
            assert!((0.0..0.25).contains(&(now - last)), "{i}: {last} {now}");
            last = now;
        }
    }

    /// The close key stands at the edge where nothing is over it, and left of the menu key at the view's top.
    #[test]
    fn what_stands_in_the_housing_opens_one_module_high_and_snaps_at_two() {
        let m = metrics(1.0);
        let u = m.u(1.0);
        let view = Rect::from_min_size(pos2(0.0, 0.0), vec2(20.0 * u, 38.0 * u));
        let tall = |f: &f32| (1.0 - f) * view.height() / u;
        let all = places(ONE_U * u, 0.0, view, &m);
        assert_eq!(all.len(), 2, "{all:?}");
        assert!((tall(&all[0]) - ONE_U).abs() < 0.01);
        assert!((tall(&all[1]) - TWO_U).abs() < 0.01);
        // A drum editor of its own height has that too; one that nearly is a module's stands for it.
        assert_eq!(places(10.0 * u, 0.0, view, &m).len(), 3);
        assert_eq!(places((ONE_U - 1.0) * u, 0.0, view, &m).len(), 2);
        // Between two places nothing holds it, near one it stands on it.
        let points = all.iter().map(|f| f * view.height()).collect::<Vec<_>>();
        assert_eq!(among(points[0] - 0.2 * u, &points, &m), points[0]);
        let free = (points[0] + points[1]) / 2.0;
        assert_eq!(among(free, &points, &m), free);
        // Where there is no room for two, only one is left.
        let low = view.with_max_y(28.0 * u);
        assert_eq!(places(ONE_U * u, 0.0, low, &m).len(), 1);
    }

    #[test]
    fn a_housed_editor_goes_down_as_one_piece_and_keeps_its_height_as_the_view_changes() {
        let m = metrics(1.0);
        let u = m.u(1.0);
        let view = Rect::from_min_size(pos2(0.0, 0.0), vec2(20.0 * u, 40.0 * u));
        let mut split = Split {
            f: 0.6,
            target: 0.6,
        };
        split.keep(view.height(), 30.0 * u);
        assert!((split.f * 30.0 - 14.0).abs() < 0.01, "{split:?}");
        // Pulled lower than it works in, it is as tall as before and leaves the view at the foot.
        let least = 9.0 * u;
        let tall = |f: f32| Split { f, target: f }.housed(view, (least, least), &m).1;
        assert_eq!(tall(0.5).bottom(), view.bottom());
        let (a, b) = (tall(0.85), tall(0.95));
        assert!((a.height() - least).abs() < 1.0 && (b.height() - a.height()).abs() < 1.0);
        assert!(b.bottom() > a.bottom() && a.bottom() > view.bottom());
    }

    #[test]
    fn the_ribbon_goes_out_to_the_edge_below_the_menu_key() {
        let m = metrics(1.0);
        let x = |top: f32| ribbon_x(VIEW, top, 1170.0, &m);
        assert_eq!(x(0.0), (1170.0f32 - 4.4 * 32.0).floor());
        assert_eq!(x(174.0), (1170.0f32 - 1.8 * 32.0).floor());
        assert!(x(70.0) > x(0.0) && x(70.0) < x(174.0));
    }

    /// The first axis past the calm zone decides: a sideways drag moves the ribbon along the band (left of where it
    /// opens, which is already at the logo), kept inside it, and leaves the split where it was, while a tap still
    /// closes. The place it lands on is what the host keeps in `Settings`.
    #[test]
    fn a_sideways_drag_moves_the_ribbon_along_the_band_and_leaves_the_split() {
        let m = metrics(1.0);
        let (mut rig, mut closed) = (Offscreen::new(), false);
        let mut split = Split {
            f: 0.4,
            target: 0.4,
        };
        let mut shift = 0.0;
        let red = Rgba::rgb(1.0, 0.0, 0.0);
        let top = split.layout(VIEW, &m).1.top();
        let from = pos2(ribbon_x(VIEW, top, 1170.0, &m) + 24.0, top + 20.0);
        let button = |pos: Pos2, pressed| Event::PointerButton {
            pos,
            button: PointerButton::Primary,
            pressed,
            modifiers: Default::default(),
        };
        {
            let mut frame = |rig: &mut Offscreen, events: Vec<Event>| {
                rig.frame(events, &mut |ui, cx| {
                    let top = split.layout(VIEW, &m).1.top();
                    closed |= ribbon(
                        ui,
                        &mut split,
                        None,
                        (VIEW, top),
                        1170.0,
                        red,
                        &mut shift,
                        cx,
                    );
                });
            };
            frame(&mut rig, vec![Event::PointerMoved(from)]);
            frame(&mut rig, vec![button(from, true)]);
            // 40 points left is past the calm zone, more sideways than down: the ribbon follows the finger.
            for dx in [-40.0, -80.0, -160.0] {
                frame(&mut rig, vec![Event::PointerMoved(from + vec2(dx, 0.0))]);
            }
            frame(&mut rig, vec![button(from + vec2(-160.0, 0.0), false)]);
        }
        assert!(!closed, "a sideways drag is no tap");
        assert_eq!(
            split,
            Split {
                f: 0.4,
                target: 0.4
            },
            "the split stayed"
        );
        // 160 points is 5 U at U = 32, and it opens furthest right: it can only go left.
        assert!((shift + 5.0).abs() < 1e-3, "moved left: {shift}");
    }

    #[test]
    fn opening_halves_the_way_to_the_target_each_frame_and_snaps_within_a_pixel_and_closing_snaps_back()
     {
        let mut split = Split::default();
        assert_eq!(split.f, 1.0);
        let mut seen = Vec::new();
        while split.step(true, 349.0, 0.5) {
            seen.push(split.f);
        }
        assert_eq!(seen[..3], [0.5, 0.25, 0.125]);
        // 0.5⁹ < 1/349 ≤ 0.5⁸: the ninth frame snaps.
        assert_eq!((seen.len(), split.f), (8, 0.0));
        assert!(!split.step(true, 349.0, 0.5));
        assert!(!split.step(false, 349.0, 0.5));
        assert_eq!(split.f, 1.0);
    }

    /// Editors open fully expanded. Every opening from closed goes to f = 0, the playlist none and the editor the whole
    /// view, whatever the splitter left; a switch between editors (open throughout) keeps the split.
    #[test]
    fn every_opening_from_closed_fills_the_view_and_a_switch_keeps_the_split() {
        let m = metrics(1.0);
        let dragged = Split {
            f: 0.4,
            target: 0.4,
        };
        for mut split in [Split::default(), dragged] {
            split.step(false, 349.0, 0.5);
            let mut seen = Vec::new();
            while split.step(true, 349.0, 0.5) {
                seen.push(split.f);
            }
            assert_eq!(seen[..2], [0.5, 0.25]);
            // The editor and its shown part start under the t band at the view's top.
            let below = VIEW.with_min_y(m.t());
            let (playlist, editor, shown) = split.layout(VIEW, &m);
            assert_eq!((playlist.height(), editor, shown), (0.0, below, below));
        }
        let mut split = dragged;
        assert!(!split.step(true, 349.0, 0.5));
        assert_eq!(split, dragged);
    }

    #[test]
    fn while_it_opens_the_editor_keeps_its_settled_size_and_slides_up_under_the_shrinking_playlist()
    {
        for ppp in [1.0, 2.0] {
            let m = metrics(ppp);
            let mut split = Split::default();
            split.step(true, 349.0 * ppp, 0.5);
            let (playlist, editor, shown) = split.layout(VIEW, &m);
            // 174.5 to the device pixel.
            let half = (174.5 * ppp).round() / ppp;
            assert_eq!(playlist.bottom(), half, "ppp {ppp}");
            assert_eq!(
                shown.y_range(),
                Rangef::new(half + 4.0 / ppp + m.t(), 349.0),
                "ppp {ppp}"
            );
            let settled = VIEW.with_min_y(m.t());
            assert_eq!(editor.size(), settled.size(), "ppp {ppp}");
            assert_eq!(editor.top(), shown.top(), "ppp {ppp}");
            while split.step(true, 349.0 * ppp, 0.5) {}
            let (_, editor, shown) = split.layout(VIEW, &m);
            assert_eq!((editor, shown), (settled, settled), "ppp {ppp}");
        }
    }
}
