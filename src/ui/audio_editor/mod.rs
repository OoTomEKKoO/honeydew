//! The audio clip editor: an audio clip's sample drawn as a waveform under its three envelope lanes `VOL`, `PAN`,
//! `SPEED` (clip keys ±1/±2/±3, the slot's Level, Pan and Speed at value/65535), on the automation editor's frame
//! ([`crate::ui::automation::geom`]).
//!
//! - **Layout.** The frame's 1.65 U ruler row with the Snap cell, 127 fixed rows, horizontal scroll and zoom only, the
//!   scroll range 2 × the loop, a new view at 4 U per beat. The left 1.5 U column is the vertical lane list on
//!   `menuFill` ([`ItemList`], bar right).
//! - **Draw order.** 1 `background`; 2 the waveform; 3 beat marks in `controlFill` (4/2/1 px, at least 2.4 U apart);
//!   4 the other lanes' envelopes in `menuFill`; 5 on `PAN` / `SPEED` a 1 px `controlFill` centre line; 6 the past-loop
//!   overlay, black α 0.15; then the markers; 7 the current lane as the automation editor's (rows from value/65535).
//! - **Waveform** ([`columns`], [`column_span`], [`wave_rows`], [`add_column`]): clamp(0.66·`text` + 0.34·channel)
//!   at α 0.66, one 1 px column per device pixel from min/max peaks; mono centred at scale h/2, stereo halves at h/4
//!   and 3h/4 at scale h/4; a column under 1 px is a 1 px line; a reversed sample mirrored; frames per px =
//!   speed·60·zoom·rate/tempo ([`Wave`]). The columns are cached per (sample generation, frames per px, first frame).
//! - **Zoom**: (12/U)·4/d … (0.01/U)·4/d beats per point, d = `TDIV` byte 0 ([`geom::zoom_limits`]).
//! - **Markers.** The sample end, a 1 px `menuFill` line strictly inside the grid; the song loop's edges, 1 px in the
//!   channel colour.
//! - **Sample-length handle** (every clip with its sample): the selection's end capsule from 0.15 U right of the sample
//!   end, centred on the wave area ([`stretch_handle`]), its touch box 2 U tall from its left edge to 2 U past the end
//!   ([`stretch_box`]); it grows up to 10 px while pressed and
//!   wobbles on release. Dragging sets the sample's length L in beats ([`stretch_len`]: snapped, clamped); on release,
//!   if the ratio changed, one undo step that re-stretches the sample and turns SYNC on ([`Action::Stretch`]).
//! - **Ruler tap.** Hides the point selection; while playing it stops (the app's playhead rule), else it seeks only
//!   before the content end, or with a loop length of 0.
//! - **Region menu** ([`region::audio_items`]): an [`Action::Region`]. [`apply`] makes its envelope part on the current
//!   lane; the app makes that with its audio part, one edit, once the edited sample is saved (`app/audio_edit.rs`).
//! - **Gestures** on the current lane (the shared law, [`gesture::is_long`] and [`gesture::left_calm`]): a tap on empty
//!   grid deselects, else adds a point; a touch on a point (1.25 U) binds and drags it once it leaves the calm zone, a
//!   release without movement is a tap (select: handles and the floating `Copy` / `Delete`; another tap deselects); a
//!   long press (300 ms, ≤ 0.5 U) then a move is a marquee, without a move it shows `Paste` while the clipboard is set;
//!   the right-edge handle scales ≥ 2 points. Each gesture is one final edit, on release, only if something changed;
//!   the points animate (pop-in, drag growth, wobble). A move's release (as the piano roll's) leaves the moved points
//!   selected with their handle and floating row hidden, a quiet selection whose frame and handle take no touch (a tap
//!   on empty grid still only deselects it): a tap on a point then selects it with them, and a box or a paste shows a
//!   selection again.
//!
//! - The waveform spans the value area (V), so full scale meets the envelope's top and bottom rows; it is drawn once
//!   from content beat 0 (the content loop's later passes are not repeated), without the slot's Sample Start.
//! - A SYNC slot is drawn at its stretched length: the source frames over n·ratio display frames (playback stretches
//!   the same way); the source length in beats that L clamps against is the unstretched n·tempo/(60·rate), Speed left
//!   out as in the ratio's law.
//! - The sample-length handle's song beat is the finger's less the handle centre's offset, so a press does not move the
//!   end; a drag counts once it leaves the calm zone, as every editor handle's and point's ([`gesture::left_calm`]). A
//!   re-sync sets @28 to L/speed (Speed in its law), then the clip-update rule sets the loop (@8: b·2ᵏ over the
//!   envelopes, 4·2ᵐ over @28, never below 4 or b; the visible length is left as it is).
//! - The content end of the ruler-tap rule is the loop length.
//! - The view is the scroller's ([`scroller`]): one finger scrolls the time on the ruler band and on empty grid
//!   (issue #56; a press on a point, a handle or the selection is the edit's), two zoom it there; the wheel zooms it
//!   over the ruler and the grid, as does a trackpad pinch over the grid. The view (zoom, scroll) is kept per clip in
//!   memory, and a new one starts at beat 0; the app re-keys the views when tracks move ([`AudioEditor::rekey`]), and
//!   a view whose clip is gone goes.
//! - The other lanes draw only their curves (1.5 px), no points. The right-edge handle is the end capsule of the
//!   selection box grown by the point radius, mid-height. A touch inside the selection's touch frame (the box grown by
//!   1.25 U) that binds no point drags the selection.
//! - Markers are drawn between the overlay (6) and the current lane (7).
//! - The envelope clipboard is the automation editor's app-wide one ([`clipboard`]).

use std::collections::HashMap;
use std::sync::{Arc, Weak};

use eframe::egui::{
    self, Color32, Id, Mesh, Painter, Pos2, Rangef, Rect, Response, Sense, Shape, Stroke, Ui, pos2,
};
use honeydew_audio::sample::SampleData;
use honeydew_audio::sample_edit::{peaks, speed_ratio};

use crate::metrics::{FontSize, Metrics};
use crate::sample_cache::Waveform;
use crate::song::fades;
use crate::song::points::{self, Point, PointKey};
use crate::song::{Channel, Clip, LaneKind, PPQ, SamplerSlot, Song};
use crate::theme::channel_color;
use crate::ui::automation::geom::{self, Frame, HIT_R, View};
use crate::ui::automation::value::time_items;
use crate::ui::automation::{clipboard, set_clipboard};
use crate::ui::clips::{FloatingRow, GridView, Selection, TimeAxis, mix};
use crate::ui::drum_grid::edit::grid_lines;
use crate::ui::graph_lane::{grow, press_growth};
use crate::ui::housing;
use crate::ui::piano_roll::Snap;
use crate::ui::piano_roll::notes::{auto_grid, snap_round};
use crate::ui::popup;
use crate::ui::region::{self, RegionOp, TimeRange};
use crate::ui::scroller::{self, Axis, Scroller, X};
use crate::ui::step_seq::pop_in;
use crate::ui::timeline::{self, KnobGesture, PlayheadKnob, RangeRuler, RangeSelect};
use crate::ui::widgets::{self, Bar, ItemList, SnapTouch, item_list_index};
use crate::ui::{UiCtx, gesture, pinch_press, primary_down_live};
use honeydew_audio::clip_edit::{ClipEdit, WarpMode};

pub(crate) mod comp;
pub(crate) mod deck;
mod fine;
mod flip;
mod rows;
pub mod tools;

use tools::{Scale, Tool, Tools, edit_columns};

/// Each slice gets a fade this long (ticks) at both ends, so a cut never clicks: 2 ticks, about 8 ms at 120 BPM.
pub const SLICE_FADE_TICKS: u32 = 2;

/// The lane list, top to bottom: lane i of the first [`ENVELOPES`] edits the clip's envelope key ±(i + 1), the last two are
/// the pages of [`tools`].
pub const LANES: [&str; 7] = ["VOL", "PAN", "SPEED", "WARP", "SLICE", "FLIP", "COMP"];
/// The last of them: `FLIP` ([`flip`]), on the slices too, which only the app's look has.
pub(crate) const FLIP: usize = 5;
/// And the one that says which of a clip's sounds plays when.
pub(crate) const COMP: usize = 6;
const ENVELOPES: usize = 3;
/// Beat marks are never closer than this, in U.
pub const MARK_GAP: f32 = 2.4;
/// The waveform colour: `text` mixed this much with the channel colour's rest, at [`WAVE_ALPHA`].
pub const WAVE_TEXT: f32 = 0.66;
pub const WAVE_ALPHA: f32 = 0.66;
const PAST_LOOP_ALPHA: f32 = 0.15;
/// Points (U) and curve lines (device px).
const POINT_R: f32 = 0.2;
const LINE_PX: f32 = 1.5;
/// The right-edge handle's touch reaches this far around its capsule, U.
const SCALE_REACH: f32 = 0.3;
/// The sample-length handle's touch box, U: this tall, centred on its capsule, and this far right of the sample end.
const STRETCH_BOX: f32 = 2.0;
/// L is clamped to these multiples of the source length.
pub(crate) const STRETCH: [f64; 2] = [0.2, 10.0];
/// The point animation: a ← 0.6·a per frame; the pop-in law; the drag floor.
const ANIM_RATE: f32 = 0.6;
const POP_GAIN: f32 = 1.0515;
const POP_W: f32 = 1.885;
const DRAG_FLOOR: f32 = 0.01;
/// The floating buttons over a point selection, as over automation points.
const OPS: [&str; 2] = ["Copy", "Delete"];

/// A clip as the editor addresses it: (channel, lane, clip id).
pub type At = (usize, usize, u32);

/// The transport as the editor sees it this frame.
#[derive(Clone, Copy, Debug, Default)]
pub struct Transport {
    /// The transport's song tick.
    pub tick: u64,
    /// How far past `tick` the playhead is drawn ([`crate::audio_link::AudioLink::playhead_lead`]): the line and the
    /// disc only, never an edit.
    pub lead: i64,
    pub playing: bool,
    /// REC is armed: the playhead disc shows the record icon.
    pub armed: bool,
    /// Preview plays the shown clip.
    pub previewing: bool,
    /// The pointer is over an overlay: the wheel and zoom are not the editor's.
    pub covered: bool,
}

/// What the editor did this frame; [`apply`] makes the song edits.
#[derive(Clone, Debug, PartialEq)]
pub enum Action {
    /// A gesture's final points for one envelope (one undo step).
    Points { key: PointKey, points: Vec<Point> },
    /// The sample-length handle's release: the length L in beats and the STR1 ratio (SYNC goes on).
    Stretch { len_beats: f64, ratio: f64 },
    /// The clip's plan as a page's gesture left it (one undo step).
    Plan(ClipEdit),
    /// Which of the clip's lanes plays when, as a swipe left it (one undo step).
    Plays(Vec<crate::song::comp::Part>),
    /// The lane the pages work on: no edit.
    Lane(usize),
    /// The fades' lengths in ticks and their curves ([`Clip::fade_curves`]), as a handle's release left them (one undo
    /// step).
    Fades((u32, u32), [u8; 2]),
    /// The ruler's range, as the song's play loop.
    PlayLoop(Option<(u32, u32)>),
    /// A ruler tap: the song tick to seek to (the app stops instead while playing).
    SetPlayhead(u64),
    /// A tap on the playhead knob: the transport plays.
    Play,
    /// The playhead knob's drop: seek to this song tick, playing or stopped, as the playlist's knob does.
    Seek(u64),
    /// A region menu pick for the current lane `key`: content ticks, the playhead at content tick `playhead`.
    Region {
        key: PointKey,
        op: RegionOp,
        range: TimeRange,
        playhead: u32,
    },
}

/// Where a sample sits on the content time axis.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Wave {
    /// Source frames.
    pub frames: usize,
    /// Source frames a content beat: speed·60·rate/tempo, over the stretch ratio of a stretched slot.
    pub per_beat: f64,
    pub reversed: bool,
}

impl Wave {
    /// `frames` at `rate` Hz and `tempo` BPM, played at the Speed param `speed` and stretched by `stretch`.
    pub fn new(
        frames: usize,
        rate: u32,
        tempo: f64,
        speed: f32,
        stretch: f64,
        reversed: bool,
    ) -> Self {
        Self {
            frames,
            per_beat: speed_ratio(speed) * 60.0 * f64::from(rate) / (tempo * stretch),
            reversed,
        }
    }

    /// The sample's end, in content beats.
    pub fn end(self) -> f64 {
        self.frames as f64 / self.per_beat
    }
}

/// The stretch a slot's sample plays and draws with: STR1's ratio while stretch (SYNC) is on, else 1 (also for a
/// ratio a file holds that is no length multiplier).
pub fn stretch_of(slot: &SamplerSlot) -> f64 {
    let r = slot.file.stretch_ratio;
    if slot.file.stretch_mode != 0 && r.is_finite() && r > 0.0 {
        r
    } else {
        1.0
    }
}

/// One channel's (min, max) per device-pixel column: `width` columns from content beat `left`, `beats_per_px`
/// apart ([`peaks`], reading the channel's `summary` where a column covers whole blocks); a reversed sample's are the
/// mirrored range's, in reverse.
pub fn columns(
    samples: &[f32],
    summary: &[(f32, f32)],
    wave: Wave,
    left: f64,
    beats_per_px: f64,
    width: usize,
) -> Vec<(f32, f32)> {
    let fpp = wave.per_beat * beats_per_px;
    let first = left * wave.per_beat;
    if !wave.reversed {
        return peaks(samples, summary, fpp, first, width);
    }
    let mirrored = wave.frames as f64 - first - width as f64 * fpp;
    let mut cols = peaks(samples, summary, fpp, mirrored, width);
    cols.reverse();
    cols
}

/// A column's y span for peaks `lo`…`hi` about `centre` at `scale` (y grows down), on whole `px`; under one `px` it
/// is a `px` line at the span's middle.
pub fn column_span(lo: f32, hi: f32, centre: f32, scale: f32, px: f32) -> Rangef {
    let (top, bottom) = (centre - hi * scale, centre - lo * scale);
    if bottom - top < px {
        let y = ((top + bottom) / 2.0 / px).floor() * px;
        return Rangef::new(y, y + px);
    }
    Rangef::new((top / px).round() * px, (bottom / px).round() * px)
}

/// Adds the waveform column at `x` to `mesh`: `px` wide over peaks `lo`…`hi` about `centre` at `scale`
/// ([`column_span`]), in `ink`. Every waveform paints its columns as one such mesh of exact quads, never with
/// `rect_filled`: egui draws a 1 px wide rect as a line segment, which shrinks a 1 px tall column (the law's "1 px
/// line") to nothing.
pub fn add_column(
    mesh: &mut Mesh,
    x: f32,
    (lo, hi): (f32, f32),
    (centre, scale): (f32, f32),
    px: f32,
    ink: Color32,
) {
    let y = column_span(lo, hi, centre, scale, px);
    mesh.add_colored_rect(Rect::from_x_y_ranges(x..=x + px, y), ink);
}

/// The quads of the untextured meshes in `shapes` (a waveform's columns, [`add_column`]), with their colours, in
/// order.
#[cfg(test)]
pub(crate) fn mesh_quads<'a>(
    shapes: impl IntoIterator<Item = &'a egui::Shape>,
) -> Vec<(Rect, Color32)> {
    let meshes = shapes.into_iter().filter_map(|s| match s {
        egui::Shape::Mesh(m) if m.texture_id == egui::TextureId::default() => Some(m),
        _ => None,
    });
    let quad = |q: &[egui::epaint::Vertex; 4]| (Rect::from_two_pos(q[0].pos, q[3].pos), q[0].color);
    meshes
        .flat_map(|m| m.vertices.as_chunks::<4>().0.iter().map(quad))
        .collect()
}

/// Each channel's centre and scale in `area`: mono centred at h/2; stereo halves at h/4 and 3h/4, at h/4.
pub fn wave_rows(area: Rect, stereo: bool) -> Vec<(f32, f32)> {
    let (top, h) = (area.top(), area.height());
    if stereo {
        vec![(top + h / 4.0, h / 4.0), (top + 3.0 * h / 4.0, h / 4.0)]
    } else {
        vec![(top + h / 2.0, h / 2.0)]
    }
}

/// The waveform's device-pixel columns over `grid`: the first one's x and how many.
pub fn pixel_columns(grid: Rect, m: &Metrics) -> (f32, usize) {
    let x0 = m.round_px(grid.left());
    (
        x0,
        ((grid.right() - x0) * m.ppp()).floor().max(0.0) as usize,
    )
}

/// The sample-length handle for the sample end at `end_x`: the selection's end capsule
/// ([`crate::ui::clips::end_handle`]) from 0.15 U right of it, centred on the wave area.
pub fn stretch_handle(f: &Frame, end_x: f32, m: &Metrics) -> Rect {
    crate::ui::clips::end_handle(Rect::from_x_y_ranges(end_x..=end_x, f.value.y_range()), m)
}

/// Its touch box: from its left edge to 2 U right of the sample end (never over the end line), 2 U tall, centred on it.
pub fn stretch_box(f: &Frame, end_x: f32, m: &Metrics) -> Rect {
    let h = stretch_handle(f, end_x, m);
    let half = m.u(STRETCH_BOX) / 2.0;
    Rect::from_x_y_ranges(
        h.left()..=end_x + 2.0 * half,
        h.center().y - half..=h.center().y + half,
    )
}

/// L for the end line dragged to content tick `tick`: the snapped song beat less the clip origin (`origin`, a song
/// tick), clamped to 0.2…10 × `src_beats`; in beats.
pub fn stretch_len(tick: f64, origin: i64, snap: Option<f64>, src_beats: f64) -> f64 {
    let o = origin as f64;
    let len = (snap_round(tick + o, snap) - o) / f64::from(PPQ);
    len.clamp(STRETCH[0] * src_beats, STRETCH[1] * src_beats)
}

/// The STR1 ratio for L: trunc(rate·60·L/tempo)/source frames.
pub fn stretch_ratio(len: f64, rate: u32, tempo: f64, frames: usize) -> f64 {
    (f64::from(rate) * 60.0 * len / tempo).trunc() / frames as f64
}

fn find(song: &Song, at: At) -> Option<(&Channel, &Clip)> {
    let ch = song.channels.get(at.0)?;
    let lane = ch.lanes.get(at.1).filter(|l| l.kind == LaneKind::Audio)?;
    Some((ch, lane.clips.iter().find(|c| c.id == at.2)?))
}

fn find_mut(song: &mut Song, at: At) -> Option<&mut Clip> {
    let lane =
        (song.channels.get_mut(at.0)?.lanes.get_mut(at.1)).filter(|l| l.kind == LaneKind::Audio)?;
    lane.clips.iter_mut().find(|c| c.id == at.2)
}

/// The envelope rows of a region op (as the automation editor's; `Insert silence` is `Insert space`, `Clear` is
/// `Delete`); `Normalize` and the fades are audio only.
fn envelope_op(pts: &mut Vec<Point>, op: RegionOp, r: TimeRange, playhead: u32, loop_end: u32) {
    let (s, e) = (r.start, r.end);
    match op {
        RegionOp::InsertSilence | RegionOp::InsertSpace => points::insert_space(pts, s, e),
        RegionOp::Duplicate => points::duplicate(pts, s, e),
        RegionOp::CopyToPlayhead | RegionOp::MoveToPlayhead => {
            points::to_playhead(pts, s, e, playhead, op == RegionOp::MoveToPlayhead);
        }
        RegionOp::Clear | RegionOp::Delete => points::delete(pts, s, e),
        RegionOp::DeleteSpace => points::delete_space(pts, s, e),
        RegionOp::Trim => points::trim(pts, s, e, loop_end),
        _ => {}
    }
}

/// Makes `action`'s edit of the clip `at` in `song`: whether the song changed (then it is one undo step). A region op
/// makes its envelope part only (its audio part is the app's) and clears the play loop (all but `Duplicate`).
pub fn apply(song: &mut Song, at: At, action: &Action) -> bool {
    match *action {
        Action::PlayLoop(play_loop) => song.play_loop = play_loop,
        Action::Region { op, .. } if !op.keeps_loop() => song.play_loop = None,
        _ => {}
    }
    let b = song.time_sig.bar_beats();
    let Some(clip) = find_mut(song, at) else {
        return false;
    };
    let set = |clip: &mut Clip, key, pts: Vec<Point>| {
        let changed = points::points(clip, key) != pts;
        if changed {
            points::set_points(clip, key, pts);
            clip.fit_loop(b);
        }
        changed
    };
    match action {
        Action::Points { key, points } => set(clip, *key, points.clone()),
        &Action::Region {
            key,
            op,
            range,
            playhead,
        } => {
            let mut pts = points::points(clip, key);
            let loop_end = clip.loop_ticks().map_or(0, |t| t as u32);
            envelope_op(&mut pts, op, range, playhead, loop_end);
            set(clip, key, pts)
        }
        &Action::Stretch { len_beats, ratio } => {
            let Some(slot) = clip.file.sample.as_deref_mut() else {
                return false;
            };
            let first = slot.picked() == 0;
            let (speed, old_ratio, synced) = slot.work(|slot| {
                let old_ratio = std::mem::replace(&mut slot.file.stretch_ratio, ratio);
                // A set length plays stretched: SYNC goes on.
                let synced = slot.file.stretch_mode != 0;
                slot.file.stretch_mode = slot.file.stretch_mode.max(1);
                (speed_ratio(slot.params[2]), old_ratio, synced)
            });
            if !first {
                // The clip lasts as long as its first lane, whatever the others do.
                return old_ratio != ratio || !synced;
            }
            let lengths = |c: &Clip| {
                (
                    c.file.source_len_beats,
                    c.loop_len_beats,
                    c.visible_len_beats,
                )
            };
            let before = lengths(clip);
            // @28 = BPM·frames/(rate·60·speed) with the stretched frames: L at Speed 1, L/speed otherwise; then the
            // @8 rule (b·2ᵏ over the envelopes, 4·2ᵐ over @28); the visible length is left as it is.
            clip.file.source_len_beats = len_beats / speed;
            clip.fit_loop(b);
            old_ratio != ratio || !synced || lengths(clip) != before
        }
        Action::Plan(edit) => set_plan(clip, edit.clone()),
        Action::Plays(plan) => {
            let slot = clip.file.sample.as_deref_mut();
            let comp = slot.and_then(|s| s.file.comp.as_deref_mut());
            comp.is_some_and(|c| c.give(plan.clone(), false))
        }
        &Action::Lane(k) => {
            let slot = clip.file.sample.as_deref_mut();
            if let Some(comp) = slot.and_then(|s| s.file.comp.as_deref_mut()) {
                comp.picked = k.min(comp.lanes.len());
            }
            false
        }
        &Action::Fades(lengths, curves) => {
            let level = clip.file.sample.as_deref().map(|s| s.params[0]);
            let before = (clip.events.clone(), clip.file.shapes.clone());
            let plateau = points::raw(level.unwrap_or(crate::params::DRUM_SLOT_PARAMS[0].default));
            clip.set_curved_fades(plateau, lengths, curves);
            (&clip.events, &clip.file.shapes) != (&before.0, &before.1)
        }
        Action::PlayLoop(_) | Action::SetPlayhead(_) | Action::Play | Action::Seek(_) => false,
    }
}

/// Gives `clip`'s slot the plan `edit`; whether it changed. A clip that plays unstretched goes on SYNC with its first
/// marker, at the length it has: markers on the beat stay there when the tempo changes.
pub fn set_plan(clip: &mut Clip, edit: ClipEdit) -> bool {
    let slot = clip.file.sample.as_deref_mut();
    slot.is_some_and(|slot| slot.work(|lane| set_slot_plan(lane, edit)))
}

fn set_slot_plan(slot: &mut SamplerSlot, edit: ClipEdit) -> bool {
    let edit = tools::kept(edit);
    if slot.file.edit == edit {
        return false;
    }
    if slot.file.stretch_mode == 0 && edit.as_ref().is_some_and(|e| !e.pins.is_empty()) {
        (slot.file.stretch_mode, slot.file.stretch_ratio) = (1, 1.0);
    }
    let slices = |e: &Option<Box<ClipEdit>>| e.as_ref().map_or(Vec::new(), |e| e.slices.clone());
    let new = slices(&edit);
    if let Some(flips) = &mut slot.file.flips
        && new != slices(&slot.file.edit)
    {
        flips.by_hand(&new);
    }
    slot.file.edit = edit;
    true
}

/// A fade handle in the finger: which end, where it went down, the fades then and now, and whether it has moved.
#[derive(Clone, Copy, Debug)]
struct FadeDrag {
    out: bool,
    at: Pos2,
    from: (u32, u32),
    now: (u32, u32),
    armed: bool,
    /// The curves then and now.
    curved: [u8; 2],
    curves: [u8; 2],
}

/// What the handle last moved is worth, on its display: it stays a moment, and a tap on it takes an exact value.
#[derive(Clone, Debug)]
struct Said {
    text: String,
    x: f32,
    /// The fade it is, and until when it stays.
    out: bool,
    until: f64,
    /// The value being typed, in ms.
    typed: Option<String>,
}

/// How long a display stays after its handle is let go, in seconds.
const SAID_S: f64 = 3.0;

#[derive(Clone, Copy, Debug, PartialEq)]
enum Anim {
    Pop,
    Grow,
    Wobble,
}

/// Points being moved (or scaled, from the right-edge handle), from `orig` as they were at the press.
#[derive(Debug)]
struct Move {
    at: Pos2,
    scale: bool,
    orig: Vec<Point>,
    sel: Vec<bool>,
    /// The point the touch bound, and whether it was selected before.
    bound: Option<(usize, bool)>,
    /// The finger has left the calm zone ([`gesture::left_calm`]).
    armed: bool,
    preview: Option<(Vec<Point>, Vec<bool>)>,
}

#[derive(Debug, Default)]
enum Gesture {
    #[default]
    Idle,
    /// On empty grid: a tap, a long press or a scroll.
    Press {
        at: Pos2,
        since: f64,
    },
    Pan {
        last: Pos2,
    },
    /// A stationary long press offers Paste while held.
    Hold {
        at: Pos2,
    },
    Marquee {
        from: Pos2,
        to: Pos2,
    },
    Points(Move),
}

/// What a waveform's columns were made for: the sample (its generation: a `Weak`, so a replaced sample's frames are
/// freed; it pins only the small `SampleData` block, so no new sample takes its address), the wave, the left beat and
/// the beats a column (as bits), how many, and the clip's edit.
type PeakKey = (Weak<SampleData>, Wave, Option<ClipEdit>, u64, u64, usize);

/// A gesture's final points, their selection and the animation it starts.
type Edit = (Vec<Point>, Vec<bool>, Anim);

/// The waveform columns of the last view (one `Vec` per channel), and the key they were made for. A scroll or zoom
/// makes them again from the sample's summary ([`Waveform`]), at most 2·256 frames a column.
#[derive(Default)]
struct Peaks {
    key: Option<PeakKey>,
    cols: Vec<Vec<(f32, f32)>>,
    /// Recomputations (tests).
    misses: usize,
    /// How fine the gear's bars are (one is 2^this beats), and how far each two of them have come out of the one they were,
    /// 0 … 1; whether they go back into it.
    level: Option<(i32, f32, bool)>,
}

impl Peaks {
    /// How fine the bars are and how far they are parted, `beat_w` points to a beat and about `step` points a bar.
    fn level(&mut self, ctx: &egui::Context, beat_w: f32, step: f32) -> (i32, f32) {
        /// They part and join over so many frames, from so wide a bar on.
        const WAY: f32 = 9.0;
        const WIDEST: f32 = 1.45;
        const LEAST: f32 = 0.7;
        let best = (step / beat_w).log2().round() as i32;
        let wide = |level: i32| 2f32.powi(level) * beat_w / step;
        let (mut level, mut parted, mut joins) = self.level.unwrap_or((best, 1.0, false));
        if (level - best).abs() > 1 || !crate::ui::anim::enabled(ctx) {
            (level, parted, joins) = (best, 1.0, false);
        }
        if wide(level) > WIDEST && parted >= 1.0 {
            (level, parted, joins) = (level - 1, 0.0, false);
        } else if wide(level) < LEAST {
            joins = true;
        } else if joins && wide(level) > LEAST * 1.1 {
            joins = false;
        }
        let by = 60.0 * crate::ui::anim::frame_dt(ctx) / WAY;
        parted = (parted + if joins { -by } else { by }).clamp(0.0, 1.0);
        if joins && parted <= 0.0 {
            (level, parted, joins) = (level + 1, 1.0, false);
        }
        if joins || parted < 1.0 {
            ctx.request_repaint();
        }
        self.level = Some((level, parted, joins));
        (level, parted * parted * (3.0 - 2.0 * parted))
    }

    /// The columns of `sample` for `wave`, `width` of them from beat `left`, `bpp` beats a column: cached while the
    /// sample's frames (its generation) and the view stay.
    fn get(
        &mut self,
        source: &Waveform,
        (wave, edit): (Wave, Option<&ClipEdit>),
        left: f64,
        bpp: f64,
        width: usize,
    ) -> &[Vec<(f32, f32)>] {
        let sample = &source.data;
        let hit = (self.key.as_ref()).is_some_and(|(s, w, e, l, b, n)| {
            std::ptr::eq(s.as_ptr(), Arc::as_ptr(sample))
                && *w == wave
                && e.as_ref() == edit
                && *l == left.to_bits()
                && *b == bpp.to_bits()
                && *n == width
        });
        if !hit {
            self.misses += 1;
            self.cols = (source.channels())
                .map(|(c, summary)| match edit {
                    Some(e) => edit_columns(c, summary, wave, e, left, bpp, width),
                    None => columns(c, summary, wave, left, bpp, width),
                })
                .collect();
            let key = (
                Arc::downgrade(sample),
                wave,
                edit.cloned(),
                left.to_bits(),
                bpp.to_bits(),
                width,
            );
            self.key = Some(key);
        }
        &self.cols
    }
}

/// The stretch handle's gesture: the length dragged to, and the press growth and release wobble.
#[derive(Default)]
struct Stretch {
    len: Option<f64>,
    origin: Option<Pos2>,
    pressed: Option<f64>,
    released: Option<(f64, f32)>,
}

/// The audio clip editor's state (module docs).
#[derive(Default)]
pub struct AudioEditor {
    /// The current envelope lane, an index of [`LANES`].
    pub lane: usize,
    pub snap: Snap,
    /// Each clip's view, by (channel, lane, clip id).
    pub(crate) views: HashMap<At, View>,
    /// The clip whose view still fits itself to the editor ([`View::fitted`]).
    fitting: Option<At>,
    /// The pass it was last drawn in, and its clip: whatever it opens on is fitted afresh.
    drawn: Option<(u64, At)>,
    /// One flag per point of the current lane, and the clip, lane and points they belong to: anything else is an
    /// outside change (another clip, an undo), which drops the selection and any gesture.
    sel: Vec<bool>,
    /// The selection is quiet: kept, its handle and floating row hidden, as a move's release leaves it (module docs).
    quiet: bool,
    seen: Option<(At, usize, Vec<Point>)>,
    gesture: Gesture,
    anim: Option<(Anim, f64)>,
    /// The held position of the Paste button and the tick it pastes at.
    paste: Option<(Pos2, f64)>,
    row: FloatingRow,
    region: RangeSelect,
    /// The playhead knob on the ruler.
    knob: PlayheadKnob,
    /// The loop's row over the time marks, and the magnet beside them.
    head: housing::Head,
    snap_menu: bool,
    peaks: Peaks,
    /// The sounds of all lanes of a clip that has more than one, as the view gives them, and what the lanes' page knows.
    pub(crate) waves: Vec<Option<Waveform>>,
    comping: comp::Comping,
    stretch: Stretch,
    /// The stretch handle's touch box as last drawn.
    handle: Option<Rect>,
    /// The view's scroll and zoom controller.
    scroller: Scroller,
    /// The `WARP` and `SLICE` pages.
    pub tools: Tools,
    /// The fade handle in the finger, and what the last one is worth.
    fade: Option<FadeDrag>,
    /// The grip last tapped (the fade-out's) and when, for a second tap.
    fade_tap: Option<(bool, f64)>,
    said: Option<Said>,
    /// The view brought closer while a handle is held, and what the finger did with the handles last.
    fine: fine::Fine,
    finger: fine::Finger,
    /// The view close to the slice in focus, and where that lies, in a clip of so many beats, as last drawn.
    near: fine::Near,
    aim: Option<(fine::Aim, f64)>,
    /// The Level is nothing but its fades: no curve is drawn and no point is touched, the row has their grips.
    bare: bool,
    /// How the clip is stretched, as its warp has it, for the pages that do not show it themselves.
    mode: Option<WarpMode>,
    /// The lower block and what goes in and out of it ([`deck`]); the curve its `CLIP` page last had.
    pub(crate) block: crate::ui::block::Block,
    pub(crate) desk: deck::Desk,
    envelope: usize,
    /// That curve and its points lie over the sound in the app's look, where the fades have their row (`MORE`, `Curve`).
    pub(super) curve: bool,
    /// How far the row of the cuts is open, 0 … 1.
    cuts: f32,
}

impl AudioEditor {
    /// Another person's change came into the song: the selection follows the envelope's points
    /// ([`crate::app::live::follow`]), and the change is no outside change that drops it.
    #[cfg(any(target_arch = "wasm32", test))]
    pub(crate) fn follow(&mut self, song: &Song) {
        let Some((at, lane, seen)) = &mut self.seen else {
            return;
        };
        if Tools::of(*lane).is_some() {
            return;
        }
        let key = PointKey::Envelope(*lane as i16);
        let pts = find(song, *at).map_or_else(Vec::new, |(_, c)| points::points(c, key));
        self.sel = crate::app::live::follow(seen, &self.sel, &pts, |p| p.tick);
        *seen = pts;
    }

    /// The clip's view as a user's own, for tests that work at a set zoom.
    #[cfg(test)]
    pub(crate) fn set_view(&mut self, at: At, view: View) {
        self.fitting = None;
        self.views.insert(at, view);
    }

    /// The view of the clip shown last.
    #[cfg(test)]
    pub(crate) fn view_of(&self) -> View {
        self.views[&self.seen.as_ref().expect("a clip").0]
    }

    /// The editor closes: the next opening shows its clip whole again.
    pub(crate) fn refit(&mut self) {
        self.views.clear();
        self.fine.drop();
        self.out_of_focus();
        self.said = None;
    }

    /// Another clip, or the editor closed: nothing is in focus, and the view goes nowhere.
    fn out_of_focus(&mut self) {
        (self.near, self.aim) = (Default::default(), None);
        self.tools.leave();
    }

    /// Android's Back: the slice in focus is left. Whether there was one.
    pub(crate) fn leave_focus(&mut self) -> bool {
        let focus = self.tools.focus().is_some() && Tools::of(self.lane) == Some(Tool::Slice);
        if focus {
            self.tools.leave();
        }
        focus
    }

    /// Follows every clip's view and the selection's clip to `track(channel, lane)` after channels or tracks moved;
    /// what was on a gone track goes (as [`crate::ui::automation::AutomationEditor::rekey`]).
    pub(crate) fn rekey(&mut self, track: &dyn Fn(usize, usize) -> Option<(usize, usize)>) {
        let views = std::mem::take(&mut self.views).into_iter();
        let moved = |((c, l, id), v)| track(c, l).map(|(c, l)| ((c, l, id), v));
        self.views = views.filter_map(moved).collect();
        self.seen = (self.seen.take()).and_then(|((c, l, id), lane, pts)| {
            let (c, l) = track(c, l)?;
            Some(((c, l, id), lane, pts))
        });
    }

    /// The editor stops showing with a touch it will not see end (`app::left_view`): the touch ends as a pinch's
    /// does, changing nothing; a drag's preview (the points' or the stretch handle's length) goes with it.
    pub(crate) fn end_touch(&mut self) {
        self.gesture = Gesture::Idle;
        self.paste = None;
        self.fade = None;
        self.tools.end_touch();
        self.comping.end_touch();
        (self.stretch.len, self.stretch.origin, self.stretch.pressed) = (None, None, None);
    }

    /// Draws the editor over `ui`'s rect for the audio clip `at` of `song`, its sample `sample` if decoded, and
    /// returns what it did. Nothing without such a clip.
    pub fn show(
        &mut self,
        ui: &mut Ui,
        cx: &UiCtx,
        song: &Song,
        at: At,
        source: Option<&Waveform>,
        t: Transport,
    ) -> Vec<Action> {
        let mut out = Vec::new();
        self.handle = None;
        let Some((ch, clip)) = find(song, at) else {
            return out;
        };
        let (m, c) = (cx.m, &cx.theme.colors);
        let (u, px) = (m.u(1.0), 1.0 / m.ppp());
        let rect = ui.max_rect();
        self.block.place(self.desk.row.is_some(), self.desk.side);
        self.block.size(5.4, 5.4, 0.46);
        let split = self.block.split(ui, rect, m);
        let rect = split.map_or(rect, |s| s.above);
        let gear = split.is_some();
        let mut f = Frame::new(rect, m);
        // The row of the page's handles, over the sound.
        let row_h = match gear && self.lane != COMP {
            true => m.u(rows::ROW),
            false => 0.0,
        };
        // The slices' cuts have a row of their own over the fades: no grip lies on another.
        // It opens over the fades' row, which slides down with the sound, and closes so.
        let on = gear && Tools::of(self.lane) == Some(Tool::Slice);
        let to = f32::from(u8::from(on));
        self.cuts += crate::ui::anim::step(ui.ctx(), 0.72) * (to - self.cuts);
        if (to - self.cuts).abs() < 0.01
            || !crate::ui::anim::enabled(ui.ctx())
            || self.drawn.is_none()
        {
            self.cuts = to;
        } else {
            ui.ctx().request_repaint();
        }
        let cuts_h = m.floor_px(row_h * self.cuts);
        f.value.min.y = (f.value.min.y + cuts_h + row_h).min(f.value.max.y - 1.0);
        f.axis.min.y = f.value.min.y;
        let sig = song.time_sig;
        let now = ui.input(|i| i.time);
        let id = Id::new("audio_editor");
        let color = channel_color(ch.hue, cx.theme);
        let ink = color.to_color32();

        // 1: the background (the ruler's rect too), and the lane list on `menuFill`.
        let painter = ui.painter_at(rect);
        painter.rect_filled(rect, 0.0, c.background.to_color32());
        let most = if split.is_some() { COMP } else { FLIP - 1 };
        // A clip with more sounds: each has a strip of its own, and the pages work on the one that is picked.
        let whole = clip.file.sample.as_deref();
        let before = self.comping.picked;
        (self.comping).follow(whole.filter(|_| gear).and_then(|s| s.file.comp.as_deref()));
        let lanes = self.comping.count;
        if before != self.comping.picked {
            self.tools.leave();
            self.tools.end_touch();
            (self.tools.audition, self.tools.lit) = (None, None);
        }
        let mut lane = self.lane.min(most);
        if let Some(split) = split {
            painter.rect_filled(rect, 0.0, widgets::gear::shade(cx, -0.42));
            self.lane = lane;
            deck::scale(&painter, cx, &f, if lanes > 1 { usize::MAX } else { lane });
            let ink = match lanes {
                1 => crate::ui::drums::calm(ink),
                _ if lane == COMP => comp::COLORS[0],
                _ => comp::COLORS[self.comping.picked],
            };
            self.deck(ui, cx, id, split, ink);
        } else {
            painter.rect_filled(f.column, 0.0, c.menu_fill.to_color32());
            let list = ItemList::new(id.with("lanes"), f.column, &LANES[..FLIP], Bar::Right, ink);
            item_list_index(ui, cx, &list, &mut lane);
            self.lane = lane;
        }
        let ink = match gear {
            true if lanes > 1 => comp::COLORS[self.comping.picked],
            true => crate::ui::drums::calm(ink),
            false => ink,
        };
        let comp = gear && self.lane == COMP;
        let waves = std::mem::take(&mut self.waves);
        // On the lanes' page the clip is its first one, which says how long it lasts.
        let (slot, source) = match gear && lanes > 1 {
            true if comp => (whole, waves.first().and_then(Option::as_ref)),
            true => (whole.map(SamplerSlot::worked), source),
            false => (whole, source),
        };
        let sample = source.map(|w| &w.data);
        let under = f.grid.with_min_y(f.grid.top() + cuts_h + row_h);
        let (lanes_room, plays_row) = match comp {
            true => comp::rooms(under, m),
            false => (under, Rect::NOTHING),
        };
        let strips = match lanes > 1 {
            true => comp::strips(lanes_room, lanes),
            false => Vec::new(),
        };
        // The strip of the lane that is worked on.
        let strip = strips.get(self.comping.picked).copied().filter(|_| !comp);
        let band = Frame {
            value: strip.unwrap_or(f.value),
            ..f
        };
        if lanes > 1
            && let Some(k) = self.lane_keys(ui, cx, id, (f.column, &strips), comp)
        {
            out.push(Action::Lane(k));
        }

        // The selection follows the clip, the lane and their points.
        // A page has no envelope of its own: a region op takes the volume's along.
        let tool = Tools::of(self.lane);
        let key = PointKey::Envelope(if tool.is_some() || comp { 0 } else { self.lane } as i16);
        let max = key.max();
        // In the app's look the sound is alone in its window, until a curve is asked for.
        let plain = gear && tool.is_none() && (!self.curve || comp);
        let mut pts = match tool.is_some() || plain {
            true => Vec::new(),
            false => points::points(clip, key),
        };
        if (self.seen.as_ref()).is_none_or(|s| s.0 != at || s.1 != self.lane || s.2 != pts) {
            if self.seen.as_ref().is_some_and(|s| s.0 != at) {
                // Another clip's view: a fling of the last one stops.
                self.scroller = Scroller::default();
                let home = self.near.home().or(self.fine.home());
                if let (Some(home), Some((was, ..))) = (home, &self.seen) {
                    self.views.insert(*was, home);
                }
                self.fine.drop();
                self.out_of_focus();
                self.said = None;
            }
            self.sel = vec![false; pts.len()];
            self.gesture = Gesture::Idle;
            self.paste = None;
            self.seen = Some((at, self.lane, pts.clone()));
        }

        // The clip's view, by the scroller (no y): one finger scrolls the time on the ruler band and on empty grid,
        // two zoom it there; the wheel zooms it over the ruler and the grid, where a trackpad pinch zooms it too.
        // Views of gone clips go.
        (self.views).retain(|&clip, _| find(song, clip).is_some());
        let loop_beats = clip.loop_len_beats;
        // A clip that opens shows whole: its loop, and its sample where that runs on past it. It keeps to that while the
        // editor grows to its size and the sample loads, until the first touch or zoom, when the view is the user's.
        // So does one that comes back, from the mixer, another editor or another clip: a zoom belongs to the visit it was
        // made in.
        let pass = ui.ctx().cumulative_pass_nr();
        let was = self.drawn.replace((pass, at));
        if was.is_some_and(|(last, clip)| clip != at || last + 2 < pass) {
            self.views.remove(&at);
            self.out_of_focus();
        }
        if !self.views.contains_key(&at) {
            self.fitting = Some(at);
        }
        let touched = ui.input(|i| {
            let on = i.pointer.latest_pos().is_some_and(|p| rect.contains(p));
            i.pointer.any_down() && on
        });
        // A finger that is down before the sound is there does not end the fit.
        let waiting = clip.file.sample.is_some() && sample.is_none();
        if (touched && !waiting) || self.fitting != Some(at) {
            self.fitting = None;
        }
        let view = match self.views.get(&at) {
            Some(&view) if self.fitting.is_none() => view,
            _ => {
                let first = waves.first().and_then(Option::as_ref).map(|w| &w.data);
                let shown = match lanes > 1 {
                    true => whole.zip(first),
                    false => slot.zip(sample),
                };
                let length = shown.map_or(0.0, |(slot, s)| {
                    let stretch = self.preview_stretch(s, song.tempo_bpm, slot);
                    let wave = Wave::new(
                        s.frames(),
                        s.sample_rate,
                        song.tempo_bpm,
                        slot.params[2],
                        stretch,
                        slot.file.reverse,
                    );
                    match wave.per_beat > 0.0 && wave.end().is_finite() {
                        true => wave.end(),
                        false => 0.0,
                    }
                });
                // The sound over the whole width, not the empty rest of a loop that is longer (owner, 27.12.).
                let all = if length > 0.0 { length } else { loop_beats };
                View::fitted(all, f.grid.width(), u, sig)
            }
        };
        let mut axes = [geom::axis(view, u, sig, loop_beats, f.grid), Axis::OFF];
        let was = axes[X];
        let options = scroller::Options {
            covered: t.covered,
            follow: false,
        };
        let zones = geom::zones(&f);
        let report = (self.scroller).update(ui, id.with("scroll"), u, &zones, &mut axes, options);
        let mut view = geom::take(view, was, axes[X]);
        if gear {
            if report.zoomed[X] {
                self.fine.drop();
            }
            if report.zoomed[X] || report.scrolled[X] {
                self.near.stay();
            }
            let limits = geom::zoom_limits(u, sig);
            let (aim, settled) = (self.aim.take(), self.fine.home());
            let near = (self.near).step(ui.ctx(), view, settled, aim, (f.grid, limits));
            if near != view {
                // Another slice while a grip's closer look goes back: this way counts.
                self.fine.drop();
                view = near;
            }
            let at = (f.grid, song.tempo_bpm / 60.0, limits);
            let mut finger = self.finger;
            finger.down |= touched;
            view = self.fine.step(ui.ctx(), view, finger, at).0;
        }
        let axis = view.axis(f.grid.left());
        let snap = self.snap.active(auto_grid(view.beat_w, u, sig), sig);

        // The gestures: the grid's first, then the widgets over it.
        let grid = ui.interact(f.grid, id.with("grid"), Sense::click_and_drag());
        crate::ui::focus::register(ui, grid.id, grid.rect, crate::ui::focus::Kind::Container);
        if report.scrolled[X] || report.zoomed[X] {
            self.fitting = None;
        }
        self.views.insert(at, view);
        let origin = region::clip_origin(Some(clip));
        let tempo = song.tempo_bpm;
        let wave_of = |stretch: f64| {
            let (slot, s) = slot.zip(sample)?;
            let w = Wave::new(
                s.frames(),
                s.sample_rate,
                tempo,
                slot.params[2],
                stretch,
                slot.file.reverse,
            );
            (w.per_beat > 0.0 && w.per_beat.is_finite()).then_some(w)
        };
        // A tap on another lane picks it; the pages get nothing of that touch.
        let (tapped, elsewhere) = match comp {
            true => (None, false),
            false => (self.comping).other_lane(ui, &grid, &strips, m),
        };
        out.extend(tapped.map(Action::Lane));
        if let Some((slot, s)) = slot.zip(sample)
            && let Some(w) = wave_of(self.preview_stretch(s, tempo, slot))
            && tool != Some(Tool::Slice)
            && !comp
        {
            let end_x = axis.x(w.end() * f64::from(PPQ));
            let src = s.frames() as f64 * tempo / (60.0 * f64::from(s.sample_rate));
            let ctx = (&band, axis, origin, snap, src, end_x);
            if let Some(stretch) = self.stretch_input(ui, id, ctx, m, now) {
                let ratio = stretch_ratio(stretch, s.sample_rate, tempo, s.frames());
                if ratio != stretch_of(slot) {
                    out.push(Action::Stretch {
                        len_beats: stretch,
                        ratio,
                    });
                }
            }
        }
        let wave = slot.and_then(|slot| {
            let s = sample?;
            wave_of(self.preview_stretch(s, tempo, slot))
        });

        // The grid's touches: a page's, a fade handle's, or the envelope's.
        let mut plan = None;
        self.mode = None;
        // A clip that is cut shows the fades of its slices in the row, on its own page too.
        let cut = gear
            && tool.is_none()
            && !comp
            && (slot.and_then(|s| s.file.edit.as_ref())).is_some_and(|e| e.slices.len() > 1);
        self.tools.row_only = cut;
        let mut sliced = None;
        if gear
            && !comp
            && let (Some(source), Some(slot), Some(wave)) = (source, slot, wave)
        {
            if tool.is_none() {
                let page = if cut { Tool::Slice } else { Tool::Warp };
                self.tools.follow(at, page, &source.data, ui.ctx());
            }
            self.mode = Some(self.tools.plan(slot, Tool::Warp, wave.end()).mode);
        }
        if tool != Some(Tool::Slice) && self.tools.close {
            // Only the slices' two pages have one in focus.
            self.tools.leave();
        }
        if let Some(tool) = tool {
            if let (Some(source), Some(slot), Some(wave)) = (source, slot, wave) {
                self.tools.follow(at, tool, &source.data, ui.ctx());
                let mut edit = self.tools.plan(slot, tool, wave.end());
                self.tools.flipping = self.lane == FLIP;
                if tool == Tool::Slice {
                    let cut = (slot.file.edit.as_ref()).is_some_and(|e| !e.slices.is_empty());
                    let stored = slot.file.flips.as_deref();
                    (self.tools.flips).follow(at, &edit, cut, &source.data, stored);
                    let flips = &self.tools.flips.kept;
                    self.tools.astray = cut && flips.now.is_none() && flips.base != edit.slices;
                }
                let scale = Scale::new(axis, wave).with(row_h, tempo);
                let place = (scale.with_cuts(cuts_h).in_lane(f.grid, strip), &f);
                let scroller = &mut self.scroller;
                let waits = self.fine.moving();
                if !elsewhere
                    && let Some(new) =
                        (self.tools).input(ui, &grid, scroller, tool, &edit, place, snap, waits, m)
                {
                    edit = new.clone();
                    out.push(Action::Plan(new));
                }
                let shown = self.tools.shown(&edit);
                self.finger = self.tools.finger(&shown, place.0);
                if self.tools.focus().is_some_and(|i| i >= shown.slices.len()) {
                    self.tools.leave();
                }
                if gear && tool == Tool::Slice {
                    self.aim = (self.tools.aim(&shown, wave.reversed)).map(|a| (a, wave.end()));
                }
                plan = Some(shown);
            }
        } else if comp {
            self.finger = fine::Finger::default();
            if lanes > 1
                && let Some(w) = wave
            {
                // The grid that is set, else the one that is seen; free of it a swipe goes as far as the finger does.
                let ticks = snap.unwrap_or_else(|| auto_grid(view.beat_w, u, sig));
                let grid_of = (ticks / f64::from(PPQ), snap.is_some());
                let scroller = &mut self.scroller;
                let plan = (self.comping).swiping(
                    ui,
                    &grid,
                    scroller,
                    &strips,
                    (axis, w.end()),
                    grid_of,
                    m,
                );
                out.extend(plan.map(Action::Plays));
            }
        } else {
            let ramps = clip.fades();
            let ramps = 2 * (usize::from(ramps.0 > 0) + usize::from(ramps.1 > 0));
            self.bare = gear && self.lane == 0 && ramps > 0 && pts.len() <= ramps;
            let slices = cut && self.tools.touching();
            let mut taken = elsewhere
                || !slices
                    && (gear || self.lane == 0)
                    && self.fade_input(
                        ui,
                        &grid,
                        (&f, row_h),
                        axis,
                        clip,
                        (snap, tempo),
                        m,
                        &mut out,
                    );
            self.finger = fine::Finger {
                down: self.fade.is_some(),
                still: self.fade.filter(|d| !d.armed).and_then(|d| {
                    // Where the fade ends: its grip may stand a little inside.
                    let (start, end) = clip.window()?;
                    Some(axis.x(match d.out {
                        false => f64::from(start + d.now.0),
                        true => f64::from(end.saturating_sub(d.now.1)),
                    }))
                }),
            };
            if !taken
                && cut
                && let (Some(slot), Some(wave)) = (slot, wave)
            {
                let mut edit = self.tools.plan(slot, Tool::Slice, wave.end());
                let place = (Scale::new(axis, wave).with(row_h, tempo), &f);
                let in_row = ui.input(|i| {
                    let low = f.grid.top() + row_h + m.u(rows::UNDER);
                    i.pointer.primary_pressed()
                        && i.pointer.interact_pos().is_some_and(|p| p.y <= low)
                });
                if slices || in_row {
                    let waits = self.fine.moving();
                    let scroller = &mut self.scroller;
                    let tool = Tool::Slice;
                    if let Some(new) =
                        (self.tools).input(ui, &grid, scroller, tool, &edit, place, snap, waits, m)
                    {
                        edit = new.clone();
                        out.push(Action::Plan(new));
                    }
                    taken = true;
                }
                let shown = self.tools.shown(&edit);
                if self.tools.touching() {
                    self.finger = self.tools.finger(&shown, place.0);
                }
                sliced = Some(shown);
            }
            if !taken
                && !plain
                && let Some((new, sel, anim)) =
                    self.grid_input(ui, &grid, &f, axis, &pts, max, snap, m, now)
            {
                pts = self.commit(at, key, new, sel, anim, now, &mut out);
            }
        }
        let edit = (plan.clone().or_else(|| sliced.clone()))
            .or_else(|| slot.and_then(|s| s.file.edit.as_deref().cloned()));

        // The fades as they are being pulled.
        let fades = self.fade.map_or_else(|| clip.fades(), |d| d.now);
        let pulled = self.fade.filter(|d| d.armed).map(|d| {
            let mut pulled = clip.clone();
            let level = slot.map_or(1.0, |s| s.params[0]);
            pulled.set_curved_fades(points::raw(level), d.now, d.curves);
            pulled
        });

        // 2 … 7 over the grid.
        let gp = ui.painter_at(f.grid);
        let drawn = region::playhead_tick(Some(clip), t.tick.saturating_add_signed(t.lead))
            .map(|p| geom::playhead(p, loop_beats * f64::from(PPQ)));
        if let (true, Some(s), Some(w)) = (gear, source, wave) {
            let vol = PointKey::Envelope(0);
            // The level as a finger draws it now.
            let level = match &self.gesture {
                Gesture::Points(Move {
                    preview: Some((p, _)),
                    ..
                }) if self.lane == 0 => p.clone(),
                _ => points::points(pulled.as_ref().unwrap_or(clip), vol),
            };
            let mut played = drawn.filter(|_| t.playing).map(|tick| deck::Played {
                x: axis.x(tick),
                within: None,
            });
            // A slice that was tapped lights up as it sounds, with no line running through it.
            if let Some(((a, b), since)) = self.tools.lit {
                let beats = (now - since) * tempo / 60.0;
                let at = a * w.end() + beats;
                // The light goes out behind its end.
                let tail = f64::from(deck::LIGHT * u / axis.beat_w);
                if t.playing || beats < 0.0 || at > b * w.end() + tail {
                    self.tools.lit = None;
                } else {
                    played = Some(deck::Played {
                        x: axis.x(at * f64::from(PPQ)),
                        within: Some([a, b].map(|p| axis.x(p * w.end() * f64::from(PPQ)))),
                    });
                    ui.ctx().request_repaint();
                }
            }
            if lanes > 1 {
                let whole = whole.expect("lanes are a slot's");
                self.paint_lanes(
                    (&gp, cx),
                    (&f, axis, &strips),
                    (whole, &waves),
                    (w, edit.as_ref()),
                    (&level, vol.max()),
                    (ink, comp, played),
                    tempo,
                );
            } else {
                deck::bars(
                    &gp,
                    m,
                    &mut self.peaks,
                    (&f, axis),
                    (s, w, edit.as_ref()),
                    (&level, vol.max(), 0.0),
                    &|_| ink,
                    played,
                    tempo,
                );
            }
        } else if let (Some(s), Some(w)) = (source, wave) {
            let tint = mix(c.text, color, 1.0 - WAVE_TEXT).to_color32();
            let fill = tint.gamma_multiply(WAVE_ALPHA);
            self.paint_wave(&gp, &f, axis, s, (w, edit.as_ref()), fill, m);
        }
        let (t0, t1) = (axis.tick(f.grid.left()), axis.tick(f.grid.right()));
        let control = c.control_fill.to_color32();
        let size = self.snap.size;
        for (tick, w) in grid_lines(t0.max(0.0), t1, axis.beat_w, u, sig, MARK_GAP, size) {
            let x = m.floor_px(axis.x(tick)) - (w / 2.0).floor() * px;
            let r = Rect::from_x_y_ranges(x..=x + w * px, f.grid.y_range());
            let line = if gear {
                widgets::gear::shade(cx, if w > 2.0 { -0.95 } else { -0.72 })
            } else {
                control
            };
            gp.rect_filled(r, 0.0, line);
        }
        let line_w = LINE_PX * px;
        let menu = c.menu_fill.to_color32();
        for other in (0..ENVELOPES).filter(|&k| k != self.lane && tool.is_none() && !gear) {
            let key = PointKey::Envelope(other as i16);
            curve(
                &gp,
                &f,
                axis,
                &points::points(clip, key),
                key.max(),
                line_w,
                |_| menu,
            );
        }
        if self.lane > 0 && tool.is_none() && !comp {
            let y = m.floor_px(f.value.center().y);
            let r = Rect::from_x_y_ranges(f.grid.x_range(), y..=y + px);
            gp.rect_filled(r, 0.0, control);
        }
        let loop_ticks = loop_beats * f64::from(PPQ);
        // In the app's look it ends where the clip does: what lies past that is not heard.
        let end = match clip.window().filter(|_| gear) {
            Some((_, end)) => f64::from(end),
            None => loop_ticks,
        };
        let past = axis.x(end).max(f.grid.left());
        if past < f.grid.right() {
            let r = Rect::from_x_y_ranges(past..=f.grid.right(), f.value.y_range());
            let dark = if gear { 0.5 } else { PAST_LOOP_ALPHA };
            let alpha = (dark * 255.0).round() as u8;
            gp.rect_filled(r, 0.0, Color32::from_black_alpha(alpha));
        }
        let marker = |x: f32, fill: Color32| {
            if f.grid.left() < x && x < f.grid.right() {
                let x = m.floor_px(x);
                gp.rect_filled(
                    Rect::from_x_y_ranges(x..=x + px, f.grid.y_range()),
                    0.0,
                    fill,
                );
            }
        };
        if let Some(w) = wave {
            marker(axis.x(w.end() * f64::from(PPQ)), menu);
        }
        if let Some((s, e)) = song.play_loop {
            for edge in [s, e] {
                let line = if gear {
                    crate::ui::main_screen::deck::loop_ink().gamma_multiply(0.7)
                } else {
                    ink
                };
                marker(axis.x((i64::from(edge) - origin) as f64), line);
            }
        }
        if gear && !comp {
            let name = if tool == Some(Tool::Warp) {
                "HITS"
            } else {
                "FADE"
            };
            let painter = ui.painter_at(f.grid.union(f.column));
            if cuts_h > 0.0 {
                let open = f.grid.union(f.column);
                let open = open.with_max_y(f.grid.top() + cuts_h);
                rows::paint(&ui.painter_at(open), cx, &f, cuts_h - row_h, "CUT");
            }
            rows::paint(&painter, cx, &f, cuts_h, name);
        }
        let mut display = None;
        if let (Some(tool), Some(plan), Some(s), Some(w)) = (tool, &plan, source, wave) {
            let scale = Scale::new(axis, w).with(row_h, tempo);
            let place = (scale.with_cuts(cuts_h).in_lane(f.grid, strip), &f);
            (self.tools).paint(&gp, cx, tool, plan, place, (s, w), snap, ink);
            // The neighbours of the slice in focus step back.
            if let Some((aim, beats)) = self.aim.filter(|_| self.near.dark() > 0.0) {
                let black = (165.0 * self.near.dark()) as u8;
                let x = |share: f64| axis.x(share * beats * f64::from(PPQ));
                let room = f.grid.with_min_y(f.grid.top() + cuts_h + row_h);
                for side in [
                    room.with_max_x(x(aim.place.0).min(room.right())),
                    room.with_min_x(x(aim.place.1).max(room.left())),
                ] {
                    if side.is_positive() {
                        gp.rect_filled(side, 0.0, Color32::from_black_alpha(black));
                    }
                }
            }
            display = self.tools.says(plan, place.0, snap, m).filter(|_| gear);
        }
        if comp {
            if lanes > 1
                && let Some(w) = wave
            {
                let x = |t: f64| axis.x(t * w.end() * f64::from(PPQ));
                let row = (plays_row, f.column);
                let painter = ui.painter_at(f.grid.union(f.column));
                comp::plays(&painter, cx, row, self.comping.shown(), &x);
            }
        } else if gear && tool.is_none() && slot.is_some() {
            if let (Some(plan), Some(w)) = (&sliced, wave) {
                let scale = Scale::new(axis, w).with(row_h, tempo);
                let place = (scale.with_cuts(cuts_h), &f);
                self.tools.paint_row(&gp, cx, plan, place, ink);
                display = self.tools.says(plan, place.0, snap, m);
            }
            let shown = pulled.as_ref().unwrap_or(clip);
            self.paint_fade_row(&gp, cx, (&f, cuts_h, row_h), axis, shown, fades, ink);
        } else if self.lane == 0 && slot.is_some() {
            paint_fades(&gp, cx, &f, axis, clip, fades);
        }
        let shown = match &self.gesture {
            Gesture::Points(Move {
                preview: Some((p, s)),
                ..
            }) => (p.clone(), s.clone()),
            _ => (pts.clone(), self.sel.clone()),
        };
        if !self.bare || shown.0.len() > pts.len() {
            self.paint_points(&gp, cx, &f, axis, &shown, max, ink, now);
        }
        if let Some((x, text)) = display {
            rows::display(&gp, cx, rows::display_rect(&f, cuts_h, x, &text, m), &text);
        }
        let boxing = if let Gesture::Marquee { from, to } = self.gesture {
            let r = Rect::from_two_pos(from, to);
            let text = c.text.to_color32();
            gp.rect(
                r,
                0.0,
                text.gamma_multiply(0.1),
                Stroke::new(px, text),
                egui::StrokeKind::Inside,
            );
            true
        } else {
            false
        };
        if let Some(w) = wave.filter(|_| tool != Some(Tool::Slice) && !comp) {
            self.paint_stretch(ui, cx, &band, axis.x(w.end() * f64::from(PPQ)), now);
        }
        #[cfg(any(target_arch = "wasm32", test))]
        crate::app::live::points(
            ui,
            cx,
            song,
            (
                "audio",
                &crate::app::live::Plot {
                    frame: &f,
                    axis,
                    key,
                    radius: m.u(POINT_R),
                    line: line_w,
                },
                at,
            ),
            (
                (&shown.0, &shown.1),
                match &self.gesture {
                    Gesture::Points(Move {
                        orig,
                        sel,
                        preview: Some(_),
                        ..
                    }) => Some((&orig[..], &sel[..])),
                    _ => None,
                },
            ),
            (
                TimeRange::in_clip(song.play_loop, origin)
                    .map(|r| (f64::from(r.start), f64::from(r.end))),
                (self.stretch.len.and(wave)).map(|w| w.end() * f64::from(PPQ)),
            ),
            t.covered,
        );

        // The ruler, its range and region menu, and the playhead.
        let rows = housing::rows(f.time.with_min_x(f.snap.left()), f.time.left(), m);
        let time = if gear { rows.marks } else { f.time };
        let rp = ui.painter_at(time);
        if !gear {
            timeline::ruler(&rp, time, time, axis.origin, axis.beat_w, sig, cx);
        }
        let playhead =
            region::playhead_tick(Some(clip), t.tick).map(|p| geom::playhead(p, loop_ticks));
        let ruler = RangeRuler {
            strip: time,
            axis,
            grid: snap,
            sig,
            ink,
            range: TimeRange::in_clip(song.play_loop, origin),
            playhead,
        };
        if report.scrolled[X] || report.zoomed[X] {
            self.region.view_moved();
        }
        let mut snap_touch = None;
        if gear {
            let auto = auto_grid(view.beat_w, u, sig);
            let text = crate::ui::main_screen::grid_name(self.snap.size, auto);
            let magnet = housing::Magnet {
                text: &text,
                on: self.snap.on,
                fixed: false,
                ink,
            };
            let o = (self.head).show(ui, cx, (id, rows), &ruler, (0.0, loop_ticks), magnet);
            if let Some(range) = o.range {
                out.push(Action::PlayLoop(range.and_then(|r| r.song_loop(origin))));
            }
            if let Some(at) = o.menu {
                self.region.open_menu(at);
            }
            snap_touch = o.snap;
        }
        self.region.banded = gear;
        let r = self
            .region
            .show_with(ui, id.with("region"), &ruler, &region::audio_items, cx);
        timeline::scroll_thumb(&rp, time, axis, (0.0, loop_ticks), cx);
        // A ruler press waiting for its long press is the scroller's too, until its range starts.
        if self.region.pending() {
            self.scroller.claim();
        } else if self.region.dragging() || self.head.busy() {
            self.scroller.yield_touch();
        }
        if let Some(range) = r.range {
            out.push(Action::PlayLoop(range.and_then(|r| r.song_loop(origin))));
        }
        if let Some(tick) = r.playhead {
            self.sel.fill(false);
            self.paste = None;
            if t.playing || f64::from(tick) < loop_ticks || loop_ticks <= 0.0 {
                out.push(Action::SetPlayhead(region::seek_tick(Some(clip), tick)));
            }
        }
        if let Some((op, range)) = r.pick {
            out.push(Action::Region {
                key,
                op,
                range,
                playhead: playhead.map_or(0, |p| p as u32),
            });
        }
        // Clipped at the value column's right edge: at beat 0 the line's left half shows in the t gap. While the knob
        // is dragged, the line and the disc follow the finger.
        let line = ui.painter_at(f.grid.with_min_x(f.column.right()));
        let x = (self.knob).line_x(
            ui,
            m,
            &ruler,
            loop_ticks - 1.0,
            axis.x(drawn.unwrap_or(0.0)),
        );
        timeline::playhead_line(&line, f.grid, x, cx);

        // Over the grid: the floating row, `Paste`, the Snap button and its menu.
        self.row.covered = t.covered;
        if let Some((new, sel)) = self.floating_row(ui, cx, &f, axis, &pts, max, boxing) {
            self.commit(at, key, new, sel, Anim::Wobble, now, &mut out);
        }
        if let Some((new, sel)) = self.paste_button(ui, cx, (&f, axis), &pts, max, snap) {
            self.quiet = false;
            self.commit(at, key, new, sel, Anim::Pop, now, &mut out);
        }
        if gear {
            match snap_touch {
                Some(SnapTouch::Menu) => self.snap_menu = true,
                Some(SnapTouch::Toggle) => {
                    self.snap.on = !self.snap.on;
                    crate::haptics::toggle(ui.ctx(), self.snap.on);
                }
                None => {}
            }
        } else {
            self.snap_button(ui, id, f.snap, ink, cx);
        }
        // The playhead knob over them all, the Snap button too, which it overhangs at beat 0 (the playhead line's
        // z-order), and whose touches it takes there while it shows, as the playlist's.
        self.knob.armed = t.armed;
        self.knob.handle = gear;
        let shown = gear || timeline::knob_shown(t.playing, self.row.showing());
        match (self.knob).show(ui, id.with("knob"), time, x, shown, cx) {
            Some(KnobGesture::Tap) => out.push(Action::Play),
            Some(KnobGesture::Drop(x)) => {
                let tick = self.knob.drop_tick(ui, &ruler, loop_ticks - 1.0, x) as u32;
                let tick = region::seek_tick(Some(clip), tick);
                out.push(Action::Seek(tick));
            }
            None => {}
        }
        self.snap_menu(ui, id, f.snap, cx);
        if gear {
            self.said(ui, cx, (id, &f), clip, (axis, tempo), &mut out);
        }
        if self.anim.is_some() {
            ui.ctx().request_repaint();
        }
        out
    }

    /// The sounds of a clip with more lanes, each in its strip: on the lanes' page (`comp`) what plays is lit in its lane's
    /// colour, on the others the picked one is, whose wave and edit are `worked`, and the rest stands back.
    #[allow(clippy::too_many_arguments)]
    fn paint_lanes(
        &mut self,
        (gp, cx): (&egui::Painter, &UiCtx),
        (f, axis, strips): (&Frame, TimeAxis, &[Rect]),
        (slot, waves): (&SamplerSlot, &[Option<Waveform>]),
        worked: (Wave, Option<&ClipEdit>),
        level: (&[Point], u16),
        (ink, comp, played): (Color32, bool, Option<deck::Played>),
        tempo: f64,
    ) {
        let m = cx.m;
        let wave_at = |k: usize| {
            let (slot, s) = (slot.lane(k), &waves.get(k)?.as_ref()?.data);
            let stretch = stretch_of(slot);
            let reverse = slot.file.reverse;
            let frames = s.frames();
            let w = Wave::new(
                frames,
                s.sample_rate,
                tempo,
                slot.params[2],
                stretch,
                reverse,
            );
            (w.per_beat > 0.0 && w.per_beat.is_finite()).then_some(w)
        };
        // All last as long as the first, also while that is being stretched.
        let (picked, free) = (self.comping.picked, !comp);
        let first = match free && picked == 0 {
            true => Some(worked.0),
            false => wave_at(0),
        };
        let Some(end) = first.map(Wave::end) else {
            return;
        };
        let ppq = f64::from(PPQ);
        let mut peaks = std::mem::take(&mut self.comping.peaks);
        for (k, strip) in strips.iter().enumerate() {
            if comp {
                let x = |t: f64| axis.x(t * end * ppq);
                comp::parts(gp, cx, *strip, self.comping.shown(), k, &x);
            }
            let own = free && k == picked;
            let Some(source) = waves.get(k).and_then(Option::as_ref) else {
                continue;
            };
            let Some(wave) = (if own { Some(worked.0) } else { wave_at(k) }) else {
                continue;
            };
            let edit = match own {
                true => worked.1,
                false => slot.lane(k).file.edit.as_deref(),
            };
            let tone = |beat: f64| match (comp, own) {
                (true, _) => self.comping.tone(k, beat / end),
                (_, true) => ink,
                _ => comp::COLORS[k].gamma_multiply(0.4),
            };
            let rounds = comp::rounds(wave.end(), end);
            peaks[k].resize_with(rounds, Peaks::default);
            // What is longer than the clip is not heard, but where it is worked on its end is seen.
            let last = if own { wave.end().max(end) } else { end };
            let clip = gp.clip_rect();
            let painter = gp.with_clip_rect(clip.with_max_x(axis.x(last * ppq).min(clip.right())));
            let frame = Frame {
                value: *strip,
                ..*f
            };
            for (n, peaks) in peaks[k].iter_mut().enumerate() {
                let from = n as f64 * wave.end();
                let axis = TimeAxis {
                    origin: axis.x(from * ppq),
                    ..axis
                };
                let sound = axis.origin..=axis.x(wave.end() * ppq);
                if *sound.start() > f.grid.right() || *sound.end() < f.grid.left() {
                    continue;
                }
                deck::bars(
                    &painter,
                    m,
                    peaks,
                    (&frame, axis),
                    (source, wave, edit),
                    (level.0, level.1, from),
                    &tone,
                    played.filter(|_| comp || own),
                    tempo,
                );
            }
        }
        self.comping.peaks = peaks;
    }

    /// A gesture's final points: they and their selection become the editor's, and the edit goes out.
    #[allow(clippy::too_many_arguments)]
    fn commit(
        &mut self,
        at: At,
        key: PointKey,
        pts: Vec<Point>,
        sel: Vec<bool>,
        anim: Anim,
        now: f64,
        out: &mut Vec<Action>,
    ) -> Vec<Point> {
        self.sel = sel;
        self.seen = Some((at, self.lane, pts.clone()));
        self.anim = Some((anim, now));
        out.push(Action::Points {
            key,
            points: pts.clone(),
        });
        pts
    }

    /// The stretch the sample shows with: the dragged length's while the handle is dragged, else the slot's.
    fn preview_stretch(&self, s: &SampleData, tempo: f64, slot: &SamplerSlot) -> f64 {
        match self.stretch.len {
            Some(len) => {
                stretch_ratio(len, s.sample_rate, tempo, s.frames()).max(f64::MIN_POSITIVE)
            }
            None => stretch_of(slot),
        }
    }

    /// The selected points' box: x at their ticks, y at their drawn centres.
    fn sel_box(
        &self,
        f: &Frame,
        axis: TimeAxis,
        pts: &[Point],
        sel: &[bool],
        max: u16,
    ) -> Option<Rect> {
        let at = |p: &Point| pos2(axis.x(p.tick.into()), f.point_y(p.value, max));
        (pts.iter().zip(sel))
            .filter(|(_, s)| **s)
            .map(|(p, _)| Rect::from_min_max(at(p), at(p)))
            .reduce(Rect::union)
    }

    /// The right-edge handle, with ≥ 2 points selected: the end capsule of their box grown by the point radius (the
    /// points as drawn).
    fn scale_handle(&self, bx: Option<Rect>, sel: &[bool], m: &Metrics) -> Option<Rect> {
        let bx = bx.filter(|_| sel.iter().filter(|s| **s).count() >= 2)?;
        Some(crate::ui::clips::end_handle(bx.expand(m.u(POINT_R)), m))
    }

    /// The gesture a press at `p` starts (module docs).
    #[allow(clippy::too_many_arguments)]
    fn press(
        &mut self,
        f: &Frame,
        axis: TimeAxis,
        pts: &[Point],
        max: u16,
        p: Pos2,
        m: &Metrics,
        now: f64,
    ) -> Gesture {
        let bx = self.sel_box(f, axis, pts, &self.sel, max);
        let moving = |scale, bound, sel: Vec<bool>| {
            Gesture::Points(Move {
                at: p,
                scale,
                orig: pts.to_vec(),
                sel,
                bound,
                armed: false,
                preview: None,
            })
        };
        // A quiet selection's handle and frame take no touch; a touch on one of its points binds it as not showing.
        if self
            .scale_handle(bx, &self.sel, m)
            .is_some_and(|h| !self.quiet && h.expand(m.u(SCALE_REACH)).contains(p))
        {
            return moving(true, None, self.sel.clone());
        }
        if let Some(i) = f.hit(axis, pts, max, p, m).filter(|_| !self.bare) {
            let was = self.sel[i] && !self.quiet;
            if !self.sel[i] {
                self.sel = (0..pts.len()).map(|j| j == i).collect();
            }
            self.anim = Some((Anim::Grow, now));
            return moving(false, Some((i, was)), self.sel.clone());
        }
        if !self.quiet && bx.is_some_and(|r| r.expand(m.u(HIT_R)).contains(p)) {
            self.anim = Some((Anim::Grow, now));
            return moving(false, None, self.sel.clone());
        }
        Gesture::Press { at: p, since: now }
    }

    /// Taps, long presses and drags on the grid (module docs). Returns a gesture's final points, selection and
    /// animation, and the scroll in points.
    #[allow(clippy::too_many_arguments)]
    fn grid_input(
        &mut self,
        ui: &Ui,
        grid: &Response,
        f: &Frame,
        axis: TimeAxis,
        pts: &[Point],
        max: u16,
        snap: Option<f64>,
        m: &Metrics,
        now: f64,
    ) -> Option<Edit> {
        let down = primary_down_live(ui, grid.id);
        let (pressed, pos, multi) = ui.input(|i| {
            let p = &i.pointer;
            (
                p.primary_pressed(),
                p.interact_pos(),
                i.multi_touch().is_some(),
            )
        });
        // A pinch only zooms; a press held over a focus loss is up and stale (`primary_down_live`): either ends the
        // gesture with no tap, drop or `Paste`.
        let stale = !down && ui.input(|i| i.pointer.primary_down());
        if multi || stale || ui.input(|i| !i.focused || crate::ui::focus_lost(i)) {
            self.gesture = Gesture::Idle;
            self.paste = None;
            return None;
        }
        self.quiet &= self.sel.contains(&true);
        if pressed
            && grid.is_pointer_button_down_on()
            && let Some(p) = pos
        {
            self.paste = None;
            self.gesture = self.press(f, axis, pts, max, p, m, now);
            // Empty grid is the scroller's until a long press holds it.
            if matches!(self.gesture, Gesture::Press { .. }) {
                self.scroller.claim();
            }
        }
        if !matches!(self.gesture, Gesture::Idle) {
            ui.ctx().request_repaint();
        }
        let u = m.u(1.0);
        if down && let Some(p) = pos {
            let next = match &mut self.gesture {
                Gesture::Press { at, since } => {
                    let moved = gesture::left_calm(*at, Some(p), u);
                    if gesture::is_long(now - *since) {
                        self.scroller.yield_touch();
                        Some(if moved {
                            Gesture::Marquee { from: *at, to: p }
                        } else {
                            Gesture::Hold { at: *at }
                        })
                    } else if moved {
                        // A drag: the scroller scrolls it.
                        Some(Gesture::Pan { last: p })
                    } else {
                        None
                    }
                }
                Gesture::Hold { at } if gesture::left_calm(*at, Some(p), u) => {
                    Some(Gesture::Marquee { from: *at, to: p })
                }
                Gesture::Marquee { to, .. } => {
                    *to = p;
                    None
                }
                Gesture::Pan { last } => {
                    *last = p;
                    None
                }
                Gesture::Points(g) => {
                    g.armed |= gesture::left_calm(g.at, Some(p), u);
                    if g.armed {
                        let d = p - g.at;
                        let dt = f64::from(d.x / axis.beat_w) * f64::from(PPQ);
                        let dr = f64::from(d.y) * 127.0 / f64::from(f.value.height());
                        g.preview = if g.scale {
                            points::scaled(&g.orig, &g.sel, dt, snap)
                        } else {
                            points::moved(&g.orig, &g.sel, dt, dr, snap, max)
                        };
                    }
                    None
                }
                _ => None,
            };
            if let Some(g) = next {
                self.gesture = g;
            }
        }
        match self.gesture {
            Gesture::Hold { at } => {
                self.paste = (!clipboard(ui.ctx()).is_empty()).then_some((at, axis.tick(at.x)));
            }
            Gesture::Marquee { .. } => self.paste = None,
            _ => {}
        }
        if down {
            return None;
        }
        let gesture = match std::mem::take(&mut self.gesture) {
            // Released in the frame its 300 ms come due: a long press without a move.
            Gesture::Press { at, since } if gesture::is_long(now - since) => Gesture::Hold { at },
            g => g,
        };
        match gesture {
            // A quiet selection too.
            Gesture::Press { .. } if self.sel.contains(&true) => {
                self.sel.fill(false);
                None
            }
            Gesture::Press { at, .. } => {
                let (new, sel) = points::create(pts, axis.tick(at.x), f.row_at(at.y), snap, max);
                Some((new, sel, Anim::Pop))
            }
            Gesture::Hold { at } => {
                self.paste = (!clipboard(ui.ctx()).is_empty()).then_some((at, axis.tick(at.x)));
                None
            }
            Gesture::Marquee { from, to } => {
                let ticks = [axis.tick(from.x), axis.tick(to.x)];
                self.sel = points::marquee(pts, ticks, [f.row_at(from.y), f.row_at(to.y)], max);
                self.quiet = false;
                None
            }
            Gesture::Points(g) => {
                self.anim = Some((Anim::Wobble, now));
                // A move's release leaves its selection quiet; a tap or a scale shows it.
                self.quiet = g.armed && !g.scale;
                match (g.preview, g.armed, g.bound) {
                    (Some((new, sel)), ..) => Some((new, sel, Anim::Wobble)),
                    // A tap: a bound point not showing selected is the selection alone (out of a quiet one too);
                    // another tap deselects.
                    (None, false, Some((i, false))) => {
                        self.sel = (0..pts.len()).map(|j| j == i).collect();
                        None
                    }
                    (None, false, _) => {
                        self.sel.fill(false);
                        None
                    }
                    // Dragged back where it started.
                    (None, true, _) => {
                        self.sel = g.sel;
                        None
                    }
                }
            }
            Gesture::Pan { .. } | Gesture::Idle => None,
        }
    }

    /// The fade handles' touches: whether a finger is on one. A drag sets the fade live, its release is the edit.
    #[allow(clippy::too_many_arguments)]
    fn fade_input(
        &mut self,
        ui: &Ui,
        grid: &Response,
        (f, row): (&Frame, f32),
        axis: TimeAxis,
        clip: &Clip,
        (snap, tempo): (Option<f64>, f64),
        m: &Metrics,
        out: &mut Vec<Action>,
    ) -> bool {
        let down = primary_down_live(ui, grid.id);
        let (pressed, pos, multi) = ui.input(|i| {
            let p = &i.pointer;
            (
                p.primary_pressed(),
                p.interact_pos(),
                i.multi_touch().is_some(),
            )
        });
        if multi || ui.input(|i| !i.focused || crate::ui::focus_lost(i)) {
            self.fade = None;
            return false;
        }
        if pressed
            && grid.is_pointer_button_down_on()
            && clip.file.sample.is_some()
            && let Some(at) = pos
            && let Some(handles) = fade_handles((f, row), axis, clip, clip.fades(), m)
            && let Some(i) = match row > 0.0 {
                // The row's: the nearer of the two.
                true => (0..2)
                    .filter(|&i| {
                        at.y <= f.grid.top() + row + m.u(rows::UNDER)
                            && (handles[i].x - at.x).abs() <= m.u(rows::REACH)
                    })
                    .min_by(|&a, &b| {
                        let far = |i: usize| (handles[i].x - at.x).abs();
                        far(a).total_cmp(&far(b))
                    }),
                false => (0..2).find(|&i| handles[i].distance(at) <= m.u(FADE_REACH)),
            }
        {
            let from = clip.fades();
            self.fade = Some(FadeDrag {
                out: i == 1,
                at,
                from,
                now: from,
                armed: false,
                curved: clip.fade_curves(),
                curves: clip.fade_curves(),
            });
            self.said = None;
        }
        let (Some(drag), Some((start, end))) = (&mut self.fade, clip.window()) else {
            return false;
        };
        ui.ctx().request_repaint();
        if down {
            if let Some(p) = pos {
                if self.fine.moving() {
                    // The handle waits until the picture stands.
                    drag.at = p;
                }
                let was = drag.armed;
                drag.armed |= gesture::left_calm(drag.at, Some(p), m.u(1.0));
                if drag.armed && !was {
                    crate::haptics::play(ui.ctx(), crate::haptics::Kind::DragStart);
                }
                if drag.armed && row > 0.0 {
                    // Up it is there sooner, down later; a finger that only pulls sideways changes nothing.
                    let up = drag.at.y - p.y;
                    let up = up.signum() * (up.abs() - m.u(0.9)).max(0.0) / m.u(3.0);
                    let k = usize::from(drag.out);
                    let curve = (f32::from(drag.curved[k]) - 100.0 * up).round();
                    let (last, curve) = (drag.curves[k], curve.clamp(0.0, 100.0) as u8);
                    if fades::curve_name(last, drag.out) != fades::curve_name(curve, drag.out) {
                        crate::haptics::play(ui.ctx(), crate::haptics::Kind::Detent);
                    }
                    drag.curves[k] = curve;
                }
                if drag.armed {
                    let moved = f64::from((p.x - drag.at.x) / axis.beat_w) * f64::from(PPQ);
                    let (fade_in, fade_out) = drag.from;
                    let span = f64::from(end - start);
                    // Short fades stay free: a line only draws the handle from close by.
                    let near = f64::from(m.u(0.3) / axis.beat_w) * f64::from(PPQ);
                    let drawn = |t: f64| match snap {
                        Some(g) if ((t / g).round() * g - t).abs() < near && t > near => {
                            (t / g).round() * g
                        }
                        _ => t,
                    };
                    let ticks = |t: f64, room: u32| {
                        drawn(t).clamp(0.0, span - f64::from(room)).round() as u32
                    };
                    let last = drag.now;
                    drag.now = if drag.out {
                        (fade_in, ticks(f64::from(fade_out) - moved, fade_in))
                    } else {
                        (ticks(f64::from(fade_in) + moved, fade_out), fade_out)
                    };
                    // The finger feels the grid's lines, and where the fade ends.
                    let of = |f: (u32, u32)| if drag.out { f.1 } else { f.0 };
                    let (was, now) = (of(last), of(drag.now));
                    let cell = |t: u32| snap.map_or(0.0, |g| (f64::from(t) / g).round());
                    if was != now && now == 0 {
                        crate::haptics::play(ui.ctx(), crate::haptics::Kind::Snap);
                    } else if cell(was) != cell(now) {
                        crate::haptics::play(ui.ctx(), crate::haptics::Kind::Detent);
                    }
                }
            }
            return true;
        }
        let drag = *drag;
        self.fade = None;
        // Two taps on a grip take its fade away, as two taps reset a knob.
        let time = ui.input(|i| i.time);
        let twice = (self.fade_tap.take())
            .is_some_and(|(out, t)| out == drag.out && time - t < widgets::DOUBLE_TAP_S);
        if !drag.armed && twice {
            let mut lengths = drag.from;
            let mut curves = drag.curved;
            match drag.out {
                true => lengths.1 = 0,
                false => lengths.0 = 0,
            }
            curves[usize::from(drag.out)] = fades::SOFT;
            if (lengths, curves) != (drag.from, drag.curved) {
                crate::haptics::play(ui.ctx(), crate::haptics::Kind::Confirm);
                out.push(Action::Fades(lengths, curves));
            }
            self.said = None;
            return true;
        }
        self.fade_tap = (!drag.armed).then_some((drag.out, time));
        // A tap on a grip shows what it is worth, to type it.
        let mut said = fade_said(clip, axis, tempo, (drag.now, drag.curves), drag.out);
        said.until = ui.input(|i| i.time) + SAID_S;
        self.said = (row > 0.0).then_some(said);
        if drag.armed && (drag.from, drag.curved) != (drag.now, drag.curves) {
            crate::haptics::play(ui.ctx(), crate::haptics::Kind::DragEnd);
            out.push(Action::Fades(drag.now, drag.curves));
        }
        true
    }

    /// The stretch handle's input: a drag sets L; returns L on release (module docs).
    fn stretch_input(
        &mut self,
        ui: &mut Ui,
        id: Id,
        (f, axis, origin, snap, src, end_x): (&Frame, TimeAxis, i64, Option<f64>, f64, f32),
        m: &Metrics,
        now: f64,
    ) -> Option<f64> {
        let touch = stretch_box(f, end_x, m);
        // Off the grid it takes no new press; a drag that takes it there carries on.
        if touch.intersects(f.grid) {
            self.handle = Some(touch);
        } else if self.stretch.pressed.is_none() {
            return None;
        }
        let response = ui.interact(touch, id.with("stretch"), Sense::click_and_drag());
        // Every frame, for their latches: a press held over a focus loss is up, and a second finger is a pinch's.
        let down = primary_down_live(ui, response.id);
        let pinch = pinch_press(ui, response.id);
        let (pressed, pos, held) = ui.input(|i| {
            let p = &i.pointer;
            (p.primary_pressed(), p.interact_pos(), p.primary_down())
        });
        if pressed && response.is_pointer_button_down_on() {
            self.stretch.pressed = Some(now);
            self.stretch.origin = pos;
        }
        self.stretch.pressed?;
        // Either cancels the drag (the shared gesture law): let go, it sets nothing.
        let cancel = pinch || held && !down;
        if down && !cancel {
            if let (Some(p), Some(o)) = (pos, self.stretch.origin)
                && (self.stretch.len.is_some() || gesture::left_calm(o, Some(p), m.u(1.0)))
            {
                let tick = axis.tick(p.x - (touch.center().x - end_x));
                self.stretch.len = Some(stretch_len(tick, origin, snap, src));
            }
            return None;
        }
        let held = now - self.stretch.pressed.take().unwrap_or(now);
        self.stretch.released = Some((now, grow(held)));
        self.stretch.origin = None;
        self.stretch.len.take().filter(|_| !cancel)
    }

    /// The sample-length handle at the sample end `end_x` ([`stretch_handle`]), grown while pressed, wobbling once let
    /// go (the graph lane knob's law).
    fn paint_stretch(&mut self, ui: &Ui, cx: &UiCtx, f: &Frame, end_x: f32, now: f64) {
        let (growth, moving) = press_growth(self.stretch.pressed, self.stretch.released, now);
        if moving {
            ui.ctx().request_repaint();
        }
        let handle = stretch_handle(f, end_x, cx.m);
        crate::ui::clips::paint_handle(&ui.painter_at(f.grid), cx, handle, (1.0, growth), false);
    }

    /// 2: the waveform's columns over the sample's extent.
    #[allow(clippy::too_many_arguments)]
    fn paint_wave(
        &mut self,
        painter: &Painter,
        f: &Frame,
        axis: TimeAxis,
        source: &Waveform,
        (wave, edit): (Wave, Option<&ClipEdit>),
        fill: Color32,
        m: &Metrics,
    ) {
        let (x0, n) = pixel_columns(f.grid, m);
        let px = 1.0 / m.ppp();
        let bpp = f64::from(px / axis.beat_w);
        let left = axis.tick(x0) / f64::from(PPQ);
        let end = wave.end();
        let cols = self.peaks.get(source, (wave, edit), left, bpp, n);
        let rows = wave_rows(f.value, cols.len() == 2);
        let mut mesh = Mesh::default();
        for (col, &row) in cols.iter().zip(&rows) {
            for (i, &peak) in col.iter().enumerate() {
                let beat = left + i as f64 * bpp;
                if beat < -1e-9 || beat >= end - 1e-9 {
                    continue;
                }
                add_column(&mut mesh, x0 + i as f32 * px, peak, row, px, fill);
            }
        }
        painter.add(mesh);
    }

    /// 7: the current lane's curve and points, the selection's guides and the right-edge handle.
    #[allow(clippy::too_many_arguments)]
    fn paint_points(
        &self,
        painter: &Painter,
        cx: &UiCtx,
        f: &Frame,
        axis: TimeAxis,
        (pts, sel): &(Vec<Point>, Vec<bool>),
        max: u16,
        ink: Color32,
        now: f64,
    ) {
        let (m, text) = (cx.m, cx.theme.colors.text.to_color32());
        let px = 1.0 / m.ppp();
        let on = |i: usize| sel.get(i) == Some(&true);
        let gear = self.block.on();
        let seg = |i: usize| match gear || on(i) || on(i + 1) {
            true => text,
            false => ink,
        };
        curve(painter, f, axis, pts, max, LINE_PX * px, seg);
        let k = self.anim_scale(now);
        for (i, p) in pts.iter().enumerate() {
            let centre = pos2(axis.x(p.tick.into()), f.point_y(p.value, max));
            let r = m.u(POINT_R) * if on(i) { k } else { 1.0 };
            if self.block.on() {
                let dark = crate::ui::widgets::gear::shade(cx, -0.45);
                let fill = if on(i) { ink } else { dark };
                let rim = Stroke::new(m.u(0.07), if on(i) { text } else { ink });
                painter.circle(centre, r * 1.35, fill, rim);
                continue;
            }
            painter.circle_filled(centre, r, if on(i) { text } else { ink });
        }
        // The point in the finger says what it is worth.
        if gear
            && let Gesture::Points(Move {
                bound: Some((i, _)),
                preview: Some(_),
                ..
            }) = &self.gesture
            && let Some(p) = pts.get(*i)
        {
            let at = pos2(axis.x(p.tick.into()), f.point_y(p.value, max));
            deck::bubble(
                painter,
                cx,
                f,
                at,
                self.lane,
                f32::from(p.value) / f32::from(max),
            );
        }
        let Some(bx) = self.sel_box(f, axis, pts, sel, max) else {
            return;
        };
        let g = f.grid;
        let v = |x: f32| Rect::from_x_y_ranges(m.floor_px(x)..=m.floor_px(x) + px, g.y_range());
        let h = |y: f32| Rect::from_x_y_ranges(g.x_range(), m.floor_px(y)..=m.floor_px(y) + px);
        let mut guides = vec![v(bx.left()), h(bx.top())];
        if bx.width() > px {
            guides.push(v(bx.right()));
        }
        if bx.height() > px {
            guides.push(h(bx.bottom()));
        }
        for r in guides {
            painter.rect_filled(r, 0.0, text);
        }
        if let Some(handle) = self.scale_handle(Some(bx), sel, m).filter(|_| !self.quiet) {
            crate::ui::clips::paint_handle(painter, cx, handle, (1.0, 0.0), false);
        }
    }

    /// The selected points' radius factor: pop-in 1.0515·sin(1.885·(1 − a)); dragged 2 − 0.6a (a ≥ 0.01); the release
    /// wobble 1 + (1 − a)·sin(2π·(1 − a)).
    fn anim_scale(&self, now: f64) -> f32 {
        let Some((anim, t0)) = self.anim else {
            return 1.0;
        };
        let a = pop_in(ANIM_RATE, now - t0);
        match anim {
            Anim::Pop if a > 0.0 => POP_GAIN * (POP_W * (1.0 - a)).sin(),
            Anim::Grow => {
                let a = ANIM_RATE.powf(((now - t0) * 60.0) as f32).max(DRAG_FLOOR);
                2.0 - 0.6 * a
            }
            Anim::Wobble => 1.0 + (1.0 - a) * (std::f32::consts::TAU * (1.0 - a)).sin(),
            Anim::Pop => 1.0,
        }
    }

    /// `Copy` and `Delete` over the point selection in a [`FloatingRow`] (waiting for a marquee). `Copy` fills the
    /// clipboard; returns the points `Delete` leaves.
    #[allow(clippy::too_many_arguments)]
    fn floating_row(
        &mut self,
        ui: &mut Ui,
        cx: &UiCtx,
        f: &Frame,
        axis: TimeAxis,
        pts: &[Point],
        max: u16,
        boxing: bool,
    ) -> Option<(Vec<Point>, Vec<bool>)> {
        let bx = self.sel_box(f, axis, pts, &self.sel, max);
        let handles: Vec<Rect> = self.scale_handle(bx, &self.sel, cx.m).into_iter().collect();
        let row_h = f.value.height() / 127.0;
        // The row floats over the touch frame (the box grown by 1.25 U, as the automation editor's), so a release
        // anywhere a touch binds the selection re-shows it.
        // A quiet selection has no row, which a release on it brings back neither.
        let sel = bx
            .filter(|_| !boxing && !self.quiet && self.paste.is_none())
            .map(|rect| Selection {
                rect: rect.expand(cx.m.u(HIT_R)),
                one_row: rect.height() < row_h,
                handles: &handles,
            });
        let view = GridView {
            grid: f.grid,
            map: [axis.origin, f.value.top(), axis.beat_w, f.value.height()],
        };
        let (i, _) = self
            .row
            .show(ui, "audio_point_button", sel, view, &OPS, cx)?;
        ui.ctx().request_repaint();
        if i == 0 {
            set_clipboard(ui.ctx(), points::copy(pts, &self.sel, max));
            return None;
        }
        let kept: Vec<Point> = (pts.iter().zip(&self.sel))
            .filter(|(_, s)| !**s)
            .map(|(p, _)| *p)
            .collect();
        let n = kept.len();
        Some((kept, vec![false; n]))
    }

    /// The `Paste` insert menu ([`crate::ui::automation::paste_menu`]); a separate tap commits the clipboard.
    fn paste_button(
        &mut self,
        ui: &mut Ui,
        cx: &UiCtx,
        (f, axis): (&Frame, TimeAxis),
        pts: &[Point],
        max: u16,
        snap: Option<f64>,
    ) -> Option<(Vec<Point>, Vec<bool>)> {
        let copied = clipboard(ui.ctx());
        if copied.is_empty() {
            self.paste = None;
            return None;
        }
        let (finger, tick) = self.paste?;
        let id = Id::new("audio_editor").with("paste");
        let x = axis.x(snap_round(tick, snap).max(0.0));
        let tap = crate::ui::automation::paste_menu(ui, cx, id, f, x, finger)?;
        self.paste = None;
        tap.then(|| points::paste(pts, &copied, tick, snap, max))
    }

    /// The Snap button in `cell` ([`widgets::snap_button`]): a tap toggles snap, a long press or a right click opens
    /// the snap menu.
    fn snap_button(&mut self, ui: &mut Ui, id: Id, cell: Rect, ink: Color32, cx: &UiCtx) {
        match widgets::snap_button(ui, id.with("snap"), cell, (self.snap.on, ink), cx) {
            Some(SnapTouch::Menu) => self.snap_menu = true,
            Some(SnapTouch::Toggle) => self.snap.on = !self.snap.on,
            None => {}
        }
    }

    /// The snap menu while open: the time modes and the grid sizes ([`time_items`]), the current ones highlighted; a
    /// mode's pick sets it and turns snap on, a size's sets the grid.
    fn snap_menu(&mut self, ui: &Ui, id: Id, cell: Rect, cx: &UiCtx) {
        if !self.snap_menu {
            return;
        }
        let ctx = ui.ctx();
        let items = time_items(self.snap);
        let result = popup::show(
            ctx,
            id.with("snap menu"),
            cell.center(),
            ctx.content_rect(),
            &items,
            cx,
        );
        if let Some(pick) = result.selected {
            self.snap = pick.snap(self.snap);
        }
        if result.close {
            self.snap_menu = false;
            ctx.request_repaint();
        }
    }
}

/// What the fade-in, or the fade-out (`out`), of `clip` is worth with these lengths and curves.
fn fade_said(
    clip: &Clip,
    axis: TimeAxis,
    tempo: f64,
    (lengths, curves): ((u32, u32), [u8; 2]),
    out: bool,
) -> Said {
    let (start, end) = clip.window().unwrap_or_default();
    let (ticks, tick, name) = match out {
        false => (lengths.0, start + lengths.0, "FADE IN"),
        true => (lengths.1, end.saturating_sub(lengths.1), "FADE OUT"),
    };
    let ms = f64::from(ticks) / f64::from(PPQ) * 60_000.0 / tempo;
    let curve = fades::curve_name(curves[usize::from(out)], out);
    Said {
        text: match ticks {
            0 => format!("{name} OFF"),
            _ => format!("{name} {ms:.0} ms  {curve}"),
        },
        x: axis.x(tick.into()),
        out,
        until: 0.0,
        typed: None,
    }
}

impl AudioEditor {
    /// The clip's fades in the row: their ramps, as loud as the sound is, and the two grips.
    #[allow(clippy::too_many_arguments)]
    fn paint_fade_row(
        &self,
        p: &Painter,
        cx: &UiCtx,
        (f, under, row_h): (&Frame, f32, f32),
        axis: TimeAxis,
        clip: &Clip,
        fades: (u32, u32),
        ink: Color32,
    ) {
        let m = cx.m;
        let (Some(grips), Some((start, end))) = (
            fade_handles((f, row_h), axis, clip, fades, m),
            clip.window(),
        ) else {
            return;
        };
        let row = rows::rect(f, under, m);
        let key = PointKey::Envelope(0);
        let level = points::points(clip, key);
        let at = |tick: f64| deck::through(&level, tick, f32::from(key.max()));
        let ends = [(start, start + fades.0), (end, end.saturating_sub(fades.1))];
        for (k, ((edge, inner), grip)) in ends.into_iter().zip(grips).enumerate() {
            let (a, b) = (f64::from(edge), f64::from(inner));
            let top = at(b).max(1e-3);
            let way = |t: f32| at(a + (b - a) * f64::from(t)) / top;
            let xs = (axis.x(a), axis.x(b));
            rows::ramp(p, row, xs, way, ink.gamma_multiply(0.75));
            let held = self.fade.is_some_and(|d| usize::from(d.out) == k);
            rows::grip(p, cx, row, grip.x, held.then_some(ink));
        }
    }

    /// The display of the fade in the finger, and for a moment after: a tap on it takes its length in ms.
    fn said(
        &mut self,
        ui: &mut Ui,
        cx: &UiCtx,
        (id, f): (Id, &Frame),
        clip: &Clip,
        (axis, tempo): (TimeAxis, f64),
        out: &mut Vec<Action>,
    ) {
        let m = cx.m;
        let painter = ui.painter_at(f.grid);
        if let Some(d) = self.fade.filter(|d| d.armed) {
            let said = fade_said(clip, axis, tempo, (d.now, d.curves), d.out);
            let r = rows::display_rect(f, 0.0, said.x, &said.text, m);
            return rows::display(&painter, cx, r, &said.text);
        }
        let now = ui.input(|i| i.time);
        let Some(said) = &mut self.said else {
            return;
        };
        if now > said.until && said.typed.is_none() {
            self.said = None;
            return;
        }
        let r = rows::display_rect(f, 0.0, said.x, &said.text, m);
        let Some(typed) = &mut said.typed else {
            rows::display(&painter, cx, r, &said.text);
            let tap = ui.interact(r.expand(m.u(0.25)), id.with("said"), Sense::click());
            if tap.clicked() {
                crate::haptics::fine(ui.ctx());
                let digits = |c: &char| c.is_ascii_digit();
                said.typed = Some(said.text.chars().filter(digits).collect());
            }
            ui.ctx().request_repaint();
            return;
        };
        // The number itself, in the same display.
        let r = Rect::from_center_size(r.center(), egui::vec2(m.u(5.4), m.u(1.3)));
        let r = r.translate(egui::vec2(
            (f.grid.left() + m.u(0.1) - r.left()).max(0.0)
                - (r.right() + m.u(0.1) - f.grid.right()).max(0.0),
            0.0,
        ));
        rows::display(&painter, cx, r, "");
        let (field, unit) = r.split_left_right_at_fraction(0.66);
        let text = widgets::gear::ink(cx, 0.95);
        let field_id = id.with("said field");
        let edit = egui::TextEdit::singleline(typed)
            .id(field_id)
            .frame(false)
            .horizontal_align(egui::Align::Max)
            .vertical_align(egui::Align::Center)
            .font(m.font_id(FontSize::Pt12))
            .text_color(text)
            .desired_width(field.width())
            .min_size(field.size());
        let mut response = ui.put(field, edit);
        crate::android_text::edit(&mut response, typed, 6);
        widgets::gear::label(
            &painter,
            cx,
            unit,
            egui::Align2::CENTER_CENTER,
            "ms",
            8,
            widgets::gear::ink(cx, 0.6),
        );
        if !response.has_focus() && !response.lost_focus() {
            response.request_focus();
        }
        if response.lost_focus() {
            let ms = typed.trim().replace(',', ".").parse::<f64>();
            let fade_out = said.out;
            self.said = None;
            let (Ok(ms), Some((start, end))) = (ms, clip.window()) else {
                return;
            };
            let ticks = (ms.max(0.0) / 60_000.0 * tempo * f64::from(PPQ)).round() as u32;
            let mut lengths = clip.fades();
            let room = end - start;
            match fade_out {
                false => lengths.0 = ticks.min(room - lengths.1.min(room)),
                true => lengths.1 = ticks.min(room - lengths.0.min(room)),
            }
            out.push(Action::Fades(lengths, clip.fade_curves()));
        }
    }
}

/// How far around a fade handle's middle a touch takes it, U; its radius, and how far under the grid's top it hangs.
const FADE_REACH: f32 = 0.95;
const FADE_R: f32 = 0.42;
const FADE_TOP: f32 = 0.85;

/// The middles of the fade handles of `clip` with `fades` long ones: over the end of the fade-in and the start of the
/// fade-out, inside the clip where there is none.
fn fade_handles(
    (f, row): (&Frame, f32),
    axis: TimeAxis,
    clip: &Clip,
    fades: (u32, u32),
    m: &Metrics,
) -> Option<[Pos2; 2]> {
    let (start, end) = clip.window()?;
    let (a, b) = (axis.x(start.into()), axis.x(end.into()));
    let x = |t: u32| axis.x(t.into());
    let inset = m.u(FADE_R + 0.15);
    let y = f.grid.top() + m.u(FADE_TOP);
    let (inset, y) = match row > 0.0 {
        true => (m.u(0.5 * rows::GRIP + 0.06), f.grid.top() + row / 2.0),
        false => (inset, y),
    };
    Some([
        pos2(x(start + fades.0).max(a + inset), y),
        pos2(x(end - fades.1.min(end)).min(b - inset), y),
    ])
}

/// The fades: what they take of the sound shaded, over their slope (which the envelope draws), and a handle at each.
fn paint_fades(p: &Painter, cx: &UiCtx, f: &Frame, axis: TimeAxis, clip: &Clip, fades: (u32, u32)) {
    let (m, colors) = (cx.m, &cx.theme.colors);
    let Some(handles) = fade_handles((f, 0.0), axis, clip, fades, m) else {
        return;
    };
    let Some((start, end)) = clip.window() else {
        return;
    };
    let (text, back) = (colors.text.to_color32(), colors.background.to_color32());
    let (top, bottom) = (f.grid.top(), f.grid.bottom());
    let vol = PointKey::Envelope(0);
    let pts = points::points(clip, vol);
    let sides = [
        (axis.x(start.into()), axis.x((start + fades.0).into())),
        (axis.x(end.into()), axis.x((end - fades.1.min(end)).into())),
    ];
    for ((edge, inner), handle) in sides.into_iter().zip(handles) {
        if edge != inner {
            // Over the envelope between its points there.
            let y = |x: f32| {
                let at = |p: &&Point| (axis.x(p.tick.into()) - x).abs() < 0.5;
                (pts.iter().find(at)).map(|p| f.point_y(p.value, vol.max()))
            };
            let corners = vec![
                pos2(edge, top),
                pos2(inner, top),
                pos2(inner, y(inner).unwrap_or(top)),
                pos2(edge, y(edge).unwrap_or(bottom)),
            ];
            let shade = back.gamma_multiply(0.65);
            p.add(Shape::convex_polygon(corners, shade, Stroke::NONE));
        }
        p.circle_filled(handle, m.u(FADE_R), text);
        // Two short bars: it is pulled sideways.
        for d in [-0.1, 0.1] {
            let x = handle.x + m.u(d);
            let bar = handle.y - m.u(0.17)..=handle.y + m.u(0.17);
            p.vline(x, bar, Stroke::new(m.u(0.06).max(1.0), back));
        }
    }
}

/// An envelope's curve: straight segments between its points (segment i in `color(i)`), none left of the first, a level
/// line from the last to the grid's right edge.
fn curve(
    painter: &Painter,
    f: &Frame,
    axis: TimeAxis,
    pts: &[Point],
    max: u16,
    width: f32,
    color: impl Fn(usize) -> Color32,
) {
    let at = |p: &Point| pos2(axis.x(p.tick.into()), f.point_y(p.value, max));
    // Over the sound's bars it keeps its colour on a light theme too.
    let line = |ends: [Pos2; 2], color: Color32| match crate::ui::contrast::on_light() {
        true => painter.add(widgets::gear::wire(ends.to_vec(), width, color)),
        false => painter.line_segment(ends, Stroke::new(width, color)),
    };
    for (i, w) in pts.windows(2).enumerate() {
        line([at(&w[0]), at(&w[1])], color(i));
    }
    if let Some(last) = pts.last() {
        let a = at(last);
        if a.x < f.grid.right() {
            line([a, pos2(f.grid.right(), a.y)], color(pts.len() - 1));
        }
    }
}

#[cfg(test)]
mod tests;
