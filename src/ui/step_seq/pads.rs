//! The step pads: a 4 × 4 view of the step sequencer's selected row, in the keyboard's place (`stepPadsBelow`). It is an
//! alternative view of the same steps, not a second sequencer: a pad is a step of the row the step view has selected, a
//! tap sets or clears it, and a long press holds it, so that a rack parameter moved meanwhile is locked to that step
//! alone ([`crate::song::Lock`]; the logic is the host's, `ui::views::drum_editor`).
//!
//! The look is the step grid's: a dark rounded pad on the beats' alternating fills; a set step is only a ring in the
//! channel colour (no fill), a held one is filled and swells a little, the playhead is a white ring that wanders over
//! the pads, a hit as it plays flashes filled; small dots on a pad's top edge say how many parameters it locks; a step
//! the row does not have is hatched. The numbers are the app's grey.

use eframe::egui::{
    Align2, Color32, Id, Painter, Rect, Sense, Stroke, StrokeKind, Ui, Vec2, pos2, vec2,
};

use crate::metrics::FontSize;
use crate::ui::{UiCtx, gesture};

/// How many pads a page holds (4 × 4).
pub const PAGE: usize = 16;

/// What the pads keep between frames.
#[derive(Clone, Debug, Default)]
pub struct StepPads {
    /// The page shown (16 steps each), for a row longer than 16 steps.
    pub page: usize,
    /// The held step (a long press latches it until it is tapped again, or another step or CLEAR is used): its pad, step
    /// and hit tick, and the rack's parameter values as the hold found them (`base`, put back when it ends) and as the
    /// pads last wrote or read them (`shown`: a change from it is the finger's).
    pub held: Option<Held>,
}

/// A held step ([`StepPads::held`]).
#[derive(Clone, Debug, PartialEq)]
pub struct Held {
    pub pad: u8,
    pub step: usize,
    /// The hit's tick (its event's `pos`), which keys its locks.
    pub tick: u32,
    /// The channel the values belong to.
    pub channel: usize,
    /// Per rack module (in rack order), its parameter values before the hold.
    pub base: Vec<Vec<f32>>,
    /// Per rack module, the values the pads put there or last saw.
    pub shown: Vec<Vec<f32>>,
}

/// What a frame of pads shows.
pub struct PadsInput<'a> {
    pub rect: Rect,
    /// The channel colour.
    pub ink: Color32,
    /// The row's steps (its cycle length): the pads past it are hatched.
    pub len: usize,
    /// Per step of the row: has a hit.
    pub set: &'a [bool],
    /// Per step of the row: how many parameters it locks.
    pub locks: &'a [usize],
    /// The step the playhead is on, while playing.
    pub playing: Option<usize>,
    /// The held step.
    pub held: Option<usize>,
    /// No clip to edit: the pads show dim and take no touch.
    pub enabled: bool,
}

/// What the pads asked for this frame.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PadsOut {
    /// A tap on a step: set or clear it.
    pub toggle: Option<usize>,
    /// A long press on a step: hold it.
    pub hold: Option<usize>,
    /// A tap while a step is held: let go of it.
    pub release: bool,
}

/// The pad of step `step` (on the page `page`) in `rect`: 4 columns, 4 rows, `gap` between them.
pub fn pad_rect(rect: Rect, index: usize, gap: f32) -> Rect {
    let size = vec2(
        (rect.width() - 3.0 * gap) / 4.0,
        (rect.height() - 3.0 * gap) / 4.0,
    );
    let (col, row) = (index % 4, index / 4);
    Rect::from_min_size(
        rect.min + vec2(col as f32 * (size.x + gap), row as f32 * (size.y + gap)),
        size,
    )
}

/// The pads' area inside the keys' area: 0.4 U in from the sides, 0.35 U under the top, 0.4 U above the bottom.
pub fn pads_area(keys: Rect, u: f32) -> Rect {
    Rect::from_min_max(
        pos2(keys.left() + 0.4 * u, keys.top() + 0.35 * u),
        pos2(keys.right() - 0.4 * u, keys.bottom() - 0.4 * u),
    )
}

impl StepPads {
    /// Draws the pads and reads their touches. The page follows the playhead while it plays.
    pub fn show(&mut self, ui: &mut Ui, cx: &UiCtx, input: &PadsInput) -> PadsOut {
        let u = cx.m.u(1.0);
        let pages = input.len.max(1).div_ceil(PAGE);
        if let Some(step) = input.playing {
            self.page = step / PAGE;
        }
        self.page = self.page.min(pages - 1);
        let gap = 0.35 * u;
        let area = pads_area(input.rect, u);
        let mut out = PadsOut::default();
        let painter = ui.painter_at(input.rect);
        for index in 0..PAGE {
            let step = self.page * PAGE + index;
            let rect = pad_rect(area, index, gap);
            let in_row = step < input.len;
            let look = Look {
                set: in_row && input.set.get(step).copied().unwrap_or(false),
                dim: !in_row,
                playhead: input.playing == Some(step),
                held: input.held == Some(step),
                locks: input.locks.get(step).copied().unwrap_or(0),
                disabled: !input.enabled,
            };
            paint_pad(&painter, cx, rect, step + 1, look, input.ink);
            if !in_row || !input.enabled {
                continue;
            }
            let mut response = ui.interact(rect, Id::new(("step pad", index)), Sense::click());
            let press = gesture::press(ui, &mut response, cx.m, Vec2::length);
            if press.long {
                crate::haptics::fine(ui.ctx());
                out.hold = Some(step);
            } else if press.tap {
                if input.held.is_some() {
                    out.release = true;
                } else {
                    out.toggle = Some(step);
                }
            }
        }
        // A row of several pages: the page's number on the area's top edge, a tap on it turns the page.
        if pages > 1 {
            let tab = Rect::from_center_size(
                pos2(input.rect.center().x, input.rect.top() + 0.35 * u),
                vec2(3.5 * u, 0.7 * u),
            );
            let response = ui.interact(tab, Id::new("step pads page"), Sense::click());
            painter.text(
                tab.center(),
                Align2::CENTER_CENTER,
                format!("{} / {}", self.page + 1, pages),
                cx.m.font_id(FontSize::Pt8),
                GREY,
            );
            if response.clicked() {
                self.page = (self.page + 1) % pages;
            }
        }
        out
    }
}

/// The app's grey (the strip's `GREY`).
const GREY: Color32 = Color32::from_rgb(128, 129, 134);

/// How one pad looks.
#[derive(Clone, Copy, Default)]
pub struct Look {
    pub set: bool,
    pub dim: bool,
    pub playhead: bool,
    pub held: bool,
    pub locks: usize,
    pub disabled: bool,
}

/// One pad, as the module doc describes. `n` is its 1-based step number.
pub fn paint_pad(p: &Painter, cx: &UiCtx, rect: Rect, n: usize, look: Look, ink: Color32) {
    let u = cx.m.u(1.0);
    let colors = &cx.theme.colors;
    let round = 0.45 * u;
    let beat_odd = ((n - 1) / 4) % 2 == 1;
    let base = if look.dim {
        colors.background
    } else if beat_odd {
        colors.module_fill
    } else {
        colors.control_fill
    };
    p.rect_filled(rect, round, base.to_color32());
    // A held pad swells a little and is filled; a set one is only a ring.
    let rect = if look.held {
        rect.expand(0.12 * u)
    } else {
        rect
    };
    if look.held {
        p.rect_filled(rect, round, ink.gamma_multiply(0.3));
    }
    if look.set && look.playhead {
        // The hit as it plays flashes filled.
        let flash = ink.lerp_to_gamma(colors.text.to_color32(), 0.35);
        p.rect_filled(rect, round, flash);
    }
    if look.set || look.held {
        let ring = if look.disabled {
            ink.gamma_multiply(0.4)
        } else {
            ink
        };
        p.rect_stroke(rect, round, Stroke::new(0.22 * u, ring), StrokeKind::Inside);
    }
    if look.dim {
        let line = Stroke::new(0.05 * u, colors.control_fill.to_color32());
        for k in 0..16 {
            let o = k as f32 * 0.9 * u;
            let a = pos2(rect.left() + 0.3 * u + o, rect.bottom() - 0.3 * u);
            let b = pos2(rect.left() + 0.3 * u + o + 1.2 * u, rect.top() + 0.3 * u);
            if b.x < rect.right() - 0.2 * u {
                p.line_segment([a, b], line);
            }
        }
    }
    if look.playhead && !look.disabled {
        p.rect_stroke(
            rect,
            round,
            Stroke::new(0.17 * u, Color32::WHITE),
            StrokeKind::Inside,
        );
    }
    // Locks: one small dot per locked parameter along the top edge, from the right.
    // They and the number go early when the pads get small (a pad under 2.6 U tall has no dots, under 1.9 U no number).
    let tall = rect.height();
    for k in 0..look.locks.min(5).min(if tall < 2.6 * u { 0 } else { 5 }) {
        let c = pos2(
            rect.right() - 0.8 * u - k as f32 * 0.55 * u,
            rect.top() + 0.7 * u,
        );
        p.circle_filled(c, 0.17 * u, colors.text.to_color32().gamma_multiply(0.7));
    }
    let number = if look.set || look.held {
        colors.text.to_color32()
    } else {
        GREY
    };
    if tall >= 1.9 * u {
        p.text(
            rect.left_top() + vec2(0.6 * u, 0.9 * u),
            Align2::LEFT_CENTER,
            n.to_string(),
            cx.m.font_id(FontSize::Pt12),
            number,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_pads_tile_the_area_in_four_rows_and_columns() {
        let area = Rect::from_min_size(pos2(10.0, 20.0), vec2(430.0, 230.0));
        let first = pad_rect(area, 0, 10.0);
        let last = pad_rect(area, 15, 10.0);
        assert_eq!(first.min, area.min);
        assert!((last.max.x - area.max.x).abs() < 1e-3);
        assert!((last.max.y - area.max.y).abs() < 1e-3);
        // Row-major: pad 4 is the second row's first.
        assert_eq!(pad_rect(area, 4, 10.0).min.x, first.min.x);
        assert!(pad_rect(area, 4, 10.0).min.y > first.max.y);
    }
}
