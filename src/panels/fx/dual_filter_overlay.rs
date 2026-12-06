//! The Dual Filter's overlays: while a knob or field of the card is held, the big picture shows what turning it does
//! (the Wavetable Osc's way: it appears on the press and fades out 0.25 s after the release). Each control gets what
//! makes sense for it: a resonance shows the curve at its lowest and highest setting, a cut-off a guide with its
//! frequency, the envelope its four stages, and so on. Controls with nothing to show (the type menus) have none.

use eframe::egui::{Align2, Color32, Pos2, Rect, Shape, Stroke, Ui, pos2, vec2};
use honeydew_audio::dual_filter as d;

use super::dual_filter::{BLUE, SAMPLE_RATE, YELLOW, at, filter_color, hz_at, signed};
use crate::metrics::FontSize;
use crate::panels::PanelState;
use crate::ui::UiCtx;

/// How long an overlay takes to fade out once its control is let go, in seconds.
const OVERLAY_FADE: f32 = 0.25;
/// The points of a ghost curve (the picture's own curves have more).
const GHOST_POINTS: usize = 240;

/// What the overlay needs to know about the card.
pub(super) struct Scene<'a> {
    pub rect: Rect,
    pub params: &'a [f32; d::PARAMS],
    /// How far the audio moves the two cut-offs now (octaves).
    pub moves: [f32; 2],
    pub selected: usize,
    pub drawn: [bool; 2],
}

/// How long the envelope's overlay stays whole after its knob is let go, so that a thumb can reach the Skew knob that the
/// Level knob turns into (seconds); it fades out after that.
const ENVELOPE_LINGER: f64 = 1.2;

/// The envelope stage a control belongs to, 1 attack, 2 decay, 3 release (their knobs and their skews), else 0.
fn stage_of(param: usize) -> usize {
    match param {
        d::ATTACK | d::ATTACK_SKEW => 1,
        d::DECAY | d::DECAY_SKEW => 2,
        d::RELEASE | d::RELEASE_SKEW => 3,
        _ => 0,
    }
}

/// Runs the overlay's clock (`state.held_shown`, `state.shown`) and draws the overlay of the control that is held, or that
/// was and is fading. Returns the envelope stage whose Skew knob the Level knob is to turn into (0: none, it stays Level).
pub(super) fn run(ui: &mut Ui, cx: &UiCtx, state: &mut PanelState, scene: &Scene) -> usize {
    let now = ui.input(|i| i.time);
    if let Some(held) = state.held_shown {
        state.shown = Some((held, None));
    } else if let Some((held, None)) = state.shown {
        state.shown = Some((held, Some(now)));
    }
    let Some((held, since)) = state.shown else {
        return 0;
    };
    let linger = if stage_of(held) > 0 {
        ENVELOPE_LINGER
    } else {
        0.0
    };
    let strength = since.map_or(1.0, |at| {
        1.0 - ((now - at - linger).max(0.0) as f32 / OVERLAY_FADE)
    });
    if strength <= 0.0 {
        state.shown = None;
        return 0;
    }
    if strength < 1.0 || since.is_some() {
        ui.ctx().request_repaint();
    }
    draw(ui, cx, scene, held, strength);
    stage_of(held)
}

/// A colour faded by the overlay's strength.
fn fade(c: Color32, strength: f32) -> Color32 {
    c.gamma_multiply(strength)
}

/// The curve (0 = filter 1, 1 = filter 2, 2 = the whole) of `params` as points in the picture.
fn curve(scene: &Scene, params: &[f32; d::PARAMS], line: usize) -> Vec<Pos2> {
    let curves = d::Curves::new(params, scene.moves, SAMPLE_RATE);
    (0..GHOST_POINTS)
        .map(|i| {
            let hz = hz_at(i * (900 - 1) / (GHOST_POINTS - 1));
            at(scene.rect, hz, curves.at(hz)[line])
        })
        .collect()
}

fn draw(ui: &mut Ui, cx: &UiCtx, scene: &Scene, held: usize, strength: f32) {
    let (m, colors) = (cx.m, &cx.theme.colors);
    let rect = scene.rect;
    let painter = ui.painter().with_clip_rect(rect);
    let p = scene.params;
    let sel = scene.selected;
    let ink = fade(colors.text.to_color32(), strength);
    let soft = fade(colors.text.to_color32().gamma_multiply(0.55), strength);
    let stroke = |c: Color32, w: f32| Stroke::new(m.t() * w, fade(c, strength));
    let text = |pos: Pos2, align: Align2, s: String, c: Color32| {
        painter.text(pos, align, s, m.font_id(FontSize::Pt10), c);
    };
    // A readout in the top right corner: what is held and its value.
    let readout = |s: String| {
        text(
            pos2(rect.right() - m.t() * 4.0, rect.top() + m.t() * 3.0),
            Align2::RIGHT_TOP,
            s,
            ink,
        );
    };
    let percent = |v: f32| format!("{}%", (v * 100.0).round() as i32);
    // The control belongs to filter 1 or filter 2 where its param says so, else to the selected filter.
    let own = |first: usize, second: usize| usize::from(held == second && held != first);
    // A dim plate behind what is drawn, so that it reads over the curves.
    let plate = |area: Rect| {
        painter.rect_filled(
            area,
            0.0,
            Color32::from_black_alpha((150.0 * strength) as u8),
        );
    };
    match held {
        // The cut-off: a guide through each marker, the held filter's with its frequency.
        d::CUTOFF | d::CUTOFF2 | d::OFFSET | d::LINK => {
            plate(rect);
            let hz = |which: usize| d::cutoff_of(p, which) * scene.moves[which].exp2();
            let lead = if held == d::CUTOFF2 { 1 } else { sel };
            for which in (0..2).filter(|&w| scene.drawn[w]) {
                let x = at(rect, hz(which), 0.0).x;
                let width = if which == lead { 1.6 } else { 0.8 };
                painter.line_segment(
                    [pos2(x, rect.top()), pos2(x, rect.bottom())],
                    stroke(filter_color(which), width),
                );
            }
            if scene.drawn[0] && scene.drawn[1] && hz(0) != hz(1) {
                // The reach between the two cut-offs: a bracket and how many semitones it is.
                let y = rect.top() + rect.height() * 0.3;
                let (a, b) = (at(rect, hz(0), 0.0).x, at(rect, hz(1), 0.0).x);
                painter.line_segment([pos2(a, y), pos2(b, y)], stroke(Color32::WHITE, 0.8));
                let semitones = 12.0 * (hz(1) / hz(0)).log2();
                text(
                    pos2((a + b) / 2.0, y - m.t() * 2.0),
                    Align2::CENTER_BOTTOM,
                    format!("{semitones:+.1} st"),
                    soft,
                );
            }
            let hz = hz(lead);
            readout(if hz >= 1000.0 {
                format!("{:.2} kHz", hz / 1000.0)
            } else {
                format!("{hz:.0} Hz")
            });
        }
        // The drive: the curve that bends the signal before the filter (a straight line is no drive).
        d::DRIVE | d::DRIVE2 => {
            let which = own(d::DRIVE, d::DRIVE2);
            let drive = p[held];
            let side = rect.height() * 0.75;
            let area = Rect::from_center_size(rect.center(), vec2(side, side));
            plate(rect);
            painter.line_segment(
                [
                    pos2(area.left(), area.center().y),
                    pos2(area.right(), area.center().y),
                ],
                stroke(Color32::WHITE, 0.4),
            );
            painter.line_segment(
                [
                    pos2(area.center().x, area.top()),
                    pos2(area.center().x, area.bottom()),
                ],
                stroke(Color32::WHITE, 0.4),
            );
            // Input (x) against output (y), both -1 … 1: the line of no drive, and the bent curve.
            let to = |x: f32, y: f32| {
                pos2(
                    area.center().x + x * area.width() / 2.0,
                    area.center().y - y.clamp(-1.0, 1.0) * area.height() / 2.0,
                )
            };
            painter.line_segment([to(-1.0, -1.0), to(1.0, 1.0)], stroke(Color32::WHITE, 0.5));
            let g = 1.0 + drive * 9.0;
            let bent: Vec<Pos2> = (0..=60)
                .map(|i| {
                    let x = i as f32 / 30.0 - 1.0;
                    to(
                        x,
                        if drive > 0.001 {
                            (x * g).tanh() / g.sqrt()
                        } else {
                            x
                        },
                    )
                })
                .collect();
            painter.add(Shape::line(bent, stroke(filter_color(which), 1.6)));
            readout(format!("DRIVE {}", percent(drive)));
        }
        // Fat: the low end the filters leave out is added back below about 140 Hz.
        d::FAT => {
            let x = at(rect, 140.0, 0.0).x;
            let area = Rect::from_min_max(rect.left_top(), pos2(x, rect.bottom()));
            painter.rect_filled(
                area,
                0.0,
                fade(Color32::WHITE.gamma_multiply(0.16), strength),
            );
            painter.line_segment(
                [pos2(x, rect.top()), pos2(x, rect.bottom())],
                stroke(Color32::WHITE, 0.8),
            );
            // The share added: a bar as tall as the setting.
            let height = rect.height() * 0.8 * p[d::FAT];
            let bar = Rect::from_min_max(
                pos2(rect.left() + m.t() * 3.0, rect.bottom() - height),
                pos2(x - m.t() * 3.0, rect.bottom()),
            );
            painter.rect_filled(
                bar,
                0.0,
                fade(Color32::WHITE.gamma_multiply(0.45), strength),
            );
            readout(format!("FAT {}", percent(p[d::FAT])));
        }
        // Pan: how loud the wet signal is in each ear (equal power).
        d::PAN => {
            let theta = p[d::PAN] * 0.5 * std::f32::consts::PI;
            let gains = [theta.cos(), theta.sin()].map(|g| (std::f32::consts::SQRT_2 * g).min(1.4));
            let side = rect.height() * 0.7;
            let area = Rect::from_center_size(rect.center(), vec2(side * 1.4, side));
            plate(rect);
            for (i, gain) in gains.iter().enumerate() {
                let w = area.width() * 0.3;
                let x = area.center().x + (i as f32 - 0.5) * area.width() * 0.45;
                let height = area.height() * 0.8 * gain / 1.4;
                let bar = Rect::from_min_max(
                    pos2(x - w / 2.0, area.bottom() - height),
                    pos2(x + w / 2.0, area.bottom()),
                );
                painter.rect_filled(bar, 0.0, fade(BLUE.lerp_to_gamma(YELLOW, 0.5), strength));
                text(
                    pos2(x, area.top() + m.t() * 2.0),
                    Align2::CENTER_TOP,
                    ["L", "R"][i].to_owned(),
                    soft,
                );
            }
            let pan = ((p[d::PAN] - 0.5) * 200.0).round() as i32;
            readout(match pan {
                0 => "PAN C".to_owned(),
                n if n < 0 => format!("PAN L{}", -n),
                n => format!("PAN R{n}"),
            });
        }
        // Dry/wet: the filtered curve at full wet against the flat line of the dry signal.
        d::DRY_WET => {
            plate(rect);
            let mut all = *p;
            all[d::DRY_WET] = 1.0;
            painter.add(Shape::line(
                curve(scene, &all, 2),
                stroke(Color32::WHITE, 0.7),
            ));
            let zero = at(rect, 20.0, 0.0).y;
            painter.line_segment(
                [pos2(rect.left(), zero), pos2(rect.right(), zero)],
                stroke(Color32::WHITE, 0.7),
            );
            painter.add(Shape::line(curve(scene, p, 2), stroke(Color32::WHITE, 1.8)));
            readout(format!("WET {}", percent(p[d::DRY_WET])));
        }
        // Level: the 0 dB line and the line the curves are lifted or lowered to.
        d::LEVEL => {
            plate(rect);
            let db = d::level_db(p);
            for (level, width) in [(0.0, 0.7), (db, 1.8)] {
                let y = at(rect, 20.0, level).y;
                painter.line_segment(
                    [pos2(rect.left(), y), pos2(rect.right(), y)],
                    stroke(Color32::WHITE, width),
                );
            }
            text(
                pos2(
                    rect.left() + m.t() * 4.0,
                    at(rect, 20.0, 0.0).y - m.t() * 2.0,
                ),
                Align2::LEFT_BOTTOM,
                "0 dB".to_owned(),
                soft,
            );
            readout(format!("LEVEL {db:+.1} dB"));
        }
        // Drift: the stretch the cut-offs sway over.
        d::DRIFT => {
            for which in (0..2).filter(|&w| scene.drawn[w]) {
                let hz = d::cutoff_of(p, which) * scene.moves[which].exp2();
                let reach = p[d::DRIFT] * d::DRIFT_OCTAVES;
                let (a, b) = (
                    at(rect, hz * (-reach).exp2(), 0.0).x,
                    at(rect, hz * reach.exp2(), 0.0).x,
                );
                let band =
                    Rect::from_min_max(pos2(a, rect.top()), pos2(b.max(a + 2.0), rect.bottom()));
                painter.rect_filled(
                    band,
                    0.0,
                    fade(filter_color(which).gamma_multiply(0.3), strength),
                );
            }
            readout(format!("DRIFT {}", percent(p[d::DRIFT])));
        }
        // Key: where the cut-off stands for a low and for a high note.
        d::KEY => {
            plate(rect);
            for which in (0..2).filter(|&w| scene.drawn[w]) {
                let base = d::cutoff_of(p, which);
                for (note, name) in [(36.0_f32, "C2"), (96.0, "C7")] {
                    let octaves = (note - 60.0) / 12.0 * p[d::KEY];
                    let x = at(rect, base * octaves.exp2(), 0.0).x;
                    painter.line_segment(
                        [pos2(x, rect.top()), pos2(x, rect.bottom())],
                        stroke(filter_color(which), 0.9),
                    );
                    if which == sel {
                        text(
                            pos2(x + m.t() * 3.0, rect.bottom() - m.t() * 14.0),
                            Align2::LEFT_BOTTOM,
                            name.to_owned(),
                            soft,
                        );
                    }
                }
            }
            readout(format!("KEY {}", percent(p[d::KEY])));
        }
        // Balance: how much of the sound goes through each filter.
        d::P_BAL => {
            let gains = d::balance_gains(p[d::P_BAL]);
            let side = rect.height() * 0.7;
            let area = Rect::from_center_size(rect.center(), vec2(side * 1.4, side));
            plate(rect);
            for (which, gain) in gains.iter().enumerate() {
                let w = area.width() * 0.3;
                let x = area.center().x + (which as f32 - 0.5) * area.width() * 0.45;
                let height = area.height() * 0.8 * gain;
                let bar = Rect::from_min_max(
                    pos2(x - w / 2.0, area.bottom() - height),
                    pos2(x + w / 2.0, area.bottom()),
                );
                painter.rect_filled(bar, 0.0, fade(filter_color(which), strength));
                text(
                    pos2(x, area.top() + m.t() * 2.0),
                    Align2::CENTER_TOP,
                    format!("{}", which + 1),
                    soft,
                );
            }
            readout(format!(
                "BAL {}",
                ((p[d::P_BAL] - 0.5) * 200.0).round() as i32
            ));
        }
        // The envelope: its four stages, and where it carries the cut-off at its peak.
        d::ENV_AMOUNT
        | d::ATTACK
        | d::DECAY
        | d::SUSTAIN
        | d::RELEASE
        | d::ATTACK_SKEW
        | d::DECAY_SKEW
        | d::RELEASE_SKEW => {
            envelope(ui, cx, scene, held, strength);
        }
        _ => {}
    }
}

/// The envelope plate (Attack, Decay, Sustain, Release as a curve with a short hold before the release), over the picture's
/// upper left; for the amount, a guide at the cut-off the envelope's peak reaches as well.
fn envelope(ui: &mut Ui, cx: &UiCtx, scene: &Scene, held: usize, strength: f32) {
    let (m, colors) = (cx.m, &cx.theme.colors);
    let rect = scene.rect;
    let painter = ui.painter().with_clip_rect(rect);
    let p = scene.params;
    let stroke = |c: Color32, w: f32| Stroke::new(m.t() * w, fade(c, strength));
    let soft = fade(colors.text.to_color32().gamma_multiply(0.55), strength);
    let ink = fade(colors.text.to_color32(), strength);
    painter.rect_filled(
        rect,
        0.0,
        Color32::from_black_alpha((150.0 * strength) as u8),
    );
    // The time axis is squeezed (square roots) so that a 1 ms attack and a 5 s release both show.
    let seconds = |i: usize| honeydew_audio::wavetable_osc::envelope_seconds(p[i]);
    let widths = [
        seconds(d::ATTACK).sqrt(),
        seconds(d::DECAY).sqrt(),
        0.7,
        seconds(d::RELEASE).sqrt(),
    ];
    let total: f32 = widths.iter().sum();
    let area = Rect::from_min_max(
        pos2(
            rect.left() + rect.width() * 0.08,
            rect.top() + rect.height() * 0.22,
        ),
        pos2(
            rect.right() - rect.width() * 0.08,
            rect.bottom() - rect.height() * 0.12,
        ),
    );
    let sustain = p[d::SUSTAIN].clamp(0.0, 1.0);
    let x = |t: f32| area.left() + area.width() * t / total;
    let y = |level: f32| area.bottom() - area.height() * level;
    // Each stage as its skew bends it (a straight line at the middle): rising attack, falling decay and release.
    let skew = |i: usize| p[i];
    let steps = 24;
    let mut line: Vec<Pos2> = Vec::new();
    for i in 0..=steps {
        let f = i as f32 / steps as f32;
        line.push(pos2(
            x(widths[0] * f),
            y(honeydew_audio::wavetable_osc::rise(f, skew(d::ATTACK_SKEW))),
        ));
    }
    for i in 1..=steps {
        let f = i as f32 / steps as f32;
        let level = sustain
            + (1.0 - sustain) * honeydew_audio::wavetable_osc::fall(1.0 - f, skew(d::DECAY_SKEW));
        line.push(pos2(x(widths[0] + widths[1] * f), y(level)));
    }
    line.push(pos2(x(widths[0] + widths[1] + widths[2]), y(sustain)));
    for i in 1..=steps {
        let f = i as f32 / steps as f32;
        let level = sustain * honeydew_audio::wavetable_osc::fall(1.0 - f, skew(d::RELEASE_SKEW));
        line.push(pos2(x(total - widths[3] * (1.0 - f)), y(level)));
    }
    let mut fill = line.clone();
    fill.push(pos2(x(total), y(0.0)));
    fill.push(pos2(x(0.0), y(0.0)));
    painter.add(Shape::convex_polygon(
        fill,
        fade(Color32::WHITE.gamma_multiply(0.12), strength),
        Stroke::NONE,
    ));
    painter.add(Shape::line(line, stroke(Color32::WHITE, 1.6)));
    // The stage being turned is named and marked.
    let name = |i: usize| match i {
        d::ATTACK => "ATTACK",
        d::DECAY => "DECAY",
        d::SUSTAIN => "SUSTAIN",
        d::RELEASE => "RELEASE",
        d::ATTACK_SKEW => "ATTACK SKEW",
        d::DECAY_SKEW => "DECAY SKEW",
        d::RELEASE_SKEW => "RELEASE SKEW",
        _ => "ENV",
    };
    let value = match held {
        d::ATTACK_SKEW | d::DECAY_SKEW | d::RELEASE_SKEW => {
            signed(((p[held] - 0.5) * 200.0).round())
        }
        d::SUSTAIN => format!("{}%", (sustain * 100.0).round() as i32),
        d::ENV_AMOUNT => format!("{}", ((p[d::ENV_AMOUNT] - 0.5) * 200.0).round() as i32),
        i => {
            let s = seconds(i);
            if s < 1.0 {
                format!("{:.0} ms", s * 1000.0)
            } else {
                format!("{s:.2} s")
            }
        }
    };
    painter.text(
        pos2(rect.right() - m.t() * 4.0, rect.top() + m.t() * 3.0),
        Align2::RIGHT_TOP,
        format!("{} {value}", name(held)),
        m.font_id(FontSize::Pt10),
        ink,
    );
    let stage = match stage_of(held) {
        1 => Some((0.0, widths[0])),
        2 => Some((widths[0], widths[0] + widths[1])),
        3 => Some((total - widths[3], total)),
        _ => None,
    };
    if let Some((from, to)) = stage {
        painter.rect_filled(
            Rect::from_min_max(pos2(x(from), area.top()), pos2(x(to), area.bottom())),
            0.0,
            fade(filter_color(scene.selected).gamma_multiply(0.25), strength),
        );
    }
    if held == d::SUSTAIN {
        painter.line_segment(
            [
                pos2(area.left(), y(sustain)),
                pos2(area.right(), y(sustain)),
            ],
            stroke(filter_color(scene.selected), 1.0),
        );
    }
    if held == d::ENV_AMOUNT {
        // Where the envelope's peak takes the cut-offs (and the line is on the picture's own axis below the plate).
        let octaves = (p[d::ENV_AMOUNT] * 2.0 - 1.0) * d::ENV_OCTAVES;
        for which in (0..2).filter(|&w| scene.drawn[w]) {
            let from = d::cutoff_of(p, which);
            let to = at(rect, from * octaves.exp2(), 0.0).x;
            let here = at(rect, from, 0.0).x;
            let yy = rect.top() + rect.height() * (0.1 + 0.06 * which as f32);
            painter.line_segment(
                [pos2(here, yy), pos2(to, yy)],
                stroke(filter_color(which), 1.4),
            );
            painter.circle_filled(
                pos2(to, yy),
                m.t() * 2.5,
                fade(filter_color(which), strength),
            );
        }
        painter.text(
            pos2(area.left(), rect.top() + m.t() * 3.0),
            Align2::LEFT_TOP,
            "cut-off at the peak".to_owned(),
            m.font_id(FontSize::Pt8),
            soft,
        );
    }
}
