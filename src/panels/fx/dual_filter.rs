//! Dual Filter (`honeydew_audio::dual_filter`): two filters in parallel. The card has the Wavetable Osc's layout: a bar
//! of six value fields, a big picture (here the frequency response of both filters and of the whole module), and under
//! it the knobs with CUTOFF big in the middle, the two TYPE dropdowns and the envelope's four knobs at the bottom.
//! Laid out by the owner from preview pictures (`src/ui/snapshot.rs`).

use eframe::egui::{Color32, Id, Mesh, Pos2, Rect, Sense, Shape, Stroke, Ui, pos2};
use honeydew_audio::analysis;
use honeydew_audio::dual_filter as d;

use super::dual_filter_overlay::{self as overlay, Scene};
use super::live_analysis_fast;
use super::wavetable_osc::{Field, field};
use crate::metrics::FontSize;
use crate::panels::build::*;
use crate::panels::{Ink, PanelState};
use crate::ui::UiCtx;

/// The panel's rows in U (as the Wavetable Osc's): the bar of fields, the picture, the knobs.
const ROWS: [f32; 5] = [1.4, 6.8, 2.6, 2.2, 2.2];
const LEVEL_EXTRA: f32 = 0.7;
/// The card's height in U (the rows, the card's header and bottom edge, as the Wavetable Osc's).
pub const HEIGHT: f32 = 15.2 + LEVEL_EXTRA + 2.0 + 0.2;
/// The space over a dropdown, the height of the label above its knob.
const TYPE_LABEL: f32 = 0.8;
/// The big knob's cell, as the Wavetable Osc's WT Pos.
const CUTOFF_CELL: f32 = 3.9;
/// The small Resonance knob over the cut-off.
const DRIFT_CELL: f32 = 2.0;
const CUTOFF_TOP: f32 = 0.4;
const CUTOFF_SIDE: f32 = 0.6;
const CAPTION_FONT: FontSize = FontSize::Pt10;

/// The picture's range: Hz on a log axis, dB up the side.
const HZ_MIN: f32 = 20.0;
const HZ_MAX: f32 = 20_000.0;
// The 0 dB line lies a little under the middle (55 % down), leaving room above it for a resonance peak.
const DB_TOP: f32 = 36.0;
const DB_BOTTOM: f32 = -30.0;
/// The sample rate the picture's formulas assume.
pub(super) const SAMPLE_RATE: f32 = 48_000.0;
/// The picture's plain dark background.
const BACKGROUND: Color32 = Color32::from_rgb(32, 35, 44);
/// What the haze reaches at the bottom edge: hardly lighter than the background.
const HAZE: Color32 = Color32::from_rgb(38, 43, 54);
/// Filter 1's line and the shade between it and the 0 dB line (Serum's blue), and filter 2's in sunflower yellow.
pub(super) const BLUE: Color32 = Color32::from_rgb(46, 120, 160);
const BLUE_SHADE: Color32 = Color32::from_rgba_premultiplied(4, 16, 23, 60);
pub(super) const YELLOW: Color32 = Color32::from_rgb(232, 200, 108);
const YELLOW_SHADE: Color32 = Color32::from_rgba_premultiplied(36, 30, 11, 60);
const POINTS: usize = 900;
/// The module-state flags of the card: which filter the knobs show (0 = filter 1, 1 = filter 2) and whether the cut-off
/// knob shown is filter 2's own (selected, and Link is Independent). Not saved: a song opens on filter 1.
const SELECTED: &str = "dual filter selected";
/// Which envelope stage's Skew knob the Level knob has turned into (0 none, 1 attack, 2 decay, 3 release).
const SKEW_STAGE: &str = "dual filter skew stage";
const OWN_CUTOFF: &str = "dual filter own cutoff";
/// The flags that say what each filter's VAR knob does (an index into [`VAR_NAMES`]), so that it carries the name of its job.
const VAR_KIND: [&str; 2] = ["dual filter var 1", "dual filter var 2"];
/// The VAR knob's caption by type group: Off, LP/HP, BP/Notch, Peak/Tilt, Ladder/Diode/Sallen-Key (slope or morph) and so on.
pub(super) const VAR_NAMES: [&str; 8] = [
    "VAR", "SLOPE", "WIDTH", "BOOST", "MORPH", "SIGN", "VOWEL", "STRETCH",
];
/// The widget id of filter `which`'s VAR knob for caption group `group` (the first group keeps the old ids 9 and 19).
const fn var_id(which: usize, group: usize) -> u32 {
    match (which, group) {
        (0, 0) => 9,
        (_, 0) => 19,
        (0, g) => 39 + g as u32,
        (_, g) => 46 + g as u32,
    }
}
/// The caption group of a type menu index (see [`d::TYPES`]).
pub(super) const fn var_group(menu: usize) -> usize {
    match menu {
        1 | 2 | 7 | 8 => 1,
        3 | 4 => 2,
        5 | 6 => 3,
        9 | 10 => 4,
        11 => 5,
        12 => 6,
        13 => 7,
        _ => 0,
    }
}
/// The `#n` of the knobs that follow the selected filter (cut-off, drive, resonance of filter 1 and of filter 2), of
/// the per-filter type and var controls, as [`PanelState::tints`] colours them.
const SHARED_1: std::ops::RangeInclusive<u32> = 2..=4;
const SHARED_2: std::ops::RangeInclusive<u32> = 30..=32;

/// A signed whole number, `0` without a sign.
pub(super) fn signed(v: f32) -> String {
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
    show: |v| ["Lin", "Ofs", "Ind"][(v.round() as usize).min(2)].to_owned(),
    defaults: &d::DEFAULTS,
};
const BALANCE: Field = Field {
    label: "BAL",
    param: d::P_BAL,
    min: -100.0,
    max: 100.0,
    drag_u: 0.08,
    show: signed,
    defaults: &d::DEFAULTS,
};
const KEY: Field = Field {
    label: "KEY",
    param: d::KEY,
    min: 0.0,
    max: 100.0,
    drag_u: 0.08,
    show: |v| format!("{}", v.round() as i32),
    defaults: &d::DEFAULTS,
};
const ENV: Field = Field {
    label: "ENV",
    param: d::ENV_AMOUNT,
    min: -100.0,
    max: 100.0,
    drag_u: 0.08,
    show: signed,
    defaults: &d::DEFAULTS,
};
const OFFSET: Field = Field {
    label: "OFS",
    param: d::OFFSET,
    min: -48.0,
    max: 48.0,
    drag_u: 0.15,
    show: signed,
    defaults: &d::DEFAULTS,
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

/// The frequency of the picture's curve point `i` (of [`POINTS`]).
pub(super) fn hz_at(i: usize) -> f32 {
    HZ_MIN * (HZ_MAX / HZ_MIN).powf(i as f32 / (POINTS - 1) as f32)
}

/// The picture's x for `hz` and y for `db`, in `rect`.
pub(super) fn at(rect: Rect, hz: f32, db: f32) -> Pos2 {
    let x = (hz / HZ_MIN).ln() / (HZ_MAX / HZ_MIN).ln();
    let y = (DB_TOP - db.clamp(DB_BOTTOM, DB_TOP)) / (DB_TOP - DB_BOTTOM);
    pos2(
        rect.left() + rect.width() * x.clamp(0.0, 1.0),
        rect.top() + rect.height() * y,
    )
}

/// The module's params as the full set (a song saved before the knobs of filter 2 existed has fewer).
fn padded(params: &[f32]) -> [f32; d::PARAMS] {
    std::array::from_fn(|i| params.get(i).copied().unwrap_or(d::DEFAULTS[i]))
}

/// The colour of filter `which`.
pub(super) fn filter_color(which: usize) -> Color32 {
    if which == 0 { BLUE } else { YELLOW }
}

/// The picture: the frequency response of filter 1 (blue) and filter 2 (yellow), and under the whole module's, as a
/// white line over a faint fill, with a marker at each filter's cut-off. A filter that is Off or that the balance
/// leaves out is not drawn. The curves carry the Level and follow the envelope, key and drift as the audio moves the
/// cut-offs now. Tapping near a marker selects that filter: the knobs of the card show it, in its colour.
fn response_picture(
    ui: &mut Ui,
    cx: &UiCtx,
    id: Id,
    rect: Rect,
    module: &mut ModuleInstance,
    state: &mut PanelState,
    _ink: Color32,
) -> Vec<usize> {
    let (m, colors) = (cx.m, &cx.theme.colors);
    // What the picture shows is what sounds: a param a modulator moves is read at its live value.
    let params = padded(&super::wavetable_osc::live_params(ui, module, state));
    let gains = d::balance_gains(params[d::P_BAL]);
    let drawn = [0, 1].map(|which| gains[which] > 0.0 && !d::is_off(&params, which));
    // How far the audio moves the cut-offs now: only asked for (and the picture only repainted) when something moves.
    let moving = params[d::ENV_AMOUNT] != 0.5 || params[d::KEY] > 0.0 || params[d::DRIFT] > 0.0;
    let moves = moving
        .then(|| live_analysis_fast(ui, module.instance_id))
        .flatten()
        .and_then(|slab| analysis::dual_filter(&slab))
        .unwrap_or([0.0; 2]);
    // The selection: a tap picks the marker nearest to it; one that is not drawn cannot be picked.
    let mut selected: usize = state.flags.get(SELECTED).copied().unwrap_or(0).min(1);
    let marker_x = |which: usize| {
        at(
            rect,
            d::cutoff_of(&params, which) * moves[which].exp2(),
            0.0,
        )
        .x
    };
    let response = ui.interact(rect, id, Sense::click());
    if response.clicked()
        && let Some(tap) = response.interact_pointer_pos()
        && let Some(pick) = (0..2).filter(|&which| drawn[which]).min_by(|&a, &b| {
            (marker_x(a) - tap.x)
                .abs()
                .total_cmp(&(marker_x(b) - tap.x).abs())
        })
    {
        selected = pick;
        crate::haptics::fine(ui.ctx());
    }
    // A selected filter that is not drawn hands over to the other one.
    if !drawn[selected] && drawn[1 - selected] {
        selected = 1 - selected;
    }
    state.flags.insert(SELECTED, selected);
    for which in 0..2 {
        let menu = d::type_of(params[if which == 0 { d::TYPE1 } else { d::TYPE2 }]);
        state.flags.insert(VAR_KIND[which], var_group(menu));
    }
    state.flags.insert(
        OWN_CUTOFF,
        usize::from(selected == 1 && d::link_of(params[d::LINK]) == 2),
    );
    let tint = filter_color(selected);
    state.tints = vec![
        (SHARED_1, tint),
        (SHARED_2, tint),
        (9..=9, BLUE),
        (15..=15, BLUE),
        (40..=46, BLUE),
        (19..=20, YELLOW),
        (47..=53, YELLOW),
    ];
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
    let label = colors.text.to_color32().gamma_multiply(0.45);
    // No grid and no 0 dB line: the sharp edge of the shades is the line.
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
    let shown = d::Curves::new(&params, moves, SAMPLE_RATE);
    let curves: Vec<[f32; 3]> = (0..POINTS).map(|i| shown.at(hz_at(i))).collect();
    // Each filter's shade fills what lies between its curve and the 0 dB line, above it as well as below, as Serum's picture does.
    let zero = at(rect, HZ_MIN, 0.0).y;
    for (which, shade) in [(0, BLUE_SHADE), (1, YELLOW_SHADE)] {
        if !drawn[which] {
            continue;
        }
        let mut mesh = Mesh::default();
        for (i, c) in curves.iter().enumerate() {
            let top = at(rect, hz_at(i), c[which]);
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
    // The whole module's line only where it differs from the single filter that is left (dry/wet below full, or both
    // filters in).
    let single = drawn.iter().filter(|&&on| on).count() <= 1 && params[d::DRY_WET] >= 1.0;
    for (which, color, width) in [
        (2, Color32::WHITE.gamma_multiply(0.5), 0.8),
        (0, BLUE, 1.3),
        (1, YELLOW, 1.3),
    ] {
        if (which < 2 && !drawn[which]) || (which == 2 && single) {
            continue;
        }
        let line: Vec<Pos2> = curves
            .iter()
            .enumerate()
            .map(|(i, c)| at(rect, hz_at(i), c[which]))
            .collect();
        painter.add(Shape::line(line, Stroke::new(m.t() * width, color)));
    }
    // The cut-off markers: the selected filter's is longer and wears its number.
    for (which, &shown) in drawn.iter().enumerate() {
        if !shown {
            continue;
        }
        let on = which == selected;
        let x = marker_x(which);
        let length = if on { 0.16 } else { 0.08 };
        painter.line_segment(
            [
                pos2(x, rect.top()),
                pos2(x, rect.top() + rect.height() * length),
            ],
            Stroke::new(m.t() * if on { 2.5 } else { 1.6 }, filter_color(which)),
        );
        if on {
            painter.text(
                pos2(x + m.t() * 3.0, rect.top() + m.t() * 2.0),
                eframe::egui::Align2::LEFT_TOP,
                format!("{}", which + 1),
                m.font_id(FontSize::Pt10),
                filter_color(which),
            );
        }
    }
    // While a knob or field is held, the picture shows what it does.
    let scene = Scene {
        rect,
        params: &params,
        moves,
        selected,
        drawn,
    };
    let stage = overlay::run(ui, cx, state, &scene);
    state.flags.insert(SKEW_STAGE, stage);
    Vec::new()
}

/// A knob of the card: its ring in the channel's colour, its caption in capitals in the muted text colour.
fn caption(id: u32, label: &'static str, param: usize) -> Part {
    knob(id, label)
        .p(param)
        .label_ink(Ink::TextMuted)
        .font(CAPTION_FONT)
}

/// Filter `which`'s VAR knob: one knob per caption group, the one for the type's job shown.
fn var_knob(which: usize, param: usize) -> Part {
    hstack(
        (0..VAR_NAMES.len())
            .map(|g| {
                caption(var_id(which, g), VAR_NAMES[g], param).show(Show::Flag(VAR_KIND[which], g))
            })
            .collect::<Vec<_>>(),
    )
}

/// The dropdown of a filter's type.
fn type_menu(id: u32, label: &'static str, param: usize) -> Part {
    spinner(id, label)
        .p(param)
        .label_ink(Ink::TextMuted)
        .compact()
        .margins(TYPE_LABEL, 0.0, 0.1, 0.0)
}

/// A knob that follows the selected filter: filter 1's (`#id1`, param `p1`) or filter 2's (`#id2`, param `p2`), one of them
/// shown by the card's [`SELECTED`] flag (the cut-off by [`OWN_CUTOFF`]).
fn per_filter(
    label: &'static str,
    flag: &'static str,
    (id1, p1): (u32, usize),
    (id2, p2): (u32, usize),
) -> Part {
    hstack([
        caption(id1, label, p1).show(Show::Flag(flag, 0)),
        caption(id2, label, p2).show(Show::Flag(flag, 1)),
    ])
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
            field_part(10, link_field, d::LINK).w(Size::U(2.9)),
            field_part(11, balance_field, d::P_BAL).w(Size::U(3.0)),
            field_part(12, key_field, d::KEY).w(Size::U(2.8)),
            field_part(13, env_field, d::ENV_AMOUNT).w(Size::U(3.0)),
            field_part(14, offset_field, d::OFFSET),
        ])
        .h(Size::U(ROWS[0])),
        display(1)
            .draw(response_picture)
            .w(Size::Percent(100.0))
            .h(Size::U(ROWS[1]))
            .margins(0.0, 0.1, 0.0, 0.1),
        hstack([
            vstack([
                pair(
                    caption(33, "DRIFT", d::DRIFT),
                    per_filter("DRIVE", SELECTED, (3, d::DRIVE), (31, d::DRIVE2)),
                ),
                hstack([var_knob(0, d::VAR1), type_menu(15, "TYPE 1", d::TYPE1)]),
                pair(
                    caption(21, "ATTACK", d::ATTACK),
                    caption(22, "DECAY", d::DECAY),
                ),
            ])
            .h(Size::U(ROWS[2] + ROWS[3] + ROWS[4] + LEVEL_EXTRA)),
            vstack([
                per_filter("RES", SELECTED, (4, d::RES), (30, d::RES2)).h(Size::U(DRIFT_CELL)),
                per_filter("CUTOFF", OWN_CUTOFF, (2, d::CUTOFF), (32, d::CUTOFF2))
                    .h(Size::U(CUTOFF_CELL - 2.0 * CUTOFF_TOP))
                    .margins(CUTOFF_TOP, CUTOFF_SIDE, CUTOFF_TOP, CUTOFF_SIDE),
                hstack([
                    caption(8, "DRY/WET", d::DRY_WET),
                    // While an envelope knob is held the Level knob is that stage's Skew knob.
                    caption(6, "LEVEL", d::LEVEL).show(Show::Flag(SKEW_STAGE, 0)),
                    caption(60, "SKEW", d::ATTACK_SKEW).show(Show::Flag(SKEW_STAGE, 1)),
                    caption(61, "SKEW", d::DECAY_SKEW).show(Show::Flag(SKEW_STAGE, 2)),
                    caption(62, "SKEW", d::RELEASE_SKEW).show(Show::Flag(SKEW_STAGE, 3)),
                ])
                .h(Size::U(ROWS[4])),
            ])
            .w(Size::U(5.6)),
            vstack([
                pair(caption(5, "FAT", d::FAT), caption(7, "PAN", d::PAN)),
                hstack([type_menu(20, "TYPE 2", d::TYPE2), var_knob(1, d::VAR2)]),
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
