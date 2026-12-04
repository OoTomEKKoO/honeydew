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

/// The panel's rows in U: Table, the picture with Level and Pan, the four mode boxes, two rows of knobs.
const ROWS: [f32; 5] = [1.5, 6.0, 1.5, 3.0, 3.0];
/// The card's height in U: the rows plus the card's header and bottom edge (`ui::rack::content_rect` takes 2 U and 1 px
/// off a card's UI height; the 0.1 covers the pixel at the smallest scale).
pub const HEIGHT: f32 = 15.0 + 2.0 + 0.1;
/// Points drawn per frame (the table's own length is 2048; this is plenty for a picture a few hundred pixels wide).
const POINTS: usize = 128;
/// The lowest and highest value the picture shows: the tables peak a little over 1 (their frames are normalised by
/// RMS), so the box leaves room and a value is clamped to it.
const RANGE: f32 = 1.25;

/// The picture's box in `rect`: how far the back of the floor sits behind the front, sideways and up, how high the
/// box stands, and the margins, all fractions of the display's width or height.
const SKEW_X: f32 = 0.14;
const SKEW_Y: f32 = 0.26;
const BOX_H: f32 = 0.50;
const PAD_X: f32 = 0.05;
const PAD_Y: f32 = 0.06;

/// The picture's pixel position of point `x` (0…1 across the cycle) with value `s` of the frame at `depth` (0 front,
/// 1 back) inside `rect`. `s` = −[`RANGE`] is the floor of the box, +[`RANGE`] its top, so no frame leaves the box and
/// the whole box (floor, four posts, top) stays inside `rect`.
fn project(rect: Rect, depth: f32, x: f32, s: f32) -> Pos2 {
    let (w, h) = (rect.width(), rect.height());
    let width = w * (1.0 - 2.0 * PAD_X - SKEW_X);
    let floor = rect.bottom() - h * PAD_Y;
    let up = (s.clamp(-RANGE, RANGE) + RANGE) / (2.0 * RANGE) * h * BOX_H;
    pos2(
        rect.left() + w * PAD_X + depth * w * SKEW_X + x * width,
        floor - depth * h * SKEW_Y - up,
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

    // The box the frames stand in: the floor and the top, each a closed quad, and the four posts between them.
    let frame = Stroke::new(1.0_f32, Color32::from_gray(90));
    let corner = |depth: f32, x: f32, s: f32| project(rect, depth, x, s);
    let ring = |s: f32| {
        vec![
            corner(0.0, 0.0, s),
            corner(0.0, 1.0, s),
            corner(1.0, 1.0, s),
            corner(1.0, 0.0, s),
        ]
    };
    painter.add(Shape::closed_line(ring(-RANGE), frame));
    painter.add(Shape::closed_line(ring(RANGE), frame));
    for (depth, x) in [(0.0, 0.0), (0.0, 1.0), (1.0, 1.0), (1.0, 0.0)] {
        painter.add(Shape::line_segment(
            [corner(depth, x, -RANGE), corner(depth, x, RANGE)],
            frame,
        ));
    }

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
        let floor_a = project(rect, pos, 0.0, -RANGE).y;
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
        spinner(1, "Table")
            .p(w::TABLE)
            .compact()
            .h(Size::U(ROWS[0])),
        hstack([
            display(2).draw(stack).margins(0.25, 0.25, 0.25, 0.0),
            vstack([knob(3, "Level").p(w::LEVEL), knob(4, "Pan").p(w::PAN)]).w(Size::U(3.0)),
        ])
        .h(Size::U(ROWS[1])),
        hstack([
            spinner(5, "Octave").p(w::OCT).compact(),
            spinner(6, "Unison").p(w::UNISON).compact(),
            spinner(7, "Warp 1").p(w::WARP1_MODE).compact(),
            spinner(8, "Warp 2").p(w::WARP2_MODE).compact(),
        ])
        .h(Size::U(ROWS[2])),
        hstack([
            knob(9, "WT Pos").p(w::POSITION),
            knob(10, "Detune").p(w::DETUNE),
            knob(11, "Blend").p(w::BLEND),
            knob(12, "Stereo").p(w::SPREAD),
            knob(13, "Phase").p(w::PHASE),
            knob(14, "Rand").p(w::RAND),
        ])
        .h(Size::U(ROWS[3])),
        hstack([
            knob(15, "Semi").p(w::SEMI),
            knob(16, "Fine").p(w::FINE),
            knob(17, "Warp 1").p(w::WARP1_AMOUNT),
            knob(18, "Warp 2").p(w::WARP2_AMOUNT),
        ])
        .h(Size::U(ROWS[4])),
    ]))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::panels::{PanelState, place};
    use eframe::egui::vec2;

    /// Every point of the picture and the whole box stay inside the display, whatever the value and the display's
    /// shape: the frames never run out of the box the owner sees, and no edge of the box is cut off.
    #[test]
    fn the_picture_and_its_box_stay_inside_the_display() {
        for (w, h) in [(300.0_f32, 200.0_f32), (160.0, 120.0), (600.0, 300.0)] {
            let rect = Rect::from_min_size(pos2(10.0, 20.0), vec2(w, h));
            for depth in [0.0_f32, 0.5, 1.0] {
                for x in [0.0_f32, 0.5, 1.0] {
                    for s in [-5.0_f32, -RANGE, 0.0, 1.14, RANGE, 5.0] {
                        let p = project(rect, depth, x, s);
                        assert!(rect.contains(p), "{p:?} outside {rect:?}");
                    }
                }
            }
        }
    }

    /// A value the tables reach (a little over 1) lies strictly between the floor and the top of the box.
    #[test]
    fn a_wave_peak_stays_inside_the_box() {
        let rect = Rect::from_min_size(pos2(0.0, 0.0), vec2(300.0, 200.0));
        for depth in [0.0_f32, 1.0] {
            let floor = project(rect, depth, 0.5, -RANGE).y;
            let top = project(rect, depth, 0.5, RANGE).y;
            for s in [-1.2_f32, 1.2] {
                let y = project(rect, depth, 0.5, s).y;
                assert!(y < floor && y > top, "{y} not in {top}..{floor}");
            }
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

    /// The card's content rect (as `ui::rack::content_rect` gives it) holds every control, and no two controls
    /// overlap (the first build's spinners ran into the knob labels and the last knob row was cut off).
    #[test]
    fn every_control_fits_the_card_and_none_overlap() {
        let u = 32.0;
        let card = Rect::from_min_size(pos2(0.0, 0.0), vec2(16.96 * u, HEIGHT * u));
        let content = crate::ui::rack::content_rect(card, HEIGHT, u);
        let module = ModuleInstance::new(w::WAVETABLE_OSC, 1);
        let panel = panel();
        let placed = place(&panel, &module, &PanelState::default(), content, u);
        assert!(placed.len() >= 18, "{} controls", placed.len());
        for (leaf, rect) in &placed {
            assert!(
                content.expand(0.5).contains_rect(*rect),
                "#{} {rect:?} outside {content:?}",
                leaf.id
            );
        }
        for (i, (a, ra)) in placed.iter().enumerate() {
            for (b, rb) in &placed[i + 1..] {
                let overlap = ra.intersect(*rb);
                assert!(
                    overlap.width() <= 0.5 || overlap.height() <= 0.5,
                    "#{} and #{} overlap: {ra:?} {rb:?}",
                    a.id,
                    b.id
                );
            }
        }
    }
}
