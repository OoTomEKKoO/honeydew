//! Trance Gate (`honeydew_audio::trance_gate`), Honeydew's own step gate. The card has the pattern window on top (all
//! steps on one page: up to 16 steps in one row, more in two rows), three rows of pills (the pattern actions, the play
//! mode, how often a new random pattern is made), the step length list and the knobs. Output level and dry/wet mix are
//! the module's common Post Gain and Mix.
//!
//! **Editing the pattern**, with no modes. Press on a step and let go: a cleared step is set (at the height you touched),
//! a set one is cleared. Press and drag: the height of every step the finger crosses follows the finger (up and down
//! shape the pattern, left and right paint it). Under the bars, between two steps, sits a small link: a tap ties the two
//! (the second one then takes the first one's level, and the gate does not close between them: one long note, as in
//! Kilohearts' Trance Gate), a tap on a tie cuts it. Dragging a tied step's height moves the whole block.
//! **<** and **>** move the pattern a step, **Random** writes a new pattern (as dense as the Density knob says), **Clear**
//! switches every step off. The mode pills choose the order of the steps; "New pattern" makes a new random pattern on its
//! own every round, every 2nd, 4th or 8th: the window then shows the pattern the engine plays and cannot be edited.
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
use crate::ui::UiCtx;

/// The rows' heights in U: the window, three pill rows, the step length list, the knobs.
const WINDOW: f32 = 5.2;
const PILLS: f32 = 1.0;
const LIST: f32 = 1.25;
const KNOBS: f32 = 2.5;
/// The card's height in U: the rows, the card's header and bottom edge.
pub const HEIGHT: f32 = WINDOW + 3.0 * PILLS + LIST + KNOBS + 2.1;
/// The strip under the bars (the step numbers and the links), in U.
const STRIP: f32 = 0.9;

fn knob_cell(id: u32, label: &'static str, param: usize) -> Part {
    knob(id, label)
        .p(param)
        .label_ink(Ink::TextMuted)
        .font(FontSize::Pt10)
        .margins(0.1, 0.1, 0.1, 0.1)
}

pub(in crate::panels) fn panel() -> Panel {
    Panel::new(vstack([
        hstack([display(1).draw(window).margins(0.1, 0.1, 0.1, 0.1)]).h(Size::U(WINDOW)),
        hstack([display(2).draw(actions).margins(0.1, 0.05, 0.1, 0.05)]).h(Size::U(PILLS)),
        hstack([display(3).draw(modes).margins(0.1, 0.05, 0.1, 0.05)]).h(Size::U(PILLS)),
        hstack([display(4).draw(renewals).margins(0.1, 0.05, 0.1, 0.05)]).h(Size::U(PILLS)),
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

/// The pattern as the window and the actions work on it: per step (up to the length) its level (0 is off) and whether it
/// is tied to the step before it.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Pattern {
    pub levels: Vec<f32>,
    pub ties: Vec<bool>,
}

impl Pattern {
    /// The first `steps` steps of the module's params (a tied step with the level it takes).
    pub(crate) fn read(params: &[f32], steps: usize) -> Self {
        let eff = g::effective_levels(params);
        Self {
            levels: eff[..steps].to_vec(),
            ties: (0..steps)
                .map(|i| i > 0 && params.get(g::TIE0 + i).copied().unwrap_or(0.0) > 0.5)
                .collect(),
        }
    }

    /// Writes the pattern to the params; returns the indices that changed.
    pub(crate) fn write(&self, params: &mut [f32]) -> Vec<usize> {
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
            put(g::LEVEL0 + i, self.levels[i]);
            put(g::TIE0 + i, if self.ties[i] { 1.0 } else { 0.0 });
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

/// Where step `i` of `n` sits in `rect`: up to 16 steps in one row, more in two rows (the first has the first half).
fn cell(rect: Rect, n: usize, i: usize) -> Rect {
    let (rows, per) = if n <= 16 { (1, n) } else { (2, n.div_ceil(2)) };
    let (row, col) = (i / per, i % per);
    let (w, h) = (rect.width() / per as f32, rect.height() / rows as f32);
    Rect::from_min_size(
        pos2(rect.left() + w * col as f32, rect.top() + h * row as f32),
        vec2(w, h),
    )
}

/// The bar area of a `cell` (its top, without the strip), and its strip.
fn parts(cell: Rect, strip: f32) -> (Rect, Rect) {
    let cut = (cell.bottom() - strip).max(cell.top());
    (
        Rect::from_min_max(cell.min, pos2(cell.right(), cut)),
        Rect::from_min_max(pos2(cell.left(), cut), cell.max),
    )
}

/// The link between step `i` and the next: where its small button sits (on the edge between the two cells, in the strip;
/// at the right edge for the last step of a row).
fn link_at(inner: Rect, n: usize, i: usize, strip: f32) -> Pos2 {
    let (_, s) = parts(cell(inner, n, i), strip);
    pos2(s.right(), s.center().y)
}

/// The step whose bar area holds `at`, if any.
fn bar_at(inner: Rect, n: usize, at: Pos2, strip: f32) -> Option<usize> {
    (0..n).find(|&i| parts(cell(inner, n, i), strip).0.contains(at))
}

/// The link whose button is at `at`, if any.
fn link_hit(inner: Rect, n: usize, at: Pos2, strip: f32, reach: f32) -> Option<usize> {
    (0..n.saturating_sub(1)).find(|&i| {
        let c = link_at(inner, n, i, strip);
        let (_, s) = parts(cell(inner, n, i), strip);
        (at.x - c.x).abs() <= reach && at.y >= s.top() && at.y <= s.bottom()
    })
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
    let strip = m.u(STRIP);
    let steps = g::steps_of(module.params[g::STEPS]);
    let auto = g::REGENS[g::regen_index(module.params[g::REGEN])] != 0;
    let view = live_analysis_fast(ui, module.instance_id).and_then(|s| analysis::trance_gate(&s));
    let inner = rect.shrink2(vec2(m.u(0.3), m.u(0.3)));
    let mut pattern = Pattern::read(&module.params, steps);
    let mut edited = Vec::new();
    // Editing is off while the engine makes the patterns.
    if !auto {
        let response = ui.interact(rect, id, Sense::click_and_drag());
        let last_id = id.with("last painted");
        let mut changed = false;
        if let Some(p) = response.interact_pointer_pos() {
            if response.clicked() {
                if let Some(i) = link_hit(inner, steps, p, strip, m.u(0.55)) {
                    pattern.toggle_tie(i);
                    changed = true;
                } else if let Some(i) = bar_at(inner, steps, p, strip) {
                    let bar = parts(cell(inner, steps, i), strip).0;
                    pattern.tap(i, level_at(bar, p.y));
                    changed = true;
                }
            } else if response.dragged() {
                // The steps the finger crossed since the last frame all take the height under it.
                if let Some(i) = bar_at(inner, steps, p, strip) {
                    let bar = parts(cell(inner, steps, i), strip).0;
                    let level = level_at(bar, p.y);
                    let last: Option<usize> = ui.data(|d| d.get_temp(last_id));
                    let (a, b) = match last {
                        Some(l) => (l.min(i), l.max(i)),
                        None => (i, i),
                    };
                    for j in a..=b {
                        pattern.paint(j, level);
                    }
                    ui.data_mut(|d| d.insert_temp(last_id, i));
                    changed = true;
                }
            }
        }
        if response.drag_stopped() || !response.dragged() {
            ui.data_mut(|d| d.remove::<usize>(last_id));
        }
        if changed {
            if response.clicked() {
                crate::haptics::fine(ui.ctx());
            }
            edited = pattern.write(&mut module.params);
        }
    }
    // What the window shows: what the engine plays while it makes the patterns, else the module's own.
    let step = view.as_ref().map(|v| v.step);
    if auto && let Some(v) = view.as_ref() {
        let n = v.steps.min(g::MAX_STEPS);
        pattern = Pattern {
            levels: v.levels[..n].to_vec(),
            ties: v.ties[..n].to_vec(),
        };
    }
    draw_window(ui, cx, rect, inner, ink, &pattern, step, auto);
    edited
}

/// The window: the steps as bars (a tied block is one bar), the lit step, the links and the step numbers.
#[allow(clippy::too_many_arguments)]
pub(crate) fn draw_window(
    ui: &Ui,
    cx: &UiCtx,
    rect: Rect,
    inner: Rect,
    ink: Color32,
    pattern: &Pattern,
    lit: Option<usize>,
    auto: bool,
) {
    let (m, colors) = (cx.m, &cx.theme.colors);
    let painter = ui.painter();
    let text = colors.text.to_color32();
    let muted = text.gamma_multiply(0.55);
    painter.rect_filled(rect, m.u(0.3), colors.control_fill.to_color32());
    let n = pattern.len();
    let strip = m.u(STRIP);
    let numbers = FontId::proportional(m.u(if n > 16 { 0.34 } else { 0.42 }));
    let hair = 1.0 / m.ppp();
    for i in 0..n {
        let c = cell(inner, n, i);
        let (bars, strip_rect) = parts(c, strip);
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
            painter.rect_filled(bar, m.u(0.12), ink.gamma_multiply(0.45 + 0.35 * level));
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
            pos2(strip_rect.center().x, strip_rect.center().y),
            Align2::CENTER_CENTER,
            format!("{}", i + 1),
            numbers.clone(),
            if sounding {
                text
            } else {
                muted.gamma_multiply(0.8)
            },
        );
        // The link to the next step: a small chain button, lit when tied; none after a cleared step.
        if i + 1 < n && level > 0.0 {
            let at = link_at(inner, n, i, strip);
            let tied = pattern.ties[i + 1];
            let radius = m.u(0.17);
            if tied {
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

/// One row of pills in `rect` with `labels` (relative widths `weights`); `selected` is lit. The index of a pill that was
/// tapped, if any.
#[allow(clippy::too_many_arguments)]
fn pills(
    ui: &mut Ui,
    cx: &UiCtx,
    id: Id,
    rect: Rect,
    ink: Color32,
    labels: &[&str],
    weights: &[f32],
    selected: Option<usize>,
) -> Option<usize> {
    let (m, colors) = (cx.m, &cx.theme.colors);
    let gap = m.u(0.25);
    let total: f32 = weights.iter().sum();
    let room = rect.width() - gap * (labels.len() - 1) as f32;
    let mut x = rect.left();
    let mut picked = None;
    for (k, label) in labels.iter().enumerate() {
        let w = room * weights[k] / total;
        let r = Rect::from_min_size(pos2(x, rect.top()), vec2(w, rect.height()));
        x += w + gap;
        let response = ui.interact(r, id.with(k), Sense::click());
        let lit = selected == Some(k);
        let fill = colors.control_fill.to_color32();
        let fill = if lit {
            ink.gamma_multiply(0.9)
        } else if response.is_pointer_button_down_on() {
            fill.gamma_multiply(1.6)
        } else {
            fill
        };
        ui.painter().rect_filled(r, m.u(0.4), fill);
        ui.painter().text(
            r.center(),
            Align2::CENTER_CENTER,
            label,
            m.font_id(FontSize::Pt10),
            if lit {
                Color32::BLACK
            } else {
                colors.text.to_color32().gamma_multiply(0.75)
            },
        );
        if response.clicked() {
            picked = Some(k);
        }
    }
    picked
}

/// The pattern actions: the shifts, Random, Clear.
fn actions(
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
    let steps = g::steps_of(module.params[g::STEPS]);
    let picked = pills(
        ui,
        cx,
        id,
        rect,
        ink,
        &["<", ">", "RANDOM", "CLEAR"],
        &[0.6, 0.6, 1.4, 1.2],
        None,
    );
    let Some(k) = picked else {
        return Vec::new();
    };
    crate::haptics::fine(ui.ctx());
    let mut pattern = Pattern::read(&module.params, steps);
    match k {
        0 => pattern.shift(-1),
        1 => pattern.shift(1),
        2 => pattern.random(
            ui.input(|i| i.time.to_bits()) ^ 0x9E37_79B9_7F4A_7C15,
            module.params[g::DENSITY],
        ),
        _ => pattern.clear(),
    }
    pattern.write(&mut module.params)
}

/// The play mode pills.
fn modes(
    ui: &mut Ui,
    cx: &UiCtx,
    id: Id,
    rect: Rect,
    module: &mut ModuleInstance,
    _: &mut PanelState,
    ink: Color32,
) -> Vec<usize> {
    select_row(
        ui,
        cx,
        id,
        rect,
        module,
        ink,
        g::MODE,
        g::MODES.len(),
        &[
            "FORWARD",
            "BACKWARD",
            "PING-PONG",
            "PENDULUM",
            "RANDOM",
            "DRUNK",
        ],
    )
}

/// How often a new random pattern is made: never (only the Random button), or every 1, 2, 4, 8 rounds.
fn renewals(
    ui: &mut Ui,
    cx: &UiCtx,
    id: Id,
    rect: Rect,
    module: &mut ModuleInstance,
    _: &mut PanelState,
    ink: Color32,
) -> Vec<usize> {
    select_row(
        ui,
        cx,
        id,
        rect,
        module,
        ink,
        g::REGEN,
        g::REGENS.len(),
        &["NEW: MANUAL", "EACH ROUND", "EVERY 2", "EVERY 4", "EVERY 8"],
    )
}

/// A row of pills that sets a menu param `param` of `count` items.
#[allow(clippy::too_many_arguments)]
fn select_row(
    ui: &mut Ui,
    cx: &UiCtx,
    id: Id,
    rect: Rect,
    module: &mut ModuleInstance,
    ink: Color32,
    param: usize,
    count: usize,
    labels: &[&str],
) -> Vec<usize> {
    if module.params.len() < g::PARAMS {
        return Vec::new();
    }
    let current = ((count - 1) as f32 * module.params[param].clamp(0.0, 1.0)).round() as usize;
    let weights = vec![1.0; labels.len()];
    let Some(k) = pills(ui, cx, id, rect, ink, labels, &weights, Some(current)) else {
        return Vec::new();
    };
    crate::haptics::fine(ui.ctx());
    let value = k as f32 / (count - 1) as f32;
    if module.params[param] == value {
        return Vec::new();
    }
    module.params[param] = value;
    vec![param]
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
        let mut p = Pattern::read(&params, 16);
        p.clear();
        p.paint(2, 0.8);
        p.toggle_tie(2);
        p.write(&mut params);
        let eff = g::effective_levels(&params);
        assert_eq!(&eff[..5], [0.0, 0.0, 0.8, 0.8, 0.0]);
        assert_eq!(Pattern::read(&params, 16), p);
    }

    #[test]
    fn a_press_height_maps_to_tenths_and_up_to_sixteen_steps_fill_one_row() {
        let bar = Rect::from_min_max(pos2(0.0, 0.0), pos2(10.0, 100.0));
        assert_eq!(level_at(bar, 0.0), 1.0);
        assert_eq!(level_at(bar, 100.0), 0.1);
        assert_eq!(level_at(bar, 50.0), 0.5);
        let r = Rect::from_min_size(pos2(0.0, 0.0), vec2(160.0, 40.0));
        assert_eq!(cell(r, 16, 15).left(), 150.0);
        assert_eq!(cell(r, 32, 16).top(), 20.0);
        assert_eq!(bar_at(r, 32, pos2(5.0, 5.0), 4.0), Some(0));
        assert_eq!(bar_at(r, 32, pos2(5.0, 18.0), 4.0), None);
        assert_eq!(bar_at(r, 32, pos2(5.0, 25.0), 4.0), Some(16));
        // The link sits on the edge between two steps in the strip.
        let c = link_at(r, 16, 3, 4.0);
        assert_eq!((c.x, c.y), (40.0, 38.0));
        assert_eq!(link_hit(r, 16, pos2(41.0, 38.0), 4.0, 3.0), Some(3));
    }
}
