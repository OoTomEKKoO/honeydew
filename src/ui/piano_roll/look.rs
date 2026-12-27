//! The roll in the studio gear look (owner, `prototypes/midi/`: `6_tasten.png` B and `7_block.png`): matt notes with a
//! little roundness whose depth is their velocity, a real piano's ivory and black with every key as high as its row, and
//! the project's scale shown by the rows alone.

use eframe::egui::{Align2, Color32, Painter, Rect, Stroke, StrokeKind, pos2, vec2};

use super::notes::{Geom, Ghost, TOP_KEY, note};
use super::{LABEL_GAP, PIANO_BLACK, Rows, SLIDE_ARROW, label_font, paint_slide};
use crate::metrics::Metrics;
use crate::song::Event;
use crate::theme::look::Piano;
use crate::theme::{Rgba, channel_color};
use crate::ui::UiCtx;
use crate::ui::graph_lane::{self, Prop};
use crate::ui::keyboard::{key_name, octave_label};
use crate::ui::widgets::gear;

/// A note's corners, in U.
const ROUND: f32 = 0.1;
/// The ivory keys from left to right, and the black ones.
const IVORY: [Color32; 2] = [
    Color32::from_rgb(0x9d, 0xa1, 0xa9),
    Color32::from_rgb(0xbf, 0xc2, 0xc8),
];
const EBONY: [Color32; 2] = [
    Color32::from_rgb(0x15, 0x16, 0x1a),
    Color32::from_rgb(0x24, 0x26, 0x2c),
];

pub(super) fn black(key: u8) -> bool {
    matches!(key % 12, 1 | 3 | 6 | 8 | 10)
}

/// The channel's colour as the editors with a block use it: a shade calmer than the theme's.
pub(super) fn calm(color: Rgba) -> Color32 {
    crate::ui::drums::calm(color.to_color32())
}

/// A note's tone at `velocity`: from deep to full.
pub(super) fn tone(cx: &UiCtx, ink: Color32, velocity: u8) -> Color32 {
    let v = f32::from(velocity) / 255.0;
    gear::mix(gear::shade(cx, -0.25), ink, 0.32 + 0.6 * v)
}

/// The notes over the grid, as [`super::paint_notes`]: the other clips' as outlines, the clip's own matt, those sounding
/// at the content tick `now` bright, the chosen ones with a light rim, each with its name while it has the room.
#[allow(clippy::too_many_arguments)]
pub(super) fn notes(
    painter: &Painter,
    g: &Geom,
    (events, selected): (&[Event], &[bool]),
    ghosts: &[Ghost],
    past: Option<Rect>,
    now: Option<f64>,
    (color, middle_c_is_c4): (Rgba, bool),
    cx: &UiCtx,
) {
    let m = cx.m;
    let px = 1.0 / m.ppp();
    let view = painter.clip_rect();
    // A hair of the grid stays between neighbours.
    let cell = |r: Rect| {
        let r = r.shrink2(vec2(px, 1.5 * px));
        r.with_max_x(r.right().max(r.left() + 2.0 * px))
    };
    let round = |r: Rect| m.u(ROUND).min(r.height() * 0.3).min(r.width() * 0.3);
    for r in ghosts.iter().map(|ghost| (cell(ghost.rect(g)), ghost.hue)) {
        let ink = channel_color(r.1, cx.theme).to_color32();
        let line = Stroke::new(1.3 * px, ink.gamma_multiply(0.4));
        painter.rect_filled(r.0, round(r.0), ink.gamma_multiply(0.05));
        painter.rect_stroke(r.0, round(r.0), line, StrokeKind::Inside);
    }
    if let Some(past) = past {
        painter.rect_filled(past, 0.0, Color32::from_black_alpha(70));
    }
    let ink = calm(color);
    let font = label_font(g, m);
    let (dark, light) = (gear::shade(cx, -0.75), cx.theme.colors.text.to_color32());
    for (i, e) in events.iter().enumerate() {
        let (Some(r), Some((pos, len, _))) = (g.note_rect(e), note(e)) else {
            continue;
        };
        let r = cell(r);
        if !view.intersects(r) {
            continue;
        }
        let &Event::Note {
            key,
            velocity,
            slide,
            ..
        } = e
        else {
            continue;
        };
        let sounds = now.is_some_and(|now| (pos..pos + len).contains(&now));
        let mut fill = tone(cx, ink, velocity);
        if sounds {
            fill = gear::mix(fill, light, 0.5);
        }
        let round = round(r);
        let sunk = crate::ui::sheet::styled(cx);
        if sunk {
            plate(painter, cx, r, round, fill);
        } else {
            painter.rect_filled(r, round, fill);
        }
        // Matt: a breath of light on the upper edge, one of shade under it.
        let (x0, x1) = (r.left() + round, r.right() - round);
        if !sunk && x1 > x0 && r.height() > m.u(0.2) {
            let line = |y: f32, h: f32, c: Color32| {
                painter.rect_filled(Rect::from_x_y_ranges(x0..=x1, y..=y + h), 0.0, c);
            };
            line(r.top(), px, Color32::from_white_alpha(30));
            line(
                r.bottom() - 1.5 * px,
                1.5 * px,
                Color32::from_black_alpha(60),
            );
        }
        if slide {
            paint_slide(painter, r, dark, m);
        }
        if selected.get(i) == Some(&true) {
            let rim = Stroke::new(m.u(0.05).max(px), light);
            painter.rect_stroke(r, round, rim, StrokeKind::Outside);
        }
        if let Some(font) = &font {
            let gap = m.u(0.16);
            let left = gap + if slide { SLIDE_ARROW * r.height() } else { 0.0 };
            let bright = velocity > 90 || sounds;
            let name = if bright {
                dark
            } else {
                light.gamma_multiply(0.75)
            };
            let text = painter.layout_no_wrap(
                key_name(key, true, middle_c_is_c4),
                eframe::egui::FontId::new(font.size * 0.85, font.family.clone()),
                name,
            );
            if left + text.size().x + gap * 0.5 <= r.width() {
                let at = pos2(r.left() + left, r.center().y - text.size().y / 2.0);
                painter.galley(at, text, name);
            }
        }
    }
}

/// A note on the field of the housing: a plate of its colour as the drum editor's hits, its upper edge lit, its shadow on
/// the metal under it.
fn plate(painter: &Painter, cx: &UiCtx, r: Rect, round: f32, fill: Color32) {
    let t = cx.m.t();
    let shadow = r.translate(vec2(0.0, 0.35 * t));
    painter.rect_filled(shadow, round, Color32::from_black_alpha(90));
    let bg = cx.theme.colors.background.to_color32();
    let (top, foot) = (
        gear::mix(fill, Color32::WHITE, 0.05),
        gear::mix(fill, bg, 0.24),
    );
    gear::slab(painter, r, round, top, foot);
    let w = (r.width() - 2.0 * round).max(0.0);
    let edge = Rect::from_min_size(r.min + vec2(round, 0.0), vec2(w, 0.35 * t));
    painter.rect_filled(edge, 0.0, Color32::from_white_alpha(70));
}

/// The piano at the left of the grid: a row of ivory or black per key, whole, each as high as its lane; the C's say
/// their octave, with `key_names` the others their name, and a key that sounds is lit.
pub(super) fn keys(
    painter: &Painter,
    keys: Rect,
    g: &Geom,
    (middle_c_is_c4, key_names): (bool, bool),
    rows: &Rows,
    color: Rgba,
    cx: &UiCtx,
) {
    let m = cx.m;
    let px = 1.0 / m.ppp();
    painter.rect_filled(keys, 0.0, gear::shade(cx, -0.6));
    let face = keys.with_max_x(keys.right() - m.u(0.06));
    let font = label_font(g, m);
    let light = calm(color);
    for key in g.key(keys.bottom()).unwrap_or(0)..=g.key(keys.top()).unwrap_or(TOP_KEY) {
        let r = Rect::from_x_y_ranges(face.x_range(), g.y(key)..=g.y(key) + g.row_h);
        let [left, right] = match cx.theme.look.as_ref().map(|l| l.piano) {
            None | Some(Piano::Piano) => {
                if black(key) {
                    EBONY
                } else {
                    IVORY
                }
            }
            // Lit from its far end as those are, of the theme's own colours.
            Some(_) => {
                let c = &cx.theme.colors;
                let own = if black(key) { c.black_key } else { c.white_key };
                let own = own.to_color32();
                [gear::tone(own, -0.1), gear::tone(own, 0.08)]
            }
        };
        gear::wash(painter, r, left, right);
        let line = if black(key) {
            Color32::from_white_alpha(18)
        } else {
            Color32::from_black_alpha(110)
        };
        painter.rect_filled(r.with_min_y(r.bottom() - px), 0.0, line);
        if crate::ui::sheet::styled(cx) {
            // Its upper edge catches the light, a gap parts it from the next, as the field's rows.
            let edge = r.with_max_y(r.top() + (0.3 * m.t()).max(px));
            painter.rect_filled(edge, 0.0, Color32::from_white_alpha(26));
            let gap = r.with_min_y(r.bottom() - (0.5 * m.t()).max(px));
            painter.rect_filled(gap, 0.0, gear::floor(cx));
        }
        if rows.lit[usize::from(key)] {
            painter.rect_filled(r, 0.0, light.gamma_multiply(0.38));
            let edge = r.with_min_x(r.right() - m.u(0.12));
            painter.rect_filled(edge.shrink2(vec2(0.0, 2.0 * px)), 0.0, light);
        }
        let text = match key % 12 {
            0 => octave_label(key, middle_c_is_c4),
            _ if key_names => key_name(key, false, middle_c_is_c4),
            _ => continue,
        };
        if let Some(font) = &font {
            // By the key's own tone: a theme may have its naturals dark.
            let ink = match crate::theme::look::luma(right.into()) < 0.45 {
                true => gear::ink(cx, 0.6),
                false => PIANO_BLACK,
            };
            let font = eframe::egui::FontId::new(font.size * 0.85, font.family.clone());
            let at = pos2(r.right() - m.u(LABEL_GAP + 0.14), r.center().y);
            painter.text(at, Align2::RIGHT_CENTER, text, font, ink);
        }
    }
    // The piano stands over the grid: its shade falls on it.
    let shade = Rect::from_min_size(keys.right_top(), vec2(m.u(0.16), keys.height()));
    let over = painter.with_clip_rect(painter.clip_rect().union(shade));
    gear::wash(
        &over,
        shade,
        Color32::from_black_alpha(110),
        Color32::TRANSPARENT,
    );
}

/// One note's bar on the `VALUES` page, `x` its start and its end: a slim lit column with a metal cap.
pub(super) fn value_bar(
    painter: &Painter,
    cx: &UiCtx,
    (prop, value): (Prop, u16),
    (x0, x1): (f32, f32),
    values: Rect,
    (ink, chosen): (Color32, bool),
) {
    let m: &Metrics = cx.m;
    let w = (x1 - x0 - 1.0 / m.ppp()).clamp(m.u(0.12), m.u(0.42));
    let ink = if chosen {
        gear::mix(ink, cx.theme.colors.text.to_color32(), 0.45)
    } else {
        ink
    };
    let x = eframe::egui::Rangef::new(x0 + m.t() * 0.5, x0 + w);
    graph_lane::gear_bar(painter, cx, prop, value, x, values, ink);
}
