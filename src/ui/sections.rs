//! The playlist's song sections (#80, a Honeydew addition): each tints the track rows' cells over its range in its colour
//! at α [`TINT_ALPHA`], under the clips, and lies as a named band in the row of parts over the loop ([`PartsRow`]), where a
//! tap on it opens its dialog ([`crate::ui::views::section_settings`]) and a tap beside them makes a new one. The ruler's
//! region menu ends with `Section…`, which makes the range's section ([`crate::song::Song::section_at`]).

use eframe::egui::{Align2, Color32, Id, Pos2, Rangef, Rect, Sense, Ui, vec2};

use crate::haptics::Kind;
use crate::song::Section;
use crate::theme::channel_color;
use crate::ui::UiCtx;
use crate::ui::clips::TimeAxis;
use crate::ui::gesture;
use crate::ui::main_screen::TrackRow;
use crate::ui::piano_roll::notes::snap_round;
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
    // In the app's look the parts sit in their own row alone.
    if crate::ui::sheet::styled(cx) {
        return;
    }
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

/// What a finger on a part holds: the part, or one of its ends.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Hold {
    Start,
    End,
    Whole,
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Press {
    part: usize,
    hold: Hold,
    origin: Pos2,
    /// The part's range as the finger found it.
    was: (u32, u32),
    moved: bool,
}

/// The row's touch.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PartsRow {
    press: Option<Press>,
    /// The word PARTS stands beside the row: the empty one does not say it again.
    pub named: bool,
}

/// What the row did in a frame.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PartsOutput {
    pub tap: Option<PartTap>,
    /// This section now lies over this range.
    pub moved: Option<(usize, u32, u32)>,
}

/// How far into a part its ends are held, in U (at most a quarter of the part, so that its middle can be held).
const END_TOUCH: f32 = 0.5;

impl PartsRow {
    /// A finger holds a part: the touch is not the playlist's scroll.
    pub fn busy(&self) -> bool {
        self.press.is_some()
    }

    /// The row of the song's parts over the loop band: each section a strip of tape in its colour over its whole range, with
    /// its name and its length in bars of `bar` ticks. A tap on one or beside them is reported. A drag moves the
    /// part alone (the clips under it stay where they are) to the place free for it nearest the finger, on the Snap
    /// `grid`; at one of its ends it changes its length up to its neighbour.
    #[allow(clippy::too_many_arguments)]
    pub fn show(
        &mut self,
        ui: &mut Ui,
        id: Id,
        strip: Rect,
        axis: TimeAxis,
        (grid, bar): (Option<f64>, u32),
        sections: &[Section],
        cx: &UiCtx,
    ) -> PartsOutput {
        let m = cx.m;
        let mut out = PartsOutput::default();
        let response = ui.interact(strip, id, Sense::click_and_drag());
        let (pressed, down, pos, two) = ui.input(|i| {
            let p = &i.pointer;
            let two = i.multi_touch().is_some_and(|t| t.num_touches > 1);
            let down = p.primary_down() && i.focused;
            (p.primary_pressed(), down, p.interact_pos(), two)
        });
        let ends = |s: &Section| (axis.x(s.start.into()), axis.x(s.end.into()));
        // The last drawn (topmost) one takes the touch.
        let under = |x: f32| {
            (sections.iter()).rposition(|s| {
                let (x0, x1) = ends(s);
                (x0..x1).contains(&x)
            })
        };
        if pressed
            && response.is_pointer_button_down_on()
            && let Some(origin) = pos
            && let Some(part) = under(origin.x)
        {
            let s = &sections[part];
            let (x0, x1) = ends(s);
            let reach = m.u(END_TOUCH).min((x1 - x0) / 4.0);
            let hold = match origin.x {
                x if x < x0 + reach => Hold::Start,
                x if x > x1 - reach => Hold::End,
                _ => Hold::Whole,
            };
            self.press = Some(Press {
                part,
                hold,
                origin,
                was: (s.start, s.end),
                moved: false,
            });
        }
        if response.clicked()
            && !self.press.is_some_and(|p| p.moved)
            && let Some(p) = response.interact_pointer_pos()
        {
            crate::haptics::fine(ui.ctx());
            out.tap = Some(match under(p.x) {
                Some(i) => PartTap::Section(i),
                None => PartTap::Empty(axis.tick(p.x).max(0.0) as u32),
            });
        }
        let mut travel = 0.0;
        if let Some(press) = &mut self.press
            && let Some(p) = pos
            && press.part < sections.len()
        {
            let now = (sections[press.part].start, sections[press.part].end);
            if two {
                // A second finger ends the drag and puts the part back.
                out.moved = (press.moved && now != press.was).then_some((
                    press.part,
                    press.was.0,
                    press.was.1,
                ));
                self.press = None;
            } else {
                travel = p.x - press.origin.x;
                if !press.moved && down && travel.abs() > m.u(gesture::CALM_U) * 0.5 {
                    press.moved = true;
                    crate::haptics::play(ui.ctx(), Kind::DragStart);
                }
                if press.moved {
                    let ticks = axis.tick(p.x) - axis.tick(press.origin.x);
                    let to = dragged(sections, press, ticks, grid);
                    if to != now {
                        crate::haptics::fine(ui.ctx());
                        out.moved = Some((press.part, to.0, to.1));
                    }
                    if !down {
                        crate::haptics::play(ui.ctx(), Kind::DragEnd);
                    }
                }
            }
        }
        if !down {
            self.press = None;
        }
        self.paint(ui, strip, axis, bar, sections, out.moved, travel, cx);
        out
    }

    #[allow(clippy::too_many_arguments)]
    fn paint(
        &self,
        ui: &Ui,
        strip: Rect,
        axis: TimeAxis,
        bar: u32,
        sections: &[Section],
        moved: Option<(usize, u32, u32)>,
        travel: f32,
        cx: &UiCtx,
    ) {
        let m = cx.m;
        let painter = ui.painter_at(strip);
        let trough = match crate::ui::sheet::styled(cx) {
            true => gear::milled_row(&painter, cx, strip),
            false => {
                painter.rect_filled(strip, 0.0, gear::shade(cx, -0.5));
                strip
            }
        };
        let painter = painter.with_clip_rect(painter.clip_rect().intersect(trough));
        if sections.is_empty() && !self.named {
            let room = strip.shrink2(vec2(m.u(0.25), 0.0));
            let quiet = gear::ink(cx, 0.35);
            gear::label(&painter, cx, room, Align2::LEFT_CENTER, "PARTS", 7, quiet);
        }
        let held = self.press.filter(|p| p.moved);
        let order = (0..sections.len())
            .filter(|&i| held.is_none_or(|p| p.part != i))
            .chain(held.map(|p| p.part));
        for i in order {
            let Some(s) = sections.get(i) else { continue };
            let (start, end) = match moved {
                Some((j, start, end)) if j == i => (start, end),
                _ => (s.start, s.end),
            };
            let up = held.filter(|p| p.part == i);
            let mut x = Rangef::new(axis.x(start.into()), axis.x(end.into()));
            // The whole part follows the finger between two steps, a little: it is held, not switched.
            if let Some(p) = up.filter(|p| p.hold == Hold::Whole) {
                let at = axis.x(p.was.0.into()) + travel;
                let lean = (at - x.min).clamp(-m.u(0.35), m.u(0.35));
                x = Rangef::new(x.min + lean, x.max + lean);
            }
            if x.max <= strip.left() || x.min >= strip.right() {
                continue;
            }
            let color = channel_color(s.hue, cx.theme).to_color32();
            let field =
                Rect::from_x_y_ranges(x, trough.y_range()).shrink2(vec2(m.u(0.035), m.u(0.04)));
            if !field.is_positive() {
                continue;
            }
            // A strip of matt tape in the part's colour, written on in dark; under a finger it is lifted off the plate.
            let round = m.u(0.05);
            let tape = gear::mix(color, gear::shade(cx, -0.3), 0.18);
            if up.is_some() {
                let shadow = field.translate(vec2(0.0, m.u(0.06)));
                painter.rect_filled(shadow, round, Color32::from_black_alpha(110));
            }
            let tone = if up.is_some() { 0.1 } else { 0.0 };
            let (lit, low) = (Color32::WHITE, Color32::BLACK);
            gear::slab(
                &painter,
                field,
                round,
                gear::mix(tape, lit, tone + 0.05),
                gear::mix(tape, low, 0.07 - 0.5 * tone),
            );
            // The name stays in view as long as the part does, its length where there is room for it.
            let seen = field.intersect(strip).shrink2(vec2(m.u(0.16), 0.0));
            let mut room = seen;
            let written = gear::mix(tape, Color32::from_rgb(14, 15, 17), 0.9);
            if seen.width() > m.u(3.2) {
                let at = room.with_min_x(room.right() - m.u(0.9));
                let quiet = gear::mix(tape, written, 0.75);
                let bars = bars_text(end - start, bar);
                gear::label(&painter, cx, at, Align2::RIGHT_CENTER, &bars, 7, quiet);
                room.max.x = at.left();
            }
            let name = s.name.to_uppercase();
            gear::label(&painter, cx, room, Align2::LEFT_CENTER, &name, 8, written);
        }
    }
}

/// A part's length in bars, to a quarter of one.
fn bars_text(len: u32, bar: u32) -> String {
    let bars = (f64::from(len) / f64::from(bar.max(1)) * 4.0).round() / 4.0;
    format!("{bars}")
}

/// The range of `press`'s part with the finger `ticks` from where it went down.
fn dragged(sections: &[Section], press: &Press, ticks: f64, grid: Option<f64>) -> (u32, u32) {
    let snap = |tick: f64| snap_round(tick.max(0.0), grid) as u32;
    let (start, end) = press.was;
    let others: Vec<(u32, u32)> = (sections.iter().enumerate())
        .filter(|&(i, _)| i != press.part)
        .map(|(_, s)| (s.start, s.end))
        .collect();
    match press.hold {
        Hold::Whole => {
            let start = place(&others, snap(f64::from(start) + ticks), end - start);
            (start, start + (press.was.1 - press.was.0))
        }
        Hold::Start => {
            // From the part before to the end; an edge that would leave no length stays.
            let least = (others.iter().map(|o| o.1))
                .filter(|&e| e <= start)
                .max()
                .unwrap_or(0);
            let to = snap(f64::from(start) + ticks).max(least);
            (if to < end { to } else { start }, end)
        }
        Hold::End => {
            let most = (others.iter().map(|o| o.0))
                .filter(|&s| s >= end)
                .min()
                .unwrap_or(u32::MAX);
            let to = snap(f64::from(end) + ticks).min(most);
            (start, if to > start { to } else { end })
        }
    }
}

/// The start nearest `want` at which `len` ticks lie over none of the `others`.
fn place(others: &[(u32, u32)], want: u32, len: u32) -> u32 {
    let free = |at: u32| {
        others
            .iter()
            .all(|&(start, end)| at + len <= start || at >= end)
    };
    let beside = others.iter().flat_map(|&(start, end)| {
        let before = start.checked_sub(len);
        before.into_iter().chain([end])
    });
    (std::iter::once(want).chain(beside))
        .filter(|&at| free(at))
        .min_by_key(|&at| at.abs_diff(want))
        .unwrap_or(want)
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

    fn song() -> Vec<Section> {
        [(0, 1024), (1024, 2048), (4096, 5120)]
            .map(|(start, end)| Section {
                start,
                end,
                name: "A".into(),
                hue: 0.0,
            })
            .to_vec()
    }

    fn press(part: usize, hold: Hold) -> Press {
        let s = &song()[part];
        Press {
            part,
            hold,
            origin: Pos2::ZERO,
            was: (s.start, s.end),
            moved: true,
        }
    }

    #[test]
    fn a_dragged_part_lands_in_the_free_place_nearest_the_finger_with_its_length() {
        let to = |part, ticks| dragged(&song(), &press(part, Hold::Whole), ticks, Some(512.0));
        // On the grid between its neighbours.
        assert_eq!(to(1, 700.0), (1536, 2560));
        // It cannot lie over another: it stops at its edge, then goes to its other side.
        assert_eq!(to(1, 2300.0), (3072, 4096));
        assert_eq!(to(1, 3900.0), (5120, 6144));
        // No room at the song's start before the first part.
        assert_eq!(to(1, -900.0), (1024, 2048));
        assert_eq!(to(2, -9000.0), (2048, 3072));
    }

    #[test]
    fn a_parts_ends_move_up_to_its_neighbours_and_never_past_each_other() {
        let to = |part, hold, ticks| dragged(&song(), &press(part, hold), ticks, Some(512.0));
        assert_eq!(to(1, Hold::End, 600.0), (1024, 2560));
        assert_eq!(to(1, Hold::End, 9000.0), (1024, 4096));
        assert_eq!(to(1, Hold::Start, -900.0), (1024, 2048));
        assert_eq!(to(2, Hold::Start, -900.0), (3072, 5120));
        assert_eq!(to(2, Hold::Start, 5000.0), (4096, 5120));
        assert_eq!(bars_text(768, 512), "1.5");
    }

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
