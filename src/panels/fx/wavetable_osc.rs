//! Wavetable Osc (`honeydew_audio::wavetable_osc`), Honeydew's own panel after Serum's oscillator (owner's screenshot,
//! ROADMAP section A): the table's name with Prev/Next on top, the 3D picture of the table at the left with Level and
//! Pan beside it, a row of spinners (Octave, Unison and the two warp modes) and two rows of knobs.
//!
//! The picture ([`stack`]) draws the table's frames one behind the other, seen from above at an angle in a frame:
//! the first frame at the front, the last at the back, the one the WT Pos knob stands on as a bright wave with the
//! area under it filled. The owner's first prototype: its look is to be tuned on the phone.

use eframe::egui::{Color32, Id, Pos2, Rect, Shape, Stroke, Ui, pos2};
use honeydew_audio::wavetable_osc as w;

use crate::panels::build::*;
use crate::ui::UiCtx;

/// The card's height in U.
pub const HEIGHT: f32 = 17.5;
/// Points drawn per frame (the table's own length is 2048; this is plenty for a picture a few hundred pixels wide).
const POINTS: usize = 128;
/// How far the back frame sits from the front one, as a fraction of the picture's width and height.
const SKEW_X: f32 = 0.16;
const SKEW_Y: f32 = 0.42;

/// The picture's pixel positions of point `x` (0…1 across the cycle) with value `s` (−1…1) of the frame at `depth`
/// (0 front, 1 back) inside `rect`.
fn project(rect: Rect, depth: f32, x: f32, s: f32) -> Pos2 {
    let pad = rect.height() * 0.08;
    let width = rect.width() * (1.0 - SKEW_X) - 2.0 * pad;
    let origin = pos2(rect.left() + pad, rect.bottom() - pad - rect.height() * 0.2);
    pos2(
        origin.x + depth * rect.width() * SKEW_X + x * width,
        origin.y - depth * rect.height() * SKEW_Y - s * rect.height() * 0.13,
    )
}

/// The wave of position `pos` between two frames: `outline` of the table's neighbours, mixed.
fn wave(table: &honeydew_audio::wavetable::FrameTable, pos: f32) -> Vec<f32> {
    let at = pos.clamp(0.0, 1.0) * (table.frames() - 1) as f32;
    let first = at.floor() as usize;
    let mix = at - first as f32;
    let a = table.outline(first, POINTS);
    if mix == 0.0 {
        return a;
    }
    let b = table.outline(first + 1, POINTS);
    a.iter().zip(&b).map(|(a, b)| a + (b - a) * mix).collect()
}

/// The picture: the well, the box, every frame's line and the bright current wave.
fn stack(
    ui: &mut Ui,
    cx: &UiCtx,
    _: Id,
    rect: Rect,
    module: &mut ModuleInstance,
    _: &mut PanelState,
    _: Color32,
) -> Vec<usize> {
    let param = |i: usize| module.params.get(i).copied().unwrap_or(0.0);
    let table_index = (param(w::TABLE) * (w::TABLES - 1) as f32).round() as usize;
    let pos = param(w::POSITION);
    let table = w::table(table_index);
    let painter = ui.painter();
    painter.rect_filled(rect, 0.0, cx.theme.colors.control_fill.to_color32());

    // The box the frames stand in: the floor's four corners and the two back posts.
    let frame = Stroke::new(1.0_f32, Color32::from_gray(90));
    let floor = [
        project(rect, 0.0, 0.0, 0.0),
        project(rect, 0.0, 1.0, 0.0),
        project(rect, 1.0, 1.0, 0.0),
        project(rect, 1.0, 0.0, 0.0),
    ];
    painter.add(Shape::closed_line(floor.to_vec(), frame));
    let post = |p: Pos2| [p, pos2(p.x, p.y - rect.height() * 0.26)];
    painter.add(Shape::line_segment(post(floor[2]), frame));
    painter.add(Shape::line_segment(post(floor[3]), frame));

    // The frames, back to front, each fainter the further back.
    let frames = table.frames();
    for f in (0..frames).rev() {
        let depth = f as f32 / (frames - 1) as f32;
        let alpha = (200.0 - 120.0 * depth) as u8;
        let line: Vec<Pos2> = table
            .outline(f, POINTS)
            .iter()
            .enumerate()
            .map(|(i, &s)| project(rect, depth, i as f32 / (POINTS - 1) as f32, s))
            .collect();
        painter.add(Shape::line(
            line,
            Stroke::new(
                1.0_f32,
                Color32::from_rgba_unmultiplied(70, 190, 150, alpha),
            ),
        ));
    }

    // The current wave: bright, with the area down to the floor filled.
    let bright = Color32::from_rgb(255, 235, 60);
    let samples = wave(&table, pos);
    let line: Vec<Pos2> = samples
        .iter()
        .enumerate()
        .map(|(i, &s)| project(rect, pos, i as f32 / (POINTS - 1) as f32, s))
        .collect();
    for pair in line.windows(2) {
        let (a, b) = (pair[0], pair[1]);
        let floor_a = project(rect, pos, 0.0, 0.0).y;
        let quad = vec![a, b, pos2(b.x, floor_a), pos2(a.x, floor_a)];
        painter.add(Shape::convex_polygon(
            quad,
            Color32::from_rgba_unmultiplied(255, 235, 60, 60),
            Stroke::NONE,
        ));
    }
    painter.add(Shape::line(line, Stroke::new(2.0_f32, bright)));
    Vec::new()
}

pub(in crate::panels) fn panel() -> Panel {
    Panel::new(vstack([
        spinner(1, "Table").p(w::TABLE).h(Size::U(1.5)),
        hstack([
            display(2).draw(stack).margins(0.5, 0.25, 0.5, 0.25),
            vstack([knob(3, "Level").p(w::LEVEL), knob(4, "Pan").p(w::PAN)]).w(Size::U(3.0)),
        ])
        .h(Size::U(7.0)),
        hstack([
            spinner(5, "Octave").p(w::OCT),
            spinner(6, "Unison").p(w::UNISON),
            spinner(7, "Warp 1").p(w::WARP1_MODE),
            spinner(8, "Warp 2").p(w::WARP2_MODE),
        ])
        .h(Size::U(1.5)),
        hstack([
            knob(9, "WT Pos").p(w::POSITION),
            knob(10, "Detune").p(w::DETUNE),
            knob(11, "Blend").p(w::BLEND),
            knob(12, "Stereo").p(w::SPREAD),
            knob(13, "Phase").p(w::PHASE),
            knob(14, "Rand").p(w::RAND),
        ])
        .h(Size::U(3.75)),
        hstack([
            knob(15, "Semi").p(w::SEMI),
            knob(16, "Fine").p(w::FINE),
            knob(17, "Warp 1").p(w::WARP1_AMOUNT),
            knob(18, "Warp 2").p(w::WARP2_AMOUNT),
        ])
        .h(Size::U(3.75)),
    ]))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every point of the picture, from the front-left floor corner to the back-right peak, stays inside the display,
    /// whatever its shape: the frames never run out of the box the owner sees.
    #[test]
    fn the_picture_stays_inside_its_display() {
        for (w, h) in [(300.0_f32, 200.0_f32), (160.0, 120.0), (600.0, 300.0)] {
            let rect = Rect::from_min_size(pos2(10.0, 20.0), eframe::egui::vec2(w, h));
            for depth in [0.0_f32, 0.5, 1.0] {
                for x in [0.0_f32, 0.5, 1.0] {
                    for s in [-1.0_f32, 0.0, 1.0] {
                        let p = project(rect, depth, x, s);
                        assert!(rect.contains(p), "{p:?} outside {rect:?}");
                    }
                }
            }
            // The posts at the back stay inside as well.
            let back = project(rect, 1.0, 1.0, 0.0);
            assert!(rect.contains(pos2(back.x, back.y - rect.height() * 0.26)));
        }
    }

    /// The current wave is a mix of its two neighbour frames, and has the points the picture draws.
    #[test]
    fn the_current_wave_has_one_point_per_sample_position() {
        let table = w::table(0);
        assert_eq!(wave(&table, 0.0).len(), POINTS);
        assert_eq!(wave(&table, 0.5).len(), POINTS);
        assert_eq!(wave(&table, 1.0).len(), POINTS);
    }
}
