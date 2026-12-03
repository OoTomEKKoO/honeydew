//! MSEG (`honeydew_audio::mseg`), Honeydew's own panel, laid out like the GM Synth's EG page: the curve over the width
//! with a narrow column of dropdowns at its right, the knobs under it. Everything is on this one page: no popup, no
//! tabs. The curve editor is the display's own draw ([`editor`]); the strip under the curve holds the quick shapes
//! (Duck, Down, Up, Gate) and `DEST`, which opens the target menu of the rack (as a Snake's Custom page does,
//! `RackPanel::snake_menu`) and shows the target's name.
//!
//! **Editing** (all of it writes the module's params, which the audio takes as plain param changes):
//! - A tap on empty space adds a point there (up to 16), snapped to the grid in x when it is on.
//! - A drag on a point moves it (between its neighbours; the first and last stay at the ends), a double tap deletes it.
//! - A tapped or dragged point shows its two Bezier handles; a drag on a handle bends the segment.
//! - The curve and its dot take the module's colour (`MSEG_SLOT`, set by the rack: the first MSEG is violet, the next
//!   green, then orange), so that stacked MSEGs tell apart, and so does the ring on the knob they drive.
//!
//! The playhead and the dot follow the audio (`analysis::mseg`), the dot at the curve's value now.

use eframe::egui::{Align2, Color32, Id, Pos2, Rect, Sense, Stroke, Ui, pos2, vec2};
use honeydew_audio::analysis;
use honeydew_audio::mseg::{
    self as m, AMOUNT, Curve, GRID, GRIDS, MAX_POINTS, MODE, POLARITY, RATE, STRAIGHT, THRESHOLD,
    TRIGGER, presets,
};

use super::live_analysis;
use crate::metrics::FontSize;
use crate::panels::build::*;
use crate::theme::Accent;
use crate::ui::UiCtx;

/// The strip under the curve, in U, and a point's and a handle's touch size.
const STRIP: f32 = 1.9;
const POINT_TOUCH: f32 = 1.5;
const POINT_R: f32 = 0.42;
const HANDLE_R: f32 = 0.3;
/// The Audio trigger's Threshold knob shows only for that trigger.
const AUDIO: Show = Show::Item(TRIGGER, 1);

/// The accent of the `slot`th MSEG of a rack, and so of its curve, its dot and the ring of its target: violet, green,
/// orange, then cyan.
pub fn accent(slot: usize) -> Accent {
    [Accent::Lfo, Accent::Envelope, Accent::Mod, Accent::Filter][slot % 4]
}

/// The name of the shape buttons, with the curve each makes.
fn shapes() -> [(&'static str, Curve); 4] {
    [
        ("Duck", presets::duck()),
        ("Down", presets::ramp_down()),
        ("Up", presets::ramp_up()),
        ("Gate", presets::gate()),
    ]
}

/// The plot's rect inside the display, and the strip's.
fn areas(rect: Rect, u: f32) -> (Rect, Rect) {
    let strip = Rect::from_x_y_ranges(rect.x_range(), rect.bottom() - STRIP * u..=rect.bottom());
    let plot = Rect::from_x_y_ranges(rect.x_range(), rect.top()..=strip.top() - 0.2 * u)
        .shrink2(vec2(0.5 * u, 0.5 * u));
    (plot, strip)
}

fn to_screen(plot: Rect, x: f32, y: f32) -> Pos2 {
    pos2(
        plot.left() + x * plot.width(),
        plot.bottom() - y * plot.height(),
    )
}

fn from_screen(plot: Rect, p: Pos2) -> (f32, f32) {
    (
        ((p.x - plot.left()) / plot.width()).clamp(0.0, 1.0),
        ((plot.bottom() - p.y) / plot.height()).clamp(0.0, 1.0),
    )
}

/// `x` snapped to the grid's columns, when the grid is on.
fn snap(params: &[f32], x: f32) -> f32 {
    let i = (6.0 * params.get(GRID).copied().unwrap_or(0.0)).round() as usize;
    match GRIDS[i.min(GRIDS.len() - 1)].0 {
        0 => x,
        n => (x * n as f32).round() / n as f32,
    }
}

/// Writes `curve` into the params, returning every index it changed.
fn write(module: &mut ModuleInstance, curve: &Curve, edited: &mut Vec<usize>) {
    let mut next = module.params.clone();
    m::set_curve(&mut next, curve);
    for (i, (a, b)) in module.params.iter().zip(&next).enumerate() {
        if a != b {
            edited.push(i);
        }
    }
    module.params = next;
}

/// The handles of segment `i` on screen: (handle 1, handle 2).
fn handles(plot: Rect, curve: &Curve, i: usize) -> (Pos2, Pos2) {
    let (p0, p1) = (curve.points[i], curve.points[i + 1]);
    let (dx, dy) = (p1.0 - p0.0, p1.1 - p0.1);
    let h = curve.segments[i];
    (
        to_screen(plot, p0.0 + h[0] * dx, p0.1 + h[1] * dy),
        to_screen(plot, p0.0 + h[2] * dx, p0.1 + h[3] * dy),
    )
}

/// The display: the curve and its editor, the strip of shapes and `DEST`; takes their touches, writes the params it
/// changes and returns their indices.
fn editor(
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
    let slot = state.flags.get(crate::panels::flag::MSEG_SLOT).copied();
    let color = slot.map_or(ink, |s| accent(s).color(colors));
    let (text, fill) = (colors.text.to_color32(), colors.control_fill.to_color32());
    let (plot, strip) = areas(rect, u);
    let mut edited = Vec::new();
    let mut curve = m::curve_of(&module.params);
    let n = curve.points.len();
    let sel_id = id.with("selected");
    let mut selected: Option<usize> = ui.data(|d| d.get_temp(sel_id));
    ui.painter().rect_filled(rect, 0.0, fill);
    // The grid: the columns of the chosen division, and the 0, 50 and 100 % lines.
    let columns = GRIDS[((6.0 * module.params[GRID]).round() as usize).min(GRIDS.len() - 1)].0;
    let faint = Stroke::new(1.0_f32, text.gamma_multiply(0.1));
    for k in 0..=columns {
        let x = plot.left() + plot.width() * k as f32 / columns.max(1) as f32;
        if columns > 0 {
            ui.painter()
                .line_segment([pos2(x, plot.top()), pos2(x, plot.bottom())], faint);
        }
    }
    for y in [0.0, 0.5, 1.0] {
        let y = plot.bottom() - y * plot.height();
        ui.painter()
            .line_segment([pos2(plot.left(), y), pos2(plot.right(), y)], faint);
    }
    // The curve: its fill and its line.
    let steps = 120;
    let line: Vec<Pos2> = (0..=steps)
        .map(|k| {
            let x = k as f32 / steps as f32;
            to_screen(plot, x, m::eval(&module.params, x))
        })
        .collect();
    let mut fill_shape = line.clone();
    fill_shape.push(pos2(plot.right(), plot.bottom()));
    fill_shape.push(pos2(plot.left(), plot.bottom()));
    ui.painter().add(eframe::egui::Shape::convex_polygon(
        fill_shape,
        color.gamma_multiply(0.18),
        Stroke::NONE,
    ));
    ui.painter()
        .add(eframe::egui::Shape::line(line, Stroke::new(2.0_f32, color)));
    // The playhead and the dot, from the audio while it runs.
    let live = live_analysis(ui, module.instance_id).and_then(|s| analysis::mseg(&s));
    let running = module.params.first().is_some_and(|&on| on >= 0.5);
    if let Some((value, phase)) = live.filter(|_| running) {
        let x = plot.left() + phase * plot.width();
        ui.painter().line_segment(
            [pos2(x, plot.top()), pos2(x, plot.bottom())],
            Stroke::new(1.0_f32, text.gamma_multiply(0.5)),
        );
        ui.painter()
            .circle_filled(to_screen(plot, phase, value), 0.3 * u, text);
    }
    // Empty space: a tap adds a point.
    let background = ui.interact(plot.expand(0.4 * u), id.with("plot"), Sense::click());
    if background.clicked()
        && n < MAX_POINTS
        && let Some(at) = background.interact_pointer_pos()
    {
        let (x, y) = from_screen(plot, at);
        let x = snap(&module.params, x);
        let i = curve.points.iter().position(|p| p.0 > x).unwrap_or(n);
        if i > 0
            && i < n
            && (x - curve.points[i - 1].0).abs() > 0.01
            && (curve.points[i].0 - x) > 0.01
        {
            curve.points.insert(i, (x, y));
            curve.segments.insert(i, STRAIGHT);
            curve.segments[i - 1] = STRAIGHT;
            selected = Some(i);
            write(module, &curve, &mut edited);
            crate::haptics::fine(ui.ctx());
        }
    }
    // The handles of the selected point's two segments.
    let touch = POINT_TOUCH * u;
    if let Some(s) = selected.filter(|&s| s < n) {
        for seg in [s.checked_sub(1), (s + 1 < n).then_some(s)]
            .into_iter()
            .flatten()
        {
            let (h1, h2) = handles(plot, &curve, seg);
            let (p0, p1) = (curve.points[seg], curve.points[seg + 1]);
            let ends = [to_screen(plot, p0.0, p0.1), to_screen(plot, p1.0, p1.1)];
            for (k, (h, end)) in [(h1, ends[0]), (h2, ends[1])].into_iter().enumerate() {
                ui.painter()
                    .line_segment([end, h], Stroke::new(1.0_f32, color.gamma_multiply(0.6)));
                let r = Rect::from_center_size(h, vec2(touch, touch));
                let response = ui.interact(r, id.with(("handle", seg, k)), Sense::drag());
                if response.dragged()
                    && let Some(at) = response.interact_pointer_pos()
                {
                    let (x, y) = from_screen(plot, at);
                    let (dx, dy) = (p1.0 - p0.0, p1.1 - p0.1);
                    let frac_x = if dx > 1e-4 {
                        ((x - p0.0) / dx).clamp(0.0, 1.0)
                    } else {
                        0.0
                    };
                    let frac_y = if dy.abs() > 1e-3 {
                        ((y - p0.1) / dy).clamp(0.0, 1.0)
                    } else {
                        curve.segments[seg][1 + 2 * k]
                    };
                    let seg_h = &mut curve.segments[seg];
                    match k {
                        0 => (seg_h[0], seg_h[1]) = (frac_x.min(seg_h[2]), frac_y),
                        _ => (seg_h[2], seg_h[3]) = (frac_x.max(seg_h[0]), frac_y),
                    }
                    write(module, &curve, &mut edited);
                }
                ui.painter().circle_filled(h, HANDLE_R * u, color);
            }
        }
    }
    // The points, last: they take the touch before a handle or the background.
    for i in 0..n {
        let (x, y) = curve.points[i];
        let at = to_screen(plot, x, y);
        let r = Rect::from_center_size(at, vec2(touch, touch));
        let response = ui.interact(r, id.with(("point", i)), Sense::click_and_drag());
        if response.double_clicked() && n > 2 && i > 0 && i + 1 < n {
            curve.points.remove(i);
            curve.segments.remove(i);
            curve.segments[i - 1] = STRAIGHT;
            selected = None;
            write(module, &curve, &mut edited);
            crate::haptics::fine(ui.ctx());
            break;
        }
        if response.clicked() || response.drag_started() {
            selected = Some(i);
        }
        if response.dragged()
            && let Some(p) = response.interact_pointer_pos()
        {
            let (nx, ny) = from_screen(plot, p);
            let nx = match i {
                0 => 0.0,
                i if i + 1 == n => 1.0,
                _ => snap(&module.params, nx)
                    .clamp(curve.points[i - 1].0 + 0.005, curve.points[i + 1].0 - 0.005),
            };
            curve.points[i] = (nx, ny);
            write(module, &curve, &mut edited);
        }
        let on = selected == Some(i);
        ui.painter()
            .circle_filled(at, POINT_R * u, if on { text } else { color });
        ui.painter()
            .circle_stroke(at, POINT_R * u, Stroke::new(1.5_f32, fill));
    }
    ui.data_mut(|d| match selected {
        Some(s) => d.insert_temp(sel_id, s),
        None => d.remove::<usize>(sel_id),
    });
    // The strip: the four shapes and DEST.
    let w = strip.width() / 6.0;
    let font = m.font_id(FontSize::Pt12);
    for (k, (name, shape)) in shapes().into_iter().enumerate() {
        let cell =
            Rect::from_min_size(strip.min + vec2(k as f32 * w, 0.0), vec2(w, strip.height()));
        let response = ui.interact(cell, id.with(("shape", k)), Sense::click());
        if response.clicked() {
            write(module, &shape, &mut edited);
            ui.data_mut(|d| d.remove::<usize>(sel_id));
            crate::haptics::fine(ui.ctx());
        }
        ui.painter().rect_filled(
            cell.shrink2(vec2(0.15 * u, 0.2 * u)),
            0.4 * u,
            colors.menu_fill.to_color32(),
        );
        ui.painter().text(
            cell.center(),
            Align2::CENTER_CENTER,
            name,
            font.clone(),
            text,
        );
    }
    let dest = Rect::from_x_y_ranges(strip.left() + 4.0 * w..=strip.right(), strip.y_range());
    let response = ui.interact(dest, id.with("dest"), Sense::click());
    if response.clicked() {
        // The rack opens the target menu (`RackPanel::snake_menu`).
        state.flags.insert(crate::panels::flag::SNAKE_TARGET, 1);
        crate::haptics::fine(ui.ctx());
    }
    ui.painter().rect_filled(
        dest.shrink2(vec2(0.15 * u, 0.2 * u)),
        0.4 * u,
        color.gamma_multiply(0.35),
    );
    let target = state.texts.get(&crate::panels::SNAKE_TARGET_TEXT);
    let label = format!("DEST  {}", target.map_or("none", |t| t.as_str()));
    crate::ui::widgets::shrink(
        ui.painter(),
        m,
        dest.shrink2(vec2(0.5 * u, 0.0)),
        Align2::CENTER_CENTER,
        &label,
        FontSize::Pt12.points() as u8,
        text,
    );
    edited
}

pub(in crate::panels) fn panel() -> Panel {
    let dropdown = |id: u32, label: &'static str, p: usize| spinner(id, label).p(p).compact();
    Panel::new(vstack([
        hstack([
            display(2).draw(editor).margins(0.2, 0.2, 0.2, 0.2),
            vstack([
                dropdown(3, "Mode", MODE),
                dropdown(4, "Trigger", TRIGGER),
                dropdown(5, "Rate", RATE),
                dropdown(6, "Grid", GRID),
            ])
            .w(Size::U(4.8)),
        ])
        .h(Size::U(10.0)),
        hstack([
            knob(7, "Amount").p(AMOUNT),
            dropdown(8, "Polarity", POLARITY),
            knob(9, "Threshold").p(THRESHOLD).show(AUDIO),
        ])
        .h(Size::U(3.8)),
    ]))
}

/// The card's height in U.
pub const HEIGHT: f32 = 14.0;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::panels::tests::{Rig, U, card};
    use eframe::egui::{Event, PointerButton};

    fn rig() -> Rig {
        let (_, content) = card(HEIGHT);
        Rig::new(m::MSEG, panel(), content)
    }

    /// The display's rect without its margins (0.2 U).
    fn display_rect(rig: &Rig) -> Rect {
        rig.rect_of(2).shrink(0.2 * U)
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
    fn a_new_module_has_a_ramp_down_and_a_tap_on_empty_space_adds_a_point_on_the_grid() {
        let mut rig = rig();
        assert_eq!(m::curve_of(&rig.module.params), presets::ramp_down());
        let (plot, _) = areas(display_rect(&rig), U);
        // The middle of the plot, a little above the line: the grid (1/8) snaps x to 0.5.
        tap(&mut rig, to_screen(plot, 0.52, 0.8));
        let curve = m::curve_of(&rig.module.params);
        assert_eq!(curve.points.len(), 3, "{curve:?}");
        assert!((curve.points[1].0 - 0.5).abs() < 1e-4);
        assert!((curve.points[1].1 - 0.8).abs() < 0.05);
        assert_eq!(curve.segments.len(), 2);
    }

    #[test]
    fn a_drag_moves_a_point_and_the_ends_keep_their_x() {
        let mut rig = rig();
        let (plot, _) = areas(display_rect(&rig), U);
        // The first point (0, 1) dragged down and right: only its y follows.
        let from = to_screen(plot, 0.0, 1.0);
        rig.frame(vec![Event::PointerMoved(from)]);
        press(&mut rig, from, true);
        for k in 1..=4 {
            let to = from + vec2(0.1 * plot.width(), k as f32 * 0.1 * plot.height());
            rig.frame(vec![Event::PointerMoved(to)]);
        }
        press(
            &mut rig,
            from + vec2(0.1 * plot.width(), 0.4 * plot.height()),
            false,
        );
        let curve = m::curve_of(&rig.module.params);
        assert_eq!(curve.points[0].0, 0.0);
        assert!((curve.points[0].1 - 0.6).abs() < 0.08, "{:?}", curve.points);
    }

    #[test]
    fn a_shape_button_writes_its_curve() {
        let mut rig = rig();
        let (_, strip) = areas(display_rect(&rig), U);
        let w = strip.width() / 6.0;
        // Gate is the fourth button.
        tap(&mut rig, pos2(strip.left() + 3.5 * w, strip.center().y));
        assert_eq!(m::curve_of(&rig.module.params), presets::gate());
    }

    #[test]
    fn the_dest_button_asks_the_rack_for_the_target_menu() {
        let mut rig = rig();
        let (_, strip) = areas(display_rect(&rig), U);
        let w = strip.width() / 6.0;
        tap(&mut rig, pos2(strip.left() + 5.0 * w, strip.center().y));
        assert!(
            rig.state
                .flags
                .contains_key(crate::panels::flag::SNAKE_TARGET)
        );
    }
}
