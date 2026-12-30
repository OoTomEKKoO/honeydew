//! Wavetable Osc (`honeydew_audio::wavetable_osc`), Honeydew's own panel: the picture of the table with two keys at each
//! side, a row of value fields under it, and two rows of knobs: what the voices do over the envelope, the two warps with
//! their modes, Pan over Level.
//!
//! **Picture** ([`stack`]). A drive into the table: the wave that sounds stands large in front, the ones after it recede
//! behind it, all in the channel's colour ([`tunnel`]); the corner's word switches to the lone wave. While a knob of the
//! envelope or the unison is held, the picture shows what it does. A tap on it opens the sample browser.
//!
//! **Keys** ([`keys`]). The die makes a table nobody has heard yet, the arrows go to the table before and after, and the
//! last one brings the other set of value fields ([`swap_fields`]).
//!
//! **Value fields** ([`field`]). They show the value; a drag up raises it, a drag down lowers it, a double tap sets it back
//! to its default.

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
const POINTS: usize = 256;
/// The lowest and highest value the picture shows: the tables peak a little over 1 (their frames are normalised by
/// RMS), so the box leaves room and a value is clamped to it.
const RANGE: f32 = 1.25;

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
const SOURCE_POINTS: usize = 1024;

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
    let source = table.outline_boosted(frame, SOURCE_POINTS, w::boosts(params));
    let read = |phase: f32| {
        // Linear between two source points, wrapping at the end of the cycle.
        let at = phase * SOURCE_POINTS as f32;
        let (low, mix) = (at.floor() as usize % SOURCE_POINTS, at.fract());
        let (a, b) = (source[low], source[(low + 1) % SOURCE_POINTS]);
        a + (b - a) * mix
    };
    (0..POINTS)
        .map(|i| {
            w::warped(
                params,
                read,
                (i as f32 / (POINTS - 1) as f32).min(0.999_999),
            )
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

/// A wave's place in the picture: its line across, the height of its middle and how far the wave swings.
struct Lay {
    left: f32,
    right: f32,
    mid: f32,
    swing: f32,
}

/// A wave at `lay`, over a body in `fill` that hides what is behind it.
fn ridge(
    painter: &egui::Painter,
    lay: &Lay,
    wave: &[f32],
    fill: [Color32; 2],
    (wide, ink): (f32, Color32),
) {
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
    painter.add(gear::wire(points, wide, ink));
}

/// The drive into the table in `rect`: the wave that sounds at `pos` in front, the ones after it behind it. They are fixed
/// places of the table, so a table that is swept drives towards the eye, wave by wave, and each goes by as it is passed
/// (owner, 29.12.: when they stood still and only changed their shape, nobody saw where in the table it was).
fn tunnel(
    painter: &egui::Painter,
    cx: &UiCtx,
    rect: Rect,
    table: &honeydew_audio::wavetable::FrameTable,
    (pos, live): (f32, &[f32]),
    color: Color32,
) {
    drive(painter, cx, rect, &|at| wave(table, at, live), pos, color);
}

/// [`tunnel`] of any waves: `wave` gives the one at a place, 0 … 1.
pub(super) fn drive(
    painter: &egui::Painter,
    cx: &UiCtx,
    rect: Rect,
    wave: &dyn Fn(f32) -> Vec<f32>,
    pos: f32,
    color: Color32,
) {
    /// How far apart the waves stand in the table, and how many can be seen.
    const APART: f32 = 1.0 / 12.0;
    const DEEP: f32 = 9.0;
    let glass = gear::shade(cx, -0.44);
    let (t, swing) = (cx.m.t(), rect.height() * 0.34);
    let lay = |deep: f32| {
        let s = 1.0 / (1.0 + 0.2 * deep);
        let half = rect.width() * 0.49 * s;
        Lay {
            left: rect.center().x - half,
            right: rect.center().x + half,
            mid: rect.top()
                + rect.height() * 0.05
                + (rect.height() * 0.95 - swing * 1.12) * (1.5 * s - 0.5).max(0.0)
                + swing * 0.3 * (1.0 - s),
            swing: swing * s,
        }
    };
    let front = fitted(wave(pos));
    for k in (0..=12).rev() {
        let at = k as f32 * APART;
        let deep = (at - pos) / APART;
        if !(0.02..=DEEP).contains(&deep) {
            continue;
        }
        // It comes out of the dark, and is gone into the front one as it gets there.
        let shown = (DEEP - deep).min(1.0) * (2.5 * deep).min(1.0);
        let s = 1.0 / (1.0 + 0.16 * deep);
        let ink = gear::mix(glass, color, 0.92 * s * shown);
        let body = [gear::mix(glass, color, 0.16 * s * shown), glass];
        let line = fitted(wave(at));
        ridge(painter, &lay(deep), &line, body, (t * 0.9, ink));
    }
    let body = [gear::mix(glass, color, 0.42), gear::mix(glass, color, 0.05)];
    ridge(
        painter,
        &lay(0.0),
        &front,
        body,
        (t * 1.15, wave_light(color)),
    );
}

/// `wave` brought down to what the picture holds, if it goes over: its peaks stay peaks.
fn fitted(mut wave: Vec<f32>) -> Vec<f32> {
    let top = wave.iter().fold(RANGE, |t, v| t.max(v.abs()));
    wave.iter_mut().for_each(|v| *v *= RANGE / top);
    wave
}

/// The lone wave at `pos` in `rect`, on its zero line.
fn lone(
    painter: &egui::Painter,
    cx: &UiCtx,
    rect: Rect,
    table: &honeydew_audio::wavetable::FrameTable,
    (pos, live): (f32, &[f32]),
    color: Color32,
) {
    let lay = Lay {
        left: rect.left() + rect.width() * 0.01,
        right: rect.right() - rect.width() * 0.01,
        mid: rect.center().y - rect.height() * 0.04,
        swing: rect.height() * 0.42,
    };
    let zero = Stroke::new(cx.m.t() * 0.5, gear::ink(cx, 0.22));
    painter.line_segment([pos2(lay.left, lay.mid), pos2(lay.right, lay.mid)], zero);
    let glass = gear::shade(cx, -0.44);
    let body = [gear::mix(glass, color, 0.42), gear::mix(glass, color, 0.05)];
    let line = (cx.m.t() * 1.15, wave_light(color));
    ridge(painter, &lay, &fitted(wave(table, pos, live)), body, line);
}

/// The width in U of the keys at each side of the picture.
const KEYS_W: f32 = 1.35;

/// The picture's window in `rect`, between the keys.
fn window(cx: &UiCtx, rect: Rect) -> Rect {
    rect.shrink2(vec2(cx.m.u(KEYS_W), 0.0))
}

/// The two keys at the left (0) or the right (1) of the picture in `rect`, the upper one first.
fn key_pair(cx: &UiCtx, rect: Rect, side: usize) -> [Rect; 2] {
    let (wide, gap) = (cx.m.u(KEYS_W), cx.m.u(0.06));
    let left = [rect.left(), rect.right() - wide + 2.0 * gap][side];
    let column = Rect::from_x_y_ranges(left..=left + wide - 2.0 * gap, rect.y_range().shrink(gap));
    let mid = column.center().y;
    [
        column.with_max_y(mid - gap * 0.5),
        column.with_min_y(mid + gap * 0.5),
    ]
}

/// The picture: its window, the table's name in the band at the top, and the waves.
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
    // While a knob of the envelope or the unison is held, the picture gives way to what it does; let go, that goes and the
    // picture comes back, on the same glass (a dark plate over it stayed to be seen, owner, 29.12.).
    let now = ui.input(|i| i.time);
    if let Some(held) = state.held_shown {
        state.shown = Some((held, None));
    } else if let Some((held, None)) = state.shown {
        state.shown = Some((held, Some(now)));
    }
    let overlay = state.shown.and_then(|(held, since)| {
        let linger = match stage_of(held) > 0 || held == w::SUSTAIN {
            true => ENVELOPE_LINGER,
            false => 0.0,
        };
        let strength = since.map_or(1.0, |at| {
            1.0 - (now - at - linger).max(0.0) as f32 / OVERLAY_FADE
        });
        let has = (w::ATTACK..=w::RELEASE).contains(&held)
            || (w::ATTACK_SKEW..=w::RELEASE_SKEW).contains(&held)
            || UNISON_PARAMS.contains(&held)
            || [w::PHASE, w::RAND].contains(&held);
        (has && strength > 0.0).then_some((held, strength.min(1.0)))
    });
    match (overlay, state.shown) {
        (None, _) => state.shown = None,
        (_, Some((_, Some(_)))) => ui.ctx().request_repaint(),
        _ => {}
    }
    state
        .flags
        .insert(SKEW_STAGE, overlay.map_or(0, |(held, _)| stage_of(held)));
    let painter = ui.painter();
    let whole = window(cx, rect);
    let rect = screen(cx, whole);
    backdrop(painter, cx, rect, cx.m.u(ROUND), color);
    gear::sunk_rim(painter, cx, whole, cx.m.u(ROUND));
    let mut faded = painter.clone();
    faded.multiply_opacity(1.0 - overlay.map_or(0.0, |(_, strength)| strength));
    let painter = &faded;
    // The table's name in the band at the top, and at its end the view a tap there brings ([`keys`]).
    let flat = ui
        .data(|d| d.get_temp::<bool>(flat_id(module.instance_id)))
        .unwrap_or(false);
    let row = rect.with_max_y(rect.top() + rect.height() * NAME_BAND);
    let row = row.shrink2(vec2(cx.m.u(0.25), 0.0));
    crate::ui::widgets::truncated(
        painter,
        row.with_max_x(row.right() - cx.m.u(1.2)),
        Align2::LEFT_CENTER,
        table_name(module, item),
        cx.m.font_id(FontSize::Pt10),
        gear::ink(cx, 1.0),
        0,
    );
    let view = if flat { "3D" } else { "2D" };
    let (right, quiet) = (Align2::RIGHT_CENTER, gear::ink(cx, 0.6));
    gear::label(painter, cx, row, right, view, 9, quiet);
    // The picture stands in what is left under the band.
    let display = rect;
    let rect = rect.with_min_y(row.bottom());
    // `Custom` without a file (or one that does not build) has nothing to draw.
    let Some(table) = table else {
        return Vec::new();
    };
    let draw = if flat { lone } else { tunnel };
    draw(painter, cx, rect, &table, (pos, &live), color);

    if let Some((held, strength)) = overlay {
        let opacity = ui.opacity();
        ui.multiply_opacity(strength);
        let place = (display, rect, color);
        if held == w::PHASE || held == w::RAND {
            let samples = fitted(wave(&table, pos, &live));
            phase_picture(ui, cx, place, &live, &samples, held);
        } else if UNISON_PARAMS.contains(&held) {
            unison_picture(ui, cx, place, (&live, &module.params), held);
        } else {
            envelope_picture(ui, cx, place, &live, held);
        }
        ui.set_opacity(opacity);
    }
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
    let painter = ui.painter();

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
    let tint = color.gamma_multiply(0.3);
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
    painter.add(Shape::line(points, Stroke::new(2.6_f32, wave_light(color))));

    // The stage lines and the name of each stage; the one being turned is lit.
    let dim = cx.theme.colors.text.to_color32().gamma_multiply(0.45);
    let lit = wave_light(color);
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
) {
    let at = |i: usize| params.get(i).copied().unwrap_or(0.0).clamp(0.0, 1.0);
    let knob = |i: usize| knobs.get(i).copied().unwrap_or(0.0).clamp(0.0, 1.0);
    let voices = (at(w::UNISON) * (w::MAX_UNISON - 1) as f32).round() as usize + 1;
    let (detune, blend, spread) = (at(w::DETUNE), at(w::BLEND), at(w::SPREAD));
    let plate = rect.shrink2(vec2(rect.width() * 0.06, rect.height() * 0.1));
    let strip_h = plate.height() * 0.14;
    let base = plate.bottom() - strip_h * 1.6;
    let top = plate.top();
    let lit = gear::mix(color, Color32::WHITE, 0.2);
    let dim = cx.theme.colors.text.to_color32().gamma_multiply(0.45);
    let painter = ui.painter();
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
        gear::slab(
            painter,
            bar,
            0.0,
            color.gamma_multiply(0.8),
            color.gamma_multiply(0.1),
        );
        let top = bar.with_max_y(bar.top() + cx.m.u(0.07));
        painter.rect_filled(top, 0.0, wave_light(color));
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
) {
    let at = |i: usize| params.get(i).copied().unwrap_or(0.0).clamp(0.0, 1.0);
    let (phase, rand) = (at(w::PHASE), at(w::RAND));
    let plate = rect.shrink2(vec2(rect.width() * 0.06, rect.height() * 0.1));
    let lit = gear::mix(color, Color32::WHITE, 0.2);
    let dim = cx.theme.colors.text.to_color32().gamma_multiply(0.45);
    let painter = ui.painter();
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
            Stroke::new(cx.m.t() * 1.2, wave_light(color)),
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

/// The key beside the picture that brings the other set of fields: a cap with the name of the set it brings.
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
    let [rect, _] = key_pair(cx, rect, 1);
    let key = fields_id(module.instance_id);
    let mut set = ui.data(|d| d.get_temp::<usize>(key)).unwrap_or(0);
    let response = ui.interact(rect, id, Sense::click());
    if response.clicked() {
        set = 1 - set;
        ui.data_mut(|d| d.insert_temp(key, set));
        crate::haptics::fine(ui.ctx());
    }
    state.flags.insert(FIELDS, set);
    gear::seated(ui.painter(), cx, rect, response.is_pointer_button_down_on());
    let word = ["VOICE", "TUNE"][set];
    let ink = gear::engraved(cx, 0.9);
    gear::label(ui.painter(), cx, rect, Align2::CENTER_CENTER, word, 8, ink);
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
        .offered(&w::WARPS_OFFERED)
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

/// What stands over and beside the picture ([`stack`]) and takes taps of its own: the corner's word that switches between the
/// table and the lone wave, the die ([`PanelState::table_random`]) and the arrows ([`PanelState::table_step`]).
fn keys(
    ui: &mut Ui,
    cx: &UiCtx,
    id: Id,
    rect: Rect,
    module: &mut ModuleInstance,
    state: &mut PanelState,
    color: Color32,
) -> Vec<usize> {
    let screen = screen(cx, window(cx, rect));
    let corner = Rect::from_min_max(
        pos2(screen.right() - cx.m.u(1.9), screen.top()),
        pos2(screen.right(), screen.top() + cx.m.u(1.3)),
    );
    if ui
        .interact(corner, id.with("flat toggle"), Sense::click())
        .clicked()
    {
        let key = flat_id(module.instance_id);
        let flat = ui.data(|d| d.get_temp::<bool>(key)).unwrap_or(false);
        ui.data_mut(|d| d.insert_temp(key, !flat));
        crate::haptics::fine(ui.ctx());
    }
    let [throw, back] = key_pair(cx, rect, 0);
    let [_, on] = key_pair(cx, rect, 1);
    for (key, name, way) in [(throw, "die", 0), (back, "previous", -1), (on, "next", 1)] {
        let response = ui.interact(key, id.with(name), Sense::click());
        let down = response.is_pointer_button_down_on();
        let ink = gear::engraved(cx, 0.9);
        gear::seated(ui.painter(), cx, key, down);
        match way {
            0 => die(ui.painter(), cx, key.center(), ink, color),
            way => arrow(ui.painter(), cx, key.center(), way as f32, ink),
        }
        if !response.clicked() {
            continue;
        }
        crate::haptics::fine(ui.ctx());
        match way {
            0 => state.table_random = true,
            way => state.table_step = Some(way),
        }
    }
    Vec::new()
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
    placed
        .iter()
        .find(|(l, _)| l.id == 1)
        .map(|(_, r)| r.shrink2(vec2(KEYS_W * u, 0.0)))
}

/// The card: the value fields, the picture, and under it two rows of knobs: each warp's mode at the far left with its
/// amount beside it (owner, 29.12.), what the voices do over the envelope, and Pan over Level at the end.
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
            // Over the picture, so that a tap on a key does not open the browser.
            display(30)
                .draw(keys)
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
            warp_mode(15, w::WARP1_MODE),
            caption(9, "WARP 1").p(w::WARP1_AMOUNT),
            caption(4, "DETUNE").p(w::DETUNE),
            caption(5, "BLEND").p(w::BLEND),
            caption(3, "SPREAD").p(w::SPREAD),
            caption(7, "PAN").p(w::PAN),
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
        .h(Size::U(ROWS[2])),
        hstack([
            warp_mode(20, w::WARP2_MODE),
            caption(19, "WARP 2").p(w::WARP2_AMOUNT),
            caption(21, "ATTACK").p(w::ATTACK),
            caption(22, "DECAY").p(w::DECAY),
            caption(23, "SUSTAIN").p(w::SUSTAIN),
            caption(24, "RELEASE").p(w::RELEASE),
            caption(2, "WT POS").p(w::POSITION),
        ])
        .h(Size::U(ROWS[3])),
    ]))
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    use crate::panels::{PanelState, place};
    use eframe::egui::vec2;

    /// The 2D/3D text in the display's top right corner switches the picture on a tap, and the tap is not a tap on the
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
        let corner = display.right_top() + vec2(-0.6 * u, 0.4 * u);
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

    /// The die and the arrows ask the rack for a table, and none of them opens the browser.
    #[test]
    fn the_keys_beside_the_picture_ask_for_a_table() {
        use crate::panels::tests::{Rig, card};
        let (_, content) = card(HEIGHT);
        let mut rig = Rig::new(w::WAVETABLE_OSC, panel(), content);
        let display = picture_rect(&rig.module, &rig.state, content, 32.0).expect("the picture");
        let (left, right) = (display.left() - 20.0, display.right() + 20.0);
        let (up, low) = (display.top() + 20.0, display.bottom() - 20.0);
        rig.click(pos2(left, up));
        assert!(std::mem::take(&mut rig.state.table_random));
        rig.click(pos2(left, low));
        assert_eq!(rig.state.table_step.take(), Some(-1));
        rig.click(pos2(right, low));
        assert_eq!(rig.state.table_step.take(), Some(1));
        // The last one brings the other value fields.
        rig.click(pos2(right, up));
        rig.frame(vec![]);
        assert_eq!(rig.state.flags.get(FIELDS), Some(&1));
        assert!(!rig.state.table_random && rig.state.table_step.is_none());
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
                // The keys' layers (#75, #30) lie over the picture (#1) on purpose.
                if a.id == 1 && matches!(b.id, 30 | 75) || (a.id, b.id) == (75, 30) {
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
