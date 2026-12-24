//! Trance Gate (`honeydew_audio::trance_gate`), Honeydew's own step gate. The card has the pattern window on top (all
//! steps on one page: up to 16 steps in one row, more in two rows; with split lanes one such block per channel), a row
//! of pattern actions and EXPAND, a row of three scrub switches (play mode, how often a new random pattern is made,
//! linked or split lanes), the step length list and the knobs. Output level and dry/wet mix are the module's common
//! Post Gain and Mix.
//!
//! **Editing the pattern**, with no modes. Press on a step and let go: a cleared step is set (at the height you touched),
//! a set one is cleared. Press and drag: the height of every step the finger crosses follows the finger (up and down
//! shape the pattern, left and right paint it). Under the bars, between two steps, sits a link button: a tap ties the two
//! (the second one then takes the first one's level, and the gate does not close between them: one long note, as in
//! Kilohearts' Trance Gate), a tap on a tie cuts it. Dragging a tied step's height moves the whole block.
//! **<** and **>** move the pattern a step, **Random** writes a new pattern (as dense as the Density knob says), **Clear**
//! switches every step off; with split lanes they work on both. **Expand** makes the card (and the window) taller for
//! precise work. The scrub switches change their value by a drag up or down (or a tap: the next one). A "new pattern"
//! that is not manual makes the patterns in the engine: the window then shows the pattern that plays and cannot be
//! edited. **Lanes** split: the left channel has the first pattern, the right channel one of its own (a row each).
//!
//! The step that sounds is lit by a thin outline; there is no line running through the window.

use eframe::egui::{
    Align2, Color32, FontId, Id, Pos2, Rect, Sense, Stroke, StrokeKind, Ui, pos2, vec2,
};
use honeydew_audio::analysis;
use honeydew_audio::trance_gate as g;

use super::live_analysis_fast;
use crate::metrics::FontSize;
use crate::panels::build::*;
use crate::panels::{Ink, PanelState};
use crate::song::ModuleInstance;
use crate::ui::widgets::gear;
use crate::ui::{Touch, UiCtx, touches};

/// The rows' heights in U: the window (it takes what the card has over, more when expanded), the actions row, the
/// switches row, the step length list, the knobs.
const WINDOW: f32 = crate::panels::BLOCK - 2.1 - 2.0 * PILLS - LIST - KNOBS;
const PILLS: f32 = 1.25;
const LIST: f32 = 1.25;
const KNOBS: f32 = 2.5;
/// The card's height in U: the rows, the card's header and bottom edge.
pub const HEIGHT: f32 = WINDOW + 2.0 * PILLS + LIST + KNOBS + 2.1;
/// With `EXPAND` the window has the room of a second block.
pub const EXPANDED_HEIGHT: f32 = crate::panels::DOUBLE_BLOCK;
/// The strip under a row of bars (the step numbers and the links), in U, at most.
const STRIP: f32 = 1.0;
/// `EXPAND`: the card grows, and its window with it (screen only).
const EXPAND: u32 = 12;

/// Whether `state` has the card expanded.
pub fn expanded(state: &PanelState) -> bool {
    state.settings.get(&EXPAND).is_some_and(|&v| v >= 0.5)
}

fn knob_cell(id: u32, label: &'static str, param: usize) -> Part {
    knob(id, label)
        .p(param)
        .label_ink(Ink::TextMuted)
        .font(FontSize::Pt10)
        .margins(0.1, 0.1, 0.1, 0.1)
}

pub(in crate::panels) fn panel() -> Panel {
    Panel::new(vstack([
        hstack([display(1).draw(window).margins(0.1, 0.1, 0.1, 0.1)]).h(Size::Flex(1.0)),
        hstack([
            display(2).draw(actions).margins(0.1, 0.05, 0.1, 0.05),
            text_toggle(EXPAND, "EXPAND").w(Size::U(3.4)),
        ])
        .h(Size::U(PILLS)),
        hstack([display(3).draw(scrubs).margins(0.1, 0.05, 0.1, 0.05)]).h(Size::U(PILLS)),
        list(5, "1/32 · 1/16 · 1/8 · 1/4 · 1/16T · 1/8T", Bar::Bottom)
            .p(g::RATE)
            .h(Size::U(LIST)),
        hstack([
            knob_cell(6, "STEPS", g::STEPS),
            knob_cell(7, "SWING", g::SWING),
            knob_cell(8, "ATTACK", g::ATTACK),
            knob_cell(9, "RELEASE", g::RELEASE),
            knob_cell(10, "DEPTH", g::DEPTH),
            knob_cell(11, "DENSITY", g::DENSITY),
        ])
        .h(Size::U(KNOBS)),
    ]))
}

/// Where lane `lane` (0 left, 1 right) keeps its levels and its ties in the params.
fn lane_base(lane: usize) -> (usize, usize) {
    if lane == 0 {
        (g::LEVEL0, g::TIE0)
    } else {
        (g::R_LEVEL0, g::R_TIE0)
    }
}

/// The pattern as the window and the actions work on it: per step (up to the length) its level (0 is off) and whether it
/// is tied to the step before it.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Pattern {
    pub levels: Vec<f32>,
    pub ties: Vec<bool>,
}

impl Pattern {
    /// The first `steps` steps of the module's lane `lane` (0 left, 1 right): a tied step with the level it takes.
    pub(crate) fn read(params: &[f32], steps: usize, lane: usize) -> Self {
        let (level0, tie0) = lane_base(lane);
        let eff = g::effective_levels_at(params, level0, tie0);
        Self {
            levels: eff[..steps].to_vec(),
            ties: (0..steps)
                .map(|i| i > 0 && params.get(tie0 + i).copied().unwrap_or(0.0) > 0.5)
                .collect(),
        }
    }

    /// Writes the pattern to the lane `lane` of the params; returns the indices that changed.
    pub(crate) fn write(&self, params: &mut [f32], lane: usize) -> Vec<usize> {
        let (level0, tie0) = lane_base(lane);
        let mut changed = Vec::new();
        let mut put = |at: usize, value: f32| {
            if let Some(slot) = params.get_mut(at)
                && *slot != value
            {
                *slot = value;
                changed.push(at);
            }
        };
        for i in 0..self.levels.len() {
            put(level0 + i, self.levels[i]);
            put(tie0 + i, if self.ties[i] { 1.0 } else { 0.0 });
        }
        changed
    }

    fn len(&self) -> usize {
        self.levels.len()
    }

    /// The first step of the block step `i` belongs to, and the last.
    fn block(&self, i: usize) -> (usize, usize) {
        let mut from = i;
        while from > 0 && self.ties[from] {
            from -= 1;
        }
        let mut to = i;
        while to + 1 < self.len() && self.ties[to + 1] {
            to += 1;
        }
        (from, to)
    }

    /// A tap on step `i`: a set step is cleared (the steps tied after it keep their level and begin a new block), a
    /// cleared one is set at `level`.
    pub(crate) fn tap(&mut self, i: usize, level: f32) {
        if i >= self.len() {
            return;
        }
        if self.levels[i] > 0.0 {
            self.levels[i] = 0.0;
            self.ties[i] = false;
            if i + 1 < self.len() {
                self.ties[i + 1] = false;
            }
        } else {
            self.levels[i] = level;
            self.ties[i] = false;
        }
    }

    /// A drag over step `i` at `level`: a set step's whole block takes the level; a cleared step is set at it.
    pub(crate) fn paint(&mut self, i: usize, level: f32) {
        if i >= self.len() {
            return;
        }
        if self.levels[i] > 0.0 {
            let (from, to) = self.block(i);
            self.levels[from..=to].fill(level);
        } else {
            self.levels[i] = level;
            self.ties[i] = false;
        }
    }

    /// The link between step `i` and the next: ties them (the next block takes `i`'s level, a cleared next step is set)
    /// or, when tied, cuts the tie.
    pub(crate) fn toggle_tie(&mut self, i: usize) {
        if i + 1 >= self.len() {
            return;
        }
        if self.ties[i + 1] {
            self.ties[i + 1] = false;
        } else if self.levels[i] > 0.0 {
            let (from, to) = self.block(i + 1);
            let level = self.levels[i];
            self.ties[i + 1] = true;
            // The next block (a cleared step is a block of its own) follows.
            let to = if self.levels[from] > 0.0 { to } else { from };
            self.levels[i + 1..=to].fill(level);
            for t in i + 2..=to {
                self.ties[t] = self.ties[t] && t > from;
            }
        }
    }

    /// Moves the pattern one step to the right (`by` ≥ 0) or left, round the end.
    pub(crate) fn shift(&mut self, by: i32) {
        if self.len() < 2 {
            return;
        }
        if by >= 0 {
            self.levels.rotate_right(1);
            self.ties.rotate_right(1);
        } else {
            self.levels.rotate_left(1);
            self.ties.rotate_left(1);
        }
        // The first step cannot be tied to a step "before" it.
        self.ties[0] = false;
    }

    pub(crate) fn clear(&mut self) {
        self.levels.fill(0.0);
        self.ties.fill(false);
    }

    /// A new random pattern from `seed`, `density` of the steps on.
    pub(crate) fn random(&mut self, seed: u64, density: f32) {
        g::random_pattern(seed, density, &mut self.levels, &mut self.ties);
    }
}

/// The level a press at height `y` in `bar` stands for: to a tenth, 1 near the top, never under a tenth.
fn level_at(bar: Rect, y: f32) -> f32 {
    let raw = ((bar.bottom() - y) / bar.height().max(1.0)).clamp(0.0, 1.0);
    ((raw * 10.0).round() / 10.0).clamp(0.1, 1.0)
}

/// How the window is laid out: `n` steps, `lanes` blocks (1 linked, 2 split) one above the other, each with one row of
/// up to 16 steps or two rows of more.
#[derive(Clone, Copy, Debug)]
struct Layout {
    rect: Rect,
    n: usize,
    lanes: usize,
    /// The height of the strip under each row of bars.
    strip: f32,
}

impl Layout {
    fn new(rect: Rect, n: usize, lanes: usize, strip_max: f32) -> Self {
        let rows = lanes * if n <= 16 { 1 } else { 2 };
        // Many rows leave less room: the strip takes at most two fifths of a row.
        let strip = strip_max.min(rect.height() / rows as f32 * 0.4);
        Self {
            rect,
            n,
            lanes,
            strip,
        }
    }

    fn per_row(&self) -> usize {
        if self.n <= 16 {
            self.n
        } else {
            self.n.div_ceil(2)
        }
    }

    /// Where step `i` of lane `lane` sits: its cell, the whole column of bar and strip.
    fn cell(&self, lane: usize, i: usize) -> Rect {
        let per = self.per_row();
        let per_lane = if self.n <= 16 { 1 } else { 2 };
        let row = lane * per_lane + i / per;
        let (w, h) = (
            self.rect.width() / per as f32,
            self.rect.height() / (self.lanes * per_lane) as f32,
        );
        Rect::from_min_size(
            pos2(
                self.rect.left() + w * (i % per) as f32,
                self.rect.top() + h * row as f32,
            ),
            vec2(w, h),
        )
    }

    /// The bar area (the cell's top) and the strip (its bottom).
    fn parts(&self, lane: usize, i: usize) -> (Rect, Rect) {
        let cell = self.cell(lane, i);
        let cut = (cell.bottom() - self.strip).max(cell.top());
        (
            Rect::from_min_max(cell.min, pos2(cell.right(), cut)),
            Rect::from_min_max(pos2(cell.left(), cut), cell.max),
        )
    }

    /// Where the link between step `i` and the next sits: on the edge between the two cells, in the strip (at the right
    /// edge for the last step of a row).
    fn link(&self, lane: usize, i: usize) -> Pos2 {
        let (_, s) = self.parts(lane, i);
        pos2(s.right(), s.center().y)
    }

    /// The step (lane, step) whose bar area holds `at`, if any.
    fn bar_at(&self, at: Pos2) -> Option<(usize, usize)> {
        (0..self.lanes).find_map(|lane| {
            (0..self.n)
                .find(|&i| self.parts(lane, i).0.contains(at))
                .map(|i| (lane, i))
        })
    }

    /// The link (lane, step) whose button is within `reach` of `at` sideways and in its strip, if any.
    fn link_hit(&self, at: Pos2, reach: f32) -> Option<(usize, usize)> {
        (0..self.lanes).find_map(|lane| {
            (0..self.n.saturating_sub(1))
                .find(|&i| {
                    let c = self.link(lane, i);
                    let (_, s) = self.parts(lane, i);
                    (at.x - c.x).abs() <= reach && at.y >= s.top() && at.y <= s.bottom()
                })
                .map(|i| (lane, i))
        })
    }
}

fn window(
    ui: &mut Ui,
    cx: &UiCtx,
    id: Id,
    rect: Rect,
    module: &mut ModuleInstance,
    _: &mut PanelState,
    ink: Color32,
) -> Vec<usize> {
    if module.params.len() < g::PARAMS {
        return Vec::new();
    }
    let m = cx.m;
    let steps = g::steps_of(module.params[g::STEPS]);
    let split = module.params[g::LANES] > 0.5;
    let lanes = 1 + usize::from(split);
    let auto = g::REGENS[g::regen_index(module.params[g::REGEN])] != 0;
    let view = live_analysis_fast(ui, module.instance_id).and_then(|s| analysis::trance_gate(&s));
    // The lanes' labels (L, R) stand in a gutter on the left.
    let gutter = if split { m.u(0.7) } else { 0.0 };
    let inner = Rect::from_min_max(
        pos2(rect.left() + m.u(0.3) + gutter, rect.top() + m.u(0.3)),
        pos2(rect.right() - m.u(0.3), rect.bottom() - m.u(0.3)),
    );
    let layout = Layout::new(inner, steps, lanes, m.u(STRIP));
    let mut patterns: Vec<Pattern> = (0..lanes)
        .map(|lane| Pattern::read(&module.params, steps, lane))
        .collect();
    let mut edited = Vec::new();
    // Editing is off while the engine makes the patterns.
    if !auto {
        // Any finger works, also while another one holds a keyboard key.
        ui.interact(rect, id, Sense::click_and_drag());
        let last_id = id.with("last painted");
        let mut changed = [false; 2];
        let mut ticked = false;
        for touch in touches(ui, id) {
            match touch {
                Touch::Press(_) => {
                    ui.data_mut(|d| d.remove::<(usize, usize)>(last_id));
                }
                Touch::Release {
                    at: p, tap: true, ..
                } => {
                    if let Some((lane, i)) =
                        layout.link_hit(p, m.u(0.5).min(layout.cell(0, 0).width() * 0.5))
                    {
                        patterns[lane].toggle_tie(i);
                        changed[lane] = true;
                        ticked = true;
                    } else if let Some((lane, i)) = layout.bar_at(p) {
                        let bar = layout.parts(lane, i).0;
                        patterns[lane].tap(i, level_at(bar, p.y));
                        changed[lane] = true;
                        ticked = true;
                    }
                }
                Touch::Release { .. } => {
                    ui.data_mut(|d| d.remove::<(usize, usize)>(last_id));
                }
                Touch::Drag(p, _) => {
                    // The steps the finger crossed since the last step (in its lane) all take the height under it.
                    if let Some((lane, i)) = layout.bar_at(p) {
                        let bar = layout.parts(lane, i).0;
                        let level = level_at(bar, p.y);
                        let last: Option<(usize, usize)> = ui.data(|d| d.get_temp(last_id));
                        let (a, b) = match last {
                            Some((l, j)) if l == lane => (j.min(i), j.max(i)),
                            _ => (i, i),
                        };
                        for j in a..=b {
                            patterns[lane].paint(j, level);
                        }
                        ui.data_mut(|d| d.insert_temp(last_id, (lane, i)));
                        changed[lane] = true;
                    }
                }
            }
        }
        for lane in 0..lanes {
            if changed[lane] {
                edited.extend(patterns[lane].write(&mut module.params, lane));
            }
        }
        if ticked && !edited.is_empty() {
            crate::haptics::fine(ui.ctx());
        }
    }
    // What the window shows: what the engine plays while it makes the patterns, else the module's own.
    let step = view.as_ref().map(|v| v.step);
    if auto && let Some(v) = view.as_ref() {
        let n = v.steps.min(g::MAX_STEPS).min(steps);
        patterns[0] = Pattern {
            levels: v.levels[..n].to_vec(),
            ties: v.ties[..n].to_vec(),
        };
        if lanes == 2 {
            patterns[1] = Pattern {
                levels: v.levels_r[..n].to_vec(),
                ties: v.ties_r[..n].to_vec(),
            };
        }
    }
    draw_window(ui, cx, rect, &layout, ink, &patterns, step, auto);
    edited
}

/// The window: the steps as bars (a tied block is one bar), the lit step, the links and the step numbers; the lanes'
/// labels when there are two.
#[allow(clippy::too_many_arguments)]
fn draw_window(
    ui: &Ui,
    cx: &UiCtx,
    rect: Rect,
    layout: &Layout,
    ink: Color32,
    patterns: &[Pattern],
    lit: Option<usize>,
    auto: bool,
) {
    let (m, colors) = (cx.m, &cx.theme.colors);
    let painter = ui.painter();
    let text = colors.text.to_color32();
    let muted = text.gamma_multiply(0.55);
    gear::glass(painter, cx, rect, m.u(0.24));
    let n = layout.n;
    let numbers = FontId::proportional(m.u(if n > 16 { 0.34 } else { 0.42 }));
    let hair = 1.0 / m.ppp();
    for (lane, pattern) in patterns.iter().enumerate() {
        let n = n.min(pattern.len());
        if patterns.len() == 2 {
            let first = layout.cell(lane, 0);
            painter.text(
                pos2(layout.rect.left() - m.u(0.35), first.top() + m.u(0.5)),
                Align2::CENTER_CENTER,
                if lane == 0 { "L" } else { "R" },
                FontId::proportional(m.u(0.5)),
                muted,
            );
        }
        for i in 0..n {
            let (bars, strip_rect) = layout.parts(lane, i);
            let col = bars.shrink2(vec2(m.u(0.04), m.u(0.06)));
            // Beat groups: a lighter backdrop every other group of four steps.
            painter.rect_filled(
                col,
                m.u(0.12),
                text.gamma_multiply(if (i / 4) % 2 == 0 { 0.07 } else { 0.035 }),
            );
            let level = pattern.levels[i];
            let tied_before = pattern.ties[i];
            let tied_after = i + 1 < n && pattern.ties[i + 1];
            if level > 0.0 {
                let h = col.height() * level;
                let left = col.left() - if tied_before { m.u(0.04) } else { 0.0 };
                let right = col.right() + if tied_after { m.u(0.04) } else { 0.0 };
                let bar = Rect::from_x_y_ranges(left..=right, (col.bottom() - h)..=col.bottom());
                let tone = gear::mix(gear::floor(cx), ink, 0.5 + 0.45 * level);
                painter.rect_filled(bar, m.u(0.12), tone);
                // The bar's height is what the finger takes hold of: a metal cap at its top.
                let at = pos2(bar.center().x, bar.top().min(bar.bottom() - m.t()));
                let cap = vec2(bar.width(), 2.0 * m.t());
                gear::cap(painter, cx, Rect::from_center_size(at, cap));
            } else {
                painter.rect_filled(
                    Rect::from_x_y_ranges(col.x_range(), (col.bottom() - m.u(0.1))..=col.bottom()),
                    m.u(0.05),
                    muted.gamma_multiply(0.35),
                );
            }
            // The step that sounds: a thin outline round its column.
            let sounding = Some(i) == lit;
            if sounding {
                painter.rect_stroke(
                    col.expand(m.u(0.03)),
                    m.u(0.14),
                    Stroke::new(hair.max(m.u(0.03)), text.gamma_multiply(0.85)),
                    StrokeKind::Outside,
                );
            }
            painter.text(
                strip_rect.center(),
                Align2::CENTER_CENTER,
                format!("{}", i + 1),
                numbers.clone(),
                if sounding {
                    text
                } else {
                    muted.gamma_multiply(0.8)
                },
            );
            // The link to the next step: a chain button, lit when tied; none after a cleared step.
            if i + 1 < n && level > 0.0 {
                let at = layout.link(lane, i);
                let radius = (m.u(0.26)).min(strip_rect.height() * 0.45);
                if pattern.ties[i + 1] {
                    painter.circle_filled(at, radius, ink);
                    painter.circle_stroke(
                        at,
                        radius,
                        Stroke::new(hair * 1.2, text.gamma_multiply(0.9)),
                    );
                } else {
                    painter.circle_stroke(
                        at,
                        radius,
                        Stroke::new(hair * 1.2, muted.gamma_multiply(0.6)),
                    );
                }
            }
        }
    }
    if auto {
        painter.text(
            pos2(rect.right() - m.u(0.4), rect.top() + m.u(0.3)),
            Align2::RIGHT_TOP,
            "AUTO",
            FontId::proportional(m.u(0.4)),
            ink,
        );
    }
}

/// One row of pills in `rect` with `labels` (relative widths `weights`). The index of a pill that was tapped, if any.
pub(super) fn pills(
    ui: &mut Ui,
    cx: &UiCtx,
    id: Id,
    rect: Rect,
    labels: &[&str],
    weights: &[f32],
) -> Option<usize> {
    let m = cx.m;
    let gap = m.u(0.25);
    let total: f32 = weights.iter().sum();
    let room = rect.width() - gap * (labels.len() - 1) as f32;
    let mut x = rect.left();
    let mut picked = None;
    for (k, label) in labels.iter().enumerate() {
        let w = room * weights[k] / total;
        let r = Rect::from_min_size(pos2(x, rect.top()), vec2(w, rect.height()));
        x += w + gap;
        ui.interact(r, id.with(k), Sense::click());
        let down_id = id.with((k, "pill down"));
        for touch in touches(ui, id.with(k)) {
            match touch {
                Touch::Press(_) => ui.data_mut(|d| d.insert_temp(down_id, true)),
                Touch::Release { tap, .. } => {
                    ui.data_mut(|d| d.remove::<bool>(down_id));
                    if tap {
                        picked = Some(k);
                    }
                }
                Touch::Drag(..) => {}
            }
        }
        let pressed = ui.data(|d| d.get_temp::<bool>(down_id)).unwrap_or(false);
        let light = pressed.then(|| gear::ink(cx, 0.8));
        gear::raised(ui.painter(), cx, r, light);
        ui.painter().text(
            r.center(),
            Align2::CENTER_CENTER,
            label,
            m.font_id(FontSize::Pt10),
            gear::ink(cx, 0.8),
        );
    }
    picked
}

/// The pattern actions: the shifts, Random, Clear. With split lanes they work on both.
fn actions(
    ui: &mut Ui,
    cx: &UiCtx,
    id: Id,
    rect: Rect,
    module: &mut ModuleInstance,
    _: &mut PanelState,
    _ink: Color32,
) -> Vec<usize> {
    if module.params.len() < g::PARAMS {
        return Vec::new();
    }
    let steps = g::steps_of(module.params[g::STEPS]);
    let picked = pills(
        ui,
        cx,
        id,
        rect,
        &["<", ">", "RANDOM", "CLEAR"],
        &[0.6, 0.6, 1.4, 1.2],
    );
    let Some(k) = picked else {
        return Vec::new();
    };
    crate::haptics::fine(ui.ctx());
    let lanes = 1 + usize::from(module.params[g::LANES] > 0.5);
    let seed = ui.input(|i| i.time.to_bits()) ^ 0x9E37_79B9_7F4A_7C15;
    let density = module.params[g::DENSITY];
    let mut changed = Vec::new();
    for lane in 0..lanes {
        let mut pattern = Pattern::read(&module.params, steps, lane);
        match k {
            0 => pattern.shift(-1),
            1 => pattern.shift(1),
            2 => pattern.random(seed.rotate_left(17 * lane as u32 + 1), density),
            _ => pattern.clear(),
        }
        changed.extend(pattern.write(&mut module.params, lane));
    }
    changed
}

/// The three scrub switches: play mode, how often a new random pattern is made, linked or split lanes.
fn scrubs(
    ui: &mut Ui,
    cx: &UiCtx,
    id: Id,
    rect: Rect,
    module: &mut ModuleInstance,
    _: &mut PanelState,
    _ink: Color32,
) -> Vec<usize> {
    if module.params.len() < g::PARAMS {
        return Vec::new();
    }
    // Short words only: a caption and its value must fit side by side in a third of the card, without arrows.
    let specs: [(usize, &str, &[&str]); 3] = [
        (
            g::MODE,
            "MODE",
            &["FWD", "BWD", "PING", "PEND", "RAND", "DRUNK"],
        ),
        (g::REGEN, "NEW", &["MAN", "EACH", "2", "4", "8"]),
        (g::LANES, "LANES", &["LNK", "SPLIT"]),
    ];
    let (m, colors) = (cx.m, &cx.theme.colors);
    let gap = m.u(0.25);
    let w = (rect.width() - 2.0 * gap) / 3.0;
    let mut changed = Vec::new();
    for (k, (param, caption, items)) in specs.iter().enumerate() {
        let r = Rect::from_min_size(
            pos2(rect.left() + (w + gap) * k as f32, rect.top()),
            vec2(w, rect.height()),
        );
        ui.interact(r, id.with(k), Sense::click_and_drag());
        let count = items.len();
        let current = ((count - 1) as f32 * module.params[*param].clamp(0.0, 1.0)).round() as usize;
        // A drag up goes on through the items, a drag down back; a tap goes on, round the end. Any finger works.
        let (acc_id, down_id) = (id.with((k, "scrub")), id.with((k, "scrub down")));
        let mut next = current;
        for touch in touches(ui, id.with(k)) {
            match touch {
                Touch::Press(_) => {
                    ui.data_mut(|d| {
                        d.insert_temp(acc_id, 0.0f32);
                        d.insert_temp(down_id, true);
                    });
                }
                Touch::Drag(_, delta) => {
                    let step = m.u(0.7);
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
                        next = (next + 1) % count;
                    }
                    ui.data_mut(|d| d.remove::<bool>(down_id));
                }
            }
        }
        if next != current {
            crate::haptics::fine(ui.ctx());
            let value = next as f32 / (count - 1) as f32;
            module.params[*param] = value;
            changed.push(*param);
        }
        let pressed = ui.data(|d| d.get_temp::<bool>(down_id)).unwrap_or(false);
        gear::glass(ui.painter(), cx, r, m.u(0.2));
        if pressed {
            ui.painter().rect_filled(r, m.u(0.2), gear::ink(cx, 0.06));
        }
        let text = colors.text.to_color32();
        // The caption small and pale, the value in the module's colour; no arrows, the caption is short.
        ui.painter().text(
            pos2(r.left() + m.u(0.4), r.center().y),
            Align2::LEFT_CENTER,
            *caption,
            m.font_id(FontSize::Pt8),
            text.gamma_multiply(0.5),
        );
        let shown = items[next.min(count - 1)];
        ui.painter().text(
            pos2(r.right() - m.u(0.4), r.center().y),
            Align2::RIGHT_CENTER,
            shown,
            m.font_id(FontSize::Pt10),
            gear::ink(cx, 1.0),
        );
    }
    changed
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pattern(levels: &[f32], ties: &[bool]) -> Pattern {
        Pattern {
            levels: levels.to_vec(),
            ties: ties.to_vec(),
        }
    }

    #[test]
    fn a_tap_sets_at_the_touched_height_and_clears_a_set_step_and_a_tie_hands_on_its_level() {
        let mut p = pattern(&[0.0, 0.0], &[false, false]);
        p.tap(0, 0.6);
        assert_eq!(p.levels, [0.6, 0.0]);
        p.tap(0, 0.6);
        assert_eq!(p.levels, [0.0, 0.0]);
        // Clearing the head of a tie: the next step keeps the level and begins a new block.
        let mut p = pattern(&[1.0, 1.0, 1.0], &[false, true, true]);
        p.tap(0, 1.0);
        assert_eq!(p.levels, [0.0, 1.0, 1.0]);
        assert_eq!(p.ties, [false, false, true]);
        // Clearing the middle one splits the block.
        let mut p = pattern(&[1.0, 1.0, 1.0], &[false, true, true]);
        p.tap(1, 1.0);
        assert_eq!(p.levels, [1.0, 0.0, 1.0]);
        assert_eq!(p.ties, [false, false, false]);
    }

    #[test]
    fn dragging_paints_the_height_and_moves_a_tied_block_as_one() {
        let mut p = pattern(&[1.0, 1.0, 0.0, 0.5], &[false, true, false, false]);
        p.paint(1, 0.4);
        assert_eq!(p.levels, [0.4, 0.4, 0.0, 0.5]);
        // A cleared step is set at the height.
        p.paint(2, 0.7);
        assert_eq!((p.levels[2], p.ties[2]), (0.7, false));
        // A lone step takes the height alone.
        p.paint(3, 0.2);
        assert_eq!(p.levels, [0.4, 0.4, 0.7, 0.2]);
    }

    #[test]
    fn the_link_ties_and_cuts_and_a_tie_to_a_cleared_step_sets_it() {
        let mut p = pattern(&[0.6, 0.0, 1.0, 1.0], &[false, false, false, true]);
        p.toggle_tie(0);
        assert_eq!(p.levels[..2], [0.6, 0.6]);
        assert_eq!(p.ties, [false, true, false, true]);
        // Tied to a block: the whole block follows.
        p.toggle_tie(1);
        assert_eq!(p.ties, [false, true, true, true]);
        assert_eq!(p.levels, [0.6, 0.6, 0.6, 0.6]);
        // Cut again.
        p.toggle_tie(1);
        assert_eq!(p.ties, [false, true, false, true]);
        // A link after a cleared step does nothing.
        let mut p = pattern(&[0.0, 1.0], &[false, false]);
        p.toggle_tie(0);
        assert_eq!(p.ties, [false, false]);
    }

    #[test]
    fn shift_keeps_the_pattern_and_the_first_step_is_never_tied() {
        let mut p = pattern(&[1.0, 1.0, 0.0, 1.0], &[false, true, false, false]);
        p.shift(1);
        assert_eq!(p.levels, [1.0, 1.0, 1.0, 0.0]);
        assert_eq!(p.ties, [false, false, true, false]);
        p.shift(-1);
        assert_eq!(p.levels, [1.0, 1.0, 0.0, 1.0]);
        assert!(!p.ties[0]);
    }

    #[test]
    fn random_makes_a_new_pattern_per_seed_with_something_on() {
        let mut p = pattern(&[0.0; 16], &[false; 16]);
        p.random(7, 0.55);
        let first = p.clone();
        assert!(p.levels.iter().any(|&l| l > 0.0));
        p.random(8, 0.55);
        assert_ne!(p, first);
        for i in 1..16 {
            assert!(!p.ties[i] || p.levels[i - 1] > 0.0);
        }
    }

    #[test]
    fn the_pattern_round_trips_through_the_params_and_the_engines_effective_levels() {
        let mut params = g::DEFAULTS.to_vec();
        let mut p = Pattern::read(&params, 16, 0);
        p.clear();
        p.paint(2, 0.8);
        p.toggle_tie(2);
        p.write(&mut params, 0);
        let eff = g::effective_levels(&params);
        assert_eq!(&eff[..5], [0.0, 0.0, 0.8, 0.8, 0.0]);
        assert_eq!(Pattern::read(&params, 16, 0), p);
    }

    #[test]
    fn a_press_height_maps_to_tenths_and_the_layout_places_rows_lanes_and_links() {
        let bar = Rect::from_min_max(pos2(0.0, 0.0), pos2(10.0, 100.0));
        assert_eq!(level_at(bar, 0.0), 1.0);
        assert_eq!(level_at(bar, 100.0), 0.1);
        assert_eq!(level_at(bar, 50.0), 0.5);
        let r = Rect::from_min_size(pos2(0.0, 0.0), vec2(160.0, 40.0));
        // 16 steps: one row; 32: two; split lanes stack.
        let one = Layout::new(r, 16, 1, 4.0);
        assert_eq!(one.cell(0, 15).left(), 150.0);
        assert_eq!(one.cell(0, 0).height(), 40.0);
        let two = Layout::new(r, 32, 1, 4.0);
        assert_eq!(two.cell(0, 16).top(), 20.0);
        assert_eq!(two.bar_at(pos2(5.0, 25.0)), Some((0, 16)));
        assert_eq!(two.bar_at(pos2(5.0, 18.0)), None);
        let split = Layout::new(r, 16, 2, 4.0);
        assert_eq!(split.cell(1, 0).top(), 20.0);
        assert_eq!(split.bar_at(pos2(5.0, 25.0)), Some((1, 0)));
        // The link sits on the edge between two steps in the strip, and a press near it hits.
        let c = one.link(0, 3);
        assert_eq!((c.x, c.y), (40.0, 38.0));
        assert_eq!(one.link_hit(pos2(41.0, 38.0), 3.0), Some((0, 3)));
        assert_eq!(one.link_hit(pos2(46.0, 38.0), 3.0), None);
        // Four rows leave a smaller strip.
        assert!(Layout::new(r, 32, 2, 40.0).strip <= 40.0 / 4.0 * 0.4 + 1e-4);
    }
}
