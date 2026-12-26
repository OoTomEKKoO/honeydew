//! The navigator bar (Tag 4): a rounded bar over the playlist's bottom edge, right above the transport, that shows the whole
//! project very small and where the playlist's view is in it.
//!
//! - The bar is 2 U tall, inset 0.3 U from the playlist's sides and bottom, a `background` panel with a
//!   thin rim and 0.5 U corners. It shows only while the playlist is at least [`MIN_AREA_U`] tall (an editor on half the view
//!   leaves the playlist less), and only with Settings `Navigator bar`.
//! - Inside, one lane per track row (a collapsed track's thinner), the song's length across its width (the last clip's end,
//!   at least a bar, a little room after it): each clip a block in its channel's colour, muted ones dimmed; the playhead a
//!   thin line; the song's section under the playhead (else the view's middle) outlined in the section's colour.
//! - A rectangle shows the view: the beats and rows the grid shows now. Dragging the bar moves the view by the finger's
//!   travel; a tap does nothing. [`show`] returns the beat and the row to centre on.

use eframe::egui::{Id, Rect, Sense, Stroke, StrokeKind, Ui, pos2, vec2};

use crate::metrics::Metrics;
use crate::song::{PPQ, Song};
use crate::theme::channel_color;
use crate::ui::UiCtx;
use crate::ui::clips::end_tick;
use crate::ui::main_screen::TrackRow;

/// The bar's height and its inset from the playlist's sides and bottom, in U.
const BAR_H: f32 = 2.0;
const INSET: f32 = 0.3;
/// The room inside the bar's rim, the corner radius and the lane's share a clip block fills, in U / share.
const PAD: f32 = 0.25;
const CORNER: f32 = 0.5;
const BLOCK_SHARE: f32 = 0.7;
/// The playlist must be at least this tall (U) for the bar to show.
pub const MIN_AREA_U: f32 = 7.0;
/// The room after the song's end, as a share of its length.
const TAIL: f64 = 0.05;

/// What the playlist shows now: the first beat and row at the grid's top left, and how many of each it shows.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct View {
    pub beat: f64,
    pub beats: f64,
    pub row: f64,
    pub rows: f64,
}

/// `v` limited to `lo..=hi` without the panic `f32::clamp` has for `lo > hi` (a bar narrower than its padding).
fn limit(v: f32, lo: f32, hi: f32) -> f32 {
    v.max(lo).min(hi.max(lo))
}

/// The bar's rect in the playlist's `area`, or `None` where the playlist is too short for it.
pub fn bar_rect(area: Rect, m: &Metrics) -> Option<Rect> {
    if area.height() < m.u(MIN_AREA_U) {
        return None;
    }
    let (inset, h) = (m.u(INSET), m.u(BAR_H));
    Some(Rect::from_x_y_ranges(
        area.left() + inset..=area.right() - inset,
        area.bottom() - inset - h..=area.bottom() - inset,
    ))
}

/// The width of a key at an end of the bar's plate, in U.
const STEP_W: f32 = 1.5;

/// The bar in a plate of its own (the app's housing): the plate with a trough for a key at each end. Returns the bar's
/// place between them.
pub fn plate(ui: &Ui, cx: &UiCtx, plate: Rect) -> Rect {
    use crate::ui::widgets::gear;
    let m = cx.m;
    gear::plate(ui.painter(), cx, plate, 0.0);
    for seat in seats(plate, m) {
        gear::glass(ui.painter(), cx, seat, m.u(0.24));
    }
    let room = plate.shrink2(vec2(0.0, m.u(0.13)));
    let [left, right] = seats(plate, m);
    let gap = m.u(0.13);
    Rect::from_x_y_ranges(left.right() + gap..=right.left() - gap, room.y_range())
}

fn seats(plate: Rect, m: &Metrics) -> [Rect; 2] {
    let room = plate.shrink2(vec2(m.u(0.14), m.u(0.13)));
    let w = m.u(STEP_W);
    [
        room.with_max_x(room.left() + w),
        room.with_min_x(room.right() - w),
    ]
}

/// The keys at the ends of the bar's `plate`: −1 for the one that goes back, 1 for the one that goes on.
pub fn steps(ui: &mut Ui, cx: &UiCtx, plate: Rect) -> Option<i32> {
    use crate::icons::{IconId, draw_icon};
    use crate::ui::widgets::gear;
    let mut out = None;
    let text = cx.theme.colors.text.to_color32();
    for (seat, name, icon, tip, by) in [
        (0, "step_prev", IconId::ChevronLeft, "One view back", -1),
        (1, "step_next", IconId::ChevronRight, "One view on", 1),
    ] {
        let seat = seats(plate, cx.m)[seat];
        let id = Id::new(("transport", name));
        let key = crate::ui::focus::interact(ui, seat, id, Sense::click());
        crate::ui::tooltip::tip(ui, seat, tip, None);
        gear::key_face(ui, cx, &key, seat, (false, text));
        draw_icon(ui.painter(), seat, icon, gear::ink(cx, 0.8), 0.8, cx.m);
        if key.clicked() {
            out = Some(by);
        }
    }
    out
}

/// The beats the bar's width stands for: the song's end (`end` beats, at least `bar` of them) and a little room.
pub fn span_beats(end: f64, bar: f64) -> f64 {
    end.max(bar) * (1.0 + TAIL)
}

/// The spot a press at `at` on the bar `inner` (its drawing area) names: the beat across `span` beats and the row down
/// `rows` full rows, clamped into them.
pub fn target(at: eframe::egui::Pos2, inner: Rect, span: f64, rows: f64) -> (f64, f64) {
    let across = f64::from(((at.x - inner.left()) / inner.width().max(1.0)).clamp(0.0, 1.0));
    let down = f64::from(((at.y - inner.top()) / inner.height().max(1.0)).clamp(0.0, 1.0));
    (across * span, down * rows)
}

/// What the bar did this frame: the spot a press named, and whether a finger is on it (a second finger's pinch or drag then
/// zooms the playlist's time, [`zoom_delta`]).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Output {
    pub target: Option<(f64, f64)>,
    pub held: bool,
}

/// The factor a second finger's move asks the playlist's time to zoom by, while a finger holds the bar: the change of the
/// two fingers' distance ([`eframe::egui::MultiTouch::zoom_delta`]) taken from horizontal movement, 1 for none. Nothing
/// without two touches.
pub fn zoom_delta(ui: &Ui) -> f32 {
    ui.input(|i| i.multi_touch())
        .filter(|t| t.num_touches >= 2)
        .map_or(1.0, |t| t.zoom_delta)
}

/// Draws the bar `bar` for `song` with its track `tracks` and the playhead `tick` (if any), the playlist's `view` and the
/// `end` of the song in beats; gives the beat and the row to centre the playlist on when the bar was pressed ([`Output`]).
pub fn show(
    ui: &mut Ui,
    cx: &UiCtx,
    bar: Rect,
    (song, tracks, tick): (&Song, &[TrackRow], Option<u64>),
    (view, end): (View, f64),
) -> Output {
    let (m, c) = (cx.m, &cx.theme.colors);
    let text = c.text.to_color32();
    let painter = ui.painter().with_clip_rect(bar.expand(m.t()));
    painter.rect(
        bar,
        m.u(CORNER),
        c.background.to_color32().gamma_multiply(0.94),
        Stroke::new(m.t(), text.gamma_multiply(0.25)),
        StrokeKind::Inside,
    );
    let inner = bar.shrink(m.u(PAD));
    let span = span_beats(end, f64::from(song.time_sig.bar_beats()));
    let total_rows: f64 = tracks
        .iter()
        .map(|t| f64::from(t.rows()))
        .sum::<f64>()
        .max(1.0);
    let x_of = |beat: f64| inner.left() + inner.width() * (beat / span) as f32;
    let y_of = |row: f64| inner.top() + inner.height() * (row / total_rows) as f32;
    let inside = painter.with_clip_rect(inner.expand(m.t()));
    // The section under the playhead, else under the view's middle, outlined behind the clips.
    let at = tick.unwrap_or_else(|| ((view.beat + view.beats / 2.0) * f64::from(PPQ)) as u64);
    if let Some(section) = song
        .sections
        .iter()
        .find(|s| (u64::from(s.start)..u64::from(s.end)).contains(&at))
    {
        let beats = |t: u32| f64::from(t) / f64::from(PPQ);
        let rect = Rect::from_x_y_ranges(
            x_of(beats(section.start))..=x_of(beats(section.end)),
            inner.y_range(),
        );
        let color = channel_color(section.hue, cx.theme).to_color32();
        inside.rect_filled(rect, m.u(0.15), color.gamma_multiply(0.18));
        inside.rect_stroke(
            rect,
            m.u(0.15),
            Stroke::new(1.5 * m.t(), color),
            StrokeKind::Inside,
        );
    }
    // A lane for each track row, the clips as blocks.
    let mut row = 0.0;
    for t in tracks {
        let lane =
            Rect::from_x_y_ranges(inner.x_range(), y_of(row)..=y_of(row + f64::from(t.rows())));
        row += f64::from(t.rows());
        let Some(l) = song
            .channels
            .get(t.channel)
            .and_then(|ch| ch.lanes.get(t.lane))
        else {
            continue;
        };
        let color = channel_color(t.hue, cx.theme).to_color32();
        let h = (lane.height() * BLOCK_SHARE).max(1.0 / m.ppp());
        let band = Rect::from_center_size(lane.center(), vec2(lane.width(), h));
        for clip in &l.clips {
            let (from, to) = (
                f64::from(clip.start_tick) / f64::from(PPQ),
                end_tick(clip) / f64::from(PPQ),
            );
            let block = Rect::from_x_y_ranges(
                x_of(from)..=x_of(to).max(x_of(from) + 1.0 / m.ppp()),
                band.y_range(),
            );
            inside.rect_filled(
                block,
                0.0,
                color.gamma_multiply(if clip.muted { 0.35 } else { 0.9 }),
            );
        }
    }
    if let Some(t) = tick {
        let x = limit(x_of(t as f64 / f64::from(PPQ)), inner.left(), inner.right());
        inside.line_segment(
            [pos2(x, inner.top()), pos2(x, inner.bottom())],
            Stroke::new(m.t(), text.gamma_multiply(0.75)),
        );
    }
    // The view: what the grid shows now.
    let seen = Rect::from_x_y_ranges(
        limit(x_of(view.beat), inner.left(), inner.right())
            ..=limit(x_of(view.beat + view.beats), inner.left(), inner.right()),
        limit(y_of(view.row), inner.top(), inner.bottom())
            ..=limit(y_of(view.row + view.rows), inner.top(), inner.bottom()),
    );
    inside.rect_filled(seen, m.u(0.2), text.gamma_multiply(0.1));
    inside.rect_stroke(
        seen,
        m.u(0.2),
        Stroke::new(1.5 * m.t(), text.gamma_multiply(0.9)),
        StrokeKind::Inside,
    );
    let response = ui.interact(bar, Id::new("navigator_bar"), Sense::click_and_drag());
    let held = response.is_pointer_button_down_on() || response.dragged();
    // A tap does nothing: the view moves only while the bar is dragged, by the finger's own travel (the bar's width is the
    // song's span), so that it never jumps to where the finger lands (feedback on package 9).
    let step = response.drag_delta();
    let target = (response.dragged() && step != vec2(0.0, 0.0)).then(|| {
        (
            view.beat + view.beats / 2.0 + f64::from(step.x / inner.width().max(1.0)) * span,
            view.row + view.rows / 2.0 + f64::from(step.y / inner.height().max(1.0)) * total_rows,
        )
    });
    Output { target, held }
}

#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui::pos2;

    #[test]
    fn the_bar_sits_2_u_tall_over_the_playlists_bottom_and_hides_in_a_short_playlist() {
        let m = Metrics::from_pixels_per_point(1.0, crate::metrics::DEFAULT_UI_SCALE);
        let u = m.u(1.0);
        let area = Rect::from_min_size(pos2(0.0, 0.0), vec2(40.0 * u, 12.0 * u));
        let bar = bar_rect(area, &m).expect("tall enough");
        assert!((bar.height() - 2.0 * u).abs() < 1e-3);
        assert_eq!((bar.left(), bar.right()), (0.3 * u, 40.0 * u - 0.3 * u));
        assert_eq!(bar.bottom(), area.bottom() - 0.3 * u);
        assert!(bar_rect(area.with_max_y(6.5 * u), &m).is_none());
    }

    #[test]
    fn a_press_names_the_beat_and_row_under_it_and_stays_inside_the_song() {
        let inner = Rect::from_min_size(pos2(10.0, 100.0), vec2(200.0, 40.0));
        let span = span_beats(32.0, 4.0);
        assert!((span - 33.6).abs() < 1e-9);
        // Half way across and a quarter down: half the span, a quarter of the 8 rows.
        let (beat, row) = target(pos2(110.0, 110.0), inner, span, 8.0);
        assert!((beat - span / 2.0).abs() < 1e-6 && (row - 2.0).abs() < 1e-6);
        // Outside the bar clamps to its ends.
        assert_eq!(target(pos2(-50.0, 0.0), inner, span, 8.0), (0.0, 0.0));
        assert_eq!(target(pos2(900.0, 900.0), inner, span, 8.0), (span, 8.0));
        // An empty song is a bar long.
        assert!((span_beats(0.0, 4.0) - 4.2).abs() < 1e-9);
    }
}
