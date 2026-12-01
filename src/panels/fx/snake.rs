//! Snake (`honeydew_audio::snake`): Honeydew's own panel after the MDD Snake device. The page list at the left (Notes,
//! Gates, Velocities, Custom, Chance, Ratchets), the 4 × 4 grid of step knobs at the right under four buttons (Random
//! and Reset for the shown page, and for every page), then the sequence's controls: Direction, Speed, Steps, Shift,
//! the Shape and the Scale on its Fundamental, and the Notes' Octave and Range, Gate Length and Swing.
//!
//! The grid is drawn here ([`grid`]): a step is a knob in the channel colour (a drag up or down sets it) under its
//! note name on the Notes page (the key it plays after the scale), else its value. A tap switches a step off and on;
//! a step that is off is dimmed and plays nothing, its values kept.

use eframe::egui::{Align2, Color32, Id, Pos2, Rect, Sense, Shape, Stroke, Ui, vec2};
use honeydew_audio::snake::{
    self as s, CELLS, DEFAULTS, DIRECTION, FUNDAMENTAL, GATE_LENGTH, KEYS, OCTAVE, PAGE, RANGE,
    SCALE, SHAPE, SHIFT, SPEED, STEPS, SWING,
};

use crate::metrics::FontSize;
use crate::panels::build::*;
use crate::ui::UiCtx;

/// The panel's height in U: the grid of 4 rows and its buttons over three rows of controls.
pub const HEIGHT: f32 = 27.0;

/// A page of the grid: its first param and the text a value shows as.
#[derive(Clone, Copy)]
struct Page {
    first: usize,
}

const PAGES: [Page; 6] = [
    Page { first: s::NOTES },
    Page { first: s::GATES },
    Page {
        first: s::VELOCITIES,
    },
    Page { first: s::CUSTOM },
    Page {
        first: s::PROBABILITY,
    },
    Page { first: s::RATCHETS },
];

/// The note name of MIDI key `key` (C4 is 60).
fn key_name(key: i16) -> String {
    let key = i32::from(key);
    format!(
        "{}{}",
        KEYS[key.rem_euclid(12) as usize],
        key.div_euclid(12) - 1
    )
}

/// The text under step `i` of `page`'s knob for its value `v`; on the Notes page the key the step plays.
fn value_text(page: usize, v: f32, p: &[f32]) -> String {
    let get = |i: usize| p.get(i).copied().unwrap_or(0.0);
    match page {
        0 => key_name(s::step_key(
            v,
            get(OCTAVE),
            get(RANGE),
            get(FUNDAMENTAL),
            get(SCALE),
        )),
        1 => format!("{:.0}%", 10.0 + 90.0 * v),
        5 => format!("{}x", 1 + (3.0 * v).round() as u32),
        _ => format!("{:.0}%", 100.0 * v),
    }
}

/// A step's value after a drag of `dy` points up over a knob area `h` points tall: the whole range takes 1.6 of it.
fn dragged(v: f32, dy: f32, h: f32) -> f32 {
    (v + dy / (1.6 * h)).clamp(0.0, 1.0)
}

/// `v` as a random value for `page` (`seed` mixed): any value, except that Chance stays mostly sure and Ratchets
/// mostly single.
fn random_value(page: usize, seed: &mut u64) -> f32 {
    *seed ^= *seed << 13;
    *seed ^= *seed >> 7;
    *seed ^= *seed << 17;
    let v = (*seed >> 40) as f32 / (1u64 << 24) as f32;
    match page {
        4 if v < 0.7 => 1.0,
        5 if v < 0.7 => 0.0,
        _ => v,
    }
}

/// An arc from 135° round the top to 405°, as points, over the fraction `from`…`to` of it.
fn arc(centre: Pos2, r: f32, from: f32, to: f32) -> Vec<Pos2> {
    let n = ((to - from) * 24.0).ceil().max(2.0) as usize;
    (0..=n)
        .map(|k| {
            let t = from + (to - from) * k as f32 / n as f32;
            let a = (135.0 + 270.0 * t).to_radians();
            centre + r * vec2(a.cos(), a.sin())
        })
        .collect()
}

/// The pill buttons over the grid, in order.
const BUTTONS: [&str; 4] = ["Random", "Reset", "Random All", "Reset All"];

/// The grid and its buttons: draws them and takes their touches, writing the params it changes and returning their
/// indices.
fn grid(
    ui: &mut Ui,
    cx: &UiCtx,
    id: Id,
    rect: Rect,
    module: &mut ModuleInstance,
    _: &mut PanelState,
    ink: Color32,
) -> Vec<usize> {
    let (m, colors) = (cx.m, &cx.theme.colors);
    let u = m.u(1.0);
    let (text, fill, control) = (
        colors.text.to_color32(),
        colors.module_fill.to_color32(),
        colors.control_fill.to_color32(),
    );
    let page = (6.0 * 0.999 * module.params.get(PAGE).copied().unwrap_or(0.0)) as usize;
    let page = page.min(5);
    let first = PAGES[page].first;
    let mut edited = Vec::new();

    // The buttons, a row 1.6 U tall across the top.
    let bar = Rect::from_min_size(rect.min, vec2(rect.width(), 1.6 * u));
    let button_w = bar.width() / BUTTONS.len() as f32;
    for (k, label) in BUTTONS.iter().enumerate() {
        let cell = Rect::from_min_size(
            bar.min + vec2(k as f32 * button_w, 0.0),
            vec2(button_w, bar.height()),
        )
        .shrink2(vec2(0.2 * u, 0.15 * u));
        let response = ui.interact(cell, id.with(("button", k)), Sense::click());
        let fill = if response.is_pointer_button_down_on() {
            ink.gamma_multiply(0.5)
        } else {
            fill
        };
        ui.painter().rect_filled(cell, cell.height() / 2.0, fill);
        ui.painter().rect_stroke(
            cell,
            cell.height() / 2.0,
            Stroke::new(1.0 / m.ppp(), ink),
            eframe::egui::StrokeKind::Inside,
        );
        ui.painter().text(
            cell.center(),
            Align2::CENTER_CENTER,
            label,
            m.font_id(FontSize::Pt8),
            text,
        );
        if response.clicked() {
            let mut seed = (ui.input(|i| i.time) * 1e6) as u64 | 1;
            // The pages a button works on: this one, or all six (and, for Reset All, the step switches).
            let pages: Vec<usize> = if k < 2 { vec![page] } else { (0..6).collect() };
            for &pg in &pages {
                for cell in 0..CELLS {
                    let at = PAGES[pg].first + cell;
                    let new = if k % 2 == 0 {
                        random_value(pg, &mut seed)
                    } else {
                        DEFAULTS[at]
                    };
                    if module.params[at] != new {
                        module.params[at] = new;
                        edited.push(at);
                    }
                }
            }
            if k == 3 {
                for cell in 0..CELLS {
                    let at = s::STEP_ON + cell;
                    if module.params[at] != DEFAULTS[at] {
                        module.params[at] = DEFAULTS[at];
                        edited.push(at);
                    }
                }
            }
        }
    }

    // The 4 × 4 knobs under them.
    let area = Rect::from_min_max(pos2_below(bar), rect.max);
    let (cell_w, cell_h) = (area.width() / 4.0, area.height() / 4.0);
    for cell in 0..CELLS {
        let (row, col) = (cell / 4, cell % 4);
        let rect = Rect::from_min_size(
            area.min + vec2(col as f32 * cell_w, row as f32 * cell_h),
            vec2(cell_w, cell_h),
        );
        let on = module.params[s::STEP_ON + cell] >= 0.5;
        let value = module.params[first + cell];
        let response = ui.interact(rect, id.with(("step", cell)), Sense::click_and_drag());
        if response.dragged() {
            let new = dragged(value, -response.drag_delta().y, rect.height());
            if new != value {
                module.params[first + cell] = new;
                edited.push(first + cell);
            }
        } else if response.clicked() {
            module.params[s::STEP_ON + cell] = if on { 0.0 } else { 1.0 };
            edited.push(s::STEP_ON + cell);
        }
        let on = module.params[s::STEP_ON + cell] >= 0.5;
        let value = module.params[first + cell];
        let alpha = if on { 1.0 } else { 0.35 };
        let label_h = 0.9 * u;
        let knob = Rect::from_min_max(rect.min, rect.max - vec2(0.0, label_h)).shrink(0.15 * u);
        let (centre, r) = (knob.center(), 0.42 * knob.width().min(knob.height()));
        let painter = ui.painter();
        painter.add(Shape::line(
            arc(centre, r, 0.0, 1.0),
            Stroke::new(0.28 * u, control),
        ));
        if value > 0.0 {
            painter.add(Shape::line(
                arc(centre, r, 0.0, value),
                Stroke::new(0.28 * u, ink.gamma_multiply(alpha)),
            ));
        }
        let a = (135.0 + 270.0 * value).to_radians();
        painter.line_segment(
            [centre, centre + 0.8 * r * vec2(a.cos(), a.sin())],
            Stroke::new(0.12 * u, text.gamma_multiply(alpha)),
        );
        painter.text(
            Pos2::new(rect.center().x, rect.bottom() - 0.45 * u),
            Align2::CENTER_CENTER,
            value_text(page, value, &module.params),
            m.font_id(FontSize::Pt8),
            ink.gamma_multiply(alpha),
        );
    }
    edited
}

/// The corner under the bar: its left edge, its bottom.
fn pos2_below(bar: Rect) -> Pos2 {
    Pos2::new(bar.left(), bar.bottom())
}

pub(in crate::panels) fn panel() -> Panel {
    let row = |parts: Vec<Part>, h: f32| hstack(parts).h(Size::U(h));
    Panel::new(vstack([
        row(
            vec![
                list(
                    1,
                    "Notes · Gates · Velocities · Custom · Chance · Ratchets",
                    Bar::Left,
                )
                .p(PAGE)
                .w(Size::U(5.0)),
                display(2).draw(grid).margins(0.3, 0.3, 0.3, 0.3),
            ],
            13.0,
        ),
        row(
            vec![
                spinner(3, "Direction").p(DIRECTION),
                spinner(4, "Speed").p(SPEED),
                knob(5, "Steps").p(STEPS),
                knob(6, "Shift").p(SHIFT),
            ],
            4.0,
        ),
        row(
            vec![
                spinner(7, "Shape").p(SHAPE),
                spinner(8, "Fundamental").p(FUNDAMENTAL),
                spinner(9, "Scale").p(SCALE),
            ],
            4.0,
        ),
        row(
            vec![
                knob(10, "Octave").p(OCTAVE),
                knob(11, "Range").p(RANGE),
                knob(12, "Gate").p(GATE_LENGTH),
                knob(13, "Swing").p(SWING),
            ],
            4.0,
        ),
    ]))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::panels::tests::{Rig, U, card};
    use eframe::egui::{Event, PointerButton, pos2};

    fn rig() -> Rig {
        let (_, content) = card(HEIGHT);
        Rig::new(s::SNAKE, panel(), content)
    }

    /// The centre of grid cell `cell` and the grid's button bar, as `grid` lays them out in the display's rect (the
    /// display's margins are 0.3 U).
    fn cell_centre(rig: &Rig, cell: usize) -> eframe::egui::Pos2 {
        let area = rig.rect_of(2).shrink(0.3 * U);
        let top = area.top() + 1.6 * U;
        let (w, h) = (area.width() / 4.0, (area.bottom() - top) / 4.0);
        pos2(
            area.left() + (cell % 4) as f32 * w + w / 2.0,
            top + (cell / 4) as f32 * h + h / 2.0,
        )
    }

    fn button_centre(rig: &Rig, k: usize) -> eframe::egui::Pos2 {
        let area = rig.rect_of(2).shrink(0.3 * U);
        pos2(
            area.left() + (k as f32 + 0.5) * area.width() / 4.0,
            area.top() + 0.8 * U,
        )
    }

    fn press(rig: &mut Rig, at: eframe::egui::Pos2, pressed: bool) {
        rig.frame(vec![Event::PointerButton {
            pos: at,
            button: PointerButton::Primary,
            pressed,
            modifiers: Default::default(),
        }]);
    }

    #[test]
    fn a_drag_up_on_a_step_raises_it_and_a_tap_switches_it_off_and_on() {
        let mut rig = rig();
        let at = cell_centre(&rig, 2);
        let before = rig.module.params[s::NOTES + 2];
        rig.frame(vec![Event::PointerMoved(at)]);
        press(&mut rig, at, true);
        for k in 1..=4 {
            rig.frame(vec![Event::PointerMoved(at - vec2(0.0, 8.0 * k as f32))]);
        }
        assert!(rig.module.params[s::NOTES + 2] > before, "the knob went up");
        assert!(rig.changed.contains(&(s::NOTES + 2)));
        press(&mut rig, at - vec2(0.0, 32.0), false);
        assert_eq!(rig.module.params[s::STEP_ON + 2], 1.0, "a drag is no tap");
        // A tap on another step.
        let other = cell_centre(&rig, 5);
        rig.click(other);
        assert_eq!(rig.module.params[s::STEP_ON + 5], 0.0);
        rig.click(other);
        assert_eq!(rig.module.params[s::STEP_ON + 5], 1.0);
        assert_eq!(rig.module.params[s::NOTES + 5], DEFAULTS[s::NOTES + 5]);
    }

    #[test]
    fn the_notes_page_names_the_keys_and_the_other_pages_show_their_values() {
        let mut rig = rig();
        // The defaults on the Notes page: C2 first (the scale's C), the next the D above it.
        let has = |rig: &Rig, text: &str| rig.texts().iter().any(|(t, _)| t == text);
        assert!(has(&rig, "C2") && has(&rig, "D2"), "{:?}", rig.texts());
        // The Velocities page (the third of six): every default is 100 of 127.
        rig.module.params[PAGE] = 0.5;
        rig.frame(vec![]);
        assert!(has(&rig, "79%") && !has(&rig, "D2"), "{:?}", rig.texts());
    }

    #[test]
    fn random_changes_the_shown_page_and_reset_puts_it_back() {
        let mut rig = rig();
        rig.click(button_centre(&rig, 0));
        let randomised: Vec<f32> = (0..CELLS)
            .map(|i| rig.module.params[s::NOTES + i])
            .collect();
        let defaults: Vec<f32> = (0..CELLS).map(|i| DEFAULTS[s::NOTES + i]).collect();
        assert_ne!(randomised, defaults);
        // Only the shown page: the gates are as they were.
        assert!((0..CELLS).all(|i| rig.module.params[s::GATES + i] == DEFAULTS[s::GATES + i]));
        rig.click(button_centre(&rig, 1));
        let reset: Vec<f32> = (0..CELLS)
            .map(|i| rig.module.params[s::NOTES + i])
            .collect();
        assert_eq!(reset, defaults);
        // Random All reaches the other pages; Reset All brings the step switches back too.
        rig.module.params[s::STEP_ON + 3] = 0.0;
        rig.click(button_centre(&rig, 2));
        assert!(
            (0..CELLS).any(|i| rig.module.params[s::VELOCITIES + i] != DEFAULTS[s::VELOCITIES + i])
        );
        rig.click(button_centre(&rig, 3));
        assert!(
            (0..CELLS).all(|i| rig.module.params[s::VELOCITIES + i] == DEFAULTS[s::VELOCITIES + i])
        );
        assert_eq!(rig.module.params[s::STEP_ON + 3], 1.0);
    }

    #[test]
    fn note_names_use_c4_as_60() {
        assert_eq!(key_name(60), "C4");
        assert_eq!(key_name(36), "C2");
        assert_eq!(key_name(42), "F#2");
    }

    #[test]
    fn a_drag_moves_the_value_by_its_share_of_the_height_and_stays_in_range() {
        assert!((dragged(0.5, 16.0, 10.0) - 1.0).abs() < 1e-6);
        assert_eq!(dragged(0.1, -100.0, 10.0), 0.0);
        assert!((dragged(0.5, 1.6, 1.0) - 1.0).abs() < 1e-6);
    }

    #[test]
    fn page_text_follows_the_page() {
        let p = DEFAULTS.to_vec();
        // The first default note: C of the base octave (C2), in C Major.
        assert_eq!(value_text(0, 0.0, &p), "C2");
        assert_eq!(value_text(1, 1.0, &p), "100%");
        assert_eq!(value_text(5, 1.0, &p), "4x");
        assert_eq!(value_text(4, 0.5, &p), "50%");
    }
}
