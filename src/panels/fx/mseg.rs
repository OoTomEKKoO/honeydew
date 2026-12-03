//! MSEG (`honeydew_audio::mseg`), Honeydew's own panel, built like the GM Synth's EG page: the curve window over the
//! full width on top, the dropdowns in one or two rows under it, the knobs in one row at the bottom. Everything is on
//! this one page: no popup, no tabs. The curve editor is the display's own draw ([`editor`]). `Dest` is a dropdown of
//! its own among the others: it shows the target's name and a tap opens the target menu of the rack (as a Snake's
//! Custom page does, `RackPanel::snake_menu`).
//!
//! **Editing** (all of it writes the module's params, which the audio takes as plain param changes):
//! - A tap on empty space adds a point there (up to 16), snapped to the grid in x and y when it is on.
//! - A drag on a point moves it (between its neighbours; the first and last stay at the ends), a double tap deletes it.
//! - A tapped point is selected (a second tap lets go): its segment (the one to its right, the last point's to its
//!   left) is drawn bold and the `Skew` knob bends it. With nothing selected, the knob sets every segment.
//! - The curve and its dot take the module's `Color` (green by default, as the GM Synth's EG), and so does the ring
//!   on the knob they drive.
//!
//! The playhead and the dot follow the audio (`analysis::mseg`), the dot at the curve's value now.

use eframe::egui::{Color32, Id, Mesh, Pos2, Rect, Sense, Shape, Stroke, Ui, pos2, vec2};
use honeydew_audio::analysis;
use honeydew_audio::mseg::{
    self as m, AMOUNT, COLOR, COLORS, Curve, GRID, GRIDS, MAX_POINTS, MODE, PHASE, POLARITY, RATE,
    SKEW, SMOOTH, STRAIGHT, THRESHOLD, TRIGGER,
};

use super::live_analysis;
use crate::metrics::FontSize;
use crate::panels::build::*;
use crate::theme::{Accent, ThemeColors};
use crate::ui::UiCtx;

/// The curve window's height in U, a dropdown row's, and the knob row's.
const CURVE: f32 = 8.0;
const ROW: f32 = 1.8;
/// The knob row, in U: the knobs as big as the owner asked for (a hair above the GM Synth filter page's).
const KNOBS: f32 = 3.1;
/// A point's touch size and radius, in U (smaller than the first versions' 0.42 and 0.34).
const POINT_TOUCH: f32 = 1.5;
const POINT_R: f32 = 0.27;
/// The Audio trigger's Threshold knob shows only for that trigger.
const AUDIO: Show = Show::Item(TRIGGER, 1);
/// The `#n` of the `Dest` dropdown ([`crate::panels::MSEG_DEST`]).
pub const DEST: u32 = 3;
/// The `#n` of the `Map` button ([`crate::panels::MSEG_MAP`]).
pub const MAP: u32 = 17;

/// The colour with index `index` of the Color param: green (the GM Synth EG's), blue, orange, red, pink, yellow.
pub fn palette(index: usize, colors: &ThemeColors) -> Color32 {
    match index {
        0 => Accent::Envelope.color(colors),
        1 => Accent::Level.color(colors),
        2 => Accent::Mod.color(colors),
        3 => Color32::from_rgb(0xE5, 0x5A, 0x54),
        4 => Accent::Fx.color(colors),
        _ => Accent::Osc.color(colors),
    }
}

/// The Color param's index in an MSEG's `params`.
pub fn color_index(params: &[f32]) -> usize {
    let v = params.get(COLOR).copied().unwrap_or(0.0).clamp(0.0, 1.0);
    ((v * (COLORS - 1) as f32).round() as usize).min(COLORS - 1)
}

/// The plot's rect inside the display: a margin all round so that the end points and their touch stay inside.
fn plot_of(rect: Rect, u: f32) -> Rect {
    rect.shrink2(vec2(0.6 * u, 0.6 * u))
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

/// The grid's columns (0: off).
fn columns(params: &[f32]) -> u32 {
    let i = (6.0 * params.get(GRID).copied().unwrap_or(0.0)).round() as usize;
    GRIDS[i.min(GRIDS.len() - 1)].0
}

/// The grid's rows for `columns`: as many, up to 8 (triplets 6), so that the cells stay big enough to hit.
fn rows(columns: u32) -> u32 {
    match columns {
        0 => 0,
        1..=8 => columns,
        12 | 24 => 6,
        _ => 8,
    }
}

/// `(x, y)` snapped to the grid's columns and rows, when the grid is on.
fn snap(params: &[f32], (x, y): (f32, f32)) -> (f32, f32) {
    let c = columns(params);
    match (c, rows(c)) {
        (0, _) => (x, y),
        (c, r) => (
            (x * c as f32).round() / c as f32,
            (y * r as f32).round() / r as f32,
        ),
    }
}

/// Writes `curve` into the params, returning every index it changed.
fn write(module: &mut ModuleInstance, curve: &Curve, edited: &mut Vec<usize>) {
    let mut next = module.params.clone();
    m::set_curve(&mut next, curve);
    for (i, (a, b)) in module.params.iter().zip(&next).enumerate() {
        if a != b && !edited.contains(&i) {
            edited.push(i);
        }
    }
    module.params = next;
}

/// The segment the selected point `i` stands for: the one to its right, the last point's to its left.
fn segment_of(i: usize, n: usize) -> usize {
    if i + 1 < n { i } else { i.saturating_sub(1) }
}

/// The curve window: grid, curve, fill, points, playhead and dot; takes their touches and the `Skew` knob's turns,
/// writes the params it changes and returns their indices.
fn editor(
    ui: &mut Ui,
    cx: &UiCtx,
    id: Id,
    rect: Rect,
    module: &mut ModuleInstance,
    _state: &mut PanelState,
    _ink: Color32,
) -> Vec<usize> {
    let (m, colors) = (cx.m, &cx.theme.colors);
    let (u, t) = (m.u(1.0), m.t());
    let color = palette(color_index(&module.params), colors);
    let (text, fill) = (colors.text.to_color32(), colors.control_fill.to_color32());
    let plot = plot_of(rect, u);
    let mut edited = Vec::new();
    let mut curve = m::curve_of(&module.params);
    let n = curve.points.len();
    // The trigger follows the mode: a Loop is always Sync, an Envelope has no Sync (it takes MIDI).
    let own = (2.0 * module.params[TRIGGER]).round() as i32;
    let wanted = match (m::mode_of(&module.params), own) {
        (0, t) if t != 0 => Some(0),
        (2, 0) => Some(2),
        _ => None,
    };
    if let Some(trigger) = wanted {
        module.params[TRIGGER] = trigger as f32 / 2.0;
        edited.push(TRIGGER);
    }
    let sel_id = id.with("selected");
    let sync_id = id.with("skew sync");
    let mut selected: Option<usize> = ui.data(|d| d.get_temp::<usize>(sel_id)).filter(|&s| s < n);
    // The `Skew` knob follows the selection: a new selection loads its segment's skew into the knob, and a turn of the
    // knob (a changed value since the last pass) bends the selected segment, or every segment with none selected.
    let segment = selected.map(|i| segment_of(i, n));
    let synced: Option<(Option<usize>, f32)> = ui.data(|d| d.get_temp(sync_id));
    match synced {
        Some((was, value)) if was == segment => {
            let now = module.params[SKEW];
            if (now - value).abs() > 1e-5 {
                match segment {
                    Some(k) => curve.skews[k] = now,
                    None => curve.skews.iter_mut().for_each(|s| *s = now),
                }
                write(module, &curve, &mut edited);
            }
        }
        _ => {
            if let Some(k) = segment {
                module.params[SKEW] = curve.skews[k];
            } else if synced.is_some() {
                module.params[SKEW] = STRAIGHT;
            }
        }
    }
    let skew_now = module.params[SKEW];
    ui.data_mut(|d| d.insert_temp(sync_id, (segment, skew_now)));
    ui.painter().rect_filled(rect, 0.0, fill);
    // The grid: the columns and rows of the chosen division (the 0, 50 and 100 % lines when it is off).
    let cols = columns(&module.params);
    let faint = Stroke::new(t, text.gamma_multiply(0.12));
    let (vertical, horizontal) = match cols {
        0 => (0, 2),
        c => (c, rows(c)),
    };
    for k in 0..=vertical {
        let x = plot.left() + plot.width() * k as f32 / vertical.max(1) as f32;
        if vertical > 0 {
            ui.painter()
                .line_segment([pos2(x, plot.top()), pos2(x, plot.bottom())], faint);
        }
    }
    for k in 0..=horizontal {
        let y = plot.bottom() - plot.height() * k as f32 / horizontal.max(1) as f32;
        ui.painter()
            .line_segment([pos2(plot.left(), y), pos2(plot.right(), y)], faint);
    }
    // The curve: its fill, a mesh of strips down to the floor (a convex polygon leaves gaps under a bent curve), and
    // its line.
    let steps = 200;
    let ys = m::shape(&module.params, steps);
    let line: Vec<Pos2> = (ys.iter().enumerate())
        .map(|(k, &y)| to_screen(plot, k as f32 / steps as f32, y))
        .collect();
    let tint = color.gamma_multiply(0.22);
    let mut mesh = Mesh::default();
    for w in line.windows(2) {
        let base = mesh.vertices.len() as u32;
        for p in [
            w[0],
            w[1],
            pos2(w[1].x, plot.bottom()),
            pos2(w[0].x, plot.bottom()),
        ] {
            mesh.colored_vertex(p, tint);
        }
        mesh.add_triangle(base, base + 1, base + 2);
        mesh.add_triangle(base, base + 2, base + 3);
    }
    ui.painter().add(Shape::mesh(mesh));
    ui.painter()
        .add(Shape::line(line.clone(), Stroke::new(1.5 * t, color)));
    // The selected segment, bold, along the curve as it is drawn (Smooth applied).
    if let Some(k) = selected.map(|i| segment_of(i, n)) {
        let (x0, x1) = (curve.points[k].0, curve.points[k + 1].0);
        let part: Vec<Pos2> = (line.iter().enumerate())
            .filter(|(i, _)| (x0..=x1).contains(&(*i as f32 / steps as f32)))
            .map(|(_, &p)| p)
            .collect();
        if part.len() >= 2 {
            ui.painter()
                .add(Shape::line(part, Stroke::new(3.0 * t, text)));
        }
    }
    // The playhead and the dot, from the audio while it runs; the dot is as small as the GM Synth EG's.
    let live = live_analysis(ui, module.instance_id).and_then(|s| analysis::mseg(&s));
    let running = module.params.first().is_some_and(|&on| on >= 0.5);
    if let Some((value, phase)) = live.filter(|_| running) {
        let x = plot.left() + phase * plot.width();
        ui.painter().line_segment(
            [pos2(x, plot.top()), pos2(x, plot.bottom())],
            Stroke::new(t, text.gamma_multiply(0.5)),
        );
        let at = to_screen(plot, phase, value);
        ui.painter().circle_filled(at, t * 1.8, color);
        ui.painter()
            .circle_stroke(at, t * 1.8, Stroke::new(t * 0.75, text));
    }
    // Empty space: a tap adds a point.
    let background = ui.interact(rect, id.with("plot"), Sense::click());
    if background.clicked()
        && n < MAX_POINTS
        && let Some(at) = background.interact_pointer_pos()
    {
        let (x, y) = snap(&module.params, from_screen(plot, at));
        let i = curve.points.iter().position(|p| p.0 > x).unwrap_or(n);
        if i > 0
            && i < n
            && (x - curve.points[i - 1].0).abs() > 0.01
            && (curve.points[i].0 - x) > 0.01
        {
            curve.points.insert(i, (x, y));
            curve.skews.insert(i, STRAIGHT);
            curve.skews[i - 1] = STRAIGHT;
            selected = Some(i);
            write(module, &curve, &mut edited);
            crate::haptics::fine(ui.ctx());
        }
    }
    // The points, last: they take the touch before the background.
    let n = curve.points.len();
    let touch = POINT_TOUCH * u;
    for i in 0..n {
        let (x, y) = curve.points[i];
        let at = to_screen(plot, x, y);
        let r = Rect::from_center_size(at, vec2(touch, touch));
        let response = ui.interact(r, id.with(("point", i)), Sense::click_and_drag());
        if response.double_clicked() && n > 2 && i > 0 && i + 1 < n {
            curve.points.remove(i);
            curve.skews.remove(i);
            curve.skews[i - 1] = STRAIGHT;
            selected = None;
            write(module, &curve, &mut edited);
            crate::haptics::fine(ui.ctx());
            break;
        }
        if response.drag_started() {
            ui.data_mut(|d| d.remove::<(f32, f32)>(id.with(("snapped", i))));
        }
        if response.clicked() {
            selected = if selected == Some(i) { None } else { Some(i) };
        } else if response.drag_started() {
            selected = Some(i);
        }
        if response.dragged()
            && let Some(p) = response.interact_pointer_pos()
        {
            let (nx, ny) = snap(&module.params, from_screen(plot, p));
            // A tick under the finger each time the point moves on to another grid cell.
            let snap_id = id.with(("snapped", i));
            let was: Option<(f32, f32)> = ui.data(|d| d.get_temp(snap_id));
            if cols > 0 && was.is_some_and(|w| w != (nx, ny)) {
                crate::haptics::fine(ui.ctx());
            }
            ui.data_mut(|d| d.insert_temp(snap_id, (nx, ny)));
            let nx = match i {
                0 => 0.0,
                i if i + 1 == n => 1.0,
                _ => nx.clamp(curve.points[i - 1].0 + 0.005, curve.points[i + 1].0 - 0.005),
            };
            curve.points[i] = (nx, ny);
            write(module, &curve, &mut edited);
        }
        let on = selected == Some(i);
        ui.painter()
            .circle_filled(at, POINT_R * u, if on { text } else { color });
        ui.painter()
            .circle_stroke(at, POINT_R * u, Stroke::new(1.5 * t, fill));
    }
    ui.data_mut(|d| match selected {
        Some(s) => d.insert_temp(sel_id, s),
        None => d.remove::<usize>(sel_id),
    });
    edited
}

pub(in crate::panels) fn panel() -> Panel {
    // Two rows of four, every cell the same size and evenly spread over the card: stacked dropdowns (label over value,
    // the value shrunk or cut to fit) never grow with their text. `Dest` is a picker: it shows the target's name (the
    // rack's text) and a tap opens the target menu. `Map` lights up and blinks while it waits for the next control
    // the user touches, which becomes the target (the rack wires it).
    // Every cell has 0.1 U round it, so the gaps between cells are 0.2 U across and down, and the outer edges are 0.1 U
    // in, flush with the curve window's.
    let cell = |part: Part| part.margins(0.1, 0.1, 0.1, 0.1);
    let dropdown =
        |id: u32, label: &'static str, p: usize| cell(spinner(id, label).p(p).compact().stacked());
    Panel::new(vstack([
        hstack([display(2).draw(editor).margins(0.1, 0.1, 0.1, 0.1)]).h(Size::U(CURVE)),
        hstack([
            cell(
                spinner(DEST, "Dest")
                    .items(&["none"])
                    .picker()
                    .compact()
                    .stacked(),
            ),
            dropdown(4, "Mode", MODE),
            dropdown(5, "Trigger", TRIGGER),
            cell(text_toggle(MAP, "Map").font(FontSize::Pt12)),
        ])
        .h(Size::U(ROW)),
        hstack([
            dropdown(6, "Rate", RATE),
            dropdown(7, "Grid", GRID),
            dropdown(8, "Polarity", POLARITY),
            dropdown(9, "Color", COLOR),
        ])
        .h(Size::U(ROW)),
        hstack([
            knob(10, "Amount").p(AMOUNT),
            knob(11, "Skew").p(SKEW),
            knob(12, "Smooth").p(SMOOTH),
            knob(13, "Phase").p(PHASE),
            knob(14, "Threshold").p(THRESHOLD).show(AUDIO),
        ])
        .h(Size::U(KNOBS)),
    ]))
}

/// The card's height in U: the curve, the two dropdown rows and the knobs, and the card's own header and foot (2 U
/// and a pixel: `ui::rack::content_rect`).
pub const HEIGHT: f32 = CURVE + 2.0 * ROW + KNOBS + 2.1;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::panels::tests::{Rig, U, card};
    use eframe::egui::{Event, PointerButton};

    fn rig() -> Rig {
        let (_, content) = card(HEIGHT);
        Rig::new(m::MSEG, panel(), content)
    }

    /// The curve window's rect without its margins (0.1 U).
    fn display_rect(rig: &Rig) -> Rect {
        rig.rect_of(2).shrink(0.1 * U)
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
    fn a_new_module_has_a_green_triangle_and_a_tap_adds_a_point_on_the_grid() {
        let mut rig = rig();
        let triangle = Curve::lines(&[(0.0, 0.0), (0.5, 1.0), (1.0, 0.0)]);
        assert_eq!(m::curve_of(&rig.module.params), triangle);
        assert_eq!(color_index(&rig.module.params), 0);
        let plot = plot_of(display_rect(&rig), U);
        // Left of the peak and a little off the grid (1/8 columns, 8 rows): x snaps to 0.25, y to 0.5.
        tap(&mut rig, to_screen(plot, 0.27, 0.52));
        let curve = m::curve_of(&rig.module.params);
        assert_eq!(curve.points.len(), 4, "{curve:?}");
        assert!((curve.points[1].0 - 0.25).abs() < 1e-4, "{curve:?}");
        assert!((curve.points[1].1 - 0.5).abs() < 1e-4, "{curve:?}");
        assert_eq!(curve.skews.len(), 3);
    }

    #[test]
    fn a_drag_moves_a_point_and_the_ends_keep_their_x() {
        let mut rig = rig();
        let plot = plot_of(display_rect(&rig), U);
        // The first point (0, 0) dragged up and right: only its y follows (snapped to the grid's rows).
        let from = to_screen(plot, 0.0, 0.0);
        rig.frame(vec![Event::PointerMoved(from)]);
        press(&mut rig, from, true);
        for k in 1..=4 {
            let to = from + vec2(0.1 * plot.width(), -(k as f32) * 0.1 * plot.height());
            rig.frame(vec![Event::PointerMoved(to)]);
        }
        press(
            &mut rig,
            from + vec2(0.1 * plot.width(), -0.4 * plot.height()),
            false,
        );
        let curve = m::curve_of(&rig.module.params);
        assert_eq!(curve.points[0].0, 0.0);
        assert!(
            (curve.points[0].1 - 0.375).abs() < 0.13,
            "{:?}",
            curve.points
        );
        let r = 8.0 * curve.points[0].1;
        assert!((r - r.round()).abs() < 1e-3, "on a row: {r}");
    }

    #[test]
    fn the_skew_knob_bends_the_selected_segment_and_all_with_none_selected() {
        let mut rig = rig();
        let plot = plot_of(display_rect(&rig), U);
        // Select the peak: its segment is the one to its right (1).
        tap(&mut rig, to_screen(plot, 0.5, 1.0));
        rig.frame(vec![]);
        rig.module.params[SKEW] = 0.9;
        rig.frame(vec![]);
        let curve = m::curve_of(&rig.module.params);
        assert_eq!(curve.skews, vec![STRAIGHT, 0.9], "{curve:?}");
        // A tap on the peak again lets go: a turn of the knob now sets every segment. (A pause first: two quick taps
        // are a double tap, which deletes the point.)
        for _ in 0..40 {
            rig.frame(vec![]);
        }
        tap(&mut rig, to_screen(plot, 0.5, 1.0));
        rig.frame(vec![]);
        rig.module.params[SKEW] = 0.2;
        rig.frame(vec![]);
        assert_eq!(m::curve_of(&rig.module.params).skews, vec![0.2, 0.2]);
    }

    #[test]
    fn the_dest_dropdown_asks_the_rack_for_the_target_menu() {
        let mut rig = rig();
        let dest = rig.rect_of(DEST).center();
        tap(&mut rig, dest);
        assert!(rig.edited_settings.contains(&DEST));
    }

    #[test]
    fn the_colour_param_picks_from_the_palette() {
        let colors = crate::theme::theme_by_id(0).colors;
        let mut p = m::defaults();
        assert_eq!(
            palette(color_index(&p), &colors),
            Accent::Envelope.color(&colors)
        );
        p[COLOR] = 1.0;
        assert_eq!(color_index(&p), COLORS - 1);
        assert_ne!(palette(0, &colors), palette(1, &colors));
    }

    #[test]
    fn everything_fits_the_card_and_the_eight_cells_are_one_size_evenly_spread() {
        let rig = rig();
        let content = rig.rect;
        for id in [DEST, 4, 5, MAP, 6, 7, 8, 9, 10, 11, 12, 13] {
            let r = rig.rect_of(id);
            assert!(
                r.bottom() <= content.bottom() + 0.5 && r.right() <= content.right() + 0.5,
                "#{id} {r:?} leaves {content:?}"
            );
        }
        let cells = [DEST, 4, 5, MAP, 6, 7, 8, 9].map(|id| rig.rect_of(id));
        assert!(
            cells
                .iter()
                .all(|r| (r.size() - cells[0].size()).abs().max_elem() < 1.5),
            "{cells:?}"
        );
        // The gaps between neighbours are equal, across and down: each cell keeps 0.1 U round it (the margins), 0.2 U
        // between two.
        for row in cells.chunks(4) {
            let gaps: Vec<f32> = row.windows(2).map(|w| w[1].left() - w[0].right()).collect();
            assert!(gaps.iter().all(|g| (g - gaps[0]).abs() < 1.5), "{row:?}");
        }
        assert!(
            (cells[4].top() - cells[0].bottom() - (cells[1].left() - cells[0].right())).abs() < 1.5
        );
    }

    #[test]
    fn the_trigger_follows_the_mode() {
        let mut rig = rig();
        // A Loop is Sync whatever was set.
        rig.module.params[TRIGGER] = 0.5;
        rig.frame(vec![]);
        assert_eq!(rig.module.params[TRIGGER], 0.0);
        // An Envelope has no Sync: it takes MIDI.
        rig.module.params[MODE] = 1.0;
        rig.frame(vec![]);
        assert_eq!(rig.module.params[TRIGGER], 1.0);
        // A One-Shot keeps Audio.
        rig.module.params[MODE] = 0.5;
        rig.module.params[TRIGGER] = 0.5;
        rig.frame(vec![]);
        assert_eq!(rig.module.params[TRIGGER], 0.5);
    }
}
