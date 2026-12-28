//! Wavetable Osc (`honeydew_audio::wavetable_osc`), Honeydew's own panel after Serum's oscillator (owner's screenshots,
//! ROADMAP section A), top to bottom: a bar of three value fields (Octave, Semi, Fine), the picture of the table, a bar
//! of two fields (Phase, Rand), and a lighter area with the knobs: WT Pos, the Unison dropdown, Detune and Blend, then
//! Pan and Level after a divider, and a row with the Warp amount knob and the Warp dropdown.
//!
//! The value fields ([`field`]) are Serum's: they show the value, a drag up raises it and a drag down lowers it, a
//! double tap sets it back to its default.
//!
//! The picture ([`stack`]) is also the table menu (a tap opens the list, the table's name stands in a band over the
//! waves). It draws every other frame of the table one behind the other, seen from above at an angle in a box, each
//! frame filled dark under its line so that the frames behind show through a little, and only the wave the WT Pos knob
//! stands on in yellow. The engine has a second warp slot (Warp 2, Warp 2 Amount); the card shows only the first.

use eframe::egui::{
    self, Align2, Color32, Id, Mesh, Pos2, Rect, Sense, Shape, Stroke, Ui, pos2, vec2,
};
use honeydew_audio::wavetable_osc as w;

use crate::metrics::FontSize;
use crate::panels::build::*;
use crate::ui::UiCtx;
use crate::ui::widgets::gear;

/// The panel's rows in U: the value fields, the picture, and two rows of knobs.
const ROWS: [f32; 4] = [1.45, HEIGHT - 2.2 - 1.45 - 2.0 * KNOBS, KNOBS, KNOBS];
const KNOBS: f32 = 2.95;
/// The card's height in U: one block, as most modules have (owner, build 4), of which the header and the bottom edge take
/// 2 U and 1 px (`ui::rack::content_rect`).
pub const HEIGHT: f32 = crate::panels::BLOCK;
/// The widths of the value fields in U (every label has three letters, so the width follows the value: Octave `+3`,
/// Semi `+12`, Fine `-100`, Unison one digit); Phase and Rand share what is left of the row.
const FIELD_OCT: f32 = 1.9;
const FIELD_SEMI: f32 = 2.35;
const FIELD_FINE: f32 = 2.6;
const FIELD_UNISON: f32 = 1.75;
/// Points drawn per frame (the table's own length is 2048; this is plenty for a picture a few hundred pixels wide).
const POINTS: usize = 128;
/// A value from this far from zero on counts as an extreme of the wave and is drawn lighter.
const EXTREME: f32 = 0.55;
/// The lowest and highest value the picture shows: the tables peak a little over 1 (their frames are normalised by
/// RMS), so the box leaves room and a value is clamped to it.
const RANGE: f32 = 1.25;

/// The picture is a real 3D box seen by a camera, as in Serum: the box is turned about its vertical axis by `YAW_DEG`
/// (the front edge sinks towards the right, the back frames stack up and to the right) and the camera looks down on it
/// by `PITCH_DEG`. Both angles and the box's proportions were measured on Serum's picture: the front edge's slope and
/// the depth axis's slope give a tilt of about 20 degrees and a turn of about 29.
const YAW_DEG: f32 = 29.0;
const PITCH_DEG: f32 = 20.0;
/// The box's depth and height as multiples of its width.
const DEPTH_RATIO: f32 = 1.38;
const HEIGHT_RATIO: f32 = 0.27;
/// How much smaller the back of the box is than the front (a light perspective): width and height of a wave at depth 1
/// are this fraction of the front's.
const BACK_SCALE: f32 = 0.95;
/// The margins round the picture, fractions of the display's width and height.
const PAD_X: f32 = 0.03;
/// How much of the space inside the margins the box fills across and up (1 is the full fit).
const WIDTH_FILL: f32 = 1.0;
const HEIGHT_FILL: f32 = 1.0;
const PAD_Y: f32 = 0.05;
/// The band at the top of the display that holds the table's name: the picture never reaches into it.
const NAME_BAND: f32 = 0.27;

/// The light of the wave that sounds and of what an overlay shows, in the channel's `color`: almost white, as a line on
/// a hot tube, so that it stands out of the table whatever the channel's colour is.
fn wave_light(color: Color32) -> Color32 {
    gear::mix(color, Color32::WHITE, 0.62)
}

/// A die at `mid`: its edge and four of its eyes in `ink`, the middle one in `eye`.
pub(crate) fn die(painter: &egui::Painter, cx: &UiCtx, mid: Pos2, ink: Color32, eye: Color32) {
    let (m, half) = (cx.m, cx.m.u(0.32));
    let edge = Rect::from_center_size(mid, vec2(2.0 * half, 2.0 * half));
    let line = Stroke::new(m.t() * 1.1, ink);
    painter.rect_stroke(edge, m.u(0.1), line, egui::StrokeKind::Middle);
    for (x, y) in [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
        painter.circle_filled(mid + vec2(x, y) * half * 0.5, m.u(0.055), ink);
    }
    painter.circle_filled(mid, m.u(0.07), eye);
}

/// The table in a small window, as the sounds of the browser are drawn: in bars. Its first wave stands in front, the
/// later ones go back behind it as in the osc's own picture. A sweep that is heard is `at` (0 to 1) of its way.
pub(crate) fn small(
    painter: &egui::Painter,
    cx: &UiCtx,
    rect: Rect,
    table: &honeydew_audio::wavetable::FrameTable,
    color: Color32,
    at: f32,
) {
    const DEEP: usize = 5;
    let both = look() == 3;
    let glass = gear::shade(cx, -0.44);
    let swing = rect.height() * 0.34;
    // As fine as the bars of a sound, and whole on the screen's pixels.
    let px = 1.0 / painter.ctx().pixels_per_point();
    let wide = (cx.m.u(0.032) / px).round().max(1.0) * px;
    let pitch = wide + (cx.m.u(0.032) / px).round().max(1.0) * px;
    // The waves from the back to the front, and among them the lit one, where the sweep is.
    let mut depths: Vec<(f32, bool)> = (0..DEEP)
        .map(|k| (k as f32 / (DEEP - 1) as f32, false))
        .filter(|(d, _)| (d - at).abs() > 0.04)
        .collect();
    depths.push((at, true));
    depths.sort_by(|a, b| b.0.total_cmp(&a.0));
    for (d, near) in depths {
        // The sweep has gone by it: only its outline is left, so that the lit one is seen through it.
        let passed = d < at;
        let s = 1.0 / (1.0 + 0.55 * d * 1.6);
        let half = rect.width() * 0.5 * s;
        let mid = egui::lerp((rect.bottom() - swing * 1.1)..=(rect.top() + swing * s), d);
        let shape = wave(table, d, &[]);
        let left = rect.center().x - half;
        let tip = |x: f32| {
            let t = ((x - left) / (2.0 * half)).clamp(0.0, 1.0) * (POINTS - 1) as f32;
            let (a, b) = (t as usize, (t as usize + 1).min(POINTS - 1));
            let v = egui::lerp(shape[a]..=shape[b], t.fract());
            mid - v.clamp(-RANGE, RANGE) / RANGE * swing * s
        };
        let foot = mid + swing * s;
        let first = ((left + wide) / pitch).ceil() as i32;
        let last = ((left + 2.0 * half - wide) / pitch).floor() as i32;
        let up = gear::mix(glass, color, if near { 1.0 } else { 0.62 - 0.32 * d });
        for i in (first..=last).filter(|_| !passed) {
            let x = i as f32 * pitch;
            let top = tip(x);
            let span = if both {
                egui::Rangef::new(top.min(mid), top.max(mid)).expand(px * 0.5)
            } else {
                egui::Rangef::new(top, foot)
            };
            // What is behind the wave does not show through between its bars.
            let cell = egui::Rangef::new(x - pitch * 0.5, x + pitch * 0.5);
            if !both || near {
                painter.rect_filled(Rect::from_x_y_ranges(cell, span), 0.0, glass);
            }
            let bar = egui::Rangef::new(x - wide * 0.5, x + wide * 0.5);
            let bar = Rect::from_x_y_ranges(bar, span);
            if both {
                painter.rect_filled(bar, wide * 0.5, up);
            } else {
                gear::slab(painter, bar, 0.0, up, gear::mix(glass, color, 0.12));
            }
        }
        if near || passed {
            // Its outline, thin and quiet.
            let ink = match near {
                true => gear::mix(color, wave_light(color), 0.55).gamma_multiply(0.75),
                false => color.gamma_multiply(0.35),
            };
            let count = (2.0 * half / px) as usize;
            let line = (0..=count)
                .map(|i| left + 2.0 * half * i as f32 / count.max(1) as f32)
                .map(|x| pos2(x, tip(x)))
                .collect();
            painter.add(gear::wire(line, cx.m.t() * 0.45, ink));
        }
    }
}

/// A chevron at `mid` pointing left (-1) or right (1).
pub(crate) fn arrow(painter: &egui::Painter, cx: &UiCtx, mid: Pos2, way: f32, ink: Color32) {
    let reach = cx.m.u(0.2);
    let tip = mid + vec2(way * reach * 0.5, 0.0);
    let back = tip - vec2(way * reach, 0.0);
    let line = vec![back - vec2(0.0, reach), tip, back + vec2(0.0, reach)];
    painter.add(Shape::line(line, Stroke::new(cx.m.t() * 1.3, ink)));
}

/// What an overlay in `display` is about, where the table's name stood: the band is free of the curve.
fn title(painter: &egui::Painter, cx: &UiCtx, display: Rect, text: String, ink: Color32) {
    let at = pos2(
        display.center().x,
        display.top() + display.height() * NAME_BAND * 0.5,
    );
    painter.text(
        at,
        Align2::CENTER_CENTER,
        text,
        cx.m.font_id(FontSize::Pt12),
        ink,
    );
}

/// The dark plate an overlay lies on: the display's own glass, closed.
fn veil(cx: &UiCtx, strength: f32) -> Color32 {
    gear::shade(cx, -0.5).gamma_multiply(strength)
}

/// A point of the box in camera space, x to the right and y up, before it is scaled to the display: point `x` (0…1
/// across the cycle) with value `s` of the frame at `depth` (0 front, 1 back).
fn camera(depth: f32, x: f32, s: f32) -> (f32, f32) {
    let (yaw, pitch) = (YAW_DEG.to_radians(), PITCH_DEG.to_radians());
    let persp = 1.0 - (1.0 - BACK_SCALE) * depth;
    let (across, back) = (x - 0.5, depth * DEPTH_RATIO);
    // On the floor: how far right, and how far away from the camera, after the turn.
    let right = (across * yaw.cos() + back * yaw.sin()) * persp;
    let away = -across * yaw.sin() + back * yaw.cos();
    let high = (s.clamp(-RANGE, RANGE) + RANGE) / (2.0 * RANGE) * HEIGHT_RATIO * persp;
    (right, high * pitch.cos() + away * pitch.sin())
}

/// The picture's pixel position of point `x` (0…1 across the cycle) with value `s` of the frame at `depth` (0 front,
/// 1 back) inside `rect`. `s` = −[`RANGE`] is the floor of the box, +[`RANGE`] its top; the whole box (its eight
/// corners) is scaled to fill `rect` less the margins (width and height each), so no frame leaves it.
fn project(rect: Rect, depth: f32, x: f32, s: f32) -> Pos2 {
    let corners = [0.0, 1.0].into_iter().flat_map(|d| {
        [0.0, 1.0]
            .into_iter()
            .flat_map(move |x| [-RANGE, RANGE].into_iter().map(move |s| camera(d, x, s)))
    });
    let (mut lo, mut hi) = ((f32::MAX, f32::MAX), (f32::MIN, f32::MIN));
    for (cx, cy) in corners {
        lo = (lo.0.min(cx), lo.1.min(cy));
        hi = (hi.0.max(cx), hi.1.max(cy));
    }
    let (w, h) = (rect.width(), rect.height());
    let (avail_w, avail_h) = (
        w * (1.0 - 2.0 * PAD_X) * WIDTH_FILL,
        h * (1.0 - 2.0 * PAD_Y) * HEIGHT_FILL,
    );
    // Width and height are fitted on their own, as Serum's picture fills its display's width.
    let (scale_x, scale_y) = (avail_w / (hi.0 - lo.0), avail_h / (hi.1 - lo.1));
    let (px, py) = camera(depth, x, s);
    pos2(
        rect.center().x + (px - (lo.0 + hi.0) / 2.0) * scale_x,
        rect.center().y - (py - (lo.1 + hi.1) / 2.0) * scale_y,
    )
}

/// The module's params as they sound now: each one an MSEG modulates at the value the MSEG has it at this frame
/// ([`crate::panels::modulation_now`], there while the song plays or a free-running envelope moves), the others as they
/// are. Only params with a ring on the card are asked, so an unmodulated card costs nothing.
pub(super) fn live_params(ui: &Ui, module: &ModuleInstance, state: &PanelState) -> Vec<f32> {
    let mut params = module.params.clone();
    for &index in state.rings.keys() {
        if let Some(now) = crate::panels::modulation_now(ui, module.instance_id, index)
            && let Some(slot) = params.get_mut(index)
        {
            *slot = now;
        }
    }
    params
}

/// The points of the table a warp is read through: finer than the picture's, so that a squeezed or repeated wave stays
/// smooth.
const SOURCE_POINTS: usize = 512;

/// Frame `frame` of `table` as the picture's [`POINTS`] values, read as the sound reads it: through both warp slots of
/// `params` (the whole table is warped, every frame, as the owner asked). Without a warp it is the plain outline.
fn outline(
    table: &honeydew_audio::wavetable::FrameTable,
    frame: usize,
    params: &[f32],
) -> Vec<f32> {
    let warped = |index: usize| params.get(index).is_some_and(|&v| v > 0.0);
    if !warped(w::WARP1_MODE) && !warped(w::WARP2_MODE) {
        return table.outline(frame, POINTS);
    }
    let source = table.outline(frame, SOURCE_POINTS);
    (0..POINTS)
        .map(|i| {
            let phase = w::warped_phase(params, (i as f32 / (POINTS - 1) as f32).min(0.999_999));
            // Linear between two source points, wrapping at the end of the cycle.
            let at = phase * SOURCE_POINTS as f32;
            let (low, mix) = (at.floor() as usize % SOURCE_POINTS, at.fract());
            let (a, b) = (source[low], source[(low + 1) % SOURCE_POINTS]);
            a + (b - a) * mix
        })
        .collect()
}

/// The wave of position `pos` between two frames: `outline` of the table's neighbours, mixed.
fn wave(table: &honeydew_audio::wavetable::FrameTable, pos: f32, params: &[f32]) -> Vec<f32> {
    let at = pos.clamp(0.0, 1.0) * (table.frames() - 1) as f32;
    let first = at.floor() as usize;
    let mix = at - first as f32;
    let a = outline(table, first, params);
    if mix == 0.0 {
        return a;
    }
    let b = outline(table, first + 1, params);
    a.iter().zip(&b).map(|(a, b)| a + (b - a) * mix).collect()
}

/// The drafts of the picture and of the preset's window (build 10): 0 is the one in the app.
pub(crate) fn look() -> u8 {
    #[cfg(test)]
    return tests::LOOK.get();
    #[cfg(not(test))]
    0
}

/// A frame's place in a drafted picture: its line across, the height of its middle and how far the wave swings.
struct Lay {
    left: f32,
    right: f32,
    mid: f32,
    swing: f32,
}

/// A wave at `lay`, over a body in `fill` that hides what is behind it.
fn ridge(painter: &egui::Painter, lay: &Lay, wave: &[f32], fill: [Color32; 2], line: Stroke) {
    let step = (lay.right - lay.left) / (wave.len() - 1) as f32;
    let points: Vec<Pos2> = (wave.iter().enumerate())
        .map(|(i, s)| {
            let y = lay.mid - s.clamp(-RANGE, RANGE) / RANGE * lay.swing;
            pos2(lay.left + i as f32 * step, y)
        })
        .collect();
    let floor = lay.mid + lay.swing * 1.15;
    let mut mesh = Mesh::default();
    for (i, p) in points.iter().enumerate() {
        mesh.colored_vertex(*p, fill[0]);
        mesh.colored_vertex(pos2(p.x, floor), fill[1]);
        if i > 0 {
            let k = 2 * i as u32 - 2;
            mesh.add_triangle(k, k + 1, k + 2);
            mesh.add_triangle(k + 1, k + 3, k + 2);
        }
    }
    painter.add(Shape::mesh(mesh));
    painter.add(Shape::line(points, line));
}

/// The drafted pictures of the table in `rect`: 1 ridges seen from the front, 2 a drive into the table with the wave
/// that sounds in front, 3 the table as a relief from above, 4 ridges beside the one wave.
fn drafted(
    painter: &egui::Painter,
    cx: &UiCtx,
    rect: Rect,
    table: &honeydew_audio::wavetable::FrameTable,
    (pos, live): (f32, &[f32]),
    color: Color32,
) {
    let glass = gear::shade(cx, -0.44);
    let bright = wave_light(color);
    let now = wave(table, pos, live);
    let last = (table.frames() - 1) as f32;
    let t = cx.m.t();
    let ridges = |rect: Rect| {
        const ROWS: usize = 13;
        let swing = rect.height() * 0.2;
        let lay = |d: f32| {
            let inset = rect.width() * (0.015 + 0.13 * d);
            Lay {
                left: rect.left() + inset,
                right: rect.right() - inset,
                mid: rect.bottom() - swing * 1.15 - d * (rect.height() - 2.25 * swing),
                swing: swing * (1.0 - 0.35 * d),
            }
        };
        for front in [false, true] {
            for k in (0..ROWS).rev() {
                let d = k as f32 / (ROWS - 1) as f32;
                if (d < pos) != front || (d - pos).abs() < 0.03 {
                    continue;
                }
                let near = 1.0 - (d - pos).abs();
                let ink = gear::mix(glass, color, 0.22 + 0.5 * near * near);
                let shape = wave(table, d, live);
                // Those before the wave that sounds are lines only: they must not hide it.
                let body = if front {
                    [Color32::TRANSPARENT; 2]
                } else {
                    [gear::mix(glass, color, 0.13), glass]
                };
                let line = Stroke::new(t * if front { 0.5 } else { 0.8 }, ink);
                ridge(painter, &lay(d), &shape, body, line);
            }
            if !front {
                let body = [color.gamma_multiply(0.62), color.gamma_multiply(0.06)];
                ridge(painter, &lay(pos), &now, body, Stroke::new(t * 1.7, bright));
            }
        }
    };
    match look() {
        1 => ridges(rect),
        2 => {
            const DEEP: usize = 9;
            let swing = rect.height() * 0.33;
            for k in (0..DEEP).rev() {
                let ahead = k as f32 * 0.11;
                if pos + ahead > 1.0 + 1e-3 {
                    continue;
                }
                let s = 1.0 / (1.0 + 0.24 * k as f32);
                let half = rect.width() * 0.49 * s;
                let lay = Lay {
                    left: rect.center().x - half,
                    right: rect.center().x + half,
                    mid: rect.top()
                        + rect.height() * 0.07
                        + (rect.height() * 0.93 - swing * 1.15) * (1.4 * s - 0.4).max(0.0)
                        + swing * 0.3 * (1.0 - s),
                    swing: swing * s,
                };
                let shape = if k == 0 {
                    now.clone()
                } else {
                    wave(table, pos + ahead, live)
                };
                let (body, line) = if k == 0 {
                    let body = gear::mix(glass, color, 0.5);
                    (
                        [body, gear::mix(glass, color, 0.08)],
                        Stroke::new(t * 1.9, bright),
                    )
                } else {
                    let ink = gear::mix(glass, color, 0.75 * s);
                    (
                        [gear::mix(glass, color, 0.2 * s), glass],
                        Stroke::new(t * 0.9, ink),
                    )
                };
                ridge(painter, &lay, &shape, body, line);
            }
        }
        3 => {
            const DOWN: usize = 24;
            let area = rect.shrink2(vec2(rect.width() * 0.015, rect.height() * 0.05));
            let mut mesh = Mesh::default();
            for k in 0..=DOWN {
                let d = k as f32 / DOWN as f32;
                let y = egui::lerp(area.bottom()..=area.top(), d);
                for (i, s) in wave(table, d, live).iter().enumerate() {
                    let x = egui::lerp(area.x_range(), i as f32 / (POINTS - 1) as f32);
                    let v = ((s / RANGE + 1.0) * 0.5).clamp(0.0, 1.0);
                    mesh.colored_vertex(pos2(x, y), gear::mix(glass, color, 0.04 + 0.7 * v * v));
                    if k > 0 && i > 0 {
                        let (a, w) = ((k * POINTS + i) as u32, POINTS as u32);
                        mesh.add_triangle(a, a - 1, a - w);
                        mesh.add_triangle(a - 1, a - w, a - w - 1);
                    }
                }
            }
            painter.add(Shape::mesh(mesh));
            let y = egui::lerp(area.bottom()..=area.top(), pos * last / last.max(1.0));
            let line = Stroke::new(t * 0.7, bright.gamma_multiply(0.6));
            painter.line_segment([pos2(area.left(), y), pos2(area.right(), y)], line);
            let lay = Lay {
                left: area.left(),
                right: area.right(),
                mid: area.center().y,
                swing: area.height() * 0.46,
            };
            let none = [Color32::TRANSPARENT; 2];
            ridge(
                painter,
                &lay,
                &now,
                none,
                Stroke::new(t * 3.4, glass.gamma_multiply(0.7)),
            );
            ridge(painter, &lay, &now, none, Stroke::new(t * 1.7, bright));
        }
        _ => {
            let cut = rect.left() + rect.width() * 0.56;
            ridges(rect.with_max_x(cut - cx.m.u(0.1)));
            // The bar of housing between the two windows, up through the name's band.
            let whole = rect.with_min_y(rect.top() - rect.height() * NAME_BAND / (1.0 - NAME_BAND));
            let bar = Rect::from_x_y_ranges(cut..=cut + cx.m.u(0.16), whole.y_range());
            gear::metal(painter, cx, bar, (0.1, 0.0));
            let one = Rect::from_min_max(pos2(bar.right() + cx.m.u(0.15), rect.top()), rect.max);
            let lay = Lay {
                left: one.left(),
                right: one.right() - cx.m.u(0.15),
                mid: one.center().y - one.height() * 0.04,
                swing: one.height() * 0.43,
            };
            let zero = Stroke::new(t * 0.5, gear::ink(cx, 0.22));
            painter.line_segment([pos2(lay.left, lay.mid), pos2(lay.right, lay.mid)], zero);
            let body = [color.gamma_multiply(0.45), color.gamma_multiply(0.05)];
            ridge(painter, &lay, &now, body, Stroke::new(t * 1.8, bright));
        }
    }
}

/// The picture: the well, the box, every frame's line and the bright current wave.
fn stack(
    ui: &mut Ui,
    cx: &UiCtx,
    _: Id,
    rect: Rect,
    module: &mut ModuleInstance,
    state: &mut PanelState,
    color: Color32,
) -> Vec<usize> {
    // What the picture shows is what sounds: a param an MSEG modulates is read at its live value.
    let live = live_params(ui, module, state);
    let param = |i: usize| live.get(i).copied().unwrap_or(0.0);
    let item = w::table_item(param(w::TABLE));
    let pos = param(w::POSITION);
    // `Custom` is the table of the file the module took (the GM Synth's way), a built-in table otherwise.
    let custom = item == w::CUSTOM_TABLE;
    let file = module.file.tables[0].as_ref();
    let table = if custom {
        file.and_then(|data| {
            honeydew_audio::gmsynth::custom_table(data.key, || {
                honeydew_audio::wavetable::FrameTable::from_cycles(&data.cycles())
            })
        })
    } else {
        Some(w::table(item))
    };
    let painter = ui.painter();
    // The metal keys that step through the tables stand at the window's sides in the second draft.
    let all = rect;
    let side = cx.m.u(1.35);
    let rect = rect.shrink2(vec2(side, 0.0));
    let (whole, rect) = (rect, screen(cx, rect));
    backdrop(painter, cx, rect, cx.m.u(ROUND), color);
    crate::ui::widgets::gear::sunk_rim(painter, cx, whole, cx.m.u(ROUND));
    // The table's name in the band at the top: a tap on the display opens the sample browser for another.
    let band = rect.height() * NAME_BAND;
    let ink = cx.theme.colors.text.to_color32();
    let font = cx.m.font_id(FontSize::Pt10);
    let name = table_name(module, item);
    // The name stands in the middle, between the arrows (which [`arrows`] draws and takes taps on) and cut short with
    // a dot to fit.
    let room = rect.width() - 2.0 * arrows_width(cx);
    let wide = |text: &str| {
        painter
            .layout_no_wrap(text.to_owned(), font.clone(), ink)
            .size()
            .x
    };
    let mut shown = name.to_owned();
    if wide(&shown) > room {
        let mut chars: Vec<char> = name.chars().collect();
        while chars.len() > 1 && wide(&format!("{}…", chars.iter().collect::<String>())) > room {
            chars.pop();
        }
        shown = format!("{}…", chars.iter().collect::<String>());
    }
    match look() {
        0 => {
            painter.text(
                pos2(rect.center().x, rect.top() + band * 0.5),
                Align2::CENTER_CENTER,
                shown,
                font,
                ink,
            );
        }
        kind => {
            let row = rect.with_max_y(rect.top() + band);
            let row = row.shrink2(vec2(cx.m.u(0.25), 0.0));
            let (left, right) = (Align2::LEFT_CENTER, Align2::RIGHT_CENTER);
            gear::label(painter, cx, row, left, &shown, 10, gear::ink(cx, 1.0));
            if kind != 4 {
                let words = ["", "2D", "2D", "2D"][usize::from(kind)];
                gear::label(painter, cx, row, right, words, 9, gear::ink(cx, 0.6));
            } else {
                let one = format!("WT POS {:.0} %", pos * 100.0);
                gear::label(painter, cx, row, right, &one, 9, gear::ink(cx, 0.6));
            }
            if kind != 2 {
                // The steps right behind the name.
                let wide = painter
                    .layout_no_wrap(shown, cx.m.font_id(FontSize::Pt10), ink)
                    .size()
                    .x;
                for (k, way) in [(0.0, -1.0), (1.0, 1.0)] {
                    let x = row.left() + wide + cx.m.u(0.7 + 0.85 * k);
                    arrow(
                        painter,
                        cx,
                        pos2(x, row.center().y),
                        way,
                        gear::ink(cx, 0.85),
                    );
                }
            }
        }
    }
    {
        let gap = cx.m.u(0.06);
        let keys = |x: f32| {
            let column =
                Rect::from_min_size(pos2(x, all.top()), vec2(side - 2.0 * gap, all.height()));
            let column = column.shrink2(vec2(0.0, gap));
            let half = column.height() * 0.5;
            [
                column.with_max_y(column.top() + half - gap * 0.5),
                column.with_min_y(column.top() + half + gap * 0.5),
            ]
        };
        let [throw, back] = keys(all.left());
        let [_, on] = keys(all.right() - side + 2.0 * gap);
        gear::seated(painter, cx, throw, false);
        die(painter, cx, throw.center(), gear::engraved(cx, 0.9), color);
        for (key, way) in [(back, -1.0), (on, 1.0)] {
            gear::seated(painter, cx, key, false);
            arrow(painter, cx, key.center(), way, gear::engraved(cx, 0.9));
        }
    }
    // The picture stands in what is left under the band.
    let display = rect;
    let rect = Rect::from_min_max(pos2(rect.left(), rect.top() + band), rect.max);
    // `Custom` without a file (or one that does not build) has nothing to draw.
    let Some(table) = table else {
        return Vec::new();
    };

    // The 2D/3D toggle ([`arrows`] draws it and takes its taps, on top of the table menu's): flat shows only the
    // current wave, in yellow.
    let flat = ui
        .data(|d| d.get_temp::<bool>(flat_id(module.instance_id)))
        .unwrap_or(false);
    let painter = ui.painter();
    if look() > 0 {
        drafted(painter, cx, rect, &table, (pos, &live), color);
    } else if flat {
        let bright = wave_light(color);
        let samples = wave(&table, pos, &live);
        let (mid, half) = (rect.center().y, rect.height() * 0.5 / RANGE * 0.92);
        let line: Vec<Pos2> = samples
            .iter()
            .enumerate()
            .map(|(i, &s)| {
                let x = rect.left() + rect.width() * i as f32 / (POINTS - 1) as f32;
                pos2(x, mid - s.clamp(-RANGE, RANGE) * half)
            })
            .collect();
        painter.line_segment(
            [pos2(rect.left(), mid), pos2(rect.right(), mid)],
            Stroke::new(1.0_f32, gear::ink(cx, 0.22)),
        );
        painter.add(Shape::line(
            line.clone(),
            Stroke::new(4.0_f32, color.gamma_multiply(0.3)),
        ));
        painter.add(Shape::line(line, Stroke::new(1.6_f32, bright)));
    } else {
        // The box the frames stand in: the floor and the top, each a closed quad, and the four posts between them.
        let frame = Stroke::new(1.0_f32, gear::ink(cx, 0.22));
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

        // The frames, back to front (every other one, and the last): a dark fill under each line, so that the frames behind
        // show through a little, then the line itself, fainter the further back.
        let frames = table.frames();
        // The middle line (the value 0) under point `x` of the frame at `depth`: Serum fills a wave only down to it, not to
        // the floor of the box, and the line runs on a slant like the floor.
        let middle_y = |depth: f32, x: f32| project(rect, depth, x, 0.0).y;
        // A light petrol, one flat tint from the line to the middle line (no gradient, as Serum's): the frames behind show
        // through, and the layers read as one body.
        let fill = color.gamma_multiply(0.2);
        // Serum draws fewer, stronger waves: every other frame, and the last, so the layers read as a landscape.
        for f in (0..frames).rev().filter(|f| f % 2 == 0 || *f == frames - 1) {
            let depth = f as f32 / (frames - 1) as f32;
            let samples = outline(&table, f, &live);
            let at = |i: usize, s: f32| project(rect, depth, i as f32 / (POINTS - 1) as f32, s);
            let line: Vec<Pos2> = samples.iter().enumerate().map(|(i, &s)| at(i, s)).collect();
            // One mesh per frame: the strip between the line and the floor.
            let mut mesh = Mesh::default();
            for (i, p) in line.iter().enumerate() {
                mesh.colored_vertex(*p, fill);
                let bottom = middle_y(depth, i as f32 / (POINTS - 1) as f32);
                mesh.colored_vertex(pos2(p.x, bottom), fill);
            }
            for i in 0..line.len() as u32 - 1 {
                let k = 2 * i;
                mesh.add_triangle(k, k + 1, k + 2);
                mesh.add_triangle(k + 1, k + 3, k + 2);
            }
            painter.add(Shape::mesh(mesh));
            // A calm, dim teal for the body of the wave, and a lighter one only where it reaches its extremes (Serum's
            // ridges), so the picture reads as a landscape and not as a bundle of bright lines.
            let alpha = (150.0 - 60.0 * depth) as u8;
            painter.add(Shape::line(
                line,
                Stroke::new(1.3_f32, color.gamma_multiply(f32::from(alpha) / 255.0)),
            ));
            let light = gear::mix(color, Color32::WHITE, 0.3).gamma_multiply(0.63 - 0.27 * depth);
            // A soft glow only on the upper peaks (not in the troughs), like light breaking on the ridges of the waves.
            let glow = color.gamma_multiply(0.12 - 0.05 * depth);
            let mut peak: Vec<Pos2> = Vec::new();
            for (i, &s) in samples.iter().enumerate() {
                if s >= EXTREME {
                    peak.push(at(i, s));
                } else if !peak.is_empty() {
                    if peak.len() > 1 {
                        painter.add(Shape::line(peak.clone(), Stroke::new(4.0_f32, glow)));
                    }
                    peak.clear();
                }
            }
            if peak.len() > 1 {
                painter.add(Shape::line(peak, Stroke::new(4.0_f32, glow)));
            }
            let mut run: Vec<Pos2> = Vec::new();
            for (i, &s) in samples.iter().enumerate() {
                if s.abs() >= EXTREME {
                    run.push(at(i, s));
                } else if !run.is_empty() {
                    if run.len() > 1 {
                        painter.add(Shape::line(
                            std::mem::take(&mut run),
                            Stroke::new(1.0_f32, light),
                        ));
                    }
                    run.clear();
                }
            }
            if run.len() > 1 {
                painter.add(Shape::line(run, Stroke::new(1.0_f32, light)));
            }
        }

        // The current wave: bright, with a faint yellow area under it down to the floor, as Serum's.
        let bright = wave_light(color);
        let samples = wave(&table, pos, &live);
        let line: Vec<Pos2> = samples
            .iter()
            .enumerate()
            .map(|(i, &s)| project(rect, pos, i as f32 / (POINTS - 1) as f32, s))
            .collect();
        let mut mesh = Mesh::default();
        let tint = wave_light(color).gamma_multiply(0.2);
        for (i, p) in line.iter().enumerate() {
            mesh.colored_vertex(*p, tint);
            mesh.colored_vertex(
                pos2(p.x, middle_y(pos, i as f32 / (POINTS - 1) as f32)),
                tint,
            );
        }
        for i in 0..line.len() as u32 - 1 {
            let k = 2 * i;
            mesh.add_triangle(k, k + 1, k + 2);
            mesh.add_triangle(k + 1, k + 3, k + 2);
        }
        painter.add(Shape::mesh(mesh));
        // A soft glow behind the line, then the line: the current wave is the one bright thing in the picture.
        painter.add(Shape::line(
            line.clone(),
            Stroke::new(4.0_f32, color.gamma_multiply(0.3)),
        ));
        painter.add(Shape::line(line, Stroke::new(1.6_f32, bright)));
    }

    // While a knob of the envelope or the unison is held, the picture shows what it does; let go, it fades out.
    let now = ui.input(|i| i.time);
    if let Some(held) = state.held_shown {
        state.shown = Some((held, None));
    } else if let Some((held, None)) = state.shown {
        state.shown = Some((held, Some(now)));
    }
    let mut stage = 0;
    if let Some((held, since)) = state.shown {
        let linger = if stage_of(held) > 0 || held == w::SUSTAIN {
            ENVELOPE_LINGER
        } else {
            0.0
        };
        let strength = since.map_or(1.0, |at| {
            1.0 - ((now - at - linger).max(0.0) as f32 / OVERLAY_FADE)
        });
        if strength <= 0.0 {
            state.shown = None;
        } else {
            if strength < 1.0 || since.is_some() {
                ui.ctx().request_repaint();
            }
            if (w::ATTACK..=w::RELEASE).contains(&held)
                || (w::ATTACK_SKEW..=w::RELEASE_SKEW).contains(&held)
            {
                envelope_picture(ui, cx, (display, rect, color), &live, held, strength);
                stage = stage_of(held);
            } else if UNISON_PARAMS.contains(&held) {
                unison_picture(
                    ui,
                    cx,
                    (display, rect, color),
                    (&live, &module.params),
                    held,
                    strength,
                );
            } else if held == w::PHASE || held == w::RAND {
                let samples = wave(&table, pos, &live);
                phase_picture(
                    ui,
                    cx,
                    (display, rect, color),
                    &live,
                    &samples,
                    held,
                    strength,
                );
            }
        }
    }
    state.flags.insert(SKEW_STAGE, stage);
    Vec::new()
}

/// How long an overlay takes to fade out once its knob is let go, in seconds.
const OVERLAY_FADE: f32 = 0.25;
/// How long the envelope's overlay stays whole after its knob is let go, so that a thumb can reach the Skew knob that
/// the Level knob turns into (seconds).
const ENVELOPE_LINGER: f64 = 1.2;
/// Which envelope stage's Skew knob the Level knob has turned into (0 none, 1 attack, 2 decay, 3 release).
const SKEW_STAGE: &str = "wavetable skew stage";

/// The envelope stage a control belongs to (1 attack, 2 decay, 3 release: the knob and its skew), else 0.
fn stage_of(param: usize) -> usize {
    match param {
        w::ATTACK | w::ATTACK_SKEW => 1,
        w::DECAY | w::DECAY_SKEW => 2,
        w::RELEASE | w::RELEASE_SKEW => 3,
        _ => 0,
    }
}

/// The envelope of the level (Attack, Decay, Sustain, Release) drawn over the picture in `rect`: a dim plate, then the
/// curve with a faint area, a short hold (the key held down) before the release, and the knob being held named with
/// its value.
fn envelope_picture(
    ui: &mut Ui,
    cx: &UiCtx,
    (display, rect, color): (Rect, Rect, Color32),
    params: &[f32],
    touched: usize,
    strength: f32,
) {
    let at = |i: usize| params.get(i).copied().unwrap_or(0.0);
    let times = [at(w::ATTACK), at(w::DECAY), at(w::RELEASE)].map(w::envelope_seconds);
    let sustain = at(w::SUSTAIN).clamp(0.0, 1.0);
    // The picture's time axis is squeezed (square roots) so that a 1 ms attack and a 5 s release both show.
    let widths = [
        times[0].sqrt(),
        times[1].sqrt(),
        0.5 * (times[0] + times[1] + times[2]).sqrt(),
        times[2].sqrt(),
    ];
    let total: f32 = widths.iter().sum();
    let plate = rect.shrink2(vec2(rect.width() * 0.04, rect.height() * 0.06));
    let x_at = |t: f32| plate.left() + plate.width() * t / total;
    // The stage letters stand under the baseline, inside the picture.
    let base = rect.bottom() - cx.m.u(0.62);
    let y_at = |level: f32| base - (base - plate.top()) * level;
    let fade = |c: Color32| c.gamma_multiply(strength);
    let painter = ui.painter();
    painter.rect_filled(display, cx.m.u(ROUND), veil(cx, strength));

    // The curve: the attack up, the decay as the glide it is, the held sustain, the release down.
    let mut points = vec![pos2(x_at(0.0), y_at(0.0))];
    let (a_end, d_end, h_end) = (
        widths[0],
        widths[0] + widths[1],
        widths[0] + widths[1] + widths[2],
    );
    // Each stage as its skew bends it (a straight attack and release, the decay's glide, at the middle).
    for k in 1..=24 {
        let t = k as f32 / 24.0;
        let level = w::rise(t, at(w::ATTACK_SKEW));
        points.push(pos2(x_at(a_end * t), y_at(level)));
    }
    for k in 1..=24 {
        let t = k as f32 / 24.0;
        let level = sustain + (1.0 - sustain) * w::fall((-4.6 * t).exp(), at(w::DECAY_SKEW));
        points.push(pos2(x_at(a_end + widths[1] * t), y_at(level)));
    }
    points.push(pos2(x_at(h_end), y_at(sustain)));
    for k in 1..=24 {
        let t = k as f32 / 24.0;
        let level = sustain * w::fall(1.0 - t, at(w::RELEASE_SKEW));
        points.push(pos2(x_at(h_end + widths[3] * t), y_at(level)));
    }
    let mut area = Mesh::default();
    let tint = fade(color.gamma_multiply(0.3));
    for p in &points {
        area.colored_vertex(*p, tint);
        area.colored_vertex(pos2(p.x, y_at(0.0)), tint);
    }
    for i in 0..points.len() as u32 - 1 {
        let k = 2 * i;
        area.add_triangle(k, k + 1, k + 2);
        area.add_triangle(k + 1, k + 3, k + 2);
    }
    painter.add(Shape::mesh(area));
    painter.add(Shape::line(
        points,
        Stroke::new(2.6_f32, fade(wave_light(color))),
    ));

    // The stage lines and the name of each stage; the one being turned is lit.
    let dim = fade(cx.theme.colors.text.to_color32().gamma_multiply(0.45));
    let lit = fade(wave_light(color));
    let stages = [
        ("A", w::ATTACK, 0.0, a_end),
        ("D", w::DECAY, a_end, d_end),
        ("S", w::SUSTAIN, d_end, h_end),
        ("R", w::RELEASE, h_end, total),
    ];
    for (name, param, from, to) in stages {
        let on = param == touched || (stage_of(param) > 0 && stage_of(param) == stage_of(touched));
        painter.line_segment(
            [
                pos2(x_at(from), y_at(0.0)),
                pos2(x_at(from), y_at(0.0) + 4.0),
            ],
            Stroke::new(1.0_f32, dim),
        );
        painter.text(
            pos2(x_at((from + to) / 2.0), base + cx.m.t()),
            Align2::CENTER_TOP,
            name,
            cx.m.font_id(FontSize::Pt10),
            if on { lit } else { dim },
        );
    }
    let skewed = (w::ATTACK_SKEW..=w::RELEASE_SKEW).contains(&touched);
    let name = if skewed {
        ["Attack skew", "Decay skew", "Release skew"][touched - w::ATTACK_SKEW]
    } else {
        ["Attack", "Decay", "Sustain", "Release"][touched - w::ATTACK]
    };
    let value = if skewed {
        format!("{:+.0}", (at(touched) - 0.5) * 200.0)
    } else if touched == w::SUSTAIN {
        format!("{:.0} %", sustain * 100.0)
    } else {
        let ms = w::envelope_seconds(at(touched)) * 1000.0;
        if ms >= 1000.0 {
            format!("{:.2} s", ms / 1000.0)
        } else {
            format!("{ms:.0} ms")
        }
    };
    title(painter, cx, display, format!("{name}  {value}"), lit);
}

/// The params whose held knob shows the unison voices: the voice count, Detune, Blend and Spread.
const UNISON_PARAMS: [usize; 4] = [w::UNISON, w::DETUNE, w::BLEND, w::SPREAD];

/// The unison voices drawn over the picture in `rect`, as Serum shows them: a vertical line for each voice, at its pitch
/// (Detune pulls them apart from the middle) and as tall as its level (Blend raises the outer voices), and under the
/// baseline a strip from L to R with a dot for each voice where Spread puts it in the stereo field. The knob being held
/// is named top left with its value.
fn unison_picture(
    ui: &mut Ui,
    cx: &UiCtx,
    (display, rect, color): (Rect, Rect, Color32),
    (params, knobs): (&[f32], &[f32]),
    held: usize,
    strength: f32,
) {
    let at = |i: usize| params.get(i).copied().unwrap_or(0.0).clamp(0.0, 1.0);
    let knob = |i: usize| knobs.get(i).copied().unwrap_or(0.0).clamp(0.0, 1.0);
    let voices = (at(w::UNISON) * (w::MAX_UNISON - 1) as f32).round() as usize + 1;
    let (detune, blend, spread) = (at(w::DETUNE), at(w::BLEND), at(w::SPREAD));
    let plate = rect.shrink2(vec2(rect.width() * 0.06, rect.height() * 0.1));
    let strip_h = plate.height() * 0.14;
    let base = plate.bottom() - strip_h * 1.6;
    let top = plate.top();
    let lit = gear::mix(color, Color32::WHITE, 0.2).gamma_multiply(strength);
    let dim = cx
        .theme
        .colors
        .text
        .to_color32()
        .gamma_multiply(0.45 * strength);
    let painter = ui.painter();
    painter.rect_filled(display, cx.m.u(ROUND), veil(cx, strength));
    painter.line_segment(
        [pos2(plate.left(), base), pos2(plate.right(), base)],
        Stroke::new(1.0_f32, dim.gamma_multiply(0.6)),
    );
    // The middle (the note's own pitch), faintly.
    let middle = plate.center().x;
    painter.line_segment(
        [pos2(middle, top), pos2(middle, base)],
        Stroke::new(1.0_f32, dim.gamma_multiply(0.25)),
    );
    // The stereo strip under the baseline.
    let strip = base + strip_h * 0.8;
    painter.line_segment(
        [pos2(plate.left(), strip), pos2(plate.right(), strip)],
        Stroke::new(1.0_f32, dim.gamma_multiply(0.5)),
    );
    for (text, x, align) in [
        ("L", plate.left(), Align2::LEFT_CENTER),
        ("R", plate.right(), Align2::RIGHT_CENTER),
    ] {
        painter.text(
            pos2(x, strip + strip_h * 0.5),
            align,
            text,
            cx.m.font_id(FontSize::Pt8),
            dim,
        );
    }
    // Modulated: the voices where the knobs stand are drawn faintly behind the ones that sound now.
    let moved = [w::DETUNE, w::BLEND, w::SPREAD]
        .iter()
        .any(|&i| (at(i) - knob(i)).abs() > 0.005);
    if moved {
        for u in 0..voices {
            let x = w::unison_place(voices, u);
            let weight = w::unison_weight(voices, u, knob(w::BLEND));
            let px = middle + x * knob(w::DETUNE) * plate.width() * 0.46;
            painter.line_segment(
                [pos2(px, base), pos2(px, base - (base - top) * weight)],
                Stroke::new(1.0_f32, dim),
            );
            let pan = (x * knob(w::SPREAD)).clamp(-1.0, 1.0);
            painter.circle_stroke(
                pos2(middle + pan * plate.width() * 0.5, strip),
                3.0,
                Stroke::new(1.0_f32, dim),
            );
        }
    }
    for u in 0..voices {
        // The voice's place from -1 (lowest) to 1 (highest), as the engine spreads them, and its weight (the middle
        // voices are full, the outer ones as loud as Blend says).
        let x = w::unison_place(voices, u);
        let weight = w::unison_weight(voices, u, blend);
        let px = middle + x * detune * plate.width() * 0.46;
        let height = (base - top) * weight;
        painter.line_segment(
            [pos2(px, base), pos2(px, base - height)],
            Stroke::new(cx.m.u(0.05), lit),
        );
        // The voice as a bar that fades towards its foot.
        let bar = Rect::from_min_max(
            pos2(px - cx.m.u(0.16), base - height),
            pos2(px + cx.m.u(0.16), base),
        );
        let ends = [color, color].map(|c| c.gamma_multiply(strength));
        gear::slab(
            painter,
            bar,
            0.0,
            ends[0].gamma_multiply(0.8),
            ends[1].gamma_multiply(0.1),
        );
        let top = bar.with_max_y(bar.top() + cx.m.u(0.07));
        painter.rect_filled(top, 0.0, wave_light(color).gamma_multiply(strength));
        // Where Spread puts the voice in the stereo field.
        let pan = (x * spread).clamp(-1.0, 1.0);
        painter.circle_filled(
            pos2(middle + pan * plate.width() * 0.5, strip),
            3.0,
            lit.gamma_multiply(0.6 + 0.4 * weight),
        );
    }
    let text = match held {
        w::UNISON => format!("Unison  {voices} voices"),
        w::DETUNE => format!("Detune  {:.0} %", detune * 100.0),
        w::BLEND => format!("Blend  {:.0} %", blend * 100.0),
        _ => format!("Spread  {:.0} %", spread * 100.0),
    };
    title(painter, cx, display, text, lit);
}

/// Where a new note starts in the wave, drawn over the picture in `rect` while the Phase or the Rand field is held: the
/// current wave `samples` across the plate, a line where the cycle starts (Phase) and, from it, a band as wide as the
/// random turn Rand allows (a note starts anywhere in it; at 100 % anywhere in the cycle, so the band wraps round).
fn phase_picture(
    ui: &mut Ui,
    cx: &UiCtx,
    (display, rect, color): (Rect, Rect, Color32),
    params: &[f32],
    samples: &[f32],
    held: usize,
    strength: f32,
) {
    let at = |i: usize| params.get(i).copied().unwrap_or(0.0).clamp(0.0, 1.0);
    let (phase, rand) = (at(w::PHASE), at(w::RAND));
    let plate = rect.shrink2(vec2(rect.width() * 0.06, rect.height() * 0.1));
    let lit = gear::mix(color, Color32::WHITE, 0.2).gamma_multiply(strength);
    let dim = cx
        .theme
        .colors
        .text
        .to_color32()
        .gamma_multiply(0.45 * strength);
    let painter = ui.painter();
    painter.rect_filled(display, cx.m.u(ROUND), veil(cx, strength));
    let (top, bottom) = (plate.top(), plate.bottom() - plate.height() * 0.05);
    let (mid, half) = ((top + bottom) * 0.5, (bottom - top) * 0.5);
    let x_of = |phase: f32| plate.left() + plate.width() * phase;
    // The band of the random start: from the phase on, wrapping at the end of the cycle.
    let reach = rand;
    let band =
        |from: f32, to: f32| Rect::from_min_max(pos2(x_of(from), top), pos2(x_of(to), bottom));
    let tint = lit.gamma_multiply(0.22);
    if phase + reach <= 1.0 {
        painter.rect_filled(band(phase, phase + reach), 0.0, tint);
    } else {
        painter.rect_filled(band(phase, 1.0), 0.0, tint);
        painter.rect_filled(band(0.0, phase + reach - 1.0), 0.0, tint);
    }
    painter.line_segment(
        [pos2(plate.left(), mid), pos2(plate.right(), mid)],
        Stroke::new(1.0_f32, dim.gamma_multiply(0.6)),
    );
    if samples.len() > 1 {
        let line: Vec<Pos2> = samples
            .iter()
            .enumerate()
            .map(|(i, s)| {
                pos2(
                    plate.left() + plate.width() * i as f32 / (samples.len() - 1) as f32,
                    mid - s.clamp(-1.0, 1.0) * half,
                )
            })
            .collect();
        painter.add(Shape::line(
            line,
            Stroke::new(cx.m.t() * 1.2, wave_light(color).gamma_multiply(strength)),
        ));
    }
    painter.line_segment(
        [pos2(x_of(phase), top), pos2(x_of(phase), bottom)],
        Stroke::new(cx.m.t() * 1.5, lit),
    );
    painter.circle_filled(pos2(x_of(phase), top), 3.0, lit);
    let text = if held == w::PHASE {
        format!("Phase  {:.0}°", phase * 360.0)
    } else {
        format!("Rand  {:.0} %", rand * 100.0)
    };
    title(painter, cx, display, text, lit);
}

/// One of Serum's value fields: its label, the param, the value's range and step, how far a drag moves it and how it
/// is shown.
pub(in crate::panels) struct Field {
    pub(in crate::panels) label: &'static str,
    pub(in crate::panels) param: usize,
    /// The value shown at param 0 and at param 1.
    pub(in crate::panels) min: f32,
    pub(in crate::panels) max: f32,
    /// How far (in U of dragging) one step of the value is.
    pub(in crate::panels) drag_u: f32,
    pub(in crate::panels) show: fn(f32) -> String,
    /// The module's defaults (normalised), which a double tap puts the value back to.
    pub(in crate::panels) defaults: &'static [f32],
}

/// A signed whole number, `0` without a sign.
fn signed(v: f32) -> String {
    match v.round() as i32 {
        0 => "0".to_owned(),
        n => format!("{n:+}"),
    }
}

const OCTAVE: Field = Field {
    label: "OCT",
    param: w::OCT,
    min: -4.0,
    max: 4.0,
    drag_u: 0.4,
    show: signed,
    defaults: &w::DEFAULTS,
};
const SEMI: Field = Field {
    label: "SEM",
    param: w::SEMI,
    min: -12.0,
    max: 12.0,
    drag_u: 0.3,
    show: signed,
    defaults: &w::DEFAULTS,
};
const FINE: Field = Field {
    label: "FIN",
    param: w::FINE,
    min: -100.0,
    max: 100.0,
    drag_u: 0.05,
    show: signed,
    defaults: &w::DEFAULTS,
};
const UNISON: Field = Field {
    label: "UNI",
    param: w::UNISON,
    min: 1.0,
    max: 8.0,
    drag_u: 0.4,
    show: |v| format!("{}", v.round() as i32),
    defaults: &w::DEFAULTS,
};
const PHASE: Field = Field {
    label: "PHA",
    param: w::PHASE,
    min: 0.0,
    max: 360.0,
    drag_u: 0.04,
    show: |v| format!("{}°", v.round() as i32),
    defaults: &w::DEFAULTS,
};
const RAND: Field = Field {
    label: "RAN",
    param: w::RAND,
    min: 0.0,
    max: 100.0,
    drag_u: 0.08,
    show: |v| format!("{}", v.round() as i32),
    defaults: &w::DEFAULTS,
};
/// The second set of the value fields ([`FIELDS`]): how the keys are played and what fattens the sound.
const PLAY: Field = Field {
    label: "PLAY",
    param: w::PLAY,
    min: 0.0,
    max: (w::PLAY_MODES.len() - 1) as f32,
    drag_u: 0.5,
    show: |v| w::PLAY_MODES[v as usize].to_owned(),
    defaults: &w::DEFAULTS,
};
const GLIDE: Field = percent("GLIDE", w::GLIDE);
const STACK: Field = Field {
    label: "STACK",
    param: w::STACK,
    min: 0.0,
    max: (w::STACKS.len() - 1) as f32,
    drag_u: 0.5,
    show: |v| w::STACKS[v as usize].to_owned(),
    defaults: &w::DEFAULTS,
};
const SUB: Field = percent("SUB", w::SUB);
const DRIFT: Field = percent("DRIFT", w::DRIFT);

const fn percent(label: &'static str, param: usize) -> Field {
    Field {
        label,
        param,
        min: 0.0,
        max: 100.0,
        drag_u: 0.08,
        show: |v| format!("{v:.0}"),
        defaults: &w::DEFAULTS,
    }
}

/// How far (points, down is positive) a finger that is not the pointer's moved over the field `id` this frame, and
/// whether one is down on it. The pointer follows the first finger only, so a field would not turn while that one holds
/// a key; `pointer_on` (the pointer is down on the field) hands the work back to its own drag.
fn other_finger_dy(ui: &Ui, id: Id, pointer_on: bool) -> (Option<f32>, bool) {
    use crate::ui::{Finger, MOUSE, fingers};
    let key = id.with("other finger");
    let mut held: Option<(u64, f32)> = ui.data(|d| d.get_temp(key));
    let mut moved = None;
    for f in fingers(ui, id) {
        match f {
            Finger::Down(finger, at) if finger != MOUSE => held = Some((finger, at.y)),
            Finger::Move(finger, at) => {
                if let Some((own, last)) = held.filter(|h| h.0 == finger) {
                    *moved.get_or_insert(0.0) += at.y - last;
                    held = Some((own, at.y));
                }
            }
            Finger::Up(finger, _) if held.is_some_and(|h| h.0 == finger) => held = None,
            _ => {}
        }
    }
    if pointer_on {
        // The pointer's own finger is the drag's: nothing to add.
        (held, moved) = (None, None);
    }
    ui.data_mut(|d| match held {
        Some(h) => d.insert_temp(key, h),
        None => d.remove::<(u64, f32)>(key),
    });
    (moved, held.is_some())
}

/// A value field in `rect`: a dark box with the label at the left and the value at the right. A drag up raises the
/// value and a drag down lowers it, one step for every [`Field::drag_u`] of dragging; a double tap sets the default.
pub(in crate::panels) fn field(
    ui: &mut Ui,
    cx: &UiCtx,
    id: Id,
    rect: Rect,
    module: &mut ModuleInstance,
    state: &mut PanelState,
    spec: &Field,
) -> Vec<usize> {
    let m = cx.m;
    let span = spec.max - spec.min;
    let value = module.params.get(spec.param).copied().unwrap_or(0.0);
    let shown = (spec.min + value * span).round();
    // An MSEG that moves this field: the value it has now is shown, and the box gets an outline in the MSEG's colour.
    let ring = state.rings.get(&spec.param).copied();
    let live = ring
        .and_then(|_| crate::panels::modulation_now(ui, module.instance_id, spec.param))
        .map(|now| (spec.min + now.clamp(0.0, 1.0) * span).round());
    let response = ui.interact(rect, id, Sense::click_and_drag());
    // A finger besides the pointer's (the first one holds a key) drags the field too ([`other_finger_dy`]).
    let (finger_dy, finger_down) = other_finger_dy(ui, id, response.is_pointer_button_down_on());
    let mut next = shown;
    if response.double_clicked() {
        next = (spec.min + spec.defaults[spec.param] * span).round();
    } else if let Some(dy) = response
        .dragged()
        .then(|| response.drag_delta().y)
        .or(finger_dy)
        .filter(|dy| *dy != 0.0)
    {
        // The drag's remainder (less than a step) is kept between frames.
        let step = m.u(spec.drag_u).max(1.0);
        let mut carry = ui.data(|d| d.get_temp::<f32>(id)).unwrap_or(0.0) - dy;
        let steps = (carry / step).trunc();
        carry -= steps * step;
        ui.data_mut(|d| d.insert_temp(id, carry));
        next = (shown + steps).clamp(spec.min, spec.max);
    } else if response.drag_stopped() {
        ui.data_mut(|d| d.insert_temp(id, 0.0_f32));
    }
    let changed = next != shown;
    // A field held down shows what it does (the Unison field draws the voices).
    if response.is_pointer_button_down_on() || finger_down {
        state.held = Some(spec.param);
    }
    if changed {
        crate::haptics::fine(ui.ctx());
    }
    if changed && let Some(v) = module.params.get_mut(spec.param) {
        *v = ((next - spec.min) / span).clamp(0.0, 1.0);
    }
    let painter = ui.painter();
    gear::glass(painter, cx, rect.shrink(m.t() * 0.5), m.t() * 3.0);
    let pad = m.t() * 4.0;
    painter.text(
        pos2(rect.left() + pad, rect.center().y),
        Align2::LEFT_CENTER,
        spec.label,
        m.font_id(FontSize::Pt10),
        gear::ink(cx, 0.6),
    );
    painter.text(
        pos2(rect.right() - pad, rect.center().y),
        Align2::RIGHT_CENTER,
        (spec.show)(if changed { next } else { live.unwrap_or(next) }),
        m.font_id(FontSize::Pt12),
        gear::ink(cx, 1.0),
    );
    if let Some(ring) = ring {
        painter.rect_stroke(
            rect.shrink(m.t()),
            m.t() * 3.0,
            Stroke::new(m.t(), ring.color),
            egui::StrokeKind::Inside,
        );
    }
    if changed {
        vec![spec.param]
    } else {
        Vec::new()
    }
}

/// The corners of the display and the width of the metal frame it stands in, in U.
const ROUND: f32 = 0.22;

/// The display inside its metal frame, which stands in `rect`.
fn screen(cx: &UiCtx, rect: Rect) -> Rect {
    crate::ui::widgets::gear::sunk_hole(cx, rect)
}

/// The picture's background: the glass every display has, with a breath of the channel's `color` rising from below.
fn backdrop(painter: &egui::Painter, cx: &UiCtx, rect: Rect, round: f32, color: Color32) {
    let (top, bottom) = (gear::shade(cx, -0.5), gear::shade(cx, -0.36));
    gear::slab(painter, rect, round, top, gear::mix(bottom, color, 0.09));
}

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
field_draw!(octave_field, OCTAVE);
field_draw!(semi_field, SEMI);
field_draw!(fine_field, FINE);
field_draw!(unison_field, UNISON);
field_draw!(phase_field, PHASE);
field_draw!(rand_field, RAND);
field_draw!(play_field, PLAY);
field_draw!(glide_field, GLIDE);
field_draw!(stack_field, STACK);
field_draw!(sub_field, SUB);
field_draw!(drift_field, DRIFT);

/// Which set of value fields the row shows: 0 the tuning, 1 the playing.
const FIELDS: &str = "wavetable fields";

fn fields_id(instance: i32) -> Id {
    Id::new(("wavetable fields", instance))
}

/// The key at the row's end that brings the other set of fields: a cap with the name of the set it brings.
fn swap_fields(
    ui: &mut Ui,
    cx: &UiCtx,
    id: Id,
    rect: Rect,
    module: &mut ModuleInstance,
    state: &mut PanelState,
    _: Color32,
) -> Vec<usize> {
    // The key right of the picture, over the one that steps on.
    let (side, gap) = (cx.m.u(1.35), cx.m.u(0.06));
    let rect = Rect::from_min_max(
        pos2(rect.right() - side + 2.0 * gap, rect.top() + gap),
        pos2(rect.right(), rect.center().y - gap * 0.5),
    );
    let key = fields_id(module.instance_id);
    let mut set = ui.data(|d| d.get_temp::<usize>(key)).unwrap_or(0);
    let response = ui.interact(rect, id, Sense::click());
    if response.clicked() {
        set = 1 - set;
        ui.data_mut(|d| d.insert_temp(key, set));
        crate::haptics::fine(ui.ctx());
    }
    state.flags.insert(FIELDS, set);
    let slot = rect;
    gear::seated(ui.painter(), cx, slot, response.is_pointer_button_down_on());
    let word = ["VOICE", "TUNE"][set];
    let ink = gear::engraved(cx, 0.9);
    gear::label(ui.painter(), cx, slot, Align2::CENTER_CENTER, word, 8, ink);
    Vec::new()
}

/// A value field in its place in the row, shown with set `set` of them.
fn slot(id: u32, draw: Draw, param: usize, wide: Option<f32>, set: usize) -> Part {
    let part = display(id).draw(draw).p(param);
    wide.map_or(part.clone(), |u| part.w(Size::U(u)))
        .margins(0.05, 0.08, 0.05, 0.08)
        .show(Show::Flag(FIELDS, set))
}

/// The space over a warp dropdown, in U: the height of the label above its knob, so that the dropdown stands level
/// with the knob.
const WARP_LABEL: f32 = 0.8;
/// The font of the knobs' captions: the value fields' style (OCT, SEM …) with capitals, a step smaller.
const CAPTION_FONT: FontSize = FontSize::Pt10;

/// A knob of the card: its ring and dot in the channel's colour, its caption in the text colour as the value fields'
/// labels are.
fn caption(id: u32, label: &'static str) -> Part {
    knob(id, label)
        .label_ink(crate::panels::Ink::TextMuted)
        .font(CAPTION_FONT)
}

/// The dropdown of a warp's mode.
fn warp_mode(id: u32, mode: usize) -> Part {
    spinner(id, "MODE")
        .p(mode)
        .label_ink(crate::panels::Ink::TextMuted)
        .compact()
        .margins(WARP_LABEL, 0.0, 0.1, 0.0)
}

/// The name the picture shows for the module's table: the file's it took, or the built-in one of `item`.
fn table_name(module: &ModuleInstance, item: usize) -> &str {
    if item == w::CUSTOM_TABLE {
        module.file.tables[0]
            .as_ref()
            .map_or("Tap to load a file", |data| data.name.as_str())
    } else {
        w::table_name(item)
    }
}

/// Where a module's 2D/3D choice is kept (the picture and the toggle over it share it).
fn flat_id(instance: i32) -> Id {
    Id::new(("wavetable flat view", instance))
}

/// The width the arrows and the corner words take at each side of the picture's name band.
fn arrows_width(cx: &UiCtx) -> f32 {
    cx.m.u(1.9)
}

/// What stands over the picture's top band ([`stack`] draws the name): the 2D/3D toggle and, with a table from a file, the
/// arrows to the previous and next sound file of its folder ([`PanelState::table_step`]) and the way back to `Basic Shapes`.
fn arrows(
    ui: &mut Ui,
    cx: &UiCtx,
    id: Id,
    rect: Rect,
    module: &mut ModuleInstance,
    state: &mut PanelState,
    _: Color32,
) -> Vec<usize> {
    if look() > 0 {
        return Vec::new();
    }
    let rect = screen(cx, rect);
    let item = w::table_item(module.params[w::TABLE]);
    let size = cx.m.u(1.3);
    let ink = cx.theme.colors.text.to_color32();
    // Each arrow stands halfway between the name and the corner's word.
    let band = rect.height() * NAME_BAND;
    let name = ui
        .painter()
        .layout_no_wrap(
            table_name(module, item).to_owned(),
            cx.m.font_id(FontSize::Pt10),
            ink,
        )
        .size()
        .x
        .min(rect.width() - 2.0 * arrows_width(cx));
    let (name_left, name_right) = (rect.center().x - name * 0.5, rect.center().x + name * 0.5);
    let left_x = (rect.left() + arrows_width(cx) * 0.5 + name_left) * 0.5;
    let right_x = (rect.right() - arrows_width(cx) * 0.5 + name_right) * 0.5;
    let left = Rect::from_center_size(pos2(left_x, rect.top() + band * 0.5), vec2(size, size));
    let right = Rect::from_center_size(pos2(right_x, rect.top() + band * 0.5), vec2(size, size));
    let mut edited = Vec::new();
    // The 2D/3D toggle in the very corner, no box: grey text naming the view a tap switches to. It lies over the picture,
    // which opens the sample browser, so its taps are the toggle's alone.
    let flat_key = flat_id(module.instance_id);
    let flat = ui.data(|d| d.get_temp::<bool>(flat_key)).unwrap_or(false);
    let corner = Rect::from_min_size(rect.min, vec2(size * 1.8, size * 1.3));
    let toggle = ui.interact(corner, id.with("flat toggle"), Sense::click());
    if toggle.clicked() {
        ui.data_mut(|d| d.insert_temp(flat_key, !flat));
        crate::haptics::fine(ui.ctx());
    }
    let word = |held: bool| Color32::from_gray(if held { 220 } else { 140 });
    let inset = vec2(cx.m.t() * 3.0, cx.m.t() * 2.0);
    let font = cx.m.font_id(FontSize::Pt10);
    ui.painter().text(
        rect.min + inset,
        Align2::LEFT_TOP,
        if flat { "3D" } else { "2D" },
        font.clone(),
        word(toggle.is_pointer_button_down_on()),
    );
    // The other corner: the way back to the standard table, and on that one what a tap on the display does.
    let at = pos2(rect.right() - inset.x, rect.top() + inset.y);
    if item == w::BASIC_TABLE {
        (ui.painter()).text(at, Align2::RIGHT_TOP, "LOAD", font, word(false));
        return edited;
    }
    let corner = Rect::from_min_max(
        pos2(rect.right() - arrows_width(cx), rect.top()),
        pos2(rect.right(), rect.top() + size * 1.3),
    );
    let back = ui.interact(corner, id.with("basic"), Sense::click());
    let ink_of = word(back.is_pointer_button_down_on());
    ui.painter()
        .text(at, Align2::RIGHT_TOP, "BASIC", font, ink_of);
    if back.clicked() {
        module.params[w::TABLE] = w::table_value(w::BASIC_TABLE);
        module.file.tables[0] = None;
        crate::haptics::fine(ui.ctx());
        edited.push(w::TABLE);
        return edited;
    }
    if item != w::CUSTOM_TABLE || module.file.tables[0].is_none() {
        return edited;
    }
    for (area, step, name) in [(left, -1, "previous"), (right, 1, "next")] {
        let response = ui.interact(area, id.with(name), Sense::click());
        let mid = pos2(
            area.center().x,
            rect.top() + rect.height() * NAME_BAND * 0.5,
        );
        let reach = cx.m.t() * 2.5;
        let tip = mid + vec2(step as f32 * reach * 0.6, 0.0);
        let back = mid - vec2(step as f32 * reach * 0.6, 0.0);
        let glow = if response.is_pointer_button_down_on() {
            1.0
        } else {
            0.7
        };
        ui.painter().add(Shape::line(
            vec![back + vec2(0.0, -reach), tip, back + vec2(0.0, reach)],
            Stroke::new(cx.m.t() * 1.2, ink.gamma_multiply(glow)),
        ));
        if !response.clicked() {
            continue;
        }
        crate::haptics::fine(ui.ctx());
        state.table_step = Some(step);
    }
    edited
}

/// The rect of the 3D picture (points), where a library file dragged over the card is dropped as its table. `u` is the
/// card's point per U and `content` its content rect, as [`crate::panels::place`] takes them.
pub fn picture_rect(
    module: &ModuleInstance,
    state: &PanelState,
    content: Rect,
    u: f32,
) -> Option<Rect> {
    let panel = crate::panels::panel_for(w::WAVETABLE_OSC)?;
    let placed = crate::panels::place(panel, module, state, content, u);
    placed.iter().find(|(l, _)| l.id == 1).map(|(_, r)| *r)
}

/// The card: the value fields, the picture, and under it two rows of knobs: what the voices do over the envelope, each warp
/// with its mode beside it, and Pan over Level at the end.
pub(in crate::panels) fn panel() -> Panel {
    Panel::new(vstack([
        layer([
            spinner(1, "Table")
                .p(w::TABLE)
                .draw(stack)
                .picker()
                .w(Size::Percent(100.0))
                .h(Size::Percent(100.0)),
            display(75)
                .draw(swap_fields)
                .w(Size::Percent(100.0))
                .h(Size::Percent(100.0)),
            // Over the picture, so that a tap on an arrow does not open the browser.
            display(30)
                .draw(arrows)
                .w(Size::Percent(100.0))
                .h(Size::Percent(100.0)),
        ])
        .margins(0.0, 0.1, 0.0, 0.1)
        .h(Size::U(ROWS[1])),
        hstack([
            slot(10, octave_field, w::OCT, Some(FIELD_OCT), 0),
            slot(11, semi_field, w::SEMI, Some(FIELD_SEMI), 0),
            slot(12, fine_field, w::FINE, Some(FIELD_FINE), 0),
            slot(16, unison_field, w::UNISON, Some(FIELD_UNISON), 0),
            slot(13, phase_field, w::PHASE, None, 0),
            slot(14, rand_field, w::RAND, None, 0),
            slot(70, play_field, w::PLAY, Some(3.5), 1),
            slot(71, glide_field, w::GLIDE, None, 1),
            slot(72, stack_field, w::STACK, Some(3.3), 1),
            slot(73, sub_field, w::SUB, None, 1),
            slot(74, drift_field, w::DRIFT, None, 1),
        ])
        .h(Size::U(ROWS[0])),
        hstack([
            caption(2, "WT POS").p(w::POSITION),
            caption(4, "DETUNE").p(w::DETUNE),
            caption(5, "BLEND").p(w::BLEND),
            caption(3, "SPREAD").p(w::SPREAD),
            caption(9, "WARP 1").p(w::WARP1_AMOUNT),
            warp_mode(15, w::WARP1_MODE),
            caption(7, "PAN").p(w::PAN),
        ])
        .h(Size::U(ROWS[2])),
        hstack([
            caption(21, "ATTACK").p(w::ATTACK),
            caption(22, "DECAY").p(w::DECAY),
            caption(23, "SUSTAIN").p(w::SUSTAIN),
            caption(24, "RELEASE").p(w::RELEASE),
            caption(19, "WARP 2").p(w::WARP2_AMOUNT),
            warp_mode(20, w::WARP2_MODE),
            // While an envelope knob is held the Level knob is that stage's Skew knob.
            hstack([
                caption(8, "LEVEL")
                    .p(w::LEVEL)
                    .show(Show::Flag(SKEW_STAGE, 0)),
                caption(60, "SKEW")
                    .p(w::ATTACK_SKEW)
                    .show(Show::Flag(SKEW_STAGE, 1)),
                caption(61, "SKEW")
                    .p(w::DECAY_SKEW)
                    .show(Show::Flag(SKEW_STAGE, 2)),
                caption(62, "SKEW")
                    .p(w::RELEASE_SKEW)
                    .show(Show::Flag(SKEW_STAGE, 3)),
            ]),
        ])
        .h(Size::U(ROWS[3])),
    ]))
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    thread_local! {
        /// Which draft of the picture and the preset's window is drawn ([`look`]).
        pub(crate) static LOOK: std::cell::Cell<u8> = const { std::cell::Cell::new(0) };
    }
    use crate::panels::{PanelState, place};
    use eframe::egui::vec2;

    /// The 2D/3D text in the display's top left corner switches the picture on a tap, and the tap is not a tap on the
    /// table menu that the whole display is (the toggle lies over it): no list opens, the table stays.
    #[test]
    fn a_tap_on_the_corner_toggles_2d_and_does_not_open_the_browser() {
        use crate::panels::tests::{Rig, card};
        let (_, content) = card(HEIGHT);
        let mut rig = Rig::new(w::WAVETABLE_OSC, panel(), content);
        let u = 32.0;
        let display = picture_rect(&rig.module, &rig.state, content, u).expect("the picture");
        let key = flat_id(rig.module.instance_id);
        let flat = |rig: &Rig| rig.ctx.data(|d| d.get_temp::<bool>(key)).unwrap_or(false);
        let table = rig.module.params[w::TABLE];
        let corner = display.min + vec2(0.6 * u, 0.4 * u);
        assert!(!flat(&rig));
        rig.click(corner);
        rig.frame(vec![]);
        assert!(flat(&rig), "the first tap goes flat");
        assert_eq!(rig.module.params[w::TABLE], table);
        rig.click(corner);
        rig.frame(vec![]);
        assert!(!flat(&rig), "the second tap is back in 3D");
        // A tap in the middle asks for a file: the flat view does not change.
        rig.click(display.center());
        rig.frame(vec![]);
        assert!(!flat(&rig));
    }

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
        assert_eq!(wave(&table, 0.0, &[]).len(), POINTS);
        assert_eq!(wave(&table, 0.5, &[]).len(), POINTS);
        assert_eq!(wave(&table, 1.0, &[]).len(), POINTS);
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
        assert!(placed.len() >= 14, "{} controls", placed.len());
        for (leaf, rect) in &placed {
            assert!(
                content.expand(0.5).contains_rect(*rect),
                "#{} {rect:?} outside {content:?}",
                leaf.id
            );
        }
        // No dead space under the last row: the card is not taller than its controls need.
        let lowest = placed
            .iter()
            .map(|(_, r)| r.bottom())
            .fold(f32::MIN, f32::max);
        assert!(
            content.bottom() - lowest < 0.5 * u,
            "{} px unused under the controls",
            content.bottom() - lowest
        );
        for (i, (a, ra)) in placed.iter().enumerate() {
            for (b, rb) in &placed[i + 1..] {
                // The arrows' layer (#30) lies over the picture (#1) on purpose.
                if (a.id, b.id) == (1, 30) {
                    continue;
                }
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

#[cfg(test)]
mod field_tests {
    use super::*;
    use crate::ui::offscreen::Offscreen;
    use eframe::egui::vec2;

    /// Runs the Octave field in a rect and drags from its middle by `dy` (negative is up); the module's Octave param after.
    fn dragged(dy: f32, start: f32) -> f32 {
        let mut module = ModuleInstance::new(w::WAVETABLE_OSC, 1);
        module.params[w::OCT] = start;
        let rect = Rect::from_min_size(pos2(20.0, 20.0), vec2(150.0, 40.0));
        let mut rig = Offscreen::new();
        let from = rect.center();
        let steps: Vec<_> = (1..=10).map(|k| vec2(0.0, dy * k as f32 / 10.0)).collect();
        rig.drag(from, &steps, &mut |ui, cx| {
            let _ = field(
                ui,
                cx,
                Id::new("oct"),
                rect,
                &mut module,
                &mut PanelState::default(),
                &OCTAVE,
            );
        });
        module.params[w::OCT]
    }

    /// A param an MSEG modulates is read at the value the MSEG has it at now, the others as they are: the picture's
    /// yellow wave follows a modulated WT Pos.
    #[test]
    fn the_picture_reads_a_modulated_param_at_its_live_value() {
        use crate::ui::widgets::Modulation;
        let mut module = ModuleInstance::new(w::WAVETABLE_OSC, 7);
        module.params[w::POSITION] = 0.2;
        module.params[w::DETUNE] = 0.3;
        let mut state = PanelState::default();
        state.rings.insert(
            w::POSITION,
            Modulation {
                amount: 0.5,
                color: Color32::WHITE,
                now: None,
                bipolar: false,
            },
        );
        let mut rig = Offscreen::new();
        let mut seen = Vec::new();
        for modulated in [false, true] {
            // Nothing is modulated until the MSEG's values are lent for the frame.
            crate::panels::set_modulation_now(
                &rig.ctx,
                if modulated {
                    vec![(7, w::POSITION as i32, 0.9), (7, w::DETUNE as i32, 0.8)]
                } else {
                    Vec::new()
                },
            );
            rig.frame(Vec::new(), &mut |ui, _| {
                seen = live_params(ui, &module, &state);
            });
            if modulated {
                // WT Pos has a ring on the card: live. Detune has none: as it stands.
                assert_eq!((seen[w::POSITION], seen[w::DETUNE]), (0.9, 0.3));
            } else {
                assert_eq!((seen[w::POSITION], seen[w::DETUNE]), (0.2, 0.3));
            }
        }
    }

    /// Serum's gesture: a drag up raises the value, a drag down lowers it, and nothing moves past the ends.
    #[test]
    fn a_drag_up_raises_and_a_drag_down_lowers() {
        let zero = 0.5;
        assert!(dragged(-60.0, zero) > zero, "up raises");
        assert!(dragged(60.0, zero) < zero, "down lowers");
        assert_eq!(dragged(-600.0, 1.0), 1.0, "the top stays");
        assert_eq!(dragged(600.0, 0.0), 0.0, "the bottom stays");
    }

    #[test]
    fn the_values_read_like_serums() {
        assert_eq!(signed(0.0), "0");
        assert_eq!(signed(2.0), "+2");
        assert_eq!(signed(-3.0), "-3");
    }
}
