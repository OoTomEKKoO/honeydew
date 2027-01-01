//! The metal housing every editor and the rack stand in (`DESIGN.md`): a thin, massive frame with round upper corners and a
//! light edge, its lower part the block with the tabs. Frame and block are one piece: they have one tone and no seam; the
//! ruler, the grid and the modules lie in it as in a window. The rim over the window is the handle that pulls it.
//!
//! The app says each frame whether the housing is drawn ([`set`]); an editor's tab row ends in the two keys all of them have,
//! `play this clip alone` and `close` ([`tail`]), whose taps the app takes from [`take`].

use eframe::egui::{
    Color32, Context, Id, Mesh, Painter, Pos2, Rect, Sense, Shape, Stroke, Ui, pos2, vec2,
};

use crate::icons::{IconId, draw_icon};
use crate::metrics::Metrics;
use crate::ui::UiCtx;
use crate::ui::loop_band::{BandRow, LoopBand};
use crate::ui::region::TimeRange;
use crate::ui::timeline::RangeRuler;
use crate::ui::widgets::{SnapTouch, gear, snap_touch};

/// The frame's sides and its rim over the window, the outer and the inner corners, in U.
const SIDE: f32 = 0.15;
pub(crate) const RIM: f32 = 0.24;
const OUTER: f32 = 0.42;
const INNER: f32 = 0.26;
/// The outer corners and how plain the bevel is, as the theme has them.
fn corner(cx: &UiCtx) -> (f32, f32) {
    use crate::theme::look::Edges;
    match cx.theme.skin.map(|s| s.edges) {
        Some(Edges::Fine) => (0.3, 0.6),
        Some(Edges::Massive) => (0.46, 1.0),
        Some(Edges::Round) => (0.85, 0.9),
        None => (OUTER, 0.6),
    }
}

/// How far over and under the rim a finger takes it, in U.
const REACH: [f32; 2] = [0.65, 0.4];
/// The two keys at the tab row's right end, in U.
pub(crate) const TAIL_W: f32 = 3.5;
/// The loop's and the time marks' rows over an editor's grid, in U.
pub(crate) const LOOP_U: f32 = crate::ui::main_screen::deck::LOOP_U;
pub(crate) const MARKS_U: f32 = crate::ui::main_screen::deck::MARKS_U;

/// The rows at the top of every editor in the housing: the loop over the time marks, and left of them the grid's magnet.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Rows {
    pub corner: Rect,
    pub band: Rect,
    pub marks: Rect,
}

/// The rows in an editor's top `strip` whose grid starts at `left`.
pub(crate) fn rows(strip: Rect, left: f32, m: &Metrics) -> Rows {
    let share = LOOP_U / (LOOP_U + MARKS_U);
    let y = m.round_px(strip.top() + share * strip.height());
    let time = strip.with_min_x(left);
    Rows {
        corner: strip.with_max_x(left),
        band: time.with_max_y(y),
        marks: time.with_min_y(y),
    }
}

/// What a finger did on the rows ([`Head::show`]).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct HeadOut {
    /// The loop, in the ruler's ticks: a new one, or none (a first drag taken back).
    pub range: Option<Option<TimeRange>>,
    /// The loop was tapped here: its menu is wanted.
    pub menu: Option<Pos2>,
    pub snap: Option<SnapTouch>,
}

/// The magnet of an editor's grid: the size it snaps to, whether it does, and whether it can be changed (the steps of a
/// drum pattern cannot).
#[derive(Clone, Copy)]
pub(crate) struct Magnet<'a> {
    pub text: &'a str,
    pub on: bool,
    pub fixed: bool,
    pub ink: Color32,
}

/// The state of the rows in one editor.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Head {
    band: LoopBand,
}

impl Head {
    /// A finger holds the loop: the touch is not the editor's scroll.
    pub fn busy(&self) -> bool {
        self.band.busy()
    }

    /// Draws `rows` for the ruler `at` (its strip the marks) and takes their touches but the marks' own; a tap in the
    /// empty loop row loops `whole`, the clip's content.
    pub fn show(
        &mut self,
        ui: &mut Ui,
        cx: &UiCtx,
        (id, rows): (Id, Rows),
        at: &RangeRuler,
        whole: (f64, f64),
        magnet: Magnet,
    ) -> HeadOut {
        let m = cx.m;
        let mut out = HeadOut::default();
        ui.painter()
            .rect_filled(rows.corner, 0.0, gear::shade(cx, -0.3));
        crate::ui::timeline::slim_marks(ui.painter(), rows.marks, at.axis, at.sig, cx);
        let row = BandRow {
            rect: rows.band,
            axis: at.axis,
            grid: at.grid,
            sig: at.sig,
            range: at.range,
            ink: crate::ui::main_screen::deck::loop_ink(),
            tap: (whole.1 >= whole.0 + 1.0).then_some(TimeRange {
                start: whole.0 as u32,
                end: whole.1 as u32,
            }),
            named: false,
        };
        let band = self.band.show(ui, id.with("loop"), &row, cx);
        if band.cleared {
            out.range = Some(None);
        }
        if let Some(range) = band.range {
            out.range = Some(Some(range));
        }
        out.menu = band.menu;
        // The magnet sits in a trough of the housing.
        let cell = rows.corner;
        let seat = cell
            .shrink2(vec2(m.u(0.09), m.u(0.08)))
            .with_max_x(cell.right() - m.u(0.16));
        gear::glass(ui.painter(), cx, seat, m.u(0.2));
        if !magnet.fixed {
            out.snap = snap_touch(ui, id.with("snap"), cell, cx);
        }
        let face = (magnet.text, magnet.on, magnet.ink);
        post(ui.painter(), cx, cell.right(), cell.y_range());
        let lit = seat.shrink(m.u(0.03));
        crate::ui::main_screen::deck::magnet_key(ui, cx, lit, face);
        out
    }
}

/// A fine strip of the housing's metal along `y`, its right edge at `x`: it parts a scale from the field beside it and goes
/// on past the magnet up to the rim (owner, 28.12.).
pub(crate) fn post(painter: &Painter, cx: &UiCtx, x: f32, y: eframe::egui::Rangef) {
    let (m, t) = (cx.m, cx.m.t());
    let strip = Rect::from_x_y_ranges(x - m.u(0.1)..=x, y);
    painter.rect_filled(
        strip.expand2(vec2(0.4 * t, 0.0)),
        0.0,
        gear::shade(cx, -0.72),
    );
    gear::wash(
        painter,
        strip,
        gear::shade(cx, 0.34),
        gear::shade(cx, -0.04),
    );
}

/// What the app says about this frame's housing.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct State {
    /// The editors stand in it.
    pub on: bool,
    /// The clip shown plays alone.
    pub solo: bool,
}

/// What the keys of a tab row asked for in this frame.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Asked {
    pub solo: bool,
    pub close: bool,
}

pub(crate) fn set(ctx: &Context, state: State) {
    ctx.data_mut(|d| d.insert_temp(Id::new("housing"), state));
}

pub(crate) fn state(ctx: &Context) -> State {
    ctx.data(|d| d.get_temp(Id::new("housing")))
        .unwrap_or_default()
}

pub(crate) fn take(ctx: &Context) -> Asked {
    ctx.data_mut(|d| d.remove_temp(Id::new("housing asked")))
        .unwrap_or_default()
}

/// The metal's tone at the rim and at the foot, where the transport goes on with it ([`gear::shade`]).
const HEAD: f32 = 0.11;
pub(crate) const FOOT: f32 = 0.02;

/// The housing's tone at `y`: one light from its rim to its foot, whatever part of it is drawn.
fn tone(ctx: &Context, y: f32) -> f32 {
    let span = ctx.data(|d| d.get_temp::<Rect>(Id::new("housing outer")));
    let t = span.map_or(1.0, |r| (y - r.top()) / r.height().max(1.0));
    HEAD + (FOOT - HEAD) * t.clamp(0.0, 1.0)
}

/// The window in the housing `outer`; it is open at the bottom, where the block or the transport follows.
pub(crate) fn inner(outer: Rect, m: &Metrics) -> Rect {
    let side = m.round_px(m.u(SIDE));
    let top = m.round_px(outer.top() + m.u(RIM)).min(outer.bottom());
    Rect::from_min_max(
        pos2(outer.left() + side, top),
        pos2(outer.right() - side, outer.bottom()),
    )
}

/// What the housing leaves open in `inner`: down to the block the editor drew in this frame ([`block_at`]).
pub(crate) fn window(ctx: &Context, inner: Rect) -> Rect {
    let block = ctx.data_mut(|d| {
        let id = Id::new("housing block");
        let block = d.get_temp::<Rect>(id);
        d.remove::<Rect>(id);
        block
    });
    match block {
        Some(block) if block.top() > inner.top() && block.left() <= inner.left() + 1.0 => {
            inner.with_max_y(block.top().min(inner.bottom()))
        }
        Some(block) if block.left() > inner.left() => inner.with_max_x(block.left()),
        _ => inner,
    }
}

/// The editor's block (its tabs and page) lies here: the lower part of the housing, its metal the frame's.
pub(crate) fn block_at(painter: &Painter, cx: &UiCtx, block: Rect) {
    let ctx = painter.ctx();
    let tones = (tone(ctx, block.top()), tone(ctx, block.bottom()));
    gear::metal(painter, cx, block, tones);
    (painter.ctx()).data_mut(|d| d.insert_temp(Id::new("housing block"), block));
}

/// Where a finger takes the rim of `outer`.
pub(crate) fn rim(outer: Rect, m: &Metrics) -> Rect {
    let y = outer.top() - m.u(REACH[0])..=outer.top() + m.u(RIM + REACH[1]);
    Rect::from_x_y_ranges(outer.x_range(), y)
}

/// The housing's body under everything in it: what lies behind it shows beside its round corners.
pub(crate) fn body(painter: &Painter, cx: &UiCtx, outer: Rect) {
    let m = cx.m;
    let r = m.u(corner(cx).0).min(outer.height());
    (painter.ctx()).data_mut(|d| d.insert_temp(Id::new("housing outer"), outer));
    let round = eframe::egui::CornerRadius {
        nw: r.round().min(255.0) as u8,
        ne: r.round().min(255.0) as u8,
        sw: 0,
        se: 0,
    };
    // Its shadow on what it stands over.
    for k in 1..=4 {
        let up = outer.with_min_y(outer.top() - m.u(0.05) * k as f32);
        painter.rect_filled(up, round, Color32::from_black_alpha(26));
    }
    painter.rect_filled(outer, round, gear::shade(cx, HEAD));
    let tones = (tone(painter.ctx(), outer.top()), FOOT);
    gear::metal_round(painter, cx, outer, r, tones);
}

/// The housing's edges over everything in it: the window's round corners, the light along its outer edge and the groove
/// to take it by. `window`: what the housing leaves open ([`inner`], down to the block).
pub(crate) fn edges(painter: &Painter, cx: &UiCtx, outer: Rect, window: Rect, held: bool) {
    let m = cx.m;
    let r = m.u(INNER);
    if window.height() > 2.0 * r {
        for (corner, dir) in [
            (window.left_top(), vec2(1.0, 1.0)),
            (window.right_top(), vec2(-1.0, 1.0)),
            (window.left_bottom(), vec2(1.0, -1.0)),
            (window.right_bottom(), vec2(-1.0, -1.0)),
        ] {
            let ink = gear::shade(cx, tone(painter.ctx(), corner.y));
            painter.add(corner_piece(corner, dir * r, ink));
        }
        gear::well(painter, cx, window, r, m.u(0.8 * SIDE));
    }
    // The light comes from above: it lies on the upper edge, goes a little way round the corners and leaves the sides dark.
    let (round, bevel) = corner(cx);
    let o = m.u(round).min(outer.height() / 2.0);
    let line = m.t() * bevel;
    let mut path = outer_edge(outer.shrink(line / 2.0), o);
    path.remove(0);
    path.pop();
    // One line from end to end, its flat part in short steps so that its light can change along it: single pieces would
    // lie over each other at their ends and show as bright notches (owner).
    let mut points = Vec::new();
    for pair in path.windows(2) {
        let (a, b) = (pair[0], pair[1]);
        let steps = ((b.x - a.x) / m.u(0.4)).ceil().max(1.0) as usize;
        points.extend((0..steps).map(|k| a.lerp(b, k as f32 / steps as f32)));
    }
    points.extend(path.last());
    let light = move |_: Rect, p: Pos2| {
        let up = 1.0 - (p.y - outer.top()) / o.max(1.0);
        let share = (p.x - outer.left()) / outer.width().max(1.0);
        let light = 150.0 * gear::sheen_at(share) * up.clamp(0.0, 1.0);
        Color32::from_white_alpha(light as u8)
    };
    let stroke = eframe::egui::epaint::PathStroke::new_uv(line, light);
    painter.add(eframe::egui::epaint::PathShape::line(points, stroke));
    if window.bottom() < outer.bottom() - 1.0 {
        // The lower lip of the window catches it too.
        let x = eframe::egui::Rangef::new(window.left() + r, window.right() - r);
        gear::sheen(painter, x, window.bottom(), m.t() * 0.45, 60);
    }
    let rim = inner(outer, m).top();
    let mid = pos2(outer.center().x, (outer.top() + rim) / 2.0);
    let grip = Rect::from_center_size(mid, vec2(m.u(1.4), m.u(0.09)));
    let ink = if held { 0.8 } else { 0.0 };
    let dark = gear::mix(
        gear::shade(cx, -0.55),
        cx.theme.colors.text.to_color32(),
        ink,
    );
    painter.rect_filled(grip, grip.height() / 2.0, dark);
    let lit = grip.translate(vec2(0.0, m.t() * 0.5));
    painter.line_segment(
        [
            lit.left_bottom() + vec2(m.u(0.05), 0.0),
            lit.right_bottom() - vec2(m.u(0.05), 0.0),
        ],
        Stroke::new(m.t() * 0.35, Color32::from_white_alpha(40)),
    );
}

/// The `field` a view in the housing works in, sunk a little into its metal: the frame goes round it and over it into the
/// head, one piece, as round the editors' windows. Drawn over what stands in it.
pub(crate) fn field(painter: &Painter, cx: &UiCtx, field: Rect) {
    let m = cx.m;
    let r = m.u(INNER);
    if field.height() <= 2.0 * r {
        return;
    }
    for (corner, dir) in [
        (field.left_top(), vec2(1.0, 1.0)),
        (field.right_top(), vec2(-1.0, 1.0)),
        (field.left_bottom(), vec2(1.0, -1.0)),
        (field.right_bottom(), vec2(-1.0, -1.0)),
    ] {
        let ink = gear::shade(cx, tone(painter.ctx(), corner.y));
        painter.add(corner_piece(corner, dir * r, ink));
    }
    gear::well(painter, cx, field, r, m.u(0.8 * SIDE));
    let x = eframe::egui::Rangef::new(field.left() + r, field.right() - r);
    gear::sheen(painter, x, field.bottom(), m.t() * 0.45, 70);
}

/// The outer edge of `rect` from its left foot over the top to its right foot, its corners of radius `r`.
fn outer_edge(rect: Rect, r: f32) -> Vec<Pos2> {
    const ARC: usize = 8;
    let mut path = vec![rect.left_bottom()];
    for (centre, from) in [
        (rect.left_top() + vec2(r, r), std::f32::consts::PI),
        (rect.right_top() + vec2(-r, r), 1.5 * std::f32::consts::PI),
    ] {
        for k in 0..=ARC {
            let a = from + std::f32::consts::FRAC_PI_2 * k as f32 / ARC as f32;
            path.push(centre + r * vec2(a.cos(), a.sin()));
        }
    }
    path.push(rect.right_bottom());
    path
}

/// The metal between the sharp corner of a window at `at` and its round one, whose centre lies `to` from it.
pub(crate) fn corner_piece(at: Pos2, to: eframe::egui::Vec2, color: Color32) -> Shape {
    const ARC: usize = 8;
    let centre = at + to;
    let mut mesh = Mesh::default();
    // A hair over the sharp corner, so that nothing of the window shows along the frame.
    let over = vec2(to.x.signum(), to.y.signum()) * 0.5;
    mesh.colored_vertex(at - over, color);
    for k in 0..=ARC {
        let a = std::f32::consts::FRAC_PI_2 * k as f32 / ARC as f32;
        let p = centre - vec2(to.x * a.cos(), to.y * a.sin());
        mesh.colored_vertex(p, color);
    }
    for k in 1..=ARC as u32 {
        mesh.add_triangle(0, k, k + 1);
    }
    // Its round edge fades out, so that it shows no steps.
    let first = mesh.vertices.len() as u32;
    for k in 0..=ARC {
        let a = std::f32::consts::FRAC_PI_2 * k as f32 / ARC as f32;
        let way = vec2(to.x * a.cos(), to.y * a.sin());
        mesh.colored_vertex(centre - way + 0.5 * way.normalized(), Color32::TRANSPARENT);
    }
    for k in 0..ARC as u32 {
        mesh.add_triangle(1 + k, 2 + k, first + k);
        mesh.add_triangle(first + k, 2 + k, first + k + 1);
    }
    Shape::mesh(mesh)
}

/// The groove between two plates that lie side by side at `y`, over `x`: a fine soft line, the corners of both round, neither
/// over the other (owner, 28.12.: no sharp edge, no shadow of one on the other).
pub(crate) fn seam(painter: &Painter, cx: &UiCtx, x: eframe::egui::Rangef, y: f32) {
    let (t, r) = (cx.m.t(), cx.m.u(0.24));
    let dark = gear::shade(cx, -0.62);
    let half = 0.55 * t;
    painter.rect_filled(Rect::from_x_y_ranges(x, y - half..=y + half), 0.0, dark);
    for (at, to) in [
        (pos2(x.min, y - half), vec2(r, -r)),
        (pos2(x.max, y - half), vec2(-r, -r)),
        (pos2(x.min, y + half), vec2(r, r)),
        (pos2(x.max, y + half), vec2(-r, r)),
    ] {
        painter.add(corner_piece(at, to, dark));
    }
    // The upper plate rounds off into it, the lower one comes out of it into the light.
    let flat = eframe::egui::Rangef::new(x.min + 0.7 * r, x.max - 0.7 * r);
    let soft = |from: f32, to: f32, ink: Color32| {
        // Even over its middle, gone at both ends, where the corners round off.
        let mut mesh = Mesh::default();
        let ends = r.min(0.25 * flat.span());
        for (x, share) in [
            (flat.min, 0.0),
            (flat.min + ends, 1.0),
            (flat.max - ends, 1.0),
            (flat.max, 0.0),
        ] {
            mesh.colored_vertex(pos2(x, from), ink.gamma_multiply(share));
            mesh.colored_vertex(pos2(x, to), Color32::TRANSPARENT);
        }
        for k in [0, 2, 4] {
            mesh.add_triangle(k, k + 1, k + 2);
            mesh.add_triangle(k + 1, k + 3, k + 2);
        }
        painter.add(Shape::mesh(mesh));
    };
    soft(y - half, y - half - 2.8 * t, Color32::from_black_alpha(92));
    soft(y + half, y + half + 2.4 * t, Color32::from_white_alpha(46));
    gear::sheen(painter, flat, y + half, 0.6 * t, 70);
}

/// The trough at the right end of a tab row, `bar` its row: play this clip alone, and close. Returns the trough's left edge,
/// where the name's room ends.
pub(crate) fn tail(ui: &mut Ui, cx: &UiCtx, bar: Rect, ink: Color32) -> f32 {
    let m = cx.m;
    let seat = bar.with_min_x(bar.right() - m.u(TAIL_W).min(bar.width() * 0.4));
    gear::glass(ui.painter(), cx, seat, m.u(0.24));
    let keys = gear::key_rects(seat.shrink(m.u(0.04)), &[1.0, 1.0]);
    let (play, close) = (keys[0], keys[1]);
    let solo = state(ui.ctx()).solo;
    let mut asked = Asked::default();
    let sense = Sense::click();
    let key = crate::ui::focus::interact(ui, play, Id::new("editor_solo"), sense);
    crate::ui::tooltip::tip(ui, play, "Play this clip alone", None);
    crate::haptics::pressed(ui.ctx(), &key, crate::haptics::Kind::Button);
    gear::key_face(ui, cx, &key, play, (solo, ink));
    // An S, as every other solo key has: a triangle here read as a second Play.
    let tone = gear::key_ink(cx, solo.then_some(ink), 0.72);
    let mid = eframe::egui::Align2::CENTER_CENTER;
    gear::label(ui.painter(), cx, play, mid, "S", 10, tone);
    asked.solo = key.clicked();
    let key = crate::ui::focus::interact(ui, close, Id::new("editor_close"), sense);
    crate::ui::tooltip::tip(ui, close, "Close the editor", None);
    crate::haptics::pressed(ui.ctx(), &key, crate::haptics::Kind::Button);
    gear::key_face(ui, cx, &key, close, (false, ink));
    draw_icon(
        ui.painter(),
        close,
        IconId::ChevronDown,
        gear::ink(cx, 0.85),
        0.8,
        m,
    );
    asked.close = key.clicked();
    if asked != Asked::default() {
        ui.ctx()
            .data_mut(|d| d.insert_temp(Id::new("housing asked"), asked));
    }
    seat.left()
}
