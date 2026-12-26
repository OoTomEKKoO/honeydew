//! A module's sign: a few strokes that show what kind of module it is (a saw for an oscillator, a falling curve for a
//! filter, fading bars for a delay …), drawn in the ink of the text beside it.

use eframe::egui::{Color32, Painter, Pos2, Rect, Shape, Stroke, pos2, vec2};

use crate::metrics::Metrics;

/// What a module does, as far as its sign tells.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Sign {
    Saw,
    Keys,
    Filter,
    Bell,
    Echo,
    Room,
    Knee,
    Clip,
    Wave,
    Steps,
    Notes,
    Gate,
    Width,
    Meter,
    Shape,
    Module,
}

fn sign(type_id: u16) -> Sign {
    match type_id {
        0 | 16 | 23 | 39 | 1009..=1011 | 1017 => sign_of_synth(type_id),
        1 | 2 | 33 | 52 => Sign::Keys,
        9 | 40 | 1013 => Sign::Filter,
        3 | 7 | 30 | 1004 | 1006 => Sign::Bell,
        18 | 19 | 47 => Sign::Echo,
        12 | 32 | 35 | 1002 => Sign::Room,
        5 | 8 | 10 | 28 | 29 | 36 | 1003 | 1015 => Sign::Knee,
        6 | 41 | 1007 => Sign::Clip,
        11 | 13 | 14 | 43 | 46 | 1012 => Sign::Wave,
        24 | 25 | 45 | 48 | 50 => Sign::Steps,
        49 | 51 => Sign::Notes,
        27 | 42 | 1008 | 1016 => Sign::Gate,
        15 | 34 | 44 => Sign::Width,
        20 | 26 => Sign::Meter,
        4 | 1005 | 1014 => Sign::Shape,
        _ => Sign::Module,
    }
}

/// The delay among the low ids and Honeydew's own modules, which are not all oscillators.
fn sign_of_synth(type_id: u16) -> Sign {
    match type_id {
        16 => Sign::Echo,
        1009 => Sign::Notes,
        1010 => Sign::Shape,
        _ => Sign::Saw,
    }
}

/// Draws the sign of module type `type_id` in the middle of `rect`, `edge` points wide.
pub(super) fn paint(
    painter: &Painter,
    m: &Metrics,
    rect: Rect,
    edge: f32,
    type_id: u16,
    color: Color32,
) {
    let area = Rect::from_center_size(rect.center(), vec2(edge, edge * 0.8));
    let at = |x: f32, y: f32| -> Pos2 {
        pos2(
            area.left() + x * area.width(),
            area.bottom() - y * area.height(),
        )
    };
    let stroke = Stroke::new((m.t() * 0.85).max(1.0), color);
    let line = |points: &[(f32, f32)]| {
        let points = points.iter().map(|p| at(p.0, p.1)).collect();
        painter.add(Shape::line(points, stroke));
    };
    let plot = |f: &dyn Fn(f32) -> f32| {
        let points = (0..=24).map(|k| k as f32 / 24.0);
        painter.add(Shape::line(points.map(|x| at(x, f(x))).collect(), stroke));
    };
    let tau = std::f32::consts::TAU;
    match sign(type_id) {
        Sign::Saw => line(&[
            (0.0, 0.1),
            (0.0, 0.9),
            (0.5, 0.1),
            (0.5, 0.9),
            (1.0, 0.1),
            (1.0, 0.9),
        ]),
        Sign::Keys => {
            line(&[(0.0, 0.0), (0.0, 1.0), (1.0, 1.0), (1.0, 0.0), (0.0, 0.0)]);
            line(&[(0.33, 0.0), (0.33, 1.0)]);
            line(&[(0.67, 0.0), (0.67, 1.0)]);
        }
        Sign::Filter => plot(&|x| {
            0.62 + 0.3 * (-((x - 0.55) / 0.12).powi(2)).exp()
                - 0.6 * ((x - 0.58) / 0.42).max(0.0).sqrt()
        }),
        Sign::Bell => plot(&|x| 0.25 + 0.65 * (-((x - 0.5) / 0.17).powi(2)).exp()),
        Sign::Echo => {
            for (k, h) in [1.0f32, 0.68, 0.42, 0.22].into_iter().enumerate() {
                let x = 0.06 + 0.29 * k as f32;
                line(&[(x, 0.5 - h / 2.0), (x, 0.5 + h / 2.0)]);
            }
        }
        Sign::Room => {
            for r in [0.3f32, 0.62, 0.95] {
                let arc = (0..=10).map(|k| {
                    let a = (k as f32 / 10.0 - 0.5) * 1.7;
                    (0.02 + r * a.cos(), 0.5 + r * 0.6 * a.sin())
                });
                line(&arc.collect::<Vec<_>>());
            }
        }
        Sign::Knee => line(&[(0.0, 0.0), (0.5, 0.62), (0.62, 0.7), (1.0, 0.8)]),
        Sign::Clip => plot(&|x| 0.5 + (1.1 * (tau * x).sin()).clamp(-0.42, 0.42)),
        Sign::Wave => plot(&|x| 0.5 + 0.4 * (tau * 1.5 * x).sin()),
        Sign::Steps => line(&[
            (0.0, 0.08),
            (0.33, 0.08),
            (0.33, 0.5),
            (0.67, 0.5),
            (0.67, 0.92),
            (1.0, 0.92),
        ]),
        Sign::Notes => {
            for (x, y) in [(0.0, 0.15), (0.24, 0.5), (0.48, 0.85), (0.72, 0.5)] {
                line(&[(x, y), (x + 0.22, y)]);
            }
        }
        Sign::Gate => line(&[
            (0.0, 0.1),
            (0.0, 0.9),
            (0.3, 0.9),
            (0.3, 0.1),
            (0.6, 0.1),
            (0.6, 0.9),
            (0.9, 0.9),
            (0.9, 0.1),
            (1.0, 0.1),
        ]),
        Sign::Width => {
            line(&[(0.25, 0.85), (0.0, 0.5), (0.25, 0.15)]);
            line(&[(0.75, 0.85), (1.0, 0.5), (0.75, 0.15)]);
            line(&[(0.5, 0.1), (0.5, 0.9)]);
        }
        Sign::Meter => {
            for (x, h) in [(0.1, 0.45), (0.37, 0.95), (0.63, 0.65), (0.9, 0.3)] {
                line(&[(x, 0.0), (x, h)]);
            }
        }
        Sign::Shape => line(&[(0.0, 0.05), (0.35, 0.95), (0.6, 0.45), (1.0, 0.05)]),
        Sign::Module => {
            line(&[(0.1, 0.1), (0.1, 0.9), (0.9, 0.9), (0.9, 0.1), (0.1, 0.1)]);
            line(&[(0.35, 0.5), (0.65, 0.5)]);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every module that can be added has a sign of its kind; only hosted plugins keep the plain one.
    #[test]
    fn every_built_in_module_has_a_sign() {
        for id in 0..=u16::MAX {
            if crate::params::module_spec(id).is_some() && !crate::song::plugin::is_plugin(id) {
                assert_ne!(sign(id), Sign::Module, "module {id}");
            }
        }
    }
}
