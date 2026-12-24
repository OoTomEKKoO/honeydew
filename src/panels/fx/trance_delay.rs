//! The Trance Delay panel (ID 16), UIHeight 7 U: a big read-out of the note value with a ruler to drag along, the
//! modes, and ring-less knobs for the rest. The first seven params are the original module's; Dry/Wet, the note
//! switch, Note, Feel, Drive, Duck and Skew were appended later, so older songs read on and sound as before.

use eframe::egui::{Align2, Color32, FontId, Id, Rect, Sense, Stroke, Ui, pos2, vec2};

use crate::metrics::FontSize;
use crate::panels::build::*;
use crate::panels::{Ink, PanelState};
use crate::song::ModuleInstance;
use crate::ui::widgets::gear;
use crate::ui::{Touch, UiCtx, touches};

const TIME: usize = 1;
const FEEDBACK: usize = 2;
const FILTER: usize = 4;
const MODE: usize = 5;
const PAN: usize = 6;
const DRY_WET: usize = 7;
const NOTE_ON: usize = 8;
const NOTE: usize = 9;
const FEEL: usize = 10;
const DRIVE: usize = 11;
const DUCK: usize = 12;
const SKEW: usize = 13;
const PARAMS: usize = 14;

/// The ruler's note values, in beats (1/32 … 1/1), and their names.
const NOTES: [(f32, &str); 6] = [
    (0.125, "1/32"),
    (0.25, "1/16"),
    (0.5, "1/8"),
    (1.0, "1/4"),
    (2.0, "1/2"),
    (4.0, "1/1"),
];

fn knob_cell(id: u32, label: &'static str, param: usize) -> Part {
    knob(id, label)
        .p(param)
        .label_ink(Ink::TextMuted)
        .font(FontSize::Pt10)
        .margins(0.1, 0.1, 0.1, 0.1)
}

pub fn panel() -> Panel {
    Panel::new(vstack([
        hstack([
            display(1).draw(readout).margins(0.1, 0.1, 0.1, 0.1),
            vstack([
                list(2, "Stereo · Ping-Pong · Mirror", Bar::Bottom)
                    .p(MODE)
                    .h(Size::Flex(1.0)),
                // The feel belongs to the note ruler: it shows once the ruler has been used.
                list(3, "Straight · Dotted · Triplet", Bar::Bottom)
                    .p(FEEL)
                    .h(Size::Flex(1.0))
                    .show(Show::Item(NOTE_ON, 1)),
            ])
            .w(Size::U(5.6)),
        ])
        .h(Size::U(3.3)),
        hstack([
            knob_cell(4, "FEEDBACK", FEEDBACK),
            knob_cell(5, "FILTER", FILTER),
            knob_cell(6, "DRIVE", DRIVE),
            knob_cell(7, "DUCK", DUCK),
            // Ping-Pong has its Input Pan (the direction of the first echo), Stereo the right lane's time skew.
            knob_cell(8, "INPUT PAN", PAN).show(Show::Item(MODE, 1)),
            knob_cell(9, "SKEW", SKEW).show(Show::Item(MODE, 0)),
            knob_cell(10, "DRY/WET", DRY_WET),
        ]),
    ]))
}

/// The time in beats the module plays: the note with its feel when the ruler has been used, else the Time list.
fn beats(params: &[f32]) -> f32 {
    if params[NOTE_ON] > 0.5 {
        let base = NOTES[((params[NOTE] * 5.0).round() as usize).min(5)].0;
        base * [1.0, 1.5, 2.0 / 3.0][((params[FEEL] * 2.0).round() as usize).min(2)]
    } else {
        [0.25, 0.375, 0.5, 0.75, 1.0][((params[TIME] * 4.0).trunc() as usize).min(4)]
    }
}

/// The big name of a time of `beats` beats and the line under it: 0.75 beats is a dotted 1/8, which reads 3/16.
fn names(beats: f32) -> (String, String) {
    for (base, name) in NOTES {
        for (factor, suffix, feel) in [
            (1.0, "", ""),
            (1.5, "D", " dotted"),
            (2.0 / 3.0, "T", " triplet"),
        ] {
            if (base * factor - beats).abs() < 1e-4 {
                let big = match suffix {
                    "D" => {
                        // A dotted note a/b is 3a/2b: 1/8 dotted = 3/16.
                        let den: u32 = name[2..].parse().unwrap_or(4);
                        format!("3/{}", den * 2)
                    }
                    "T" => format!("{name}T"),
                    _ => name.to_string(),
                };
                return (big, format!("{name}{feel}  ·  {beats:.2} beat"));
            }
        }
    }
    (format!("{beats:.2}"), "beats".to_string())
}

/// The read-out and the ruler: a drag along the ruler picks the note value (it clicks into the six).
fn readout(
    ui: &mut Ui,
    cx: &UiCtx,
    id: Id,
    rect: Rect,
    module: &mut ModuleInstance,
    _: &mut PanelState,
    ink: Color32,
) -> Vec<usize> {
    if module.params.len() < PARAMS {
        return Vec::new();
    }
    let (m, colors) = (cx.m, &cx.theme.colors);
    let mut changed = Vec::new();
    let ruler = Rect::from_min_max(
        pos2(rect.left() + m.u(0.5), rect.bottom() - m.u(1.5)),
        pos2(rect.right() - m.u(0.5), rect.bottom() - m.u(0.4)),
    );
    let x_of = |i: usize| ruler.left() + ruler.width() * (0.04 + 0.92 * i as f32 / 5.0);
    ui.interact(
        ruler.expand2(vec2(0.0, m.u(0.4))),
        id,
        Sense::click_and_drag(),
    );
    // The note the module plays now, as a ruler position (the Time list's items sit on the nearest note).
    let current = {
        let b = beats(&module.params);
        let distance = |i: usize| {
            [1.0, 1.5, 2.0 / 3.0]
                .iter()
                .map(|f| (NOTES[i].0 * f - b).abs())
                .fold(f32::MAX, f32::min)
        };
        (0..6)
            .min_by(|&x, &y| distance(x).total_cmp(&distance(y)))
            .unwrap_or(0)
    };
    for touch in touches(ui, id) {
        let at = match touch {
            Touch::Press(p) | Touch::Drag(p, _) => p,
            Touch::Release { at, tap: true, .. } => at,
            Touch::Release { .. } => continue,
        };
        let i = (0..6)
            .min_by(|&a, &b| (x_of(a) - at.x).abs().total_cmp(&(x_of(b) - at.x).abs()))
            .unwrap_or(0);
        let value = i as f32 / 5.0;
        // The first touch takes the ruler over from the Time list: the note switch goes on with the feel as it is.
        if module.params[NOTE_ON] < 0.5 {
            module.params[NOTE_ON] = 1.0;
            changed.push(NOTE_ON);
            // The Time list's dotted items (3/8, 3/4) become the dotted feel.
            let legacy = beats(&{
                let mut p = module.params.clone();
                p[NOTE_ON] = 0.0;
                p
            });
            let dotted = [0.375, 0.75].iter().any(|d| (d - legacy).abs() < 1e-4);
            module.params[FEEL] = if dotted { 0.5 } else { 0.0 };
            changed.push(FEEL);
        }
        if (module.params[NOTE] - value).abs() > 1e-4 || changed.contains(&NOTE_ON) {
            if (module.params[NOTE] - value).abs() > 1e-4 {
                crate::haptics::fine(ui.ctx());
            }
            module.params[NOTE] = value;
            changed.push(NOTE);
        }
    }
    let current = if module.params[NOTE_ON] > 0.5 {
        ((module.params[NOTE] * 5.0).round() as usize).min(5)
    } else {
        current
    };
    // The big name, and what it is.
    let (big, small) = names(beats(&module.params));
    let text = colors.text.to_color32();
    ui.painter().text(
        pos2(rect.left() + m.u(0.6), rect.top() + m.u(0.2)),
        Align2::LEFT_TOP,
        big,
        FontId::proportional(m.u(1.5)),
        text,
    );
    ui.painter().text(
        pos2(rect.right() - m.u(0.6), rect.top() + m.u(0.95)),
        Align2::RIGHT_CENTER,
        small,
        m.font_id(FontSize::Pt8),
        text.gamma_multiply(0.5),
    );
    // The ruler: a thin line, ticks with the note names, the part up to the handle in the module's colour.
    let y = ruler.top() + m.u(0.3);
    let slot = Rect::from_x_y_ranges(ruler.x_range(), y - m.u(0.09)..=y + m.u(0.09));
    gear::glass(ui.painter(), cx, slot, m.u(0.09));
    for (i, (_, name)) in NOTES.iter().enumerate() {
        let x = x_of(i);
        ui.painter().line_segment(
            [pos2(x, y - m.u(0.42)), pos2(x, y - m.u(0.22))],
            Stroke::new(m.t() * 0.5, text.gamma_multiply(0.4)),
        );
        ui.painter().text(
            pos2(x, y + m.u(0.65)),
            Align2::CENTER_CENTER,
            *name,
            m.font_id(FontSize::Pt8),
            text.gamma_multiply(0.45),
        );
    }
    let hx = x_of(current);
    ui.painter().line_segment(
        [pos2(ruler.left(), y), pos2(hx, y)],
        Stroke::new(m.u(0.16), ink),
    );
    // The metal cap with its mark, as every slider's.
    let cap = Rect::from_center_size(pos2(hx, y), vec2(m.u(0.4), m.u(0.72)));
    gear::cap(ui.painter(), cx, cap);
    let mark = Rect::from_center_size(cap.center(), vec2(m.t() * 0.7, m.u(0.4)));
    ui.painter().rect_filled(mark, 0.0, gear::ink(cx, 0.9));
    changed
}
