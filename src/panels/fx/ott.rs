//! OTT (`honeydew_audio::ott`), Honeydew's own multiband compressor. The card (laid out by the owner from preview
//! pictures, `src/ui/snapshot.rs`) has the picture of the three bands on top, the band levels under it and one row of
//! the five knobs that shape the sound. Output level and dry/wet mix are the module's common Post Gain and Mix.

use eframe::egui::{Align2, Color32, FontId, Id, Rect, Sense, Stroke, Ui, pos2, vec2};
use honeydew_audio::analysis;
use honeydew_audio::ott as o;

use super::live_analysis_fast;
use crate::metrics::FontSize;
use crate::panels::build::*;
use crate::panels::{Ink, PanelState};
use crate::song::ModuleInstance;
use crate::theme::Tint;
use crate::ui::widgets::gear;
use crate::ui::{Touch, UiCtx, touches};

/// The panel's rows in U: the picture, the band levels, the five knobs.
const ROWS: [f32; 3] = [HEIGHT - 2.0 - 2.4 - 3.1, 2.4, 3.1];
/// The card's height in U: the rows, the card's header and bottom edge.
pub const HEIGHT: f32 = crate::panels::BLOCK;

const UP: Tint = Tint::Green;
const DOWN: Tint = Tint::Orange;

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

/// The picture's drawing area inside `rect` (the dB tracks): [`draw_bands`] and the drag on the lines share it.
fn tracks(m: &crate::metrics::Metrics, rect: Rect) -> Rect {
    let (pad, head, foot) = (m.u(0.3), m.u(0.8), m.u(0.9));
    Rect::from_min_max(
        pos2(rect.left() + pad, rect.top() + head),
        pos2(rect.right() - pad, rect.bottom() - foot),
    )
}

/// The two lines of each band (down, up), dB, as the module's params put them: the Up and Down knobs' lines moved by
/// the band's own offsets.
fn lines_of(params: &[f32]) -> [(f32, f32); 3] {
    let v = |i: usize| params.get(i).copied().unwrap_or(o::DEFAULTS[i]);
    [0, 1, 2].map(|b| o::band_lines(v(o::DOWN), v(o::UP), v(o::DOWN_OFF + b), v(o::UP_OFF + b)))
}

/// The picture from the module's analysis ([`analysis::ott`]); at rest (no stream) the bands stand empty. A drag on a
/// band takes the nearer of its two lines and moves it (the band's offset changes, the knob stays); a double tap
/// puts both of the band's lines back where the knobs have them.
fn picture(
    ui: &mut Ui,
    cx: &UiCtx,
    id: Id,
    rect: Rect,
    module: &mut ModuleInstance,
    _: &mut PanelState,
    ink: Color32,
) -> Vec<usize> {
    let levels = live_analysis_fast(ui, module.instance_id)
        .and_then(|slab| analysis::ott(&slab))
        .unwrap_or([[-90.0; 2]; 3]);
    let mut changed = Vec::new();
    if module.params.len() >= o::PARAMS {
        let m = cx.m;
        let inner = tracks(m, rect);
        let third = inner.width() / 3.0;
        let band_at = |x: f32| (((x - inner.left()) / third).floor().max(0.0) as usize).min(2);
        let y_of = |db: f32| inner.top() + inner.height() * (-db.clamp(-60.0, 0.0) / 60.0);
        let db_of = |y: f32| -60.0 * ((y - inner.top()) / inner.height().max(1.0)).clamp(0.0, 1.0);
        // Any finger works, also while another one holds a keyboard key (egui's pointer follows the first only).
        ui.interact(rect, id, Sense::click_and_drag());
        let grab_id = id.with("grabbed line");
        let params = module.params.clone();
        let knob = |i: usize| params[i];
        for touch in touches(ui, id) {
            match touch {
                Touch::Press(p) => {
                    let b = band_at(p.x);
                    let (down, up) = lines_of(&params)[b];
                    let is_down = (y_of(down) - p.y).abs() <= (y_of(up) - p.y).abs();
                    ui.data_mut(|d| d.insert_temp(grab_id, (b, is_down)));
                    crate::haptics::fine(ui.ctx());
                }
                Touch::Drag(p, _) => {
                    let Some((b, is_down)) = ui.data(|d| d.get_temp::<(usize, bool)>(grab_id))
                    else {
                        continue;
                    };
                    let db = db_of(p.y);
                    let (knob_line, at) = if is_down {
                        (o::down_threshold(knob(o::DOWN)), o::DOWN_OFF + b)
                    } else {
                        (o::up_threshold(knob(o::UP)), o::UP_OFF + b)
                    };
                    let value = o::offset_for(db, knob_line);
                    if module.params[at] != value {
                        // A tick for every whole dB the line crosses.
                        let step = |v: f32| ((v - 0.5) * 2.0 * o::OFFSET_DB).round() as i32;
                        if step(module.params[at]) != step(value) {
                            crate::haptics::fine(ui.ctx());
                        }
                        module.params[at] = value;
                        changed.push(at);
                    }
                }
                Touch::Release { at, double, .. } => {
                    ui.data_mut(|d| d.remove::<(usize, bool)>(grab_id));
                    if double {
                        let b = band_at(at.x);
                        for i in [o::DOWN_OFF + b, o::UP_OFF + b] {
                            if module.params[i] != 0.5 {
                                module.params[i] = 0.5;
                                changed.push(i);
                                crate::haptics::fine(ui.ctx());
                            }
                        }
                    }
                }
            }
        }
    }
    draw_bands(ui, cx, rect, ink, levels, lines_of(&module.params));
    changed
}

/// The picture: three bands side by side. Each has a dark track in dB (0 at the top, −60 at the bottom) with two zones:
/// below the lower line the compression lifts quiet parts (up arrow, green), above the upper line it presses loud
/// ones down (down arrow, orange). The bar in the channel's colour is the level that goes out, a faint tick across it the
/// level that came in; the two lines are where DOWN and UP begin: the knobs move all of them, a drag on a band moves its own. Under each band stands what the module did in dB. The two dividers are the crossovers, with their
/// frequencies. `levels` are per band the level in and out, dB.
pub(crate) fn draw_bands(
    ui: &Ui,
    cx: &UiCtx,
    rect: Rect,
    ink: Color32,
    levels: [[f32; 2]; 3],
    lines: [(f32, f32); 3],
) {
    let m = cx.m;
    let painter = ui.painter();
    let colors = &cx.theme.colors;
    let text = colors.text.to_color32();
    let muted = text.gamma_multiply(0.55);
    painter.rect_filled(rect, m.u(0.3), colors.control_fill.to_color32());
    let (head, foot) = (m.u(0.8), m.u(0.9));
    let inner = tracks(m, rect);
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
        let (down_line, up_line) = lines[b];
        let top_zone = Rect::from_x_y_ranges(col.x_range(), db(0.0)..=db(down_line));
        let low_zone = Rect::from_x_y_ranges(col.x_range(), db(up_line)..=db(-60.0));
        painter.rect_filled(top_zone, m.u(0.1), gear::hue(DOWN).gamma_multiply(0.13));
        painter.rect_filled(low_zone, m.u(0.1), gear::hue(UP).gamma_multiply(0.13));
        for (y, color) in [
            (db(down_line), gear::hue(DOWN)),
            (db(up_line), gear::hue(UP)),
        ] {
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
            gear::hue(DOWN).gamma_multiply(0.85),
        );
        painter.text(
            low_zone.left_bottom() + vec2(m.u(0.2), -m.u(0.15)),
            Align2::LEFT_BOTTOM,
            "UP",
            small_font.clone(),
            gear::hue(UP).gamma_multiply(0.85),
        );
        // What the band did, signed: lifted green, pressed down orange. Nothing to say without a signal.
        if input > -85.0 {
            let change = output - input;
            painter.text(
                pos2(col.center().x, rect.bottom() - foot * 0.5),
                Align2::CENTER_CENTER,
                format!("{change:+.1} dB"),
                name_font.clone(),
                if change > 0.0 {
                    gear::hue(UP)
                } else {
                    gear::hue(DOWN)
                },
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
