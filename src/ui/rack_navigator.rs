//! The rack's navigator bar (design stage): a slim bar over the rack's bottom edge with one pill per module, in rack order
//! from left to right, each marked by a three-letter code. Dragging along the bar scrolls the rack up and down and snaps
//! from pill to pill with a tick; a tap on a pill scrolls the rack to that module (and unfolds it if it is folded; it folds
//! again once it has left the view). The transport's navigator button shows and hides it in the rack view as it does
//! the playlist's bar.
//!
//! This file has the codes and the look; the gestures follow once the picture is judged.

use eframe::egui::{Align2, Color32, Mesh, Rect, Shape, Stroke, StrokeKind, Ui, pos2, vec2};

use crate::metrics::{FontSize, Metrics};
use crate::ui::UiCtx;

/// The bar's height and its inset from the rack's sides and bottom, in U.
pub const BAR_H: f32 = 1.5;
const INSET: f32 = 0.3;
const PAD: f32 = 0.2;
const GAP: f32 = 0.12;
const CORNER: f32 = 0.45;
/// The narrowest a pill gets before the bar scrolls sideways, in U.
pub const MIN_PILL_U: f32 = 1.25;

/// The three-letter code of module type `id` for its pill: short, and different for every module type that can be added.
pub fn code(id: u16) -> &'static str {
    match id {
        0 => "MIN",
        1 => "DWS",
        2 => "GMS",
        3 => "EQU",
        4 => "MFX",
        5 | 28 => "LIM",
        6 => "DIS",
        7 => "GEQ",
        8 => "CMP",
        9 => "FLT",
        10 | 29 => "DUC",
        11 => "CHO",
        12 | 32 => "REV",
        13 => "FLA",
        14 => "PHA",
        15 => "STE",
        16 => "TRD",
        18 => "TAD",
        19 => "TRB",
        20 => "LEV",
        23 => "SSW",
        24 => "TUN",
        25 => "PIT",
        26 => "ANA",
        27 => "GAT",
        30 => "TEQ",
        33 => "SLI",
        34 => "SPA",
        35 => "RV2",
        36 => "MBC",
        39 => "3XO",
        40 => "CMB",
        41 => "WSH",
        42 => "TSP",
        43 => "WOF",
        44 => "SPR",
        45 => "PI2",
        46 => "TRE",
        47 => "NEC",
        48 => "TRN",
        49 => "RND",
        50 => "SCA",
        51 => "ARP",
        52 => "SFP",
        1000 | 1001 => "PLG",
        1002 => "LRV",
        1003 => "LLM",
        1004 => "DEQ",
        1005 => "MOD",
        1006 => "DES",
        1007 => "DEN",
        1008 => "HTM",
        1009 => "SNK",
        1010 => "MSG",
        1011 => "WOS",
        1012 => "FMM",
        1013 => "DFL",
        _ => "???",
    }
}

/// One module's pill.
#[derive(Clone, Copy, Debug)]
pub struct Pill {
    pub code: &'static str,
    /// The module's card is folded (the pill is an outline).
    pub folded: bool,
    /// The card is in the rack's view now (a soft fill).
    pub in_view: bool,
    /// The card the rack is snapped to (the channel colour).
    pub current: bool,
}

/// The bar's rect in the rack's `area`.
pub fn bar_rect(area: Rect, m: &Metrics) -> Rect {
    let (inset, h) = (m.u(INSET), m.u(BAR_H));
    Rect::from_x_y_ranges(
        area.left() + inset..=area.right() - inset,
        area.bottom() - inset - h..=area.bottom() - inset,
    )
}

/// How far the pills are shifted left (px) so that the current one is in view: none while they all fit, else the current
/// one is centred, as far as the ends allow.
pub fn scroll_of(pills: &[Pill], width: f32, gap: f32, inner: f32) -> f32 {
    let total = pills.len() as f32 * (width + gap) - gap;
    if total <= inner {
        return 0.0;
    }
    let at = pills.iter().position(|p| p.current).unwrap_or(0) as f32;
    (at * (width + gap) + width / 2.0 - inner / 2.0).clamp(0.0, total - inner)
}

/// Draws the bar and its pills in `rect`; `ink` is the channel's colour. The pills are never narrower than
/// [`MIN_PILL_U`]: with more of them than fit, the row slides under the bar's rim so that the current pill stays in view,
/// and the rim's ends fade.
pub fn draw(ui: &mut Ui, cx: &UiCtx, rect: Rect, pills: &[Pill], ink: Color32) {
    let (m, colors) = (cx.m, &cx.theme.colors);
    let painter = ui.painter();
    let corner = m.u(CORNER);
    let background = colors.background.to_color32();
    painter.rect_filled(rect, corner, background);
    painter.rect_stroke(
        rect,
        corner,
        Stroke::new(m.t(), colors.text.to_color32().gamma_multiply(0.25)),
        StrokeKind::Inside,
    );
    if pills.is_empty() {
        return;
    }
    let inner = rect.shrink2(vec2(m.u(PAD), m.u(PAD)));
    let gap = m.u(GAP);
    let width = ((inner.width() + gap) / pills.len() as f32 - gap).max(m.u(MIN_PILL_U));
    let scroll = scroll_of(pills, width, gap, inner.width());
    let painter = painter.with_clip_rect(inner.expand2(vec2(0.0, m.u(PAD))));
    let text = colors.text.to_color32();
    for (i, pill) in pills.iter().enumerate() {
        let left = inner.left() + i as f32 * (width + gap) - scroll;
        let r = Rect::from_min_size(pos2(left, inner.top()), vec2(width, inner.height()));
        if r.right() < inner.left() || r.left() > inner.right() {
            continue;
        }
        let round = r.height() / 2.0;
        let (fill, stroke, ink_text) = if pill.current {
            (ink, Stroke::NONE, Color32::BLACK)
        } else if pill.in_view {
            (
                ink.gamma_multiply(0.28),
                Stroke::new(m.t(), ink.gamma_multiply(0.6)),
                text,
            )
        } else {
            (
                colors.control_fill.to_color32(),
                Stroke::NONE,
                text.gamma_multiply(0.7),
            )
        };
        if pill.folded {
            painter.rect_stroke(
                r,
                round,
                Stroke::new(m.t() * 1.2, ink.gamma_multiply(0.8)),
                StrokeKind::Inside,
            );
        } else {
            painter.rect_filled(r, round, fill);
            if stroke != Stroke::NONE {
                painter.rect_stroke(r, round, stroke, StrokeKind::Inside);
            }
        }
        painter.text(
            r.center(),
            Align2::CENTER_CENTER,
            pill.code,
            m.font_id(FontSize::Pt10),
            if pill.folded {
                text.gamma_multiply(0.8)
            } else {
                ink_text
            },
        );
    }
    // Where pills run on under the rim, the bar's ends fade them out.
    let total = pills.len() as f32 * (width + gap) - gap;
    let fade = m.u(0.9);
    let mut ends = Vec::new();
    if scroll > 0.5 {
        ends.push(true);
    }
    if scroll < total - inner.width() - 0.5 {
        ends.push(false);
    }
    for left_end in ends {
        let (edge, toward) = if left_end {
            (inner.left(), 1.0)
        } else {
            (inner.right(), -1.0)
        };
        let mut mesh = Mesh::default();
        let clear = background.gamma_multiply(0.0);
        for (x, c) in [(edge, background), (edge + toward * fade, clear)] {
            mesh.colored_vertex(pos2(x, inner.top()), c);
            mesh.colored_vertex(pos2(x, inner.bottom()), c);
        }
        mesh.add_triangle(0, 1, 2);
        mesh.add_triangle(1, 3, 2);
        painter.add(Shape::mesh(mesh));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every module type that can be added has its own code, and every code is three characters.
    #[test]
    fn the_codes_are_three_letters_and_do_not_repeat() {
        let mut seen: std::collections::HashMap<&str, u16> = std::collections::HashMap::new();
        for id in 0..=u16::MAX {
            let Some(spec) = crate::params::module_spec(id) else {
                continue;
            };
            let c = code(id);
            assert_eq!(c.chars().count(), 3, "{id} {}", spec.display_name);
            assert_ne!(c, "???", "{id} {}", spec.display_name);
            // The same module under two ids (the old limiter) shares its code; nothing else does.
            if let Some(&other) = seen.get(c) {
                let (a, b) = (
                    crate::params::module_spec(other).unwrap().display_name,
                    spec.display_name,
                );
                assert_eq!(a, b, "{c}: {other} and {id}");
            }
            seen.insert(c, id);
        }
    }
}
