//! OTT (`honeydew_audio::ott`), Honeydew's own multiband compressor. The card (laid out by the owner from preview
//! pictures, `src/ui/snapshot.rs`) has the picture of the three bands on top, the band levels under it and one row of
//! the five knobs that shape the sound. Output level and dry/wet mix are the module's common Post Gain and Mix.

use eframe::egui::{Align2, Color32, FontId, Id, Rect, Stroke, Ui, pos2, vec2};
use honeydew_audio::analysis;
use honeydew_audio::ott as o;

use super::live_analysis_fast;
use crate::metrics::FontSize;
use crate::panels::build::*;
use crate::panels::{Ink, PanelState};
use crate::song::ModuleInstance;
use crate::ui::UiCtx;

/// The panel's rows in U: the picture, the band levels, the five knobs.
const ROWS: [f32; 3] = [5.4, 2.2, 2.9];
/// The card's height in U: the rows, the card's header and bottom edge.
pub const HEIGHT: f32 = 5.4 + 2.2 + 2.9 + 2.0;

const UP_COLOR: Color32 = Color32::from_rgb(98, 206, 160);
const DOWN_COLOR: Color32 = Color32::from_rgb(242, 140, 96);

fn knob_cell(id: u32, label: &'static str, param: usize) -> Part {
    knob(id, label)
        .p(param)
        .label_ink(Ink::TextMuted)
        .font(FontSize::Pt10)
        .margins(0.1, 0.1, 0.1, 0.1)
}

pub(in crate::panels) fn panel() -> Panel {
    Panel::new(vstack([
        hstack([display(1).draw(picture).margins(0.1, 0.1, 0.1, 0.1)]).h(Size::U(ROWS[0])),
        hstack([
            knob_cell(2, "LOW", o::LOW),
            knob_cell(3, "MID", o::MID),
            knob_cell(4, "HIGH", o::HIGH),
        ])
        .h(Size::U(ROWS[1])),
        hstack([
            knob_cell(5, "IN", o::IN_GAIN),
            knob_cell(6, "UP", o::UP),
            knob_cell(7, "DEPTH", o::DEPTH).w(Size::U(4.2)),
            knob_cell(8, "DOWN", o::DOWN),
            knob_cell(9, "TIME", o::TIME),
        ])
        .h(Size::U(ROWS[2])),
    ]))
}

/// The picture from the module's analysis ([`analysis::ott`]); at rest (no stream) the bands stand empty.
fn picture(
    ui: &mut Ui,
    cx: &UiCtx,
    _: Id,
    rect: Rect,
    module: &mut ModuleInstance,
    _: &mut PanelState,
    ink: Color32,
) -> Vec<usize> {
    let levels = live_analysis_fast(ui, module.instance_id)
        .and_then(|slab| analysis::ott(&slab))
        .unwrap_or([[-90.0; 2]; 3]);
    let (down, up) = (
        module
            .params
            .get(o::DOWN)
            .copied()
            .unwrap_or(o::DEFAULTS[o::DOWN]),
        module
            .params
            .get(o::UP)
            .copied()
            .unwrap_or(o::DEFAULTS[o::UP]),
    );
    draw_bands(ui, cx, rect, ink, levels, (down, up));
    Vec::new()
}

/// The picture: three bands side by side. Each has a dark track in dB (0 at the top, −60 at the bottom) with two zones:
/// below the lower line the compression lifts quiet parts (up arrow, green), above the upper line it presses loud
/// ones down (down arrow, orange). The bar in the channel's colour is the level that goes out, a faint tick across it the
/// level that came in; the two lines are where DOWN and UP begin and move with those knobs. Under each band stands what the module did in dB. The two dividers are the crossovers, with their
/// frequencies. `levels` are per band the level in and out, dB.
pub(crate) fn draw_bands(
    ui: &Ui,
    cx: &UiCtx,
    rect: Rect,
    ink: Color32,
    levels: [[f32; 2]; 3],
    knobs: (f32, f32),
) {
    let (down_line, up_line) = (o::down_threshold(knobs.0), o::up_threshold(knobs.1));
    let m = cx.m;
    let painter = ui.painter();
    let colors = &cx.theme.colors;
    let text = colors.text.to_color32();
    let muted = text.gamma_multiply(0.55);
    painter.rect_filled(rect, m.u(0.3), colors.control_fill.to_color32());
    let (pad, head, foot) = (m.u(0.3), m.u(0.8), m.u(0.9));
    let inner = Rect::from_min_max(
        pos2(rect.left() + pad, rect.top() + head),
        pos2(rect.right() - pad, rect.bottom() - foot),
    );
    let db = |v: f32| inner.top() + inner.height() * (-v.clamp(-60.0, 0.0) / 60.0);
    let third = inner.width() / 3.0;
    let stroke = |w: f32, c: Color32| Stroke::new(w, c);
    let hair = 1.0 / m.ppp();
    let name_font = FontId::proportional(m.u(0.5));
    let small_font = FontId::proportional(m.u(0.36));
    for (b, name) in ["LOW", "MID", "HIGH"].into_iter().enumerate() {
        let col = Rect::from_min_size(
            pos2(inner.left() + third * b as f32, inner.top()),
            vec2(third, inner.height()),
        )
        .shrink2(vec2(m.u(0.2), 0.0));
        let top_zone = Rect::from_x_y_ranges(col.x_range(), db(0.0)..=db(down_line));
        let low_zone = Rect::from_x_y_ranges(col.x_range(), db(up_line)..=db(-60.0));
        painter.rect_filled(top_zone, m.u(0.1), DOWN_COLOR.gamma_multiply(0.13));
        painter.rect_filled(low_zone, m.u(0.1), UP_COLOR.gamma_multiply(0.13));
        for (y, color) in [(db(down_line), DOWN_COLOR), (db(up_line), UP_COLOR)] {
            painter.line_segment(
                [pos2(col.left(), y), pos2(col.right(), y)],
                stroke(hair, color.gamma_multiply(0.8)),
            );
        }
        // One bar per band: the level that comes out, in the channel's colour; a faint tick across it marks the level
        // that went in. Where the tick sits above the bar's top the band is pressed, below it lifted.
        let [input, output] = levels[b];
        let bar = Rect::from_x_y_ranges(
            (col.center().x - col.width() * 0.2)..=(col.center().x + col.width() * 0.2),
            db(output)..=db(-60.0),
        );
        painter.rect_filled(bar, m.u(0.08), ink.gamma_multiply(0.5));
        if input > -85.0 {
            painter.line_segment(
                [
                    pos2(bar.left() - m.u(0.15), db(input)),
                    pos2(bar.right() + m.u(0.15), db(input)),
                ],
                stroke(m.u(0.05), text.gamma_multiply(0.45)),
            );
        }
        painter.text(
            pos2(col.center().x, rect.top() + head * 0.5),
            Align2::CENTER_CENTER,
            name,
            name_font.clone(),
            muted,
        );
        painter.text(
            top_zone.left_top() + vec2(m.u(0.2), m.u(0.15)),
            Align2::LEFT_TOP,
            "DOWN",
            small_font.clone(),
            DOWN_COLOR.gamma_multiply(0.85),
        );
        painter.text(
            low_zone.left_bottom() + vec2(m.u(0.2), -m.u(0.15)),
            Align2::LEFT_BOTTOM,
            "UP",
            small_font.clone(),
            UP_COLOR.gamma_multiply(0.85),
        );
        // What the band did, signed: lifted green, pressed down orange. Nothing to say without a signal.
        if input > -85.0 {
            let change = output - input;
            painter.text(
                pos2(col.center().x, rect.bottom() - foot * 0.5),
                Align2::CENTER_CENTER,
                format!("{change:+.1} dB"),
                name_font.clone(),
                if change > 0.0 { UP_COLOR } else { DOWN_COLOR },
            );
        }
    }
    for (b, hz) in ["88 Hz", "2.5 kHz"].into_iter().enumerate() {
        let x = inner.left() + third * (b + 1) as f32;
        painter.line_segment(
            [pos2(x, rect.top() + head * 0.55), pos2(x, inner.bottom())],
            stroke(hair, muted.gamma_multiply(0.5)),
        );
        painter.text(
            pos2(x, rect.bottom() - foot * 0.5),
            Align2::CENTER_CENTER,
            hz,
            small_font.clone(),
            muted,
        );
    }
}
