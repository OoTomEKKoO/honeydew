//! Trance Gate (`honeydew_audio::trance_gate`), Honeydew's own step gate. The card has the pattern window on top (all
//! steps on one page: up to 16 steps in one row, more in two rows), a row of pattern actions, the step length list and
//! the knobs Steps, Attack, Release and Depth. Output level and dry/wet mix are the module's common Post Gain and Mix.
//!
//! **Editing the pattern** (no modes): a tap on a step sets it, a tap on a set step clears it again; a drag over several
//! steps sets them all and ties them into one long open gate (the Kilohearts way: a tied step does not close and open
//! again). A tap on a step of a tie clears just that step; the steps after it keep their level and start a new tie.
//! **Shift** moves the pattern a step either way, **Reverse** turns it round, **Random** writes a new random pattern (not
//! the params), **Clear** switches every step off.
//!
//! The playhead is a thin line that runs through the window with the song, and the step it is on lights up.

use eframe::egui::{Align2, Color32, FontId, Id, Rect, Sense, Stroke, Ui, pos2, vec2};
use honeydew_audio::analysis;
use honeydew_audio::trance_gate as g;

use super::live_analysis_fast;
use crate::metrics::FontSize;
use crate::panels::build::*;
use crate::panels::{Ink, PanelState};
use crate::song::ModuleInstance;
use crate::ui::UiCtx;

/// The rows' heights in U: the window, the actions, the step length list, the knobs.
const ROWS: [f32; 4] = [4.6, 1.05, 1.25, 2.5];
/// The card's height in U: the rows, the card's header and bottom edge.
pub const HEIGHT: f32 = 4.6 + 1.05 + 1.25 + 2.5 + 2.1;

fn knob_cell(id: u32, label: &'static str, param: usize) -> Part {
    knob(id, label)
        .p(param)
        .label_ink(Ink::TextMuted)
        .font(FontSize::Pt10)
        .margins(0.1, 0.1, 0.1, 0.1)
}

pub(in crate::panels) fn panel() -> Panel {
    Panel::new(vstack([
        hstack([display(1).draw(window).margins(0.1, 0.1, 0.1, 0.1)]).h(Size::U(ROWS[0])),
        hstack([display(2).draw(actions).margins(0.1, 0.05, 0.1, 0.05)]).h(Size::U(ROWS[1])),
        list(3, "1/32 · 1/16 · 1/8 · 1/4 · 1/16T · 1/8T", Bar::Bottom)
            .p(g::RATE)
            .h(Size::U(ROWS[2])),
        hstack([
            knob_cell(4, "STEPS", g::STEPS),
            knob_cell(5, "ATTACK", g::ATTACK),
            knob_cell(6, "RELEASE", g::RELEASE),
            knob_cell(7, "DEPTH", g::DEPTH),
        ])
        .h(Size::U(ROWS[3])),
    ]))
}

/// The pattern as the window and the actions work on it: per step (up to the length) whether it is on, its level and
/// whether it is tied to the step before it.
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

    /// A tap: clears a set step (the steps tied after it keep their level and begin a new tie) or sets a cleared one.
    pub(crate) fn tap(&mut self, i: usize) {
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
            self.levels[i] = 1.0;
            self.ties[i] = false;
        }
    }

    /// A drag from step `a` to step `b` (either way): sets all of them into one tied block that begins at the first.
    pub(crate) fn tie(&mut self, a: usize, b: usize) {
        let (from, to) = (a.min(b), a.max(b).min(self.len() - 1));
        let level = if self.levels[from] > 0.0 {
            self.levels[from]
        } else {
            1.0
        };
        for i in from..=to {
            self.levels[i] = level;
            self.ties[i] = i > from;
        }
        self.ties[from] = false;
        if to + 1 < self.len() {
            self.ties[to + 1] = false;
        }
    }

    /// Moves the pattern one step to the right (`by` 1) or left (`by` −1), round the end.
    pub(crate) fn shift(&mut self, by: i32) {
        let n = self.len();
        if n < 2 {
            return;
        }
        if by >= 0 {
            self.levels.rotate_right(1);
            self.ties.rotate_right(1);
        } else {
            self.levels.rotate_left(1);
            self.ties.rotate_left(1);
        }
        // The first step cannot be tied to a step "before" it, and a tie that went round the end is cut.
        self.ties[0] = false;
    }

    /// Turns the pattern round: a tied block stays a block.
    pub(crate) fn reverse(&mut self) {
        let n = self.len();
        let old_ties = self.ties.clone();
        self.levels.reverse();
        for j in 0..n {
            let i = n - 1 - j;
            // New step j is tied to j − 1 when old step i + 1 was tied to old step i.
            self.ties[j] = i + 1 < n && old_ties[i + 1];
        }
    }

    pub(crate) fn clear(&mut self) {
        self.levels.fill(0.0);
        self.ties.fill(false);
    }

    /// A random pattern from `seed`: about half the steps on, some softer, some tied to the one before.
    pub(crate) fn random(&mut self, seed: u64) {
        let mut x = seed | 1;
        let mut next = move || {
            x ^= x << 13;
            x ^= x >> 7;
            x ^= x << 17;
            (x >> 11) as f32 / (1u64 << 53) as f32
        };
        for i in 0..self.len() {
            let on = next() < 0.55;
            let tie = on && i > 0 && self.levels[i - 1] > 0.0 && next() < 0.25;
            self.levels[i] = match (on, tie) {
                (false, _) => 0.0,
                (true, true) => self.levels[i - 1],
                (true, false) if next() < 0.2 => 0.6,
                (true, false) => 1.0,
            };
            self.ties[i] = tie;
        }
        // At least one step stays on.
        if self.levels.iter().all(|&l| l == 0.0) {
            self.levels[0] = 1.0;
        }
    }
}

/// Where step `i` of `n` sits in `rect`: up to 16 steps in one row, more in two rows (the first row has the first half).
fn cell(rect: Rect, n: usize, i: usize) -> Rect {
    let (rows, per) = if n <= 16 { (1, n) } else { (2, n.div_ceil(2)) };
    let (row, col) = (i / per, i % per);
    let (w, h) = (rect.width() / per as f32, rect.height() / rows as f32);
    Rect::from_min_size(
        pos2(rect.left() + w * col as f32, rect.top() + h * row as f32),
        vec2(w, h),
    )
}

/// The step under `at`, if any.
fn step_at(rect: Rect, n: usize, at: eframe::egui::Pos2) -> Option<usize> {
    (0..n).find(|&i| cell(rect, n, i).contains(at))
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
    let steps = g::steps_of(module.params[g::STEPS]);
    let mut pattern = Pattern::read(&module.params, steps);
    let inner = rect.shrink2(vec2(cx.m.u(0.3), cx.m.u(0.3)));
    // Editing: a tap sets or clears the step; a drag over several ties them.
    let response = ui.interact(rect, id, Sense::click_and_drag());
    let drag_id = id.with("drag from");
    let mut dragging: Option<(usize, usize)> = None;
    if response.drag_started()
        && let Some(start) = response
            .interact_pointer_pos()
            .and_then(|p| step_at(inner, steps, p))
    {
        ui.data_mut(|d| d.insert_temp(drag_id, start));
    }
    let from: Option<usize> = ui.data(|d| d.get_temp(drag_id));
    if response.dragged()
        && let (Some(from), Some(at)) = (from, response.interact_pointer_pos())
        && let Some(to) = step_at(inner, steps, at)
    {
        dragging = Some((from, to));
    }
    let mut before = pattern.clone();
    if response.drag_stopped() {
        if let Some((from, to)) = ui.data(|d| d.get_temp::<(usize, usize)>(drag_id.with("last"))) {
            if from != to {
                pattern.tie(from, to);
            } else {
                pattern.tap(from);
            }
        }
        ui.data_mut(|d| {
            d.remove::<usize>(drag_id);
            d.remove::<(usize, usize)>(drag_id.with("last"));
        });
    } else if response.clicked()
        && let Some(i) = response
            .interact_pointer_pos()
            .and_then(|p| step_at(inner, steps, p))
    {
        pattern.tap(i);
        crate::haptics::fine(ui.ctx());
    }
    if let Some(d) = dragging {
        ui.data_mut(|data| data.insert_temp(drag_id.with("last"), d));
    }
    std::mem::swap(&mut before, &mut pattern);
    let edited = if before != pattern {
        before.write(&mut module.params)
    } else {
        Vec::new()
    };
    let shown = if edited.is_empty() { &pattern } else { &before };
    let position =
        live_analysis_fast(ui, module.instance_id).and_then(|s| analysis::trance_gate(&s));
    draw_window(
        ui,
        cx,
        rect,
        inner,
        ink,
        shown,
        dragging,
        position.map(|p| p[0]),
    );
    edited
}

/// The window: the steps as bars (a tied block is one bar), the lit step, the playhead and the step numbers.
#[allow(clippy::too_many_arguments)]
pub(crate) fn draw_window(
    ui: &Ui,
    cx: &UiCtx,
    rect: Rect,
    inner: Rect,
    ink: Color32,
    pattern: &Pattern,
    dragging: Option<(usize, usize)>,
    position: Option<f32>,
) {
    let (m, colors) = (cx.m, &cx.theme.colors);
    let painter = ui.painter();
    let text = colors.text.to_color32();
    let muted = text.gamma_multiply(0.55);
    painter.rect_filled(rect, m.u(0.3), colors.control_fill.to_color32());
    let n = pattern.len();
    let lit = position.map(|p| (p as usize).min(n.saturating_sub(1)));
    let numbers = FontId::proportional(m.u(if n > 16 { 0.34 } else { 0.42 }));
    for i in 0..n {
        let c = cell(inner, n, i);
        let col = c.shrink2(vec2(m.u(0.04), m.u(0.1)));
        let bar_area = Rect::from_min_max(col.min, pos2(col.right(), col.bottom() - m.u(0.55)));
        // Beat groups: a lighter backdrop every other group of four steps.
        painter.rect_filled(
            bar_area,
            m.u(0.12),
            text.gamma_multiply(if (i / 4) % 2 == 0 { 0.07 } else { 0.035 }),
        );
        let level = pattern.levels[i];
        let tied_before = pattern.ties[i];
        let tied_after = i + 1 < n && pattern.ties[i + 1];
        let in_drag = dragging.is_some_and(|(a, b)| (a.min(b)..=a.max(b)).contains(&i));
        if level > 0.0 || in_drag {
            let h = bar_area.height() * if in_drag { 1.0 } else { level };
            let left = bar_area.left() - if tied_before { m.u(0.04) } else { 0.0 };
            let right = bar_area.right() + if tied_after { m.u(0.04) } else { 0.0 };
            let bar =
                Rect::from_x_y_ranges(left..=right, (bar_area.bottom() - h)..=bar_area.bottom());
            let fill = if Some(i) == lit {
                Color32::WHITE
            } else {
                ink.gamma_multiply(if in_drag { 0.55 } else { 0.5 + 0.4 * level })
            };
            painter.rect_filled(bar, m.u(0.12), fill);
        } else {
            painter.rect_filled(
                Rect::from_x_y_ranges(
                    bar_area.x_range(),
                    (bar_area.bottom() - m.u(0.12))..=bar_area.bottom(),
                ),
                m.u(0.06),
                muted.gamma_multiply(0.35),
            );
        }
        if Some(i) == lit {
            painter.rect_stroke(
                bar_area.expand(m.u(0.06)),
                m.u(0.15),
                Stroke::new(m.u(0.1), ink),
                eframe::egui::StrokeKind::Outside,
            );
        }
        // Numbers: every step up to 16; with more every fourth.
        if n <= 16 || i % 4 == 0 {
            painter.text(
                pos2(col.center().x, col.bottom() - m.u(0.27)),
                Align2::CENTER_CENTER,
                format!("{}", i + 1),
                numbers.clone(),
                if Some(i) == lit { text } else { muted },
            );
        }
    }
    // The playhead: a thin line through the step it is on.
    if let Some(p) = position {
        let at = (p.max(0.0) as usize).min(n.saturating_sub(1));
        let c = cell(inner, n, at);
        let x = c.left() + c.width() * p.fract();
        painter.line_segment(
            [pos2(x, c.top()), pos2(x, c.bottom() - m.u(0.55))],
            Stroke::new(m.u(0.1), Color32::WHITE),
        );
    }
}

/// The action pills under the window: the shifts, Reverse, Random and Clear.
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
    let (m, colors) = (cx.m, &cx.theme.colors);
    let steps = g::steps_of(module.params[g::STEPS]);
    let names = ["<", ">", "REVERSE", "RANDOM", "CLEAR"];
    // The shifts are narrower than the words.
    let weights = [0.6, 0.6, 1.4, 1.4, 1.2];
    let gap = m.u(0.25);
    let total: f32 = weights.iter().sum();
    let room = rect.width() - gap * (names.len() - 1) as f32;
    let mut x = rect.left();
    let mut pattern = Pattern::read(&module.params, steps);
    let mut picked = None;
    for (k, name) in names.iter().enumerate() {
        let w = room * weights[k] / total;
        let r = Rect::from_min_size(pos2(x, rect.top()), vec2(w, rect.height()));
        x += w + gap;
        let response = ui.interact(r, id.with(k), Sense::click());
        let fill = colors.control_fill.to_color32();
        ui.painter().rect_filled(
            r,
            m.u(0.4),
            if response.is_pointer_button_down_on() {
                fill.gamma_multiply(1.6)
            } else {
                fill
            },
        );
        ui.painter().text(
            r.center(),
            Align2::CENTER_CENTER,
            name,
            m.font_id(FontSize::Pt10),
            colors.text.to_color32().gamma_multiply(0.75),
        );
        if response.clicked() {
            picked = Some(k);
        }
    }
    let Some(k) = picked else {
        return Vec::new();
    };
    crate::haptics::fine(ui.ctx());
    match k {
        0 => pattern.shift(-1),
        1 => pattern.shift(1),
        2 => pattern.reverse(),
        3 => pattern.random(ui.input(|i| i.time.to_bits()) ^ 0x9E37_79B9_7F4A_7C15),
        _ => pattern.clear(),
    }
    pattern.write(&mut module.params)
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
    fn a_tap_sets_and_clears_and_a_tie_hands_on_its_level() {
        let mut p = pattern(&[0.0, 0.0], &[false, false]);
        p.tap(0);
        assert_eq!(p.levels, [1.0, 0.0]);
        p.tap(0);
        assert_eq!(p.levels, [0.0, 0.0]);
        // Clearing the head of a tie: the next step keeps the level and begins a new block.
        let mut p = pattern(&[1.0, 1.0, 1.0], &[false, true, true]);
        p.tap(0);
        assert_eq!(p.levels, [0.0, 1.0, 1.0]);
        assert_eq!(p.ties, [false, false, true]);
        // Clearing the middle one splits the block.
        let mut p = pattern(&[1.0, 1.0, 1.0], &[false, true, true]);
        p.tap(1);
        assert_eq!(p.levels, [1.0, 0.0, 1.0]);
        assert_eq!(p.ties, [false, false, false]);
    }

    #[test]
    fn a_drag_ties_the_steps_from_the_first_to_the_last_either_way() {
        let mut p = pattern(&[0.0; 5], &[false; 5]);
        p.tie(3, 1);
        assert_eq!(p.levels, [0.0, 1.0, 1.0, 1.0, 0.0]);
        assert_eq!(p.ties, [false, false, true, true, false]);
        // A block that ends in front of a tied step cuts that tie.
        let mut p = pattern(&[1.0, 1.0, 1.0, 1.0], &[false, true, true, true]);
        p.tie(0, 1);
        assert_eq!(p.ties, [false, true, false, true]);
    }

    #[test]
    fn shift_and_reverse_keep_the_pattern_and_the_blocks() {
        let mut p = pattern(&[1.0, 1.0, 0.0, 1.0], &[false, true, false, false]);
        p.shift(1);
        assert_eq!(p.levels, [1.0, 1.0, 1.0, 0.0]);
        assert_eq!(p.ties, [false, false, true, false]);
        let mut p = pattern(&[1.0, 1.0, 0.0, 1.0], &[false, true, false, false]);
        p.reverse();
        assert_eq!(p.levels, [1.0, 0.0, 1.0, 1.0]);
        assert_eq!(p.ties, [false, false, false, true]);
    }

    #[test]
    fn random_writes_a_different_pattern_with_something_on() {
        let mut p = pattern(&[0.0; 16], &[false; 16]);
        p.random(7);
        let first = p.clone();
        assert!(p.levels.iter().any(|&l| l > 0.0));
        p.random(8);
        assert_ne!(p, first);
        // Ties never point at a cleared step.
        for i in 1..16 {
            assert!(!p.ties[i] || p.levels[i - 1] > 0.0);
        }
    }

    #[test]
    fn the_pattern_round_trips_through_the_params_and_the_engines_effective_levels() {
        let mut params = g::DEFAULTS.to_vec();
        let mut p = Pattern::read(&params, 16);
        p.clear();
        p.tie(2, 4);
        p.write(&mut params);
        let eff = g::effective_levels(&params);
        assert_eq!(&eff[..6], [0.0, 0.0, 1.0, 1.0, 1.0, 0.0]);
        assert_eq!(Pattern::read(&params, 16), p);
    }

    #[test]
    fn up_to_sixteen_steps_fill_one_row_and_more_two() {
        let r = Rect::from_min_size(pos2(0.0, 0.0), vec2(160.0, 40.0));
        assert_eq!(cell(r, 16, 15).left(), 150.0);
        assert_eq!(cell(r, 16, 0).height(), 40.0);
        assert_eq!(cell(r, 32, 16).top(), 20.0);
        assert_eq!(cell(r, 32, 16).left(), 0.0);
        assert_eq!(step_at(r, 32, pos2(5.0, 25.0)), Some(16));
    }
}
