//! Snake (`honeydew_audio::snake`): Honeydew's own panel after the MDD Snake device, in two sizes (the Size param, the
//! expand button at the right end of the button row): compact, the default, and expanded, with bigger knobs.
//!
//! The first display ([`grid`]) draws what the builder has no part for: at the left a dark container with the six
//! pages (Notes, Gates, Velocities, Custom, Chance, Ratchets); over the grid a row of flat buttons (Random and Reset
//! for the shown page, then for every page, and the expand button); and the 4 × 4 grid of step knobs, drawn as every
//! arc knob of the app is ([`paint_arc_dial`]). A drag up or down sets a step, a tap switches it off and on; a step
//! that is off is dimmed and plays nothing, its values kept. Under a knob its note name (Notes) or its value.
//!
//! Under the grid: Direction, Speed and Shape in a row of dropdowns, Fundamental and Scale in another, and the six
//! small knobs Steps, Shift, Octave, Range, Gate and Swing in one row.

use eframe::egui::{Align2, Color32, Id, Pos2, Rect, Sense, Stroke, Ui, Vec2, vec2};
use honeydew_audio::analysis;
use honeydew_audio::snake::{
    self as s, CELLS, DEFAULTS, DIRECTION, FUNDAMENTAL, GATE_LENGTH, KEYS, LAYOUT, MOD_AMOUNT,
    OCTAVE, PAGE, RANGE, SCALE, SHAPE, SHIFT, SPEED, STEPS, SWING,
};

use super::live_analysis;
use crate::icons::{IconId, draw_icon};
use crate::metrics::FontSize;
use crate::panels::build::*;
use crate::ui::widgets::Control;
use crate::ui::widgets::gear;
use crate::ui::{UiCtx, gesture};

/// The card's heights in U: compact (the default) and expanded.
pub const COMPACT_HEIGHT: f32 = crate::panels::BLOCK;
pub const EXPANDED_HEIGHT: f32 = crate::panels::DOUBLE_BLOCK;

/// The card's height for `params`: expanded while the Size param is on its second item.
pub fn height(params: &[f32]) -> f32 {
    if params.get(LAYOUT).is_some_and(|&v| v >= 0.5) {
        EXPANDED_HEIGHT
    } else {
        COMPACT_HEIGHT
    }
}

/// A page of the grid: its first param.
const PAGES: [usize; 6] = [
    s::NOTES,
    s::GATES,
    s::VELOCITIES,
    s::CUSTOM,
    s::PROBABILITY,
    s::RATCHETS,
];

/// The pages' names on the container's rows.
const PAGE_NAMES: [&str; 6] = [
    "Notes",
    "Gates",
    "Velocities",
    "Custom",
    "Chance",
    "Ratchets",
];

/// The buttons in the top row, left to right: Random All stands over the pages, then Random and Reset for the shown
/// page, then Reset All.
const BUTTONS: [&str; 4] = ["Random All", "Random", "Reset", "Reset All"];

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

/// A random value for `page`, from `seed` (advanced): any value, except that Chance stays mostly sure and Ratchets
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

/// The display `rect`'s parts, in points: the pages' container at the left, the button row across the whole width, and
/// the grid under it, right of the container; the container is flush with the grid's top and bottom.
fn areas(rect: Rect, u: f32) -> (Rect, Rect, Rect) {
    let expanded = rect.height() > 12.0 * u;
    let bar_h = if expanded { 1.8 * u } else { 1.4 * u };
    let container_w = (0.3 * rect.width()).min(5.0 * u);
    let gap = 0.3 * u;
    let (x, top) = (rect.left() + container_w + gap, rect.top() + bar_h);
    let grid = Rect::from_min_max(Pos2::new(x, top), rect.max);
    let bar = Rect::from_min_max(rect.min, Pos2::new(rect.right(), top));
    let container = Rect::from_min_max(
        Pos2::new(rect.left(), top),
        Pos2::new(rect.left() + container_w, rect.bottom()),
    );
    (container, bar, grid)
}

/// The display: the pages' container, the buttons and the grid; takes their touches, writes the params it changes and
/// returns their indices.
fn grid(
    ui: &mut Ui,
    cx: &UiCtx,
    id: Id,
    rect: Rect,
    module: &mut ModuleInstance,
    state: &mut PanelState,
    ink: Color32,
) -> Vec<usize> {
    let (m, colors) = (cx.m, &cx.theme.colors);
    let u = m.u(1.0);
    let text = colors.text.to_color32();
    let page = ((6.0 * 0.999 * module.params.get(PAGE).copied().unwrap_or(0.0)) as usize).min(5);
    let first = PAGES[page];
    let (container, bar, area) = areas(rect, u);
    let mut edited = Vec::new();
    let set = |module: &mut ModuleInstance, at: usize, value: f32, edited: &mut Vec<usize>| {
        if let Some(v) = module.params.get_mut(at)
            && *v != value
        {
            *v = value;
            edited.push(at);
        }
    };

    // The pages: a dark container at the left, the shown one lifted and in plain text, the others in the channel colour.
    gear::glass(ui.painter(), cx, container, 0.24 * u);
    let row_h = container.height() / 6.0;
    for (i, name) in PAGE_NAMES.iter().enumerate() {
        let row = Rect::from_min_size(
            container.min + vec2(0.0, i as f32 * row_h),
            vec2(container.width(), row_h),
        );
        let mut response = ui.interact(row, id.with(("page", i)), Sense::click_and_drag());
        let press = gesture::press(ui, &mut response, m, Vec2::length);
        if i == page {
            let key = row.shrink2(vec2(0.12 * u, 0.08 * u));
            gear::raised(ui.painter(), cx, key, None);
            // Its light stands at the key's side: under the name there is no room in rows this low.
            let light = Rect::from_center_size(
                Pos2::new(key.left() + 0.22 * u, key.center().y),
                vec2(0.1 * u, 0.5 * key.height()),
            );
            gear::glow(ui.painter(), light, 0.05 * u, 0.12 * u, ink);
            ui.painter().rect_filled(light, 0.05 * u, ink);
        }
        // The Custom page takes the name of the param it modulates, when that fits the container.
        let font = m.font_id(FontSize::Pt10);
        let target = state.texts.get(&crate::panels::SNAKE_TARGET_TEXT);
        let label = match target {
            Some(t) if i == 3 => {
                let width = ui
                    .painter()
                    .layout_no_wrap(t.clone(), font.clone(), text)
                    .size()
                    .x;
                if width <= container.width() - 0.6 * u {
                    t.as_str()
                } else {
                    name
                }
            }
            _ => name,
        };
        ui.painter().text(
            row.center(),
            Align2::CENTER_CENTER,
            label,
            font,
            if i == page { text } else { gear::ink(cx, 0.6) },
        );
        if i == 3 && (press.long || response.secondary_clicked()) {
            // A long press on Custom: the rack opens the menu of the module and param the page modulates.
            state.flags.insert(crate::panels::flag::SNAKE_TARGET, 1);
            crate::haptics::strong(ui.ctx());
        } else if press.tap {
            set(module, PAGE, s::menu_value(i), &mut edited);
            crate::haptics::fine(ui.ctx());
        }
    }

    // The buttons over the grid, flat: only their text, lit while pressed, and the expand button at the right end.
    let expand_w = 1.8 * u;
    let button_w = (bar.width() - expand_w) / BUTTONS.len() as f32;
    for (k, label) in BUTTONS.iter().enumerate() {
        let cell = Rect::from_min_size(
            bar.min + vec2(k as f32 * button_w, 0.0),
            vec2(button_w, bar.height()),
        );
        let response = ui.interact(cell, id.with(("button", k)), Sense::click());
        let light = response.is_pointer_button_down_on().then_some(ink);
        let key = cell.shrink2(vec2(0.08 * u, 0.12 * u));
        gear::raised(ui.painter(), cx, key, light);
        let name = key.shrink(0.1 * u);
        gear::label(
            ui.painter(),
            cx,
            name,
            Align2::CENTER_CENTER,
            label,
            8,
            gear::ink(cx, 0.85),
        );
        if response.clicked() {
            let mut seed = (ui.input(|i| i.time) * 1e6) as u64 | 1;
            // The pages a button works on: this one, or all six (and, for Reset All, the step switches).
            let all = k == 0 || k == 3;
            let pages: Vec<usize> = if all { (0..6).collect() } else { vec![page] };
            crate::haptics::strong(ui.ctx());
            for &pg in &pages {
                for cell in 0..CELLS {
                    let at = PAGES[pg] + cell;
                    let new = if k < 2 {
                        random_value(pg, &mut seed)
                    } else {
                        DEFAULTS[at]
                    };
                    set(module, at, new, &mut edited);
                }
            }
            if k == 3 {
                for cell in 0..CELLS {
                    let at = s::STEP_ON + cell;
                    set(module, at, DEFAULTS[at], &mut edited);
                }
            }
        }
    }
    let toggle = Rect::from_min_size(
        Pos2::new(bar.right() - expand_w, bar.top()),
        vec2(expand_w, bar.height()),
    );
    let expanded = module.params.get(LAYOUT).is_some_and(|&v| v >= 0.5);
    let response = ui.interact(toggle, id.with("expand"), Sense::click());
    draw_icon(
        ui.painter(),
        toggle,
        IconId::Expand,
        if expanded { ink } else { text },
        0.6,
        m,
    );
    if response.clicked() {
        crate::haptics::strong(ui.ctx());
        set(
            module,
            LAYOUT,
            if expanded { 0.0 } else { 1.0 },
            &mut edited,
        );
    }

    // The 4 × 4 knobs. The one that plays is marked while the transport runs (the engine's feed).
    let playing = live_analysis(ui, module.instance_id).and_then(|slab| analysis::snake(&slab));
    if playing.is_some() {
        ui.ctx().request_repaint();
    }
    let (cell_w, cell_h) = (area.width() / 4.0, area.height() / 4.0);
    let label_h = 0.8 * u;
    // The cells past Steps are not walked: their knobs are not drawn, only their places stay.
    let active = s::active_cells(&module.params);
    for cell in (0..CELLS).filter(|&cell| active[cell]) {
        let (row, col) = (cell / 4, cell % 4);
        let rect = Rect::from_min_size(
            area.min + vec2(col as f32 * cell_w, row as f32 * cell_h),
            vec2(cell_w, cell_h),
        );
        let value = module.params[first + cell];
        let response = ui.interact(rect, id.with(("step", cell)), Sense::click_and_drag());
        let raw_key = id.with(("raw", cell));
        if response.drag_started() {
            ui.data_mut(|d| d.insert_temp(raw_key, value));
        }
        if response.dragged() {
            // The drag runs on its own value, so that the Notes' steps, which snap to the scale, still move slowly.
            let raw = ui.data(|d| d.get_temp::<f32>(raw_key)).unwrap_or(value);
            let raw = dragged(raw, -response.drag_delta().y, rect.height());
            ui.data_mut(|d| d.insert_temp(raw_key, raw));
            let get = |i: usize| module.params.get(i).copied().unwrap_or(0.0);
            let new = if page == 0 {
                s::snap_value(raw, get(OCTAVE), get(RANGE), get(FUNDAMENTAL), get(SCALE))
            } else {
                raw
            };
            if new != value {
                crate::haptics::fine(ui.ctx());
            }
            set(module, first + cell, new, &mut edited);
        } else if response.clicked() {
            crate::haptics::fine(ui.ctx());
            let on = module.params[s::STEP_ON + cell] >= 0.5;
            set(
                module,
                s::STEP_ON + cell,
                if on { 0.0 } else { 1.0 },
                &mut edited,
            );
        }
        let on = module.params[s::STEP_ON + cell] >= 0.5;
        let value = module.params[first + cell];
        let alpha = if on { 1.0 } else { 0.3 };
        // In the compact card's low rows the value stands beside its knob, which so keeps a size to take hold of.
        let beside = !expanded;
        let (d, centre) = if beside {
            let d = (rect.width() * 0.56).min(rect.height() * 0.98);
            (d, Pos2::new(rect.left() + 0.55 * d, rect.center().y))
        } else {
            let high = rect.height() - label_h;
            let centre = Pos2::new(rect.center().x, rect.top() + high / 2.0);
            ((rect.width() * 0.85).min(high), centre)
        };
        if playing == Some(cell) {
            // The note sounds: a bright disc in the channel colour behind the knob and a ring round it, for as long as
            // the note lasts.
            ui.painter()
                .circle_filled(centre, 0.66 * d, ink.gamma_multiply(0.5));
            ui.painter()
                .circle_stroke(centre, 0.66 * d, Stroke::new(m.t() * 2.0, text));
        }
        let lit = response.hovered() || response.is_pointer_button_down_on();
        let look = Control::new(response.id, rect, "", ink.gamma_multiply(alpha), 0.0);
        gear::knob_face(ui.painter(), cx, centre, d, value, &look, lit);
        if !on {
            // A step that is off: the whole knob goes dark, the card's colour over it.
            ui.painter().circle_filled(
                centre,
                0.56 * d,
                colors.module_fill.to_color32().gamma_multiply(0.8),
            );
        }
        ui.painter().text(
            match beside {
                true => Pos2::new((centre.x + d / 2.0 + rect.right()) / 2.0, rect.center().y),
                false => Pos2::new(rect.center().x, rect.bottom() - label_h / 2.0),
            },
            Align2::CENTER_CENTER,
            value_text(page, value, &module.params),
            m.font_id(FontSize::Pt8),
            ink.gamma_multiply(alpha),
        );
    }
    edited
}

/// The Custom page is shown: the last knob is its modulation's Amount instead of Swing.
const CUSTOM_PAGE: Show = Show::Item(PAGE, 3);
const COMPACT: Show = Show::Item(LAYOUT, 0);
const EXPANDED: Show = Show::Item(LAYOUT, 1);

/// The panel's rows in one size: the display `id` of the given height, two rows of dropdowns and the knob row; the
/// controls' ids start at `base`. `small`: the compact heights.
fn block(base: u32, small: bool) -> Part {
    let (display_h, drop_h, knob_h) = if small {
        (COMPACT_HEIGHT - 2.4 - 1.7 - 2.5, 1.7, 2.5)
    } else {
        (EXPANDED_HEIGHT - 2.4 - 2.0 * 2.4 - 4.2, 2.4, 4.2)
    };
    let dropdown = |id: u32, label: &'static str, p: usize| spinner(id, label).p(p).compact();
    let first = [
        dropdown(base + 1, "Direction", DIRECTION),
        dropdown(base + 2, "Speed", SPEED),
        dropdown(base + 3, "Shape", SHAPE),
    ];
    let second = |scale: f32| {
        [
            dropdown(base + 4, "Fundamental", FUNDAMENTAL).w(Size::Flex(1.0)),
            dropdown(base + 5, "Scale", SCALE).w(Size::Flex(scale)),
        ]
    };
    // The compact card has them in one row.
    let dropdowns = if small {
        hstack(first.into_iter().chain(second(1.4))).h(Size::U(drop_h))
    } else {
        vstack([
            hstack(first).h(Size::U(drop_h)),
            hstack(second(2.0)).h(Size::U(drop_h)),
        ])
        .h(Size::U(2.0 * drop_h))
    };
    vstack([
        display(base)
            .draw(grid)
            .margins(0.2, 0.2, 0.2, 0.2)
            .h(Size::U(display_h)),
        dropdowns,
        hstack([
            knob(base + 6, "Steps").p(STEPS),
            knob(base + 7, "Shift").p(SHIFT),
            knob(base + 8, "Octave").p(OCTAVE),
            knob(base + 9, "Range").p(RANGE),
            knob(base + 10, "Gate").p(GATE_LENGTH),
            knob(base + 11, "Swing")
                .p(SWING)
                .show(Show::Not(&CUSTOM_PAGE)),
            knob(base + 12, "M.Amount").p(MOD_AMOUNT).show(CUSTOM_PAGE),
        ])
        .h(Size::U(knob_h)),
    ])
}

pub(in crate::panels) fn panel() -> Panel {
    Panel::new(vstack([
        block(2, true).show(COMPACT),
        block(22, false).show(EXPANDED),
    ]))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::panels::tests::{Rig, U, card};
    use eframe::egui::{Event, PointerButton, pos2};

    fn rig() -> Rig {
        let (_, content) = card(COMPACT_HEIGHT);
        Rig::new(s::SNAKE, panel(), content)
    }

    /// The display's rect without its margins (0.2 U).
    fn display_rect(rig: &Rig) -> Rect {
        rig.rect_of(2).shrink(0.2 * U)
    }

    fn cell_centre(rig: &Rig, cell: usize) -> Pos2 {
        let (_, _, area) = areas(display_rect(rig), U);
        let (w, h) = (area.width() / 4.0, area.height() / 4.0);
        pos2(
            area.left() + (cell % 4) as f32 * w + w / 2.0,
            area.top() + (cell / 4) as f32 * h + h / 2.0,
        )
    }

    fn button_centre(rig: &Rig, k: usize) -> Pos2 {
        let (_, bar, _) = areas(display_rect(rig), U);
        let w = (bar.width() - 1.8 * U) / 4.0;
        pos2(bar.left() + (k as f32 + 0.5) * w, bar.center().y)
    }

    fn page_centre(rig: &Rig, page: usize) -> Pos2 {
        let (container, _, _) = areas(display_rect(rig), U);
        pos2(
            container.center().x,
            container.top() + (page as f32 + 0.5) * container.height() / 6.0,
        )
    }

    fn press(rig: &mut Rig, at: Pos2, pressed: bool) {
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
    fn the_pages_container_switches_the_page_and_the_texts_follow() {
        let mut rig = rig();
        // The defaults on the Notes page: C2 first (the scale's C), the next the D above it.
        let has = |rig: &Rig, text: &str| {
            rig.texts()
                .iter()
                .any(|(t, _)| t.eq_ignore_ascii_case(text))
        };
        assert!(has(&rig, "C2") && has(&rig, "D2"), "{:?}", rig.texts());
        for name in PAGE_NAMES {
            assert!(has(&rig, name), "{name}");
        }
        // The Velocities page (the third of six): every default is 100 of 127.
        rig.click(page_centre(&rig, 2));
        assert_eq!(rig.module.params[PAGE], s::menu_value(2));
        // The next frame draws the new page.
        rig.frame(vec![]);
        assert!(has(&rig, "79%") && !has(&rig, "D2"), "{:?}", rig.texts());
    }

    #[test]
    fn random_changes_the_shown_page_and_reset_puts_it_back() {
        let mut rig = rig();
        // Random (the second button) on the shown page.
        rig.click(button_centre(&rig, 1));
        let randomised: Vec<f32> = (0..CELLS)
            .map(|i| rig.module.params[s::NOTES + i])
            .collect();
        let defaults: Vec<f32> = (0..CELLS).map(|i| DEFAULTS[s::NOTES + i]).collect();
        assert_ne!(randomised, defaults);
        // Only the shown page: the gates are as they were.
        assert!((0..CELLS).all(|i| rig.module.params[s::GATES + i] == DEFAULTS[s::GATES + i]));
        // Reset (the third) puts it back.
        rig.click(button_centre(&rig, 2));
        let reset: Vec<f32> = (0..CELLS)
            .map(|i| rig.module.params[s::NOTES + i])
            .collect();
        assert_eq!(reset, defaults);
        // Random All reaches the other pages; Reset All brings the step switches back too.
        rig.module.params[s::STEP_ON + 3] = 0.0;
        rig.click(button_centre(&rig, 0));
        assert!(
            (0..CELLS).any(|i| rig.module.params[s::VELOCITIES + i] != DEFAULTS[s::VELOCITIES + i])
        );
        rig.click(button_centre(&rig, 3));
        assert!(
            (0..CELLS).all(|i| rig.module.params[s::VELOCITIES + i] == DEFAULTS[s::VELOCITIES + i])
        );
        assert_eq!(rig.module.params[s::STEP_ON + 3], 1.0);
    }

    /// The expand button turns the card between its two sizes, and the height follows the Size param.
    #[test]
    fn the_expand_button_switches_between_the_compact_and_the_expanded_card() {
        let mut rig = rig();
        assert_eq!(height(&rig.module.params), COMPACT_HEIGHT);
        let (_, bar, _) = areas(display_rect(&rig), U);
        rig.click(pos2(bar.right() - 0.9 * U, bar.center().y));
        assert_eq!(rig.module.params[LAYOUT], 1.0);
        assert_eq!(height(&rig.module.params), EXPANDED_HEIGHT);
        const { assert!(EXPANDED_HEIGHT > COMPACT_HEIGHT + 4.0) };
        // No size in params saved before it: compact.
        assert_eq!(height(&DEFAULTS[..LAYOUT]), COMPACT_HEIGHT);
    }

    #[test]
    fn the_container_is_flush_with_the_grid_and_the_rows_fit_the_card() {
        let rig = rig();
        let (container, bar, area) = areas(display_rect(&rig), U);
        assert_eq!(
            (container.top(), container.bottom()),
            (area.top(), area.bottom())
        );
        assert!(bar.bottom() == area.top() && container.right() < area.left());
        // The display and the three rows under it fit the compact card's content rect.
        let (_, content) = card(COMPACT_HEIGHT);
        assert!(rig.rect_of(2).bottom() < content.bottom());
        for id in [3, 6, 8, 9, 10, 11, 12, 13] {
            assert!(
                rig.rect_of(id).bottom() <= content.bottom() + 1.0,
                "#{id}: {:?} vs {:?}",
                rig.rect_of(id),
                content
            );
        }
    }

    /// The cells past Steps are hidden: no knob and no note name, only the active cells' places carry them.
    #[test]
    fn the_cells_past_steps_are_not_drawn() {
        let mut rig = rig();
        rig.module.params[STEPS] = 3.0 / 15.0; // four steps
        rig.module.params[SHAPE] = 0.0; // Rows: cells 0 to 3
        rig.frame(vec![]);
        let notes = |rig: &Rig| {
            rig.texts()
                .iter()
                .filter(|(t, r)| {
                    // The grid's note names: under the knobs (right of the page container).
                    r.left() > 100.0
                        && t.chars().next().is_some_and(|c| "CDEFGAB".contains(c))
                        && t.len() <= 3
                        && t.chars().last().is_some_and(|c| c.is_ascii_digit())
                })
                .count()
        };
        // Four names in the grid (the Octave knob's own value reads C2 too and sits lower: counted apart by its place).
        let (_, _, area) = areas(display_rect(&rig), U);
        let in_grid = rig
            .texts()
            .iter()
            .filter(|(t, r)| {
                area.contains(r.center())
                    && t.len() <= 3
                    && t.chars().last().is_some_and(|c| c.is_ascii_digit())
            })
            .count();
        assert_eq!(in_grid, 4, "{:?} ({} notes)", rig.texts(), notes(&rig));
        // A hidden cell takes no touch: a tap on cell 8 switches nothing.
        rig.click(cell_centre(&rig, 8));
        assert_eq!(rig.module.params[s::STEP_ON + 8], 1.0);
    }

    /// The Notes knobs move over the notes of the scale only: whatever the drag, the value is one the scale plays.
    #[test]
    fn a_notes_drag_lands_on_the_scales_notes() {
        let mut rig = rig();
        let at = cell_centre(&rig, 0);
        rig.frame(vec![Event::PointerMoved(at)]);
        press(&mut rig, at, true);
        for k in 1..=12 {
            rig.frame(vec![Event::PointerMoved(at - vec2(0.0, 3.0 * k as f32))]);
            let v = rig.module.params[s::NOTES];
            let p = &rig.module.params;
            assert_eq!(
                s::snap_value(v, p[OCTAVE], p[RANGE], p[FUNDAMENTAL], p[SCALE]),
                v,
                "step {k}: {v}"
            );
        }
        press(&mut rig, at - vec2(0.0, 36.0), false);
        assert!(
            rig.module.params[s::NOTES] > DEFAULTS[s::NOTES],
            "a slow drag still moves it"
        );
    }

    /// A long press on the Custom page asks the rack for the target menu (a flag); a tap only shows the page. With a
    /// target, the page carries its param's name.
    #[test]
    fn a_long_press_on_custom_asks_for_the_target_menu_and_the_page_takes_the_params_name() {
        let mut rig = rig();
        let custom = page_centre(&rig, 3);
        rig.click(custom);
        assert!(
            !rig.state
                .flags
                .contains_key(crate::panels::flag::SNAKE_TARGET)
        );
        assert_eq!(rig.module.params[PAGE], s::menu_value(3));
        // Held for 0.4 s: the flag.
        rig.frame(vec![Event::PointerMoved(custom)]);
        press(&mut rig, custom, true);
        for _ in 0..30 {
            rig.frame(vec![]);
        }
        press(&mut rig, custom, false);
        assert!(
            rig.state
                .flags
                .contains_key(crate::panels::flag::SNAKE_TARGET)
        );
        // The rack gives the name; the page shows it in place of `Custom`.
        rig.state
            .texts
            .insert(crate::panels::SNAKE_TARGET_TEXT, "Cutoff".to_owned());
        rig.frame(vec![]);
        let has = |text: &str| {
            rig.texts()
                .iter()
                .any(|(t, _)| t.eq_ignore_ascii_case(text))
        };
        assert!(has("Cutoff") && !has("Custom"), "{:?}", rig.texts());
        // A name too long for the container stays `Custom`.
        rig.state.texts.insert(
            crate::panels::SNAKE_TARGET_TEXT,
            "A very long parameter name indeed".to_owned(),
        );
        rig.frame(vec![]);
        assert!(
            rig.texts()
                .iter()
                .any(|(t, _)| t.eq_ignore_ascii_case("Custom"))
        );
    }

    /// On the Custom page the last knob is the modulation's Amount, `M.Amount`, in Swing's place.
    #[test]
    fn the_custom_page_shows_m_amount_in_place_of_swing() {
        let mut rig = rig();
        let has = |rig: &Rig, text: &str| {
            rig.texts()
                .iter()
                .any(|(t, _)| t.eq_ignore_ascii_case(text))
        };
        assert!(has(&rig, "Swing") && !has(&rig, "M.Amount"));
        rig.module.params[PAGE] = s::menu_value(3);
        rig.frame(vec![]);
        assert!(
            has(&rig, "M.Amount") && !has(&rig, "Swing"),
            "{:?}",
            rig.texts()
        );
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
