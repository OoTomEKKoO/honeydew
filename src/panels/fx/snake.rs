//! Snake (`honeydew_audio::snake`): Honeydew's own panel after the MDD Snake device, one block high.
//!
//! Over it the six pages (NOTE, GATE, VEL, CHANCE, RATCHET and MOD, the Custom page) as a rail. At the left the field
//! ([`field`]): the 4 × 4 steps, each filled as high as its value on the shown page; a drag up or down sets it, a tap
//! switches the step off and on. The way the steps are walked shows as dots, and while a key is held the snake itself
//! crawls along it. With `DRAW` on the next stroke over the field is the way ([`s::WAY`]).
//! At the right the knobs, and under them what works on the whole page. The MOD page has its three targets there
//! ([`targets`]): a tap picks one, `MAP` waits for the control it is to move. Under it all Direction, Speed, Shape and
//! the key.

use eframe::egui::{Align2, Color32, CornerRadius, Id, Pos2, Rect, Sense, Shape, Stroke, Ui, vec2};
use honeydew_audio::analysis;
use honeydew_audio::snake::{
    self as s, AMOUNTS, CELLS, DEFAULTS, DIRECTION, DRAWN, FUNDAMENTAL, GATE_LENGTH, GLIDE, KEYS,
    OCTAVE, PAGE, RANGE, SCALE, SHAPE, SHIFT, SPEED, STEPS, SWING, TARGETS,
};

use super::live_analysis;
use crate::panels::build::*;
use crate::panels::flag::{SNAKE_MAP, SNAKE_MAPPING, SNAKE_TARGET};
use crate::theme::Accent;
use crate::ui::widgets::gear;
use crate::ui::{UiCtx, gesture};

/// The pages of the rail, in its order: the name, the steps' first param and the page's place among the Page param's
/// items.
const PAGES: [(&str, usize, usize); 6] = [
    ("NOTE", s::NOTES, 0),
    ("GATE", s::GATES, 1),
    ("VEL", s::VELOCITIES, 2),
    ("CHANCE", s::PROBABILITY, 4),
    ("RATCHET", s::RATCHETS, 5),
    ("MOD", s::CUSTOM, 3),
];
/// The Custom page's item.
const MOD: usize = 3;
/// `ALL`: DICE and RESET work on every page.
const ALL: &str = "snake all pages";
/// The next stroke over the field is the way.
const DRAWING: &str = "snake drawing";
/// The target the MOD page's DEPTH, MAP and menu are of.
const SLOT: &str = "snake slot";
/// The share of a page's key, from its left, that is its lamp's.
const LAMP_SHARE: f32 = 0.36;
/// The cells of the snake's body, its head first.
const LENGTH: usize = 5;

/// The shown page's item.
fn shown_page(params: &[f32]) -> usize {
    ((6.0 * 0.999 * params.get(PAGE).copied().unwrap_or(0.0)) as usize).min(5)
}

/// Sets param `at` and notes it as edited when that changes it.
fn set(module: &mut ModuleInstance, at: usize, value: f32, edited: &mut Vec<usize>) {
    if let Some(v) = module.params.get_mut(at)
        && *v != value
    {
        *v = value;
        edited.push(at);
    }
}

fn flag(state: &PanelState, key: &'static str) -> usize {
    state.flags.get(key).copied().unwrap_or(0)
}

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
        MOD => match (200.0 * v - 100.0).round() {
            0.0 => "0".to_owned(),
            v => format!("{v:+.0}"),
        },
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

/// The colour of page `page`: the module's, and the modulations' on MOD.
fn page_ink(cx: &UiCtx, page: usize, ink: Color32) -> Color32 {
    match page {
        MOD => Accent::Lfo.color(&cx.theme.colors),
        _ => ink,
    }
}

/// The pages' rail.
fn pages(
    ui: &mut Ui,
    cx: &UiCtx,
    id: Id,
    rect: Rect,
    module: &mut ModuleInstance,
    _: &mut PanelState,
    ink: Color32,
) -> Vec<usize> {
    let mut edited = Vec::new();
    let page = shown_page(&module.params);
    let keys = PAGES
        .map(|(_, _, item)| gear::Key::new("", (item == page).then(|| page_ink(cx, page, ink))));
    let touch = gear::rail(ui, cx, id, rect, &keys);
    let places = gear::key_rects(rect, &[1.0; PAGES.len()]);
    // A page's lamp is its switch: a tap on the lamp's half of a key, or on the key that is shown already.
    if let Some(k) = touch.tapped {
        let item = PAGES[k].2;
        let at = ui.input(|i| i.pointer.interact_pos().or(i.pointer.latest_pos()));
        let lamp = at.is_some_and(|p| p.x < places[k].left() + LAMP_SHARE * places[k].width());
        if lamp || item == page {
            crate::haptics::strong(ui.ctx());
            let on = if s::lane_on(&module.params, item) {
                0.0
            } else {
                1.0
            };
            set(module, s::LANES + item, on, &mut edited);
        } else {
            crate::haptics::fine(ui.ctx());
            set(module, PAGE, s::menu_value(item), &mut edited);
        }
    }
    let u = cx.m.u(1.0);
    for (&(name, _, item), place) in PAGES.iter().zip(places) {
        let (on, shown) = (s::lane_on(&module.params, item), item == page);
        let light = page_ink(cx, item, ink);
        let lit = ui
            .ctx()
            .animate_bool_with_time(id.with(("lamp", item)), on, 0.12);
        let at = Pos2::new(place.left() + 0.36 * u, place.center().y);
        let painter = ui.painter();
        let r = 0.1 * u;
        painter.circle_filled(at, 1.45 * r, gear::floor(cx));
        painter.circle_filled(at, r, gear::shade(cx, 0.2));
        painter.circle_filled(at, 2.0 * r, light.gamma_multiply(0.2 * lit));
        painter.circle_filled(at, r, light.gamma_multiply(lit));
        let color = gear::ink(cx, if shown { 1.0 } else { 0.4 + 0.28 * lit });
        let room = place.with_min_x(at.x + 0.22 * u);
        let room = room.with_max_x(room.right() - 0.1 * u);
        gear::label(painter, cx, room, Align2::CENTER_CENTER, name, 9, color);
    }
    edited
}

/// Cell `cell`'s place in the field `rect`.
fn cell_rect(rect: Rect, cell: usize, u: f32) -> Rect {
    let inner = rect.shrink(0.08 * u);
    let size = inner.size() / 4.0;
    let at = vec2((cell % 4) as f32 * size.x, (cell / 4) as f32 * size.y);
    Rect::from_min_size(inner.min + at, size).shrink(0.08 * u)
}

/// The cell of the field `rect` under `at`, if the finger is well inside it: a stroke that cuts a corner takes only the
/// cells it means.
fn cell_at(rect: Rect, at: Pos2, u: f32) -> Option<usize> {
    (0..CELLS).find(|&c| cell_rect(rect, c, u).shrink(0.18 * u).contains(at))
}

/// Where the snake was: its cells, the head first, and when it came to the head's.
#[derive(Clone, Copy, Debug, Default)]
struct Trail {
    cells: [u8; LENGTH],
    len: usize,
    since: f64,
}

/// The snake over the field, from the engine's feed: the head on the step that runs, its body on the ones before.
fn crawl(ui: &Ui, cx: &UiCtx, id: Id, rect: Rect, step: Option<usize>, ink: Color32) {
    let u = cx.m.u(1.0);
    let now = ui.input(|i| i.time);
    let key = id.with("trail");
    let mut trail: Trail = ui.data(|d| d.get_temp(key)).unwrap_or_default();
    let runs = ui
        .ctx()
        .animate_bool_with_time(id.with("runs"), step.is_some(), 0.18);
    if let Some(cell) = step
        && (trail.len == 0 || usize::from(trail.cells[0]) != cell)
    {
        // A new run starts with a short one.
        if runs < 0.05 {
            trail.len = 0;
        }
        trail.cells.rotate_right(1);
        trail.cells[0] = cell as u8;
        trail.len = (trail.len + 1).min(LENGTH);
        trail.since = now;
        ui.data_mut(|d| d.insert_temp(key, trail));
    }
    if runs <= 0.0 || trail.len == 0 {
        return;
    }
    let centre = |k: usize| cell_rect(rect, usize::from(trail.cells[k]), u).center();
    // The head slides on to its cell, and the tail's end draws in with it.
    let way = (((now - trail.since) / 0.07) as f32).clamp(0.0, 1.0);
    let way = way * (2.0 - way);
    let mut body: Vec<Pos2> = (0..trail.len).map(centre).collect();
    if body.len() > 1 {
        body[0] = body[1] + (body[0] - body[1]) * way;
        if body.len() == LENGTH {
            let end = LENGTH - 1;
            body[end] = body[end] + (body[end - 1] - body[end]) * way;
        }
    }
    let head = body[0];
    let painter = ui.painter_at(rect);
    // A calm thread, not a beam: thin, and paler from cell to cell toward its tail.
    let r = 0.055 * u;
    let thread = gear::mix(ink, cx.theme.colors.text.to_color32(), 0.25);
    for (k, pair) in body.windows(2).enumerate().rev() {
        let alpha = 0.62 * (1.0 - k as f32 / LENGTH as f32) * runs;
        let color = gear::mix(gear::floor(cx), thread, 0.9).gamma_multiply(alpha);
        painter.line_segment([pair[0], pair[1]], Stroke::new(2.0 * r, color));
    }
    painter.circle_filled(head, 0.26 * u, thread.gamma_multiply(0.16 * runs));
    painter.circle_filled(head, 0.13 * u, thread.gamma_multiply(0.95 * runs));
}

/// The field: the steps of the shown page, their way and the snake on it; takes their touches, writes the params it
/// changes and returns their indices.
fn field(
    ui: &mut Ui,
    cx: &UiCtx,
    id: Id,
    rect: Rect,
    module: &mut ModuleInstance,
    state: &mut PanelState,
    ink: Color32,
) -> Vec<usize> {
    let m = cx.m;
    let u = m.u(1.0);
    let page = shown_page(&module.params);
    let ink = page_ink(cx, page, ink);
    let first = PAGES.iter().find(|p| p.2 == page).map_or(s::NOTES, |p| p.1);
    // A page that is switched off shows its values, resting.
    let lane =
        ui.ctx()
            .animate_bool_with_time(id.with("lane"), s::lane_on(&module.params, page), 0.12);
    let mut edited = Vec::new();
    gear::glass(ui.painter(), cx, rect, 0.24 * u);

    // A stroke in progress: the cells it went over, in their order.
    let drawing = flag(state, DRAWING) == 1;
    let stroke_id = id.with("stroke");
    let mut stroke: Vec<usize> = Vec::new();
    if drawing {
        let response = ui.interact(rect, id.with("draw"), Sense::drag());
        stroke = ui.data(|d| d.get_temp(stroke_id)).unwrap_or_default();
        if let Some(at) = response
            .interact_pointer_pos()
            .filter(|_| response.dragged())
            && let Some(cell) = cell_at(rect, at, u)
            && !stroke.contains(&cell)
        {
            stroke.push(cell);
            crate::haptics::fine(ui.ctx());
        }
        if response.drag_stopped() && stroke.len() > 1 {
            // The cells it left out come after it, for when Steps is turned up again.
            let rest = (0..CELLS).filter(|c| !stroke.contains(c));
            for (i, cell) in stroke.iter().copied().chain(rest).enumerate() {
                set(module, s::WAY + i, cell as f32 / 15.0, &mut edited);
            }
            set(module, DRAWN, 1.0, &mut edited);
            set(module, STEPS, (stroke.len() - 1) as f32 / 15.0, &mut edited);
            state.flags.insert(DRAWING, 0);
            crate::haptics::strong(ui.ctx());
        }
        if response.drag_stopped() {
            stroke.clear();
        }
        ui.data_mut(|d| d.insert_temp(stroke_id, stroke.clone()));
    }

    let slab = live_analysis(ui, module.instance_id);
    let sounds = slab.as_ref().and_then(|slab| analysis::snake(slab));
    let step = slab.as_ref().and_then(|slab| analysis::snake_step(slab));
    if step.is_some() {
        crate::ui::anim::moves(ui.ctx());
    }
    // The cells past Steps are not walked: only their places stay.
    let active = s::active_cells(&module.params);
    let floor = gear::floor(cx);
    let radius = 0.16 * u;
    for (cell, &walks) in active.iter().enumerate() {
        let r = cell_rect(rect, cell, u);
        let walked = if drawing {
            stroke.contains(&cell)
        } else {
            walks
        };
        if walked && !drawing {
            touch_step(ui, id, r, module, (page, first, cell), &mut edited);
        }
        let on = walked && module.params[s::STEP_ON + cell] >= 0.5;
        let value = module.params[first + cell].clamp(0.0, 1.0);
        let painter = ui.painter();
        painter.rect_filled(
            r,
            radius,
            gear::shade(cx, if walked { -0.22 } else { -0.33 }),
        );
        if walked {
            let glow = ui.ctx().animate_bool_with_time(
                id.with(("sounds", cell)),
                sounds == Some(cell),
                0.12,
            );
            let strength = if on { 0.36 + 0.3 * glow } else { 0.1 };
            let strength = 0.08 + (strength - 0.08) * lane;
            let top = r.bottom() - value * r.height();
            let filled = r.with_min_y(top.min(r.bottom() - 1.0));
            // Square where it ends under the cell's rounded top.
            let round = |far: f32| radius.min(far.max(0.0)) as u8;
            let corner = CornerRadius {
                nw: round(radius - (top - r.top())),
                ne: round(radius - (top - r.top())),
                sw: radius as u8,
                se: radius as u8,
            };
            painter.rect_filled(filled, corner, gear::mix(floor, ink, strength));
            let y = top.clamp(r.top() + m.t(), r.bottom() - m.t());
            let line = Stroke::new(
                m.t() * 1.1,
                ink.gamma_multiply(if on { 0.25 + 0.75 * lane } else { 0.3 }),
            );
            painter.hline(r.x_range().shrink(0.02 * u), y, line);
        }
        let edge = Stroke::new(
            m.t() * 0.3,
            Color32::from_white_alpha(if walked { 24 } else { 10 }),
        );
        painter.rect_stroke(r, radius, edge, eframe::egui::StrokeKind::Inside);
    }

    // The way, under the names and the snake.
    let order = s::order(&module.params);
    let count = active.iter().filter(|&&a| a).count();
    let way: Vec<Pos2> = match drawing {
        true => stroke
            .iter()
            .map(|&c| cell_rect(rect, c, u).center())
            .collect(),
        false => (order[..count].iter())
            .map(|&c| cell_rect(rect, usize::from(c), u).center())
            .collect(),
    };
    let quiet = gear::ink(cx, 0.3);
    if drawing {
        let line = Stroke::new(0.3 * u, ink);
        ui.painter().add(Shape::line(way.clone(), line));
        for &p in &way {
            ui.painter().circle_filled(p, 0.15 * u, ink);
        }
    } else {
        let dots = Shape::dotted_line(&way, quiet, 0.26 * u, 0.045 * u);
        ui.painter().extend(dots);
        crawl(ui, cx, id, rect, step, ink);
    }

    for cell in (0..CELLS).filter(|&c| !drawing && active[c]) {
        let r = cell_rect(rect, cell, u);
        let on = module.params[s::STEP_ON + cell] >= 0.5;
        let text = match on {
            true => value_text(page, module.params[first + cell], &module.params),
            false => "OFF".to_owned(),
        };
        // Named on a dark ground of its own, so that it reads over the fill, the way and the snake.
        let font = m.font_id_pt(8.0);
        let color = gear::ink(cx, if on { 0.4 + 0.55 * lane } else { 0.4 });
        let galley = ui.painter().layout_no_wrap(text, font, color);
        let at = Pos2::new(r.left() + 0.14 * u, r.bottom() - 0.1 * u - galley.size().y);
        let ground = Rect::from_min_size(at, galley.size()).expand2(vec2(0.07 * u, 0.0));
        ui.painter()
            .rect_filled(ground, 0.1 * u, floor.gamma_multiply(0.62));
        ui.painter().galley(at, galley, color);
    }
    // The way back stands in the middle of a resting page; the steps around it can still be set.
    if lane < 1.0 && !drawing {
        let key = Rect::from_center_size(rect.center(), vec2(3.6 * u, 1.35 * u));
        let response = ui.interact(key, id.with("lane on"), Sense::click());
        if response.clicked() {
            crate::haptics::strong(ui.ctx());
            set(module, s::LANES + page, 1.0, &mut edited);
        }
        let mut painter = ui.painter().clone();
        painter.multiply_opacity(1.0 - lane);
        gear::raised(&painter, cx, key, None);
        let text = "TURN ON";
        gear::label(
            &painter,
            cx,
            key,
            Align2::CENTER_CENTER,
            text,
            10,
            gear::ink(cx, 0.95),
        );
    }
    if drawing && stroke.is_empty() {
        gear::label(
            ui.painter(),
            cx,
            rect.shrink(0.6 * u),
            Align2::CENTER_CENTER,
            "DRAW A WAY",
            12,
            gear::ink(cx, 0.8),
        );
    }
    edited
}

/// The finger on step `cell` of the page `page` (whose steps start at param `first`) in `r`: a drag sets its value, a
/// tap switches it off or on.
fn touch_step(
    ui: &Ui,
    id: Id,
    r: Rect,
    module: &mut ModuleInstance,
    (page, first, cell): (usize, usize, usize),
    edited: &mut Vec<usize>,
) {
    let value = module.params[first + cell];
    let response = ui.interact(r, id.with(("step", cell)), Sense::click_and_drag());
    let raw_key = id.with(("raw", cell));
    if response.drag_started() {
        ui.data_mut(|d| d.insert_temp(raw_key, value));
    }
    if response.dragged() {
        // The drag runs on its own value, so that the notes, which snap to the scale, still move slowly.
        let raw = ui.data(|d| d.get_temp::<f32>(raw_key)).unwrap_or(value);
        let raw = dragged(raw, -response.drag_delta().y, r.height());
        ui.data_mut(|d| d.insert_temp(raw_key, raw));
        let get = |i: usize| module.params.get(i).copied().unwrap_or(0.0);
        let new = match page {
            0 => s::snap_value(raw, get(OCTAVE), get(RANGE), get(FUNDAMENTAL), get(SCALE)),
            _ => raw,
        };
        // A note, a repeat or an end of the way is felt.
        let notch = match page {
            0 => new != value,
            5 => (3.0 * new).round() != (3.0 * value).round(),
            _ => new != value && (new == 0.0 || new == 1.0),
        };
        if notch {
            crate::haptics::fine(ui.ctx());
        }
        set(module, first + cell, new, edited);
    } else if response.clicked() {
        crate::haptics::fine(ui.ctx());
        let on = module.params[s::STEP_ON + cell] >= 0.5;
        set(
            module,
            s::STEP_ON + cell,
            if on { 0.0 } else { 1.0 },
            edited,
        );
    }
}

/// What works on the whole page: DICE, RESET, both for every page with ALL (MOD has the WAVE there), and DRAW.
fn actions(
    ui: &mut Ui,
    cx: &UiCtx,
    id: Id,
    rect: Rect,
    module: &mut ModuleInstance,
    state: &mut PanelState,
    ink: Color32,
) -> Vec<usize> {
    let mut edited = Vec::new();
    let page = shown_page(&module.params);
    let ink = page_ink(cx, page, ink);
    let all = flag(state, ALL) == 1 && page != MOD;
    let drawing = flag(state, DRAWING) == 1;
    let drawn = module.params.get(DRAWN).is_some_and(|&v| v >= 0.5);
    // DRAW blinks while it waits for its stroke.
    let blink = !drawing || (ui.input(|i| i.time) * 2.5).fract() < 0.5;
    if drawing {
        ui.ctx()
            .request_repaint_after(std::time::Duration::from_millis(100));
    }
    let keys = [
        gear::Key::new("DICE", None),
        gear::Key::new("RESET", None),
        match page {
            MOD => gear::Key::new("WAVE", None),
            _ => gear::Key::new("ALL", all.then_some(ink)),
        },
        gear::Key::new("DRAW", ((drawing || drawn) && blink).then_some(ink)),
    ];
    let Some(k) = gear::rail(ui, cx, id, rect, &keys).tapped else {
        return edited;
    };
    let shown = |p: &&(&str, usize, usize)| all || p.2 == page;
    match (k, page) {
        (0 | 1, _) => {
            crate::haptics::strong(ui.ctx());
            let mut seed = (ui.input(|i| i.time) * 1e6) as u64 | 1;
            for &(_, first, item) in PAGES.iter().filter(shown) {
                for (at, &rest) in DEFAULTS.iter().enumerate().skip(first).take(CELLS) {
                    let new = match k {
                        0 => random_value(item, &mut seed),
                        _ => rest,
                    };
                    set(module, at, new, &mut edited);
                }
            }
            if k == 1 && all {
                for (at, &rest) in DEFAULTS.iter().enumerate().skip(s::STEP_ON).take(CELLS) {
                    set(module, at, rest, &mut edited);
                }
            }
        }
        // One rise and fall along the way the snake walks.
        (2, MOD) => {
            crate::haptics::strong(ui.ctx());
            let order = s::order(&module.params);
            let count = s::active_cells(&module.params)
                .iter()
                .filter(|&&a| a)
                .count();
            for (i, &cell) in order[..count].iter().enumerate() {
                let turn = i as f32 / count as f32 * std::f32::consts::TAU;
                set(
                    module,
                    s::CUSTOM + usize::from(cell),
                    0.5 + 0.4 * turn.sin(),
                    &mut edited,
                );
            }
        }
        (2, _) => {
            crate::haptics::fine(ui.ctx());
            state.flags.insert(ALL, usize::from(!all));
        }
        // Off, waiting for a stroke, off again: a drawn way is drawn anew by the first tap and left by the second.
        _ => {
            crate::haptics::fine(ui.ctx());
            state.flags.insert(DRAWING, usize::from(!drawing));
            if drawing && drawn {
                set(module, DRAWN, 0.0, &mut edited);
                set(module, STEPS, 1.0, &mut edited);
            }
        }
    }
    edited
}

/// The three targets of the MOD page: a tap picks one, a tap on the picked one or a free place opens the menu of the
/// modules and their params.
fn targets(
    ui: &mut Ui,
    cx: &UiCtx,
    id: Id,
    rect: Rect,
    module: &mut ModuleInstance,
    state: &mut PanelState,
    _: Color32,
) -> Vec<usize> {
    let m = cx.m;
    let u = m.u(1.0);
    let ink = page_ink(cx, MOD, Color32::WHITE);
    let height = rect.height() / TARGETS as f32;
    for (slot, &amount_at) in AMOUNTS.iter().enumerate() {
        let row = Rect::from_min_size(
            rect.min + vec2(0.0, slot as f32 * height),
            vec2(rect.width(), height),
        );
        let row = row.shrink2(vec2(0.0, 0.06 * u));
        let mut response = ui.interact(row, id.with(("target", slot)), Sense::click_and_drag());
        let press = gesture::press(ui, &mut response, m, eframe::egui::Vec2::length);
        let name = state
            .texts
            .get(&crate::panels::snake_target_text(slot))
            .cloned();
        let picked = flag(state, SLOT) == slot;
        if press.tap || press.long || response.secondary_clicked() {
            crate::haptics::fine(ui.ctx());
            if picked || press.long || name.is_none() {
                state.flags.insert(SNAKE_TARGET, slot + 1);
            }
            state.flags.insert(SLOT, slot);
        }
        let painter = ui.painter();
        if picked {
            gear::raised(painter, cx, row, None);
            let edge = Stroke::new(m.t() * 0.6, ink);
            painter.rect_stroke(row, 0.18 * u, edge, eframe::egui::StrokeKind::Inside);
        } else {
            gear::glass(painter, cx, row, 0.18 * u);
        }
        let inner = row.shrink2(vec2(0.3 * u, 0.08 * u));
        let Some(name) = name else {
            let color = gear::ink(cx, 0.55);
            gear::label(
                painter,
                cx,
                inner,
                Align2::CENTER_CENTER,
                "+ TARGET",
                9,
                color,
            );
            continue;
        };
        let (param, of) = name.split_once(" : ").unwrap_or((&name, ""));
        let split = inner.right() - 2.2 * u;
        let names = inner.with_max_x(split - 0.1 * u);
        let (up, low) = names.split_top_bottom_at_fraction(0.56);
        let white = gear::ink(cx, 0.95);
        gear::label(painter, cx, up, Align2::LEFT_CENTER, param, 10, white);
        gear::label(
            painter,
            cx,
            low,
            Align2::LEFT_CENTER,
            of,
            7,
            gear::ink(cx, 0.55),
        );
        let amount = 200.0 * module.params[amount_at] - 100.0;
        let text = format!("{amount:+.0} %");
        let place = inner.with_min_x(split);
        gear::label(painter, cx, place, Align2::RIGHT_CENTER, &text, 10, ink);
    }
    Vec::new()
}

/// MAP: the next control touched on any card is the picked target.
fn map_key(
    ui: &mut Ui,
    cx: &UiCtx,
    id: Id,
    rect: Rect,
    _: &mut ModuleInstance,
    state: &mut PanelState,
    _: Color32,
) -> Vec<usize> {
    let u = cx.m.u(1.0);
    let ink = page_ink(cx, MOD, Color32::WHITE);
    let key = Rect::from_center_size(
        rect.center(),
        vec2(rect.width() - 0.3 * u, (rect.height() * 0.62).min(1.9 * u)),
    );
    let response = ui.interact(rect, id, Sense::click());
    let waits = flag(state, SNAKE_MAPPING) == flag(state, SLOT) + 1;
    let lit = waits && (ui.input(|i| i.time) * 2.5).fract() < 0.6;
    let painter = ui.painter();
    if lit {
        gear::glow(painter, key, 0.2 * u, 0.25 * u, ink);
    }
    let down = lit || response.is_pointer_button_down_on();
    gear::raised(painter, cx, key, None);
    if down {
        painter.rect_filled(key, 0.18 * u, ink);
    }
    let edge = Stroke::new(cx.m.t() * 0.6, ink);
    painter.rect_stroke(key, 0.18 * u, edge, eframe::egui::StrokeKind::Inside);
    let color = match down {
        true => gear::floor(cx),
        false => gear::ink(cx, 0.95),
    };
    gear::label(painter, cx, key, Align2::CENTER_CENTER, "MAP", 12, color);
    if response.clicked() {
        crate::haptics::strong(ui.ctx());
        state.flags.insert(SNAKE_MAP, flag(state, SLOT) + 1);
    }
    Vec::new()
}

/// The Shape's place while the way is a drawn one: a tap goes back to the Shape.
fn drawn_shape(
    ui: &mut Ui,
    cx: &UiCtx,
    id: Id,
    rect: Rect,
    module: &mut ModuleInstance,
    _: &mut PanelState,
    ink: Color32,
) -> Vec<usize> {
    let u = cx.m.u(1.0);
    let mut edited = Vec::new();
    let r = rect.shrink(0.1 * u);
    if ui.interact(rect, id, Sense::click()).clicked() {
        crate::haptics::fine(ui.ctx());
        set(module, DRAWN, 0.0, &mut edited);
        set(module, STEPS, 1.0, &mut edited);
    }
    gear::glass(ui.painter(), cx, r, 0.24 * u);
    let (up, low) = r.shrink(0.12 * u).split_top_bottom_at_fraction(0.42);
    let painter = ui.painter();
    gear::label(
        painter,
        cx,
        up,
        Align2::CENTER_CENTER,
        "SHAPE",
        8,
        gear::ink(cx, 0.6),
    );
    gear::label(
        painter,
        cx,
        low,
        Align2::CENTER_CENTER,
        "Drawn  \u{00d7}",
        11,
        ink,
    );
    edited
}

const MOD_PAGE: Show = Show::Item(PAGE, MOD);
const OWN_WAY: Show = Show::Item(DRAWN, 1);

pub(in crate::panels) fn panel() -> Panel {
    const RAIL_H: f32 = 1.4;
    const MENUS_H: f32 = 1.7;
    /// The lower menus stand as far from the field above them as from the card's edge below.
    const ABOVE_H: f32 = 0.3;
    const MIDDLE_H: f32 = crate::panels::BLOCK - 2.4 - RAIL_H - MENUS_H - ABOVE_H;
    const ACTIONS_H: f32 = 1.35;
    let caption = |id: u32, label: &'static str, p: usize| knob(id, label).p(p);
    let menu = |id: u32, label: &'static str, p: usize| spinner(id, label).p(p).compact().stacked();
    let knobs = vstack([
        hstack([
            caption(9, "STEPS", STEPS),
            caption(10, "SHIFT", SHIFT),
            caption(11, "OCTAVE", OCTAVE),
        ]),
        hstack([
            caption(12, "RANGE", RANGE),
            caption(13, "GATE", GATE_LENGTH),
            caption(14, "SWING", SWING),
        ]),
    ]);
    let depth = |slot: usize| {
        caption(17 + slot as u32, "DEPTH", AMOUNTS[slot]).show(Show::Flag(SLOT, slot))
    };
    let modulation = vstack([
        display(16)
            .draw(targets)
            .margins(0.1, 0.2, 0.05, 0.1)
            .h(Size::Flex(1.25)),
        hstack([
            tint(hstack([depth(0), depth(1), depth(2)]), Accent::Lfo),
            tint(caption(20, "GLIDE", GLIDE), Accent::Lfo),
            display(21).draw(map_key),
        ])
        .h(Size::Flex(1.0)),
    ]);
    Panel::new(vstack([
        display(2)
            .draw(pages)
            .margins(0.15, 0.2, 0.05, 0.2)
            .h(Size::U(RAIL_H)),
        hstack([
            display(3)
                .draw(field)
                .margins(0.05, 0.1, 0.05, 0.2)
                .w(Size::Flex(1.05)),
            vstack([
                knobs.show(Show::Not(&MOD_PAGE)),
                modulation.show(MOD_PAGE),
                display(15)
                    .draw(actions)
                    .margins(0.05, 0.2, 0.05, 0.1)
                    .h(Size::U(ACTIONS_H)),
            ])
            .w(Size::Flex(1.0)),
        ])
        .h(Size::U(MIDDLE_H)),
        spacer(23).h(Size::U(ABOVE_H)),
        hstack([
            menu(4, "DIR", DIRECTION),
            menu(5, "SPEED", SPEED),
            menu(6, "SHAPE", SHAPE).show(Show::Not(&OWN_WAY)),
            display(22).draw(drawn_shape).show(OWN_WAY),
            menu(7, "KEY", FUNDAMENTAL),
            menu(8, "SCALE", SCALE).w(Size::Flex(1.2)),
        ])
        .h(Size::U(MENUS_H)),
    ]))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::panels::tests::{Rig, U, card};
    use eframe::egui::{Event, PointerButton, pos2};

    fn rig() -> Rig {
        let (_, content) = card(crate::panels::BLOCK);
        Rig::new(s::SNAKE, panel(), content)
    }

    /// The field's glass.
    fn field_rect(rig: &Rig) -> Rect {
        let r = rig.rect_of(3);
        Rect::from_min_max(
            r.min + vec2(0.2 * U, 0.05 * U),
            r.max - vec2(0.1 * U, 0.05 * U),
        )
    }

    fn cell_centre(rig: &Rig, cell: usize) -> Pos2 {
        cell_rect(field_rect(rig), cell, U).center()
    }

    /// The middle of key `k` of the `n` on the rail `id`.
    fn key(rig: &Rig, id: u32, k: usize, n: usize) -> Pos2 {
        let r = rig.rect_of(id).shrink(0.2 * U);
        pos2(
            r.left() + (k as f32 + 0.5) * r.width() / n as f32,
            r.center().y,
        )
    }

    fn page_key(rig: &Rig, k: usize) -> Pos2 {
        key(rig, 2, k, 6)
    }

    fn action(rig: &Rig, k: usize) -> Pos2 {
        key(rig, 15, k, 4)
    }

    fn has(rig: &Rig, text: &str) -> bool {
        (rig.texts().iter()).any(|(t, _)| t.eq_ignore_ascii_case(text))
    }

    fn press(rig: &mut Rig, at: Pos2, pressed: bool) {
        rig.frame(vec![Event::PointerButton {
            pos: at,
            button: PointerButton::Primary,
            pressed,
            modifiers: Default::default(),
        }]);
    }

    fn values(rig: &Rig, first: usize) -> Vec<f32> {
        rig.module.params[first..first + CELLS].to_vec()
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
        assert!(rig.module.params[s::NOTES + 2] > before, "the step went up");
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
    fn the_rail_switches_the_page_and_the_texts_follow() {
        let mut rig = rig();
        // The defaults on the Notes page: C2 first (the scale's C), the next the D above it.
        assert!(has(&rig, "C2") && has(&rig, "D2"), "{:?}", rig.texts());
        for (name, ..) in PAGES {
            assert!(has(&rig, name), "{name}");
        }
        for (k, (_, first, item)) in PAGES.into_iter().enumerate() {
            rig.click(page_key(&rig, k));
            assert_eq!(shown_page(&rig.module.params), item);
            rig.frame(vec![]);
            let text = value_text(item, rig.module.params[first], &rig.module.params);
            assert!(has(&rig, &text), "{text}: {:?}", rig.texts());
        }
    }

    #[test]
    fn dice_changes_the_shown_page_and_reset_puts_it_back() {
        let mut rig = rig();
        let default = |first: usize| DEFAULTS[first..first + CELLS].to_vec();
        rig.click(action(&rig, 0));
        assert_ne!(values(&rig, s::NOTES), default(s::NOTES));
        assert_eq!(values(&rig, s::GATES), default(s::GATES), "only its page");
        rig.click(action(&rig, 1));
        assert_eq!(values(&rig, s::NOTES), default(s::NOTES));
        // With ALL both reach the other pages, and RESET brings the step switches back too.
        rig.module.params[s::STEP_ON + 3] = 0.0;
        rig.click(action(&rig, 2));
        rig.click(action(&rig, 0));
        for (_, first, _) in PAGES {
            assert_ne!(values(&rig, first), default(first));
        }
        rig.click(action(&rig, 1));
        for (_, first, _) in PAGES {
            assert_eq!(values(&rig, first), default(first));
        }
        assert_eq!(rig.module.params[s::STEP_ON + 3], 1.0);
    }

    /// DRAW, then one stroke: the cells it went over are the way, as many as Steps then has. A tap on the Shape's place
    /// goes back to the Shape.
    #[test]
    fn a_stroke_after_draw_is_the_way() {
        let mut rig = rig();
        rig.click(action(&rig, 3));
        let cells = [0, 1, 2, 6, 5, 9];
        let from = cell_centre(&rig, cells[0]);
        rig.frame(vec![Event::PointerMoved(from)]);
        press(&mut rig, from, true);
        for pair in cells.windows(2) {
            let (a, b) = (cell_centre(&rig, pair[0]), cell_centre(&rig, pair[1]));
            for k in 1..=4 {
                rig.frame(vec![Event::PointerMoved(a.lerp(b, k as f32 / 4.0))]);
            }
        }
        let end = cell_centre(&rig, 9);
        press(&mut rig, end, false);
        let p = &rig.module.params;
        assert_eq!(s::order(p)[..6], [0, 1, 2, 6, 5, 9]);
        assert_eq!((p[DRAWN], p[STEPS]), (1.0, 5.0 / 15.0));
        assert_eq!(values(&rig, s::NOTES), DEFAULTS[s::NOTES..s::NOTES + CELLS]);
        assert!(p[s::STEP_ON..s::STEP_ON + CELLS].iter().all(|&v| v == 1.0));
        rig.frame(vec![]);
        // The next stroke sets values again.
        rig.click(cell_centre(&rig, 0));
        assert_eq!(rig.module.params[s::STEP_ON], 0.0);
        rig.click(rig.rect_of(22).center());
        assert_eq!(rig.module.params[DRAWN], 0.0);
        assert_eq!(s::order(&rig.module.params), s::path(1));
    }

    #[test]
    fn everything_fits_the_card() {
        let mut rig = rig();
        let (_, content) = card(crate::panels::BLOCK);
        for (page, ids) in [
            (0, &[2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15][..]),
            (5, &[2, 3, 4, 5, 6, 7, 8, 15, 16, 17, 20, 21][..]),
        ] {
            rig.click(page_key(&rig, page));
            rig.frame(vec![]);
            for &id in ids {
                let r = rig.rect_of(id);
                assert!(content.expand(1.0).contains_rect(r), "#{id}: {r:?}");
            }
        }
    }

    /// The cells past Steps carry no name and take no touch.
    #[test]
    fn the_cells_past_steps_are_not_walked() {
        let mut rig = rig();
        rig.module.params[STEPS] = 3.0 / 15.0; // four steps
        rig.module.params[SHAPE] = 0.0; // Rows: cells 0 to 3
        rig.frame(vec![]);
        let area = field_rect(&rig);
        let names = (rig.texts().iter())
            .filter(|(_, r)| area.contains(r.center()))
            .count();
        assert_eq!(names, 4, "{:?}", rig.texts());
        rig.click(cell_centre(&rig, 8));
        assert_eq!(rig.module.params[s::STEP_ON + 8], 1.0);
    }

    /// The notes move over those of the scale only: whatever the drag, the value is one the scale plays.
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

    /// MOD: a tap on a free target asks the rack for its menu, one on a named target picks it, and DEPTH and MAP are of
    /// the picked one.
    #[test]
    fn the_mod_page_has_three_targets_with_a_depth_each() {
        let mut rig = rig();
        rig.click(page_key(&rig, 5));
        rig.frame(vec![]);
        assert!(!has(&rig, "Swing") && has(&rig, "Depth") && has(&rig, "Glide"));
        let row = |rig: &Rig, slot: usize| {
            let r = rig.rect_of(16);
            pos2(
                r.center().x,
                r.top() + (slot as f32 + 0.5) * r.height() / 3.0,
            )
        };
        rig.click(row(&rig, 1));
        assert_eq!(rig.state.flags.remove(SNAKE_TARGET), Some(2));
        for (slot, name) in ["Cutoff : Filter", "Drive : Distortion"].iter().enumerate() {
            let id = crate::panels::snake_target_text(slot);
            rig.state.texts.insert(id, (*name).to_owned());
        }
        rig.frame(vec![]);
        assert!(has(&rig, "Cutoff") && has(&rig, "Distortion") && has(&rig, "+ TARGET"));
        rig.click(row(&rig, 0));
        assert_eq!(rig.state.flags.get(SNAKE_TARGET), None, "only picked");
        assert_eq!(flag(&rig.state, SLOT), 0);
        rig.click(row(&rig, 1));
        rig.click(rig.rect_of(21).center());
        assert_eq!(rig.state.flags.get(SNAKE_MAP), Some(&2));
        // The second target's DEPTH is in view.
        rig.frame(vec![]);
        let knob = rig.rect_of(18).center();
        rig.frame(vec![Event::PointerMoved(knob)]);
        press(&mut rig, knob, true);
        rig.frame(vec![Event::PointerMoved(knob - vec2(0.0, 30.0))]);
        press(&mut rig, knob - vec2(0.0, 30.0), false);
        let p = &rig.module.params;
        assert!(p[s::MOD_AMOUNT_2] > 0.5 && p[s::MOD_AMOUNT] == 0.5);
        // WAVE: a rise and fall along the way.
        rig.click(action(&rig, 2));
        let wave = values(&rig, s::CUSTOM);
        assert!(wave.iter().any(|&v| v > 0.85) && wave.iter().any(|&v| v < 0.15));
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
