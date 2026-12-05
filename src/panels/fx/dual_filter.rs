//! Dual Filter (`honeydew_audio::dual_filter`): two filters in parallel. The card has the Wavetable Osc's layout: a bar
//! of six value fields, a big picture (here the frequency response of both filters and of the whole module), and under
//! it the knobs with CUTOFF big in the middle, the two TYPE dropdowns and the envelope's four knobs at the bottom.
//! Laid out by the owner from preview pictures (`src/ui/snapshot.rs`).

use eframe::egui::{Color32, Id, Mesh, Pos2, Rect, Shape, Stroke, Ui, pos2};
use honeydew_audio::dual_filter as d;

use super::wavetable_osc::{Field, field};
use crate::metrics::FontSize;
use crate::panels::build::*;
use crate::panels::{Ink, PanelState};
use crate::ui::UiCtx;

/// The panel's rows in U (as the Wavetable Osc's): the bar of fields, the picture, the knobs.
const ROWS: [f32; 5] = [1.4, 6.8, 2.6, 2.2, 2.2];
const LEVEL_EXTRA: f32 = 0.4;
/// The card's height in U (the rows, the card's header and bottom edge, as the Wavetable Osc's).
pub const HEIGHT: f32 = 15.2 + LEVEL_EXTRA + 2.0 + 0.2;
/// The space over a dropdown, the height of the label above its knob.
const TYPE_LABEL: f32 = 0.8;
/// The big knob's cell, as the Wavetable Osc's WT Pos.
const CUTOFF_CELL: f32 = 4.9;
const CUTOFF_TOP: f32 = 0.4;
const CUTOFF_SIDE: f32 = 1.0;
const CAPTION_FONT: FontSize = FontSize::Pt10;

/// The picture's range: Hz on a log axis, dB up the side.
const HZ_MIN: f32 = 20.0;
const HZ_MAX: f32 = 20_000.0;
const DB_TOP: f32 = 24.0;
const DB_BOTTOM: f32 = -36.0;
/// The sample rate the picture's formulas assume.
const SAMPLE_RATE: f32 = 48_000.0;
/// The picture's plain dark background.
const BACKGROUND: Color32 = Color32::from_rgb(32, 35, 44);
/// What the haze reaches at the bottom edge: hardly lighter than the background.
const HAZE: Color32 = Color32::from_rgb(38, 43, 54);
/// Filter 1's line and the shade between it and the 0 dB line (Serum's blue), and filter 2's in sunflower yellow.
const BLUE: Color32 = Color32::from_rgb(46, 120, 160);
const BLUE_SHADE: Color32 = Color32::from_rgba_premultiplied(4, 16, 23, 60);
const YELLOW: Color32 = Color32::from_rgb(232, 200, 108);
const YELLOW_SHADE: Color32 = Color32::from_rgba_premultiplied(36, 30, 11, 60);
const POINTS: usize = 160;

/// A signed whole number, `0` without a sign.
fn signed(v: f32) -> String {
    match v.round() as i32 {
        0 => "0".to_owned(),
        n => format!("{n:+}"),
    }
}

const LINK: Field = Field {
    label: "LNK",
    param: d::LINK,
    min: 0.0,
    max: 2.0,
    drag_u: 0.9,
    show: |v| ["Linked", "Offset", "Indep"][(v.round() as usize).min(2)].to_owned(),
};
const BALANCE: Field = Field {
    label: "BAL",
    param: d::P_BAL,
    min: -100.0,
    max: 100.0,
    drag_u: 0.08,
    show: signed,
};
const KEY: Field = Field {
    label: "KEY",
    param: d::KEY,
    min: 0.0,
    max: 100.0,
    drag_u: 0.08,
    show: |v| format!("{}", v.round() as i32),
};
const ENV: Field = Field {
    label: "ENV",
    param: d::ENV_AMOUNT,
    min: -100.0,
    max: 100.0,
    drag_u: 0.08,
    show: signed,
};
const OFFSET: Field = Field {
    label: "OFS",
    param: d::OFFSET,
    min: -48.0,
    max: 48.0,
    drag_u: 0.15,
    show: signed,
};
const DRIFT: Field = Field {
    label: "DRF",
    param: d::DRIFT,
    min: 0.0,
    max: 100.0,
    drag_u: 0.08,
    show: |v| format!("{}", v.round() as i32),
};

/// A [`Draw`] function for each field (a draw is a plain function: it cannot carry its field).
macro_rules! field_draw {
    ($name:ident, $spec:expr) => {
        fn $name(
            ui: &mut Ui,
            cx: &UiCtx,
            id: Id,
            rect: Rect,
            module: &mut ModuleInstance,
            state: &mut PanelState,
            _: Color32,
        ) -> Vec<usize> {
            field(ui, cx, id, rect, module, state, &$spec)
        }
    };
}
field_draw!(link_field, LINK);
field_draw!(balance_field, BALANCE);
field_draw!(key_field, KEY);
field_draw!(env_field, ENV);
field_draw!(offset_field, OFFSET);
field_draw!(drift_field, DRIFT);

/// The picture's x for `hz` and y for `db`, in `rect`.
fn at(rect: Rect, hz: f32, db: f32) -> Pos2 {
    let x = (hz / HZ_MIN).ln() / (HZ_MAX / HZ_MIN).ln();
    let y = (DB_TOP - db.clamp(DB_BOTTOM, DB_TOP)) / (DB_TOP - DB_BOTTOM);
    pos2(
        rect.left() + rect.width() * x.clamp(0.0, 1.0),
        rect.top() + rect.height() * y,
    )
}

/// The picture: the frequency response of filter 1 (blue) and filter 2 (blue), and under the whole module's, as a
/// white line over a faint fill, with a marker at each filter's cut-off.
fn response_picture(
    ui: &mut Ui,
    cx: &UiCtx,
    _id: Id,
    rect: Rect,
    module: &mut ModuleInstance,
    _state: &mut PanelState,
    _ink: Color32,
) -> Vec<usize> {
    let (m, colors) = (cx.m, &cx.theme.colors);
    let painter = ui.painter().with_clip_rect(rect);
    // A very faint haze rising from the bottom edge.
    let mut haze = Mesh::default();
    for (y, color) in [(rect.top(), BACKGROUND), (rect.bottom(), HAZE)] {
        haze.colored_vertex(pos2(rect.left(), y), color);
        haze.colored_vertex(pos2(rect.right(), y), color);
    }
    haze.add_triangle(0, 1, 2);
    haze.add_triangle(1, 3, 2);
    painter.add(Shape::mesh(haze));
    let faint = colors.text.to_color32().gamma_multiply(0.07);
    let label = colors.text.to_color32().gamma_multiply(0.45);
    // No grid: only the frequency labels and the 0 dB line the shades end at.
    for hz in [100.0, 1000.0, 10_000.0] {
        let x = at(rect, hz, 0.0).x;
        let text = if hz >= 1000.0 {
            format!("{}k", (hz / 1000.0) as i32)
        } else {
            format!("{}", hz as i32)
        };
        painter.text(
            pos2(x + m.t() * 2.0, rect.bottom() - m.t() * 2.0),
            eframe::egui::Align2::LEFT_BOTTOM,
            text,
            m.font_id(FontSize::Pt8),
            label,
        );
    }
    let zero_y = at(rect, HZ_MIN, 0.0).y;
    painter.line_segment(
        [pos2(rect.left(), zero_y), pos2(rect.right(), zero_y)],
        Stroke::new(m.t(), faint),
    );
    let curves: Vec<[f32; 3]> = (0..POINTS)
        .map(|i| {
            let hz = HZ_MIN * (HZ_MAX / HZ_MIN).powf(i as f32 / (POINTS - 1) as f32);
            d::curves_db(&module.params, hz, SAMPLE_RATE)
        })
        .collect();
    let hz_at = |i: usize| HZ_MIN * (HZ_MAX / HZ_MIN).powf(i as f32 / (POINTS - 1) as f32);
    // Each filter's shade fills what lies between its curve and the 0 dB line, as Serum's picture does.
    let zero = at(rect, HZ_MIN, 0.0).y;
    let gains_shade = d::balance_gains(module.params[d::P_BAL]);
    for (which, shade) in [(0, BLUE_SHADE), (1, YELLOW_SHADE)] {
        if gains_shade[which] <= 0.0 {
            continue;
        }
        let mut mesh = Mesh::default();
        for (i, c) in curves.iter().enumerate() {
            let mut top = at(rect, hz_at(i), c[which]);
            // The shade ends at the 0 dB line: where the curve rises above it there is none.
            top.y = top.y.max(zero);
            mesh.colored_vertex(top, shade);
            mesh.colored_vertex(pos2(top.x, zero), shade);
            if i > 0 {
                let k = (i * 2) as u32;
                mesh.add_triangle(k - 2, k - 1, k);
                mesh.add_triangle(k - 1, k + 1, k);
            }
        }
        painter.add(Shape::mesh(mesh));
    }
    // A filter the balance leaves out of the mix is not drawn, and the whole module's line only where it differs from
    // the single filter that is left (dry/wet below full, or both filters in).
    let gains = d::balance_gains(module.params[d::P_BAL]);
    let single = gains.contains(&0.0) && module.params[d::DRY_WET] >= 1.0;
    for (which, color, width) in [
        (2, Color32::WHITE.gamma_multiply(0.5), 0.8),
        (0, BLUE, 1.3),
        (1, YELLOW, 1.3),
    ] {
        if (which < 2 && gains[which] <= 0.0) || (which == 2 && single) {
            continue;
        }
        let line: Vec<Pos2> = curves
            .iter()
            .enumerate()
            .map(|(i, c)| at(rect, hz_at(i), c[which]))
            .collect();
        painter.add(Shape::line(line, Stroke::new(m.t() * width, color)));
    }
    for (which, color) in [(0, BLUE), (1, YELLOW)] {
        if gains[which] <= 0.0 {
            continue;
        }
        let x = at(rect, d::cutoff_of(&module.params, which), 0.0).x;
        painter.line_segment(
            [
                pos2(x, rect.top()),
                pos2(x, rect.top() + rect.height() * 0.08),
            ],
            Stroke::new(m.t() * 2.0, color),
        );
    }
    Vec::new()
}

/// A knob of the card: its ring in the channel's colour, its caption in capitals in the muted text colour.
fn caption(id: u32, label: &'static str, param: usize) -> Part {
    knob(id, label)
        .p(param)
        .label_ink(Ink::TextMuted)
        .font(CAPTION_FONT)
}

/// The dropdown of a filter's type.
fn type_menu(id: u32, label: &'static str, param: usize) -> Part {
    spinner(id, label)
        .p(param)
        .label_ink(Ink::TextMuted)
        .compact()
        .margins(TYPE_LABEL, 0.0, 0.1, 0.0)
}

pub(in crate::panels) fn panel() -> Panel {
    let pair = |a: Part, b: Part| hstack([a, b]);
    let field_part = |id: u32, draw: crate::panels::Draw, param: usize| {
        display(id)
            .draw(draw)
            .p(param)
            .margins(0.05, 0.08, 0.05, 0.08)
    };
    Panel::new(vstack([
        hstack([
            field_part(10, link_field, d::LINK).w(Size::U(3.4)),
            field_part(11, balance_field, d::P_BAL).w(Size::U(2.7)),
            field_part(12, key_field, d::KEY).w(Size::U(2.4)),
            field_part(13, env_field, d::ENV_AMOUNT).w(Size::U(2.7)),
            field_part(14, offset_field, d::OFFSET).w(Size::U(2.5)),
            field_part(16, drift_field, d::DRIFT),
        ])
        .h(Size::U(ROWS[0])),
        display(1)
            .draw(response_picture)
            .w(Size::Percent(100.0))
            .h(Size::U(ROWS[1]))
            .margins(0.0, 0.1, 0.0, 0.1),
        hstack([
            vstack([
                pair(caption(4, "RES", d::RES), caption(3, "DRIVE", d::DRIVE)),
                hstack([
                    caption(9, "VAR", d::VAR1),
                    type_menu(15, "TYPE 1", d::TYPE1),
                ]),
                pair(
                    caption(21, "ATTACK", d::ATTACK),
                    caption(22, "DECAY", d::DECAY),
                ),
            ])
            .h(Size::U(ROWS[2] + ROWS[3] + ROWS[4] + LEVEL_EXTRA)),
            vstack([
                caption(2, "CUTOFF", d::CUTOFF)
                    .h(Size::U(CUTOFF_CELL - 2.0 * CUTOFF_TOP))
                    .margins(CUTOFF_TOP, CUTOFF_SIDE, CUTOFF_TOP, CUTOFF_SIDE),
                hstack([
                    caption(8, "DRY/WET", d::DRY_WET),
                    caption(6, "LEVEL", d::LEVEL),
                ])
                .h(Size::U(ROWS[4])),
            ])
            .w(Size::U(5.6)),
            vstack([
                pair(caption(5, "FAT", d::FAT), caption(7, "PAN", d::PAN)),
                hstack([
                    type_menu(20, "TYPE 2", d::TYPE2),
                    caption(19, "VAR", d::VAR2),
                ]),
                pair(
                    caption(23, "SUSTAIN", d::SUSTAIN),
                    caption(24, "RELEASE", d::RELEASE),
                ),
            ])
            .h(Size::U(ROWS[2] + ROWS[3] + ROWS[4] + LEVEL_EXTRA)),
        ])
        .h(Size::U(ROWS[2] + ROWS[3] + ROWS[4] + LEVEL_EXTRA)),
    ]))
}
