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

/// The panel's rows in U: the Octave/Semi/Fine bar, the picture, the Phase/Rand bar, the knobs and the warp row.
const ROWS: [f32; 5] = [1.4, 6.8, 2.6, 2.2, 2.2];
/// The card's height in U: the rows plus the card's header and bottom edge (`ui::rack::content_rect` takes 2 U and 1 px
/// off a card's UI height; the rows are 13.8 and the margins of the picture and the two bars add 0.2, and 0.2 more
/// covers the pixel at the smallest scale).
pub const HEIGHT: f32 = 15.2 + LEVEL_EXTRA + 2.0 + 0.2;
/// The widths of the value fields in U (every label has three letters, so the width follows the value: Octave `+3`,
/// Semi `+12`, Fine `-100`, Unison one digit); Phase and Rand share what is left of the row.
const FIELD_OCT: f32 = 2.1;
const FIELD_SEMI: f32 = 2.6;
const FIELD_FINE: f32 = 3.0;
const FIELD_UNISON: f32 = 2.0;
/// The value fields' number colour, a lime green as Serum's.
pub(in crate::panels) const LIME: Color32 = Color32::from_rgb(168, 208, 112);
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
const NAME_BAND: f32 = 0.13;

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

/// The picture: the well, the box, every frame's line and the bright current wave.
fn stack(
    ui: &mut Ui,
    cx: &UiCtx,
    _: Id,
    rect: Rect,
    module: &mut ModuleInstance,
    state: &mut PanelState,
    _: Color32,
) -> Vec<usize> {
    // What the picture shows is what sounds: a param an MSEG modulates is read at its live value.
    let live = live_params(ui, module, state);
    let param = |i: usize| live.get(i).copied().unwrap_or(0.0);
    let table_index = (param(w::TABLE) * (w::TABLE_ITEMS - 1) as f32).round() as usize;
    let pos = param(w::POSITION);
    // `Custom` is the table of the file the module took (the GM Synth's way), a built-in table otherwise.
    let custom = table_index == w::TABLES;
    let file = module.file.tables[0].as_ref();
    let table = if custom {
        file.and_then(|data| {
            honeydew_audio::gmsynth::custom_table(data.key, || {
                honeydew_audio::wavetable::FrameTable::from_cycles(&data.cycles())
            })
        })
    } else {
        Some(w::table(table_index))
    };
    let painter = ui.painter();
    backdrop(painter, rect);
    // The table's name and a chevron in the band at the top: the whole display is the table menu.
    let band = rect.height() * NAME_BAND;
    let ink = cx.theme.colors.text.to_color32();
    let font = cx.m.font_id(FontSize::Pt10);
    let name = if custom {
        file.map_or("Custom: tap to load a file", |data| data.name.as_str())
    } else {
        honeydew_audio::wavetable_factory::NAMES
            .get(table_index)
            .copied()
            .unwrap_or_default()
    };
    let pad = cx.m.t() * 5.0;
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
    painter.text(
        pos2(rect.center().x, rect.top() + band * 0.5),
        Align2::CENTER_CENTER,
        shown,
        font,
        ink,
    );
    let w_chev = cx.m.t() * 2.0;
    let at = pos2(
        rect.right() - pad - w_chev,
        rect.top() + band * 0.5 + cx.m.t(),
    );
    painter.add(Shape::line(
        vec![
            at + vec2(-w_chev, -w_chev * 0.5),
            at + vec2(0.0, w_chev * 0.5),
            at + vec2(w_chev, -w_chev * 0.5),
        ],
        Stroke::new(cx.m.t(), ink.gamma_multiply(0.7)),
    ));
    // The picture stands in what is left under the band.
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
    if flat {
        let bright = Color32::from_rgb(255, 230, 20);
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
            Stroke::new(1.0_f32, Color32::from_gray(90)),
        );
        painter.add(Shape::line(
            line.clone(),
            Stroke::new(4.0_f32, Color32::from_rgba_unmultiplied(255, 230, 20, 45)),
        ));
        painter.add(Shape::line(line, Stroke::new(1.6_f32, bright)));
    } else {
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

        // The frames, back to front (every other one, and the last): a dark fill under each line, so that the frames behind
        // show through a little, then the line itself, fainter the further back.
        let frames = table.frames();
        // The middle line (the value 0) under point `x` of the frame at `depth`: Serum fills a wave only down to it, not to
        // the floor of the box, and the line runs on a slant like the floor.
        let middle_y = |depth: f32, x: f32| project(rect, depth, x, 0.0).y;
        // A light petrol, one flat tint from the line to the middle line (no gradient, as Serum's): the frames behind show
        // through, and the layers read as one body.
        let fill = Color32::from_rgba_unmultiplied(72, 152, 126, 60);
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
                Stroke::new(
                    1.3_f32,
                    Color32::from_rgba_unmultiplied(110, 180, 128, alpha),
                ),
            ));
            let light =
                Color32::from_rgba_unmultiplied(160, 232, 135, (160.0 - 70.0 * depth) as u8);
            // A soft glow only on the upper peaks (not in the troughs), like light breaking on the ridges of the waves.
            let glow = Color32::from_rgba_unmultiplied(160, 232, 125, (30.0 - 14.0 * depth) as u8);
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
        let bright = Color32::from_rgb(255, 230, 20);
        let samples = wave(&table, pos, &live);
        let line: Vec<Pos2> = samples
            .iter()
            .enumerate()
            .map(|(i, &s)| project(rect, pos, i as f32 / (POINTS - 1) as f32, s))
            .collect();
        let mut mesh = Mesh::default();
        let tint = Color32::from_rgba_unmultiplied(235, 215, 20, 62);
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
            Stroke::new(4.0_f32, Color32::from_rgba_unmultiplied(255, 230, 20, 45)),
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
                envelope_picture(ui, cx, rect, &live, held, strength);
                stage = stage_of(held);
            } else if UNISON_PARAMS.contains(&held) {
                unison_picture(ui, cx, rect, (&live, &module.params), held, strength);
            } else if held == w::PHASE || held == w::RAND {
                let samples = wave(&table, pos, &live);
                phase_picture(ui, cx, rect, &live, &samples, held, strength);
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
    rect: Rect,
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
    let base = plate.bottom() - plate.height() * 0.14;
    let y_at = |level: f32| base - plate.height() * 0.7 * level;
    let fade = |c: Color32| c.gamma_multiply(strength);
    let painter = ui.painter();
    painter.rect_filled(
        rect,
        0.0,
        fade(Color32::from_rgba_unmultiplied(12, 16, 18, 235)),
    );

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
    let tint = fade(Color32::from_rgba_unmultiplied(255, 230, 20, 46));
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
        Stroke::new(2.6_f32, fade(Color32::from_rgb(255, 230, 20))),
    ));

    // The stage lines and the name of each stage; the one being turned is lit.
    let dim = fade(cx.theme.colors.text.to_color32().gamma_multiply(0.45));
    let lit = fade(Color32::from_rgb(255, 230, 20));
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
            pos2(x_at((from + to) / 2.0), y_at(0.0) + 6.0),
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
    painter.text(
        pos2(plate.left(), rect.top() + 4.0),
        Align2::LEFT_TOP,
        format!("{name}  {value}"),
        cx.m.font_id(FontSize::Pt12),
        lit,
    );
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
    rect: Rect,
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
    let top = plate.top() + plate.height() * 0.2;
    let lit = Color32::from_rgb(160, 232, 120).gamma_multiply(strength);
    let dim = cx
        .theme
        .colors
        .text
        .to_color32()
        .gamma_multiply(0.45 * strength);
    let painter = ui.painter();
    painter.rect_filled(
        rect,
        0.0,
        Color32::from_rgba_unmultiplied(12, 16, 18, 235).gamma_multiply(strength),
    );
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
            Stroke::new(3.0_f32, lit.gamma_multiply(0.35 + 0.65 * weight)),
        );
        painter.circle_filled(pos2(px, base - height), 3.0, lit);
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
    painter.text(
        pos2(plate.left(), rect.top() + 4.0),
        Align2::LEFT_TOP,
        text,
        cx.m.font_id(FontSize::Pt12),
        lit,
    );
}

/// Where a new note starts in the wave, drawn over the picture in `rect` while the Phase or the Rand field is held: the
/// current wave `samples` across the plate, a line where the cycle starts (Phase) and, from it, a band as wide as the
/// random turn Rand allows (a note starts anywhere in it; at 100 % anywhere in the cycle, so the band wraps round).
fn phase_picture(
    ui: &mut Ui,
    cx: &UiCtx,
    rect: Rect,
    params: &[f32],
    samples: &[f32],
    held: usize,
    strength: f32,
) {
    let at = |i: usize| params.get(i).copied().unwrap_or(0.0).clamp(0.0, 1.0);
    let (phase, rand) = (at(w::PHASE), at(w::RAND));
    let plate = rect.shrink2(vec2(rect.width() * 0.06, rect.height() * 0.1));
    let lit = Color32::from_rgb(160, 232, 120).gamma_multiply(strength);
    let dim = cx
        .theme
        .colors
        .text
        .to_color32()
        .gamma_multiply(0.45 * strength);
    let painter = ui.painter();
    painter.rect_filled(
        rect,
        0.0,
        Color32::from_rgba_unmultiplied(12, 16, 18, 235).gamma_multiply(strength),
    );
    let (top, bottom) = (
        plate.top() + plate.height() * 0.2,
        plate.bottom() - plate.height() * 0.05,
    );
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
            Stroke::new(
                cx.m.t() * 1.2,
                Color32::from_rgb(220, 230, 215).gamma_multiply(strength),
            ),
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
    painter.text(
        pos2(plate.left(), rect.top() + 4.0),
        Align2::LEFT_TOP,
        text,
        cx.m.font_id(FontSize::Pt12),
        lit,
    );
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
    let (m, colors) = (cx.m, &cx.theme.colors);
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
    let fill = colors.control_fill.to_color32();
    painter.rect_filled(rect.shrink(m.t()), m.t() * 3.0, fill);
    let pad = m.t() * 4.0;
    let text = colors.text.to_color32();
    painter.text(
        pos2(rect.left() + pad, rect.center().y),
        Align2::LEFT_CENTER,
        spec.label,
        m.font_id(FontSize::Pt12),
        text.gamma_multiply(0.75),
    );
    painter.text(
        pos2(rect.right() - pad, rect.center().y),
        Align2::RIGHT_CENTER,
        (spec.show)(if changed { next } else { live.unwrap_or(next) }),
        m.font_id(FontSize::Pt12),
        LIME,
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

/// The picture's background after Serum's: dark at the top, turning into a milky green towards the bottom, as Serum's (a vertical gradient from dark at the top to the milky green at the bottom, one mesh).
pub(in crate::panels) fn backdrop(painter: &egui::Painter, rect: Rect) {
    const STOPS: [(f32, Color32); 2] = [
        (0.0, Color32::from_rgb(20, 28, 30)),
        (1.0, Color32::from_rgb(54, 82, 68)),
    ];
    let mut mesh = Mesh::default();
    for (at, color) in STOPS {
        let y = rect.top() + rect.height() * at;
        mesh.colored_vertex(pos2(rect.left(), y), color);
        mesh.colored_vertex(pos2(rect.right(), y), color);
    }
    for row in 0..1u32 {
        let i = row * 2;
        mesh.add_triangle(i, i + 1, i + 2);
        mesh.add_triangle(i + 1, i + 3, i + 2);
    }
    painter.add(Shape::mesh(mesh));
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

/// The space over a warp dropdown, in U: the height of the label above its knob, so that the dropdown stands level
/// with the knob.
const WARP_LABEL: f32 = 0.8;
/// The big WT Pos knob stands in a cell of this height in U (Level under it keeps its place); it is a little smaller
/// than the cell allowed, so margins round it (margins add to a part's height: the knob's own height is the cell less
/// the two margins at the top and bottom).
const WT_POS_CELL: f32 = 5.0;
/// The knobs' area is 7 U tall (the three rows of the side columns); the Level knob under the big one needs 0.4 U more
/// (5 + 2.4), which only the middle column gets.
const LEVEL_EXTRA: f32 = 0.4;
const WT_POS_TOP: f32 = 0.4;
const WT_POS_SIDE: f32 = 1.0;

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

/// The name the picture shows for the module's table: the built-in table's, or the custom file's.
fn table_name(module: &ModuleInstance) -> &str {
    let index = (module.params[w::TABLE] * (w::TABLE_ITEMS - 1) as f32).round() as usize;
    if index == w::TABLES {
        module.file.tables[0]
            .as_ref()
            .map_or("Custom: tap to load a file", |data| data.name.as_str())
    } else {
        honeydew_audio::wavetable_factory::NAMES
            .get(index)
            .copied()
            .unwrap_or_default()
    }
}

/// Where a module's 2D/3D choice is kept (the picture and the toggle over it share it).
fn flat_id(instance: i32) -> Id {
    Id::new(("wavetable flat view", instance))
}

/// The width the arrows and the dropdown chevron take at each side of the picture's name band.
fn arrows_width(cx: &UiCtx) -> f32 {
    cx.m.u(1.9)
}

/// The two arrows of the picture's top band (over [`stack`], which draws the name): the previous and the next table.
/// On a built-in table they step through the list (and on to `Custom` and round); on `Custom` they take the previous or
/// next sound file of the folder the table's file is in ([`PanelState::table_step`]).
fn arrows(
    ui: &mut Ui,
    cx: &UiCtx,
    id: Id,
    rect: Rect,
    module: &mut ModuleInstance,
    state: &mut PanelState,
    _: Color32,
) -> Vec<usize> {
    let size = cx.m.u(1.3);
    let ink = cx.theme.colors.text.to_color32();
    // Each arrow stands halfway between the name and the edge (the right one: and the dropdown chevron's room).
    let band = rect.height() * NAME_BAND;
    let name = ui
        .painter()
        .layout_no_wrap(
            table_name(module).to_owned(),
            cx.m.font_id(FontSize::Pt10),
            ink,
        )
        .size()
        .x
        .min(rect.width() - 2.0 * arrows_width(cx));
    let (name_left, name_right) = (rect.center().x - name * 0.5, rect.center().x + name * 0.5);
    let left_x = (rect.left() + name_left) * 0.5;
    let right_x = (rect.right() - arrows_width(cx) + name_right) * 0.5;
    let left = Rect::from_center_size(pos2(left_x, rect.top() + band * 0.5), vec2(size, size));
    let right = Rect::from_center_size(pos2(right_x, rect.top() + band * 0.5), vec2(size, size));
    let index = (module.params[w::TABLE] * (w::TABLE_ITEMS - 1) as f32).round() as usize;
    let mut edited = Vec::new();
    // The 2D/3D toggle in the very corner, no box: grey text naming the view a tap switches to. It lies over the table
    // menu (the whole picture is one), so its taps are the toggle's and never open the list.
    let flat_key = flat_id(module.instance_id);
    let flat = ui.data(|d| d.get_temp::<bool>(flat_key)).unwrap_or(false);
    let corner = Rect::from_min_size(rect.min, vec2(size * 1.8, size * 1.3));
    let toggle = ui.interact(corner, id.with("flat toggle"), Sense::click());
    if toggle.clicked() {
        ui.data_mut(|d| d.insert_temp(flat_key, !flat));
        crate::haptics::fine(ui.ctx());
    }
    let grey = Color32::from_gray(if toggle.is_pointer_button_down_on() {
        220
    } else {
        140
    });
    ui.painter().text(
        rect.min + vec2(cx.m.t() * 3.0, cx.m.t() * 2.0),
        Align2::LEFT_TOP,
        if flat { "3D" } else { "2D" },
        cx.m.font_id(FontSize::Pt10),
        grey,
    );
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
        if index == w::TABLES {
            state.table_step = Some(step);
        } else {
            // Round the list; `Custom` without a file is passed over.
            let has_file = module.file.tables[0].is_some();
            let mut next = index;
            for _ in 0..w::TABLE_ITEMS {
                next = (next as i32 + step).rem_euclid(w::TABLE_ITEMS as i32) as usize;
                if next != w::TABLES || has_file {
                    break;
                }
            }
            module.params[w::TABLE] = next as f32 / (w::TABLE_ITEMS - 1) as f32;
            edited.push(w::TABLE);
        }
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

/// The card: the value fields, the picture, and under it the knobs with the WT Pos knob big in the middle (the owner
/// picked this layout from two previews) and the other knobs round it, and Level under it.
pub(in crate::panels) fn panel() -> Panel {
    let pair = |a: Part, b: Part| hstack([a, b]);
    Panel::new(vstack([
        hstack([
            display(10)
                .draw(octave_field)
                .p(w::OCT)
                .w(Size::U(FIELD_OCT))
                .margins(0.05, 0.08, 0.05, 0.08),
            display(11)
                .draw(semi_field)
                .p(w::SEMI)
                .w(Size::U(FIELD_SEMI))
                .margins(0.05, 0.08, 0.05, 0.08),
            display(12)
                .draw(fine_field)
                .p(w::FINE)
                .w(Size::U(FIELD_FINE))
                .margins(0.05, 0.08, 0.05, 0.08),
            display(16)
                .draw(unison_field)
                .p(w::UNISON)
                .w(Size::U(FIELD_UNISON))
                .margins(0.05, 0.08, 0.05, 0.08),
            display(13)
                .draw(phase_field)
                .p(w::PHASE)
                .margins(0.05, 0.08, 0.05, 0.08),
            display(14)
                .draw(rand_field)
                .p(w::RAND)
                .margins(0.05, 0.08, 0.05, 0.08),
        ])
        .h(Size::U(ROWS[0])),
        layer([
            spinner(1, "Table")
                .p(w::TABLE)
                .draw(stack)
                .w(Size::Percent(100.0))
                .h(Size::Percent(100.0)),
            // Over the picture, so that a tap on an arrow is not a tap on the table menu.
            display(30)
                .draw(arrows)
                .w(Size::Percent(100.0))
                .h(Size::Percent(100.0)),
        ])
        .margins(0.0, 0.1, 0.0, 0.1)
        .h(Size::U(ROWS[1])),
        hstack([
            vstack([
                pair(
                    caption(4, "DETUNE").p(w::DETUNE),
                    caption(3, "SPREAD").p(w::SPREAD),
                ),
                hstack([
                    caption(9, "WARP 1").p(w::WARP1_AMOUNT),
                    warp_mode(15, w::WARP1_MODE),
                ]),
                pair(
                    caption(21, "ATTACK").p(w::ATTACK),
                    caption(22, "DECAY").p(w::DECAY),
                ),
            ])
            .h(Size::U(ROWS[2] + ROWS[3] + ROWS[4])),
            vstack([
                caption(2, "WT POS")
                    .p(w::POSITION)
                    .h(Size::U(WT_POS_CELL - 2.0 * WT_POS_TOP))
                    .margins(WT_POS_TOP, WT_POS_SIDE, WT_POS_TOP, WT_POS_SIDE),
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
                ])
                .h(Size::U(2.4)),
            ])
            .w(Size::U(5.6)),
            vstack([
                pair(caption(5, "BLEND").p(w::BLEND), caption(7, "PAN").p(w::PAN)),
                hstack([
                    warp_mode(20, w::WARP2_MODE),
                    caption(19, "WARP 2").p(w::WARP2_AMOUNT),
                ]),
                pair(
                    caption(23, "SUSTAIN").p(w::SUSTAIN),
                    caption(24, "RELEASE").p(w::RELEASE),
                ),
            ])
            .h(Size::U(ROWS[2] + ROWS[3] + ROWS[4])),
        ])
        .h(Size::U(ROWS[2] + ROWS[3] + ROWS[4] + LEVEL_EXTRA)),
    ]))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::panels::{PanelState, place};
    use eframe::egui::vec2;

    /// The 2D/3D text in the display's top left corner switches the picture on a tap, and the tap is not a tap on the
    /// table menu that the whole display is (the toggle lies over it): no list opens, the table stays.
    #[test]
    fn a_tap_on_the_corner_toggles_2d_and_does_not_open_the_table_menu() {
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
        // A tap in the middle still belongs to the table menu: the flat view does not change.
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
