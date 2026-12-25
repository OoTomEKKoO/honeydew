//! The playlist's song sections (#80, a Honeydew addition): each tints the track rows' cells over its range in its colour
//! at α [`TINT_ALPHA`], under the clips, and lies as a named band in the row of parts over the loop ([`parts`]), where a
//! tap on it opens its dialog ([`crate::ui::views::section_settings`]) and a tap beside them makes a new one. The ruler's
//! region menu ends with `Section…`, which makes the range's section ([`crate::song::Song::section_at`]).

use eframe::egui::{Align2, Id, Rect, Sense, Ui, vec2};

use crate::song::Section;
use crate::theme::channel_color;
use crate::ui::UiCtx;
use crate::ui::clips::TimeAxis;
use crate::ui::main_screen::TrackRow;
use crate::ui::popup::PopupItem;
use crate::ui::region::{self, RegionOp, TimeRange};
use crate::ui::widgets::gear;

/// The tint's alpha over the rows: only a breath, the parts' row names them.
const TINT_ALPHA: f32 = 0.05;

/// The playlist's region menu: the editors' items ([`region::items`]), then `Section…`.
pub fn region_items(range: TimeRange, playhead: Option<f64>) -> Vec<PopupItem<RegionOp>> {
    let mut items = region::items(range, playhead, false);
    items.push(PopupItem::new(
        RegionOp::Section,
        0,
        items.len(),
        "Section…",
    ));
    items
}

/// Tints the cells of the track `rows` (each with its top, `row_h` tall, the last device pixel the gap) in the clip
/// `grid` over each section's range on `axis`, in its colour at α [`TINT_ALPHA`]: the rows only, not the background
/// below the last one.
pub fn tint(
    ui: &Ui,
    grid: Rect,
    rows: &[(TrackRow, f32)],
    row_h: f32,
    axis: TimeAxis,
    sections: &[Section],
    cx: &UiCtx,
) {
    let (painter, px) = (ui.painter_at(grid), 1.0 / cx.m.ppp());
    for s in sections {
        let color = channel_color(s.hue, cx.theme).to_color32();
        let color = color.gamma_multiply(TINT_ALPHA);
        let x = axis.x(s.start.into())..=axis.x(s.end.into());
        for &(t, top) in rows {
            let cells = Rect::from_x_y_ranges(x.clone(), top..=top + row_h * t.rows() - px);
            painter.rect_filled(cells, 0.0, color);
        }
    }
}

/// What a tap on the song parts' row was on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PartTap {
    /// The section of this index.
    Section(usize),
    /// No section, at this song tick.
    Empty(u32),
}

/// The row of the song's parts over the loop band: each section a band in its colour over its range, with its full colour
/// at its start and its name in what shows of it. Returns a tap on it.
pub fn parts(
    ui: &mut Ui,
    id: Id,
    strip: Rect,
    axis: TimeAxis,
    sections: &[Section],
    cx: &UiCtx,
) -> Option<PartTap> {
    let m = cx.m;
    let response = ui.interact(strip, id, Sense::click());
    let painter = ui.painter_at(strip);
    painter.rect_filled(strip, 0.0, gear::shade(cx, -0.25));
    if sections.is_empty() {
        let room = strip.shrink2(vec2(m.u(0.25), 0.0));
        let quiet = gear::ink(cx, 0.35);
        gear::label(&painter, cx, room, Align2::LEFT_CENTER, "PARTS", 7, quiet);
    }
    let mut hit = None;
    let at = (response.clicked())
        .then(|| response.interact_pointer_pos())
        .flatten();
    for (i, s) in sections.iter().enumerate() {
        let (x0, x1) = (axis.x(s.start.into()), axis.x(s.end.into()));
        if x1 <= strip.left() || x0 >= strip.right() {
            continue;
        }
        let color = channel_color(s.hue, cx.theme).to_color32();
        let gap = m.u(0.03);
        let band = Rect::from_x_y_ranges(x0 + gap..=x1 - gap, strip.y_range())
            .shrink2(vec2(0.0, m.u(0.06)));
        let body = gear::mix(gear::shade(cx, -0.1), color, 0.38);
        painter.rect_filled(band, m.u(0.12), body);
        let start = band.with_max_x((band.left() + m.u(0.12)).min(band.right()));
        painter.rect_filled(start, m.u(0.05), color);
        let seen = Rect::from_x_y_ranges(start.right()..=band.right(), band.y_range());
        let room = seen.intersect(strip).shrink2(vec2(m.u(0.16), 0.0));
        let name = s.name.to_uppercase();
        let ink = gear::ink(cx, 0.92);
        gear::label(&painter, cx, room, Align2::LEFT_CENTER, &name, 8, ink);
        // The last drawn (topmost) one takes the tap.
        if at.is_some_and(|p| (x0..x1).contains(&p.x)) {
            hit = Some(PartTap::Section(i));
        }
    }
    let at = at?;
    crate::haptics::fine(ui.ctx());
    hit.or(Some(PartTap::Empty(axis.tick(at.x).max(0.0) as u32)))
}

/// The range a tap on the empty row at `tick` makes a section over: four bars from the bar there, cut short where the next
/// section starts.
pub fn new_part(sections: &[Section], tick: u32, bar: u32) -> (u32, u32) {
    let start = tick / bar * bar;
    let start = (sections.iter().map(|s| s.end))
        .filter(|&end| end <= tick)
        .fold(start, u32::max);
    let end = (sections.iter().map(|s| s.start))
        .filter(|&s| s > start)
        .fold(start + 4 * bar, u32::min);
    (start, end)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_new_part_is_four_bars_or_what_the_next_one_leaves() {
        let part = |start, end| Section {
            start,
            end,
            name: String::new(),
            hue: 0.0,
        };
        assert_eq!(new_part(&[], 1100, 512), (1024, 3072));
        let sections = [part(0, 700), part(2048, 4096)];
        assert_eq!(new_part(&sections, 1100, 512), (1024, 2048));
        // In the bar another part ends in, it starts there.
        assert_eq!(new_part(&sections, 800, 512), (700, 2048));
    }
}
