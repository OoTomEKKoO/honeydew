//! Drag and drop of audio files onto the playlist.
//!
//! - **External files** dragged over the window (egui's hovered files, native and web; audio or project files, or
//!   files the platform does not name): a full-screen curtain fades in, `background` at α 0.85·p under `Drop to
//!   import files` (FontSize 4, centred, shrunk to fit) in `text` at α p. p eases toward 1 while files hover over the
//!   window and back to 0 once they leave or drop, frame-time based: p ← p + (target − p)·(1 − e^(−Δt/0.05)). It is
//!   drawn over everything.
//! - **Android** (Tag 4): files dragged in from a file manager (split screen, DeX) reach the app through `HoneydewActivity`'s
//!   drag listener, which reports where the drag is (egui gets no position there) and, on the drop, the files copied into the
//!   cache. They are shown and dropped like an external drag with a position: the drop target below, drawn while they hover.
//!   Over a target the curtain stays away, so the playlist shows under the line, as it does for a browser's file.
//! - **In-app:** a long press (300 ms) then a drag (more than 0.5 U) on an audio file row of a side browser
//!   ([`row_dragged`]) drags that file ([`start`]); its name follows the pointer, just above it, and the browser hides for the drag
//!   (`ui::views`), so that the playlist under it is seen. Released over the
//!   playlist it drops there; anywhere else the drag is cancelled.
//! - **Drop target** ([`playlist`]): while a drag is over the playlist the playlist shows where it lands ([`place`]),
//!   in `accent` pulsing k = 0.9 + 0.1·sin(2π·0.4·t), with 2t lines: over an audio track a highlight across its row
//!   (α 0.05k at the row's ends rising to 0.25k at the drop x) and a vertical line at the snapped beat; otherwise an
//!   insertion line between channels (before or after the hovered channel, by the half of its rows the pointer is in),
//!   or after the last row (within half a row below it). It shows only where the pointer's position is known: egui
//!   reports none during an external drag on most platforms (X11, Wayland, the web), and then only the curtain shows.
//!   It is drawn over the curtain, which would hide it.
//!
//! - **Sent:** SONGS' `Send to playlist` (#106) hands its files over ([`send`]) as if dropped off the playlist.
//!
//! [`end_frame`] draws all of it, last in the frame, and hands the app what was dropped ([`Dropped`]): the app makes the
//! clips (`app/file_drop.rs`).

use std::path::{Path, PathBuf};

use eframe::egui::{
    Align2, Color32, Context, DroppedFile, Id, InputState, LayerId, Mesh, Order, Pos2, Rect,
    Response, Shape, Stroke, StrokeKind, Ui, Vec2, pos2, vec2,
};

use crate::metrics::{FontSize, Metrics};
use crate::project_files::{is_audio, is_project};
use crate::song::{LaneKind, Song};
use crate::ui::clips::TimeAxis;
use crate::ui::{UiCtx, gesture, widgets};

/// The curtain's text.
pub const DROP_TO_IMPORT: &str = "Drop to import files";
/// The curtain's `background` alpha at p = 1.
const CURTAIN_ALPHA: f32 = 0.85;
/// The curtain's time constant (s).
const TAU_S: f32 = 0.05;
/// The highlight's alpha over an audio track, at its ends and at the drop x (times k).
const HIGHLIGHT_ALPHA: [f32; 2] = [0.05, 0.25];
/// The pulse's frequency (Hz) and depth: k = 1 − DEPTH + DEPTH·sin(2π·f·t).
const PULSE_HZ: f64 = 0.4;
const PULSE_DEPTH: f32 = 0.1;
/// The dragged name's box: its height and side padding, and its gap above the pointer, in U.
const LABEL_H: f32 = 1.0;
const LABEL_PAD: f32 = 0.25;
const LABEL_GAP: f32 = 1.0;

/// Marks this pass as one a browser was hidden in for the drag, so that it is not taken as closed ([`continuing`]).
pub(crate) fn hidden_for_drag(ctx: &Context) {
    let pass = ctx.cumulative_pass_nr();
    ctx.data_mut(|d| d.insert_temp(Id::new("drag_hidden_pass"), pass));
}

/// Whether a browser last drawn in pass `last` goes on in this one: it was drawn right before, or hidden for a drag
/// right before (the sample browser keeps its search, folder and scroll across a drag onto the playlist, owner 12.12.).
pub(crate) fn continuing(ctx: &Context, last: u64) -> bool {
    let pass = ctx.cumulative_pass_nr();
    last + 1 == pass
        || ctx.data(|d| d.get_temp::<u64>(Id::new("drag_hidden_pass")))
            == Some(pass.saturating_sub(1))
}

/// Where a drop on the playlist lands.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Place {
    /// On channel `channel`'s audio track `lane`, its clip at song tick `tick`.
    Track {
        channel: usize,
        lane: usize,
        tick: u32,
    },
    /// A new Audio channel inserted at channel index `at`, its clip at `tick`.
    Insert { at: usize, tick: u32 },
    /// The sample of pad `pad` (a row of the drum editor) of drum channel `channel` (Tag 4).
    Pad { channel: usize, pad: usize },
    /// The loop of the Slicer with instance id `instance_id` on channel `channel` (the rebuilt Slicer, fork).
    Slicer { channel: usize, instance_id: i32 },
    /// The custom table of the Wavetable Osc with instance id `instance_id` on channel `channel`.
    Wavetable { channel: usize, instance_id: i32 },
    /// The sample of an audio clip whose editor is open.
    Clip(crate::ui::preview::ClipKey),
}

/// A sound pulled out of an open editor: the app makes a file of it and the drag goes on with that ([`pull`]).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Pull {
    /// The slice of the audio editor's clip that lies there, in shares of its render.
    Slice((f64, f64)),
    /// The sample of a pad of the drum editor's kit.
    Pad(usize),
}

/// Asks the app for the drag of `what`.
pub fn pull(ctx: &Context, what: Pull) {
    ctx.data_mut(|d| d.insert_temp(id().with("pull"), Some(what)));
    ctx.request_repaint();
}

/// The app's: what an editor asked to pull out.
pub fn take_pull(ctx: &Context) -> Option<Pull> {
    let pull: Option<Option<Pull>> = ctx.data_mut(|d| d.remove_temp(id().with("pull")));
    pull.flatten()
}

/// What was dropped this frame ([`end_frame`]).
pub enum Dropped {
    /// Audio files from outside the app, where they landed (`None`: off the playlist, or where egui gives no position).
    External(Vec<DroppedFile>, Option<Place>),
    /// A browser's audio file, dropped on the playlist.
    Library(PathBuf, Place),
    /// Library audio files sent to the playlist ([`send`]): no place, as off the playlist.
    Sent(Vec<PathBuf>),
}

/// What lives between frames, in the context's memory.
#[derive(Clone, Default)]
struct State {
    /// The in-app drag: the file and its row's name.
    dragged: Option<(PathBuf, String)>,
    /// The drop target the playlist found, with the frame it found it in and its shapes.
    target: Option<(u64, Place, Vec<Shape>)>,
    /// Where the housing's metal pointer stands on that target: its point.
    pointer: Option<Pos2>,
    /// The curtain's p.
    p: f32,
    /// The files [`send`] hands over.
    sent: Vec<PathBuf>,
    /// The neighbour a card asked for ([`step`]).
    step: Option<Step>,
    /// The track header the drag is over: which, since when, and whether its dwell already fired.
    header: Option<HeaderDwell>,
}

/// A drag's dwell over a track header ([`header_dwell`]).
#[derive(Clone, Copy, PartialEq)]
struct HeaderDwell {
    target: (usize, usize),
    since: f64,
    done: bool,
}

fn id() -> Id {
    Id::new("file_drag")
}

fn state(ctx: &Context) -> State {
    ctx.data(|d| d.get_temp(id())).unwrap_or_default()
}

fn keep(ctx: &Context, state: State) {
    ctx.data_mut(|d| d.insert_temp(id(), state));
}

/// Starts an in-app drag of the audio file `path`, shown as `name` (a browser row's [`row_dragged`]). One under way
/// stays.
pub fn start(ctx: &Context, path: &Path, name: &str) {
    let mut s = state(ctx);
    if s.dragged.is_none() {
        s.dragged = Some((path.to_owned(), name.to_owned()));
        keep(ctx, s);
        ctx.request_repaint();
    }
}

/// Hands the library's audio files `paths` to the playlist ([`Dropped::Sent`], this frame's [`end_frame`]).
pub fn send(ctx: &Context, paths: Vec<PathBuf>) {
    let mut s = state(ctx);
    s.sent.extend(paths);
    keep(ctx, s);
    ctx.request_repaint();
}

/// A card wants the sound file before (-1) or after (1) `from` in its folder, as if it had been dropped on `place`.
#[derive(Clone)]
pub struct Step {
    pub from: crate::flm::chunk::ContentPath,
    pub by: i32,
    pub place: Place,
}

/// Asks for a [`Step`]; the app takes it with this frame's drops.
pub fn step(ctx: &Context, step: Step) {
    let mut s = state(ctx);
    s.step = Some(step);
    keep(ctx, s);
    ctx.request_repaint();
}

pub fn take_step(ctx: &Context) -> Option<Step> {
    let mut s = state(ctx);
    let step = s.step.take();
    if step.is_some() {
        keep(ctx, s);
    }
    step
}

/// An in-app drag is under way: the browser's list does not scroll with it.
pub fn dragging(ctx: &Context) -> bool {
    state(ctx).dragged.is_some()
}

/// Whether the press on the browser row `response` starts a drag of it this frame: held past its long press
/// ([`gesture::press`]), then moved out of the calm zone. The row's click stays egui's: a long press released where it
/// went down still picks. Call it every frame the row shows.
pub fn row_dragged(ui: &Ui, response: &Response, m: &Metrics) -> bool {
    let press = gesture::press(ui, &mut response.clone(), m, Vec2::length);
    press.held
        && ui.input(|i| {
            (i.pointer.press_origin())
                .is_some_and(|o| gesture::left_calm(o, i.pointer.latest_pos(), m.u(1.0)))
        })
}

/// An external drag that Android's activity reports (a file dragged from a file manager in split screen or DeX; egui gets
/// no position for those): where it hovers, in points.
#[cfg(target_os = "android")]
fn native_hover(ctx: &Context) -> Option<Pos2> {
    let (x, y) = crate::android::drag_hover()?;
    Some(pos2(x, y) / ctx.pixels_per_point())
}

/// Where the files of such a drop, waiting for this frame's end, landed, in points.
#[cfg(target_os = "android")]
fn native_dropped_at(ctx: &Context) -> Option<Pos2> {
    let (x, y) = crate::android::drag_dropped_at()?;
    Some(pos2(x, y) / ctx.pixels_per_point())
}

/// The audio files of such a drop (copied into the cache by the activity), once.
#[cfg(target_os = "android")]
fn native_dropped() -> Vec<DroppedFile> {
    (crate::android::take_dropped().into_iter())
        .filter(|path| is_audio(path))
        .map(|path| DroppedFile {
            name: path
                .file_name()
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_default(),
            path: Some(path),
            ..Default::default()
        })
        .collect()
}

#[cfg(not(target_os = "android"))]
fn native_hover(_: &Context) -> Option<Pos2> {
    None
}

#[cfg(not(target_os = "android"))]
fn native_dropped_at(_: &Context) -> Option<Pos2> {
    None
}

#[cfg(not(target_os = "android"))]
fn native_dropped() -> Vec<DroppedFile> {
    Vec::new()
}

/// External files hover over the window that `fits`, or that the platform does not name (the web).
fn hovering(i: &InputState, fits: fn(&Path) -> bool) -> bool {
    (i.raw.hovered_files.iter()).any(|f| f.path.as_deref().is_none_or(fits))
}

/// A file a drop does something with: an audio file, or a project file, which opens.
fn known(path: &Path) -> bool {
    is_audio(path) || is_project(path)
}

/// The audio files dropped on the window this frame; none when a project file is among them, which opens instead.
fn audio_dropped(i: &InputState) -> Vec<DroppedFile> {
    let path = |f: &DroppedFile| f.path.clone().unwrap_or_else(|| PathBuf::from(&f.name));
    if (i.raw.dropped_files.iter()).any(|f| is_project(&path(f))) {
        return Vec::new();
    }
    (i.raw.dropped_files.iter())
        .filter(|f| is_audio(&path(f)))
        .cloned()
        .collect()
}

/// The playlist's frame: while a drag is over `area` (the rows and their header column), finds where it lands
/// ([`place`]) and keeps it with the target's shapes for [`end_frame`]. `rows` are the playlist's rows (channel,
/// lane, top), `row_h` tall; `grid` is the clip grid on `axis`; `unit` the snap grid in ticks.
pub fn playlist(
    ui: &Ui,
    cx: &UiCtx,
    song: &Song,
    (area, grid): (Rect, Rect),
    (rows, row_h): (&[(usize, usize, f32, f32)], f32),
    axis: TimeAxis,
    unit: f64,
) {
    let ctx = ui.ctx();
    let mut s = state(ctx);
    // An external drag the platform places itself (Android's drag listener): its hover, or where its files dropped.
    let native = native_hover(ctx).or_else(|| native_dropped_at(ctx));
    let pos = ui.input(|i| match &s.dragged {
        // Not the latest position, which a finger's lift clears in its release frame (`PointerGone`).
        Some(_) => i.pointer.interact_pos(),
        None if native.is_some() => native,
        None if hovering(i, is_audio) || !audio_dropped(i).is_empty() => i.pointer.hover_pos(),
        None => None,
    });
    let Some(pos) = pos.filter(|p| area.contains(*p)) else {
        return;
    };
    let styled = crate::ui::sheet::styled(cx);
    // In the app's look all of the empty song under the last track takes a sound, as a track of its own.
    let last = rows.iter().map(|r| r.2 + r.3).reduce(f32::max);
    let at = match last {
        Some(last) if styled => pos2(pos.x, pos.y.min(last + 0.25 * row_h)),
        _ => pos,
    };
    let Some((place, y)) = self::place(song, (rows, row_h), at, grid.left(), axis, unit) else {
        return;
    };
    let (m, accent) = (cx.m, cx.theme.colors.accent.to_color32());
    let t = ui.input(|i| i.time);
    let k = 1.0 - PULSE_DEPTH + PULSE_DEPTH * (std::f64::consts::TAU * PULSE_HZ * t).sin() as f32;
    let line = Stroke::new(2.0 * m.t(), accent.gamma_multiply(k));
    let mut pointer = None;
    let shapes = match place {
        Place::Track {
            channel,
            lane,
            tick,
        } => {
            let h = (rows.iter().find(|r| (r.0, r.1) == (channel, lane))).map_or(row_h, |r| r.3);
            let row = Rect::from_x_y_ranges(grid.x_range(), y..=y + h).intersect(area);
            // A narrow window can leave the clip grid outside the area (no room for the highlight): then there is none.
            if row.width() < 0.0 || row.height() < 0.0 {
                return;
            }
            let x = axis.x(f64::from(tick)).clamp(row.left(), row.right());
            let [edge, peak] = HIGHLIGHT_ALPHA.map(|a| accent.gamma_multiply(a * k));
            pointer = styled.then_some(pos2(x, row.top()));
            vec![
                highlight(row, pos.x.clamp(row.left(), row.right()), edge, peak),
                Shape::line_segment([pos2(x, row.top()), pos2(x, row.bottom())], line),
            ]
        }
        // A pad's row is the drum editor's ([`drum_rows`]), a Slicer's card the rack's ([`slicer_card`]): never found
        // over the playlist.
        Place::Pad { .. } | Place::Slicer { .. } | Place::Wavetable { .. } | Place::Clip(_) => {
            return;
        }
        Place::Insert { tick, .. } => {
            let y = y.clamp(area.top(), area.bottom().max(area.top()));
            // The line between the tracks, and a small arrow on it where the sample starts, pointing down at the
            // new track's place: as it was before, no band over the track above (owner, 12.12.).
            let x = axis
                .x(f64::from(tick))
                .clamp(area.left(), area.right().max(area.left()));
            if styled {
                pointer = Some(pos2(x, y));
                s.target = Some((
                    ctx.cumulative_frame_nr(),
                    place,
                    slot(area, pos2(x, y), accent.gamma_multiply(k), cx),
                ));
                s.pointer = pointer;
                keep(ctx, s);
                ctx.request_repaint();
                return;
            }
            let size = m.u(0.5);
            let arrow = vec![
                pos2(x - size, y - size * 1.6),
                pos2(x + size, y - size * 1.6),
                pos2(x, y),
            ];
            vec![
                Shape::line_segment([pos2(area.left(), y), pos2(area.right(), y)], line),
                Shape::convex_polygon(arrow, accent.gamma_multiply(k), Stroke::NONE),
            ]
        }
    };
    s.target = Some((ctx.cumulative_frame_nr(), place, shapes));
    s.pointer = pointer;
    keep(ctx, s);
    // The pulse runs.
    ctx.request_repaint();
}

/// The housing's place for a new track: a dark slot between two tracks over the width of `area`, a line of `light` in
/// it that is strongest at `at`, where the sound will start.
fn slot(area: Rect, at: Pos2, light: Color32, cx: &UiCtx) -> Vec<Shape> {
    let t = cx.m.t();
    let band = |h: f32| Rect::from_x_y_ranges(area.x_range(), at.y - h..=at.y + h);
    let dark = widgets::gear::shade(cx, -0.75);
    vec![
        Shape::rect_filled(band(2.6 * t), 0.0, Color32::from_black_alpha(70)),
        Shape::rect_filled(band(1.8 * t), 0.0, dark),
        highlight(band(0.7 * t), at.x, light.gamma_multiply(0.45), light),
    ]
}

/// The edge zone of the drum rows that scrolls them while a file is dragged over it (U), and the fastest scroll in it (U/s).
const EDGE_ZONE: f32 = 1.5;
const EDGE_SPEED: f32 = 6.0;

/// How far the rows should scroll this frame (U, positive down) for a drag at `y` over the rows `body`: nothing in the middle,
/// up to [`EDGE_SPEED`] U/s at the very edge of the top or bottom zone of `zone` points.
pub fn edge_scroll(y: f32, body: Rect, zone: f32, dt: f32, u: f32) -> f32 {
    let zone = zone.min(body.height() / 2.0).max(1.0);
    let (up, down) = (
        ((body.top() + zone - y) / zone).clamp(0.0, 1.0),
        ((y - (body.bottom() - zone)) / zone).clamp(0.0, 1.0),
    );
    let _ = u;
    // Slow at first, so that a finger on the rim row can still drop there.
    (down * down - up * up) * EDGE_SPEED * dt
}

/// The drum editor's frame (Tag 4): while a drag is over the rows of drum channel `channel` (`body`, the rows' area; row `i`
/// from `top` + i·`pitch`, `count` of them), the row under it is the drop target ([`Place::Pad`]), marked with a pulsing
/// outline. Under the last row (while the kit has room, `room`) the empty row is a new pad (`Place::Pad` with `pad == count`),
/// marked with a plus. Where the drag is the pointer's, as [`playlist`]'s is. Returns how far the rows should scroll this
/// frame, in U (positive down): a drag near the top or bottom edge scrolls them.
pub fn drum_rows(
    ui: &Ui,
    cx: &UiCtx,
    channel: usize,
    body: Rect,
    (top, pitch): (f32, f32),
    (count, room): (usize, bool),
) -> f32 {
    let ctx = ui.ctx();
    let mut s = state(ctx);
    let native = native_hover(ctx).or_else(|| native_dropped_at(ctx));
    let pos = ui.input(|i| match &s.dragged {
        Some(_) => i.pointer.interact_pos(),
        None if native.is_some() => native,
        None if hovering(i, is_audio) || !audio_dropped(i).is_empty() => i.pointer.hover_pos(),
        None => None,
    });
    let Some(pos) = pos.filter(|p| body.contains(*p)) else {
        return 0.0;
    };
    let (m, accent) = (cx.m, cx.theme.colors.accent.to_color32());
    let dt = ui.input(|i| i.stable_dt.min(0.1));
    let scroll = edge_scroll(pos.y, body, m.u(EDGE_ZONE), dt, m.u(1.0));
    let pad = ((pos.y - top) / pitch.max(1.0)).floor();
    // Past the last row: the new pad, one row tall, while the kit has room for another.
    if pad < 0.0 || pad as usize > count || (pad as usize == count && !room) {
        return scroll;
    }
    let pad = pad as usize;
    let t = ui.input(|i| i.time);
    let k = 1.0 - PULSE_DEPTH + PULSE_DEPTH * (std::f64::consts::TAU * PULSE_HZ * t).sin() as f32;
    let row = Rect::from_x_y_ranges(
        body.x_range(),
        top + pad as f32 * pitch..=top + (pad + 1) as f32 * pitch,
    )
    .intersect(body);
    let mut shapes = vec![
        Shape::rect_filled(row, 0.0, accent.gamma_multiply(HIGHLIGHT_ALPHA[1] * k)),
        Shape::rect_stroke(
            row,
            0.0,
            Stroke::new(2.0 * m.t(), accent.gamma_multiply(k)),
            StrokeKind::Inside,
        ),
    ];
    if pad == count {
        // A plus in the new row, so that it reads as "a new pad here".
        let (c, r) = (row.center(), (row.height() * 0.2).min(m.u(0.8)));
        let stroke = Stroke::new(3.0 * m.t(), accent.gamma_multiply(k));
        shapes.push(Shape::line_segment(
            [c - vec2(r, 0.0), c + vec2(r, 0.0)],
            stroke,
        ));
        shapes.push(Shape::line_segment(
            [c - vec2(0.0, r), c + vec2(0.0, r)],
            stroke,
        ));
    }
    s.target = Some((
        ctx.cumulative_frame_nr(),
        Place::Pad { channel, pad },
        shapes,
    ));
    keep(ctx, s);
    ctx.request_repaint();
    scroll
}

/// The corner radius of the Slicer's waveform window (U), and of its drop highlight.
pub const WINDOW_ROUND_U: f32 = 0.2;

/// How long a drag must hover over a track header, or over the rack tab, before it acts (s): the header makes its track
/// current, the tab opens the rack, so that a library file can be carried to a Slicer without letting go.
pub const DWELL_S: f64 = 1.0;

/// The hover time of a drag over something, for the target `key`: how far `over` has held, 0 … 1 of `secs`. It starts
/// when `over` first holds and resets as soon as it does not, or when the drag has ended. A pure step: [`dwell`] keeps
/// the start time in the context's memory.
fn dwell_step(started: Option<f64>, now: f64, over: bool, secs: f64) -> (Option<f64>, f32) {
    if !over {
        return (None, 0.0);
    }
    let start = started.unwrap_or(now);
    (Some(start), (((now - start) / secs).clamp(0.0, 1.0)) as f32)
}

/// How far an in-app drag has hovered over `key`'s target ([`dwell_step`]); `over` is whether the pointer is on it now.
/// Asks for repaints while it counts. 0 when no drag is under way.
pub fn dwell(ctx: &Context, key: Id, over: bool, secs: f64) -> f32 {
    let memory = id().with(("dwell", key));
    let over = over && dragging(ctx);
    let started = ctx.data(|d| d.get_temp::<Option<f64>>(memory)).flatten();
    let now = ctx.input(|i| i.time);
    let (started, progress) = dwell_step(started, now, over, secs);
    ctx.data_mut(|d| d.insert_temp(memory, started));
    if started.is_some() && progress < 1.0 {
        ctx.request_repaint();
    }
    progress
}

/// The track headers' dwell (the rebuilt Slicer's drag route): while an in-app drag is over a row of the header `column`
/// (`rows`: channel, lane, top, height, as [`playlist`]'s), that header shows it reacts (a tint that deepens and a ring that
/// fills), and after [`DWELL_S`] a short vibration confirms and the call returns the header's `(channel, lane)`, once;
/// the drag then goes on to the rack button. Moving to another header starts its dwell again.
pub fn header_dwell(
    ui: &Ui,
    cx: &UiCtx,
    column: Rect,
    rows: &[(usize, usize, f32, f32)],
) -> Option<(usize, usize)> {
    let ctx = ui.ctx();
    let mut s = state(ctx);
    let pos = s
        .dragged
        .as_ref()
        .and_then(|_| ui.input(|i| i.pointer.interact_pos()));
    let over = pos.filter(|p| column.contains(*p)).and_then(|p| {
        let row = rows.iter().find(|r| p.y >= r.2 && p.y < r.2 + r.3)?;
        Some((
            (row.0, row.1),
            Rect::from_x_y_ranges(column.x_range(), row.2..=row.2 + r_h(row)),
        ))
    });
    let Some((target, cell)) = over else {
        if s.header.take().is_some() {
            keep(ctx, s);
        }
        return None;
    };
    let now = ui.input(|i| i.time);
    let mut dwell = match s.header {
        Some(d) if d.target == target => d,
        _ => HeaderDwell {
            target,
            since: now,
            done: false,
        },
    };
    let progress = (((now - dwell.since) / DWELL_S).clamp(0.0, 1.0)) as f32;
    let accent = cx.theme.colors.accent.to_color32();
    let painter = ctx.layer_painter(LayerId::new(Order::Tooltip, id()));
    painter.rect_filled(cell, 0.0, accent.gamma_multiply(0.12 + 0.28 * progress));
    dwell_ring(
        ui,
        cx,
        cell.center(),
        cell.width().min(cell.height()) * 0.35,
        progress,
    );
    let fire = progress >= 1.0 && !dwell.done;
    if fire {
        dwell.done = true;
        crate::haptics::strong(ctx);
    }
    s.header = Some(dwell);
    keep(ctx, s);
    ctx.request_repaint();
    fire.then_some(target)
}

/// A playlist row's height (its fourth value).
fn r_h(row: &(usize, usize, f32, f32)) -> f32 {
    row.3
}

/// The in-app drag's file for a clip's sample `path` ([`start`] takes a file system path): built-in content is below
/// [`crate::content::ROOT`], any other file resolves in its root. `None` for a path that is no file (a missing one).
pub fn clip_file(
    files: &crate::project_files::ProjectFiles,
    path: &crate::flm::chunk::ContentPath,
) -> Option<PathBuf> {
    use crate::flm::chunk::{ContentPath, ContentRoot};
    if let ContentPath::Shorthand {
        root: ContentRoot::App,
        relative,
    } = path
        && let Some(inside) = relative.strip_prefix("Built-in/")
    {
        return Some(Path::new(crate::content::ROOT).join(inside));
    }
    files.resolve(path)
}

/// The ring that fills around a target while a drag dwells on it (`progress` 0 … 1): a faint full circle and the
/// accent arc over it, growing clockwise from the top; the whole ring swells a little with the progress, so that the
/// icon reads as reacting.
pub fn dwell_ring(ui: &Ui, cx: &UiCtx, centre: Pos2, radius: f32, progress: f32) {
    if progress <= 0.0 {
        return;
    }
    let accent = cx.theme.colors.accent.to_color32();
    let r = radius * (1.0 + 0.25 * progress);
    let stroke = |alpha: f32| Stroke::new(3.0 * cx.m.t(), accent.gamma_multiply(alpha));
    let painter = ui.ctx().layer_painter(LayerId::new(Order::Tooltip, id()));
    let steps = 48;
    let point = |k: f32| {
        let angle = -std::f32::consts::FRAC_PI_2 + std::f32::consts::TAU * k;
        centre + vec2(angle.cos(), angle.sin()) * r
    };
    let ring: Vec<Pos2> = (0..=steps)
        .map(|n| point(n as f32 / steps as f32))
        .collect();
    painter.add(Shape::line(ring, stroke(0.3)));
    let arc_steps = ((steps as f32 * progress).ceil() as usize).max(1);
    let arc: Vec<Pos2> = (0..=arc_steps)
        .map(|n| point(progress * n as f32 / arc_steps as f32))
        .collect();
    painter.add(Shape::line(arc, stroke(1.0)));
}

/// The Slicer card's drop target (the rebuilt Slicer): while an in-app drag is over `rect` (the card's content), it
/// is the target ([`Place::Slicer`]), marked with a pulsing outline on `window` (the waveform window, or the `LOAD SAMPLE`
/// button before a loop is loaded), not on the whole card. Where the drag is the pointer's, as [`playlist`]'s is.
pub fn slicer_card(
    ui: &Ui,
    cx: &UiCtx,
    (channel, instance_id): (usize, i32),
    (rect, window): (Rect, Rect),
) {
    drop_card(
        ui,
        cx,
        Place::Slicer {
            channel,
            instance_id,
        },
        (rect, window),
    );
}

/// The Wavetable Osc card's drop target: a library file dragged over `rect` (the card's content) is the target
/// ([`Place::Wavetable`]), marked with the pulsing outline on `window` (the 3D picture): the file becomes its table.
pub fn wavetable_card(
    ui: &Ui,
    cx: &UiCtx,
    (channel, instance_id): (usize, i32),
    (rect, window): (Rect, Rect),
) {
    drop_card(
        ui,
        cx,
        Place::Wavetable {
            channel,
            instance_id,
        },
        (rect, window),
    );
}

/// The open audio editor's drop target: a sound dragged over it from elsewhere takes the place of the clip's sample, once
/// the app has asked. One pulled out of this very editor finds no target in it: let go there, it stays.
pub fn clip_card(ui: &Ui, cx: &UiCtx, key: crate::ui::preview::ClipKey, rect: Rect) {
    let own = ui.input(|i| i.pointer.press_origin());
    if !own.is_some_and(|p| rect.contains(p)) {
        drop_card(ui, cx, Place::Clip(key), (rect, rect));
    }
}

/// What [`slicer_card`] and [`wavetable_card`] share: `place` is the target while the drag is over `rect`.
fn drop_card(ui: &Ui, cx: &UiCtx, place: Place, (rect, window): (Rect, Rect)) {
    let ctx = ui.ctx();
    let mut s = state(ctx);
    if s.dragged.is_none() {
        return;
    }
    let over = ui
        .input(|i| i.pointer.interact_pos())
        .is_some_and(|p| rect.contains(p));
    if !over {
        return;
    }
    let (m, accent) = (cx.m, cx.theme.colors.accent.to_color32());
    let t = ui.input(|i| i.time);
    let k = 1.0 - PULSE_DEPTH + PULSE_DEPTH * (std::f64::consts::TAU * PULSE_HZ * t).sin() as f32;
    // The whole card takes the drop; the highlight is the waveform window's only, with its rounded corners.
    let round = m.u(WINDOW_ROUND_U);
    let shapes = vec![
        Shape::rect_filled(window, round, accent.gamma_multiply(HIGHLIGHT_ALPHA[1] * k)),
        Shape::rect_stroke(
            window,
            round,
            Stroke::new(2.0 * m.t(), accent.gamma_multiply(k)),
            StrokeKind::Inside,
        ),
    ];
    s.target = Some((ctx.cumulative_frame_nr(), place, shapes));
    keep(ctx, s);
    ctx.request_repaint();
}

/// `row` filled `edge` at its ends, rising linearly to `peak` at `x`.
fn highlight(row: Rect, x: f32, edge: Color32, peak: Color32) -> Shape {
    let mut mesh = Mesh::default();
    for (x, color) in [(row.left(), edge), (x, peak), (row.right(), edge)] {
        mesh.colored_vertex(pos2(x, row.top()), color);
        mesh.colored_vertex(pos2(x, row.bottom()), color);
    }
    for i in [0, 2] {
        mesh.add_triangle(i, i + 1, i + 2);
        mesh.add_triangle(i + 1, i + 2, i + 3);
    }
    Shape::mesh(mesh)
}

/// Where a file dropped at `pos` lands over the playlist rows `rows` (channel, lane, top, height: a collapsed track's
/// is less than a full row's `row_h`, #83), with the y of what marks it (the track's top, or the insertion line):
/// - over an audio track, that track ([`Place::Track`]);
/// - over another track, a new channel ([`Place::Insert`]) before its channel when `pos` is in the upper half of the
///   channel's rows, after it in the lower half; within half a row below the last row, after the last channel;
/// - `None` anywhere else.
///
/// The tick is `pos.x` on `axis` rounded to the grid `unit`, and 0 left of the grid (`grid_left`: the header column).
/// The new channel's index is that of the first channel below the line, the master never: the master, shown where
/// [`Song::master_below`] puts it, stays below the channel it follows.
pub fn place(
    song: &Song,
    (rows, row_h): (&[(usize, usize, f32, f32)], f32),
    pos: Pos2,
    grid_left: f32,
    axis: TimeAxis,
    unit: f64,
) -> Option<(Place, f32)> {
    let tick = match pos.x < grid_left {
        true => 0,
        false => ((axis.tick(pos.x).max(0.0) / unit).round() * unit).round() as u32,
    };
    let mut rows = rows.to_vec();
    rows.sort_by(|a, b| a.2.total_cmp(&b.2));
    let mut order: Vec<usize> = rows.iter().map(|r| r.0).collect();
    order.dedup();
    // A new channel at playlist place `p` goes in at the index of the first channel from there on.
    let at = |p: usize| {
        (order.get(p..).unwrap_or_default().iter())
            .copied()
            .find(|&c| c != 0)
            .unwrap_or(song.channels.len())
    };
    let Some(&(channel, lane, top, _)) = rows.iter().find(|r| (r.2..r.2 + r.3).contains(&pos.y))
    else {
        let bottom = rows.last().map(|r| r.2 + r.3)?;
        let below = (bottom..bottom + row_h / 2.0).contains(&pos.y);
        return below.then(|| {
            (
                Place::Insert {
                    at: at(order.len()),
                    tick,
                },
                bottom,
            )
        });
    };
    let lane_kind = song.channels.get(channel).and_then(|c| c.lanes.get(lane));
    if lane_kind.is_some_and(|l| l.kind == LaneKind::Audio) {
        return Some((
            Place::Track {
                channel,
                lane,
                tick,
            },
            top,
        ));
    }
    let spans = rows
        .iter()
        .filter(|r| r.0 == channel)
        .map(|r| (r.2, r.2 + r.3));
    let (first, end) = spans.fold((top, top), |(a, b), (t, e)| (a.min(t), b.max(e)));
    let p = order.iter().position(|&c| c == channel)?;
    Some(match pos.y < (first + end) / 2.0 {
        true => (Place::Insert { at: at(p), tick }, first),
        false => (
            Place::Insert {
                at: at(p + 1),
                tick,
            },
            end,
        ),
    })
}

/// The frame's end: draws the curtain, the drop target the playlist found this frame and the dragged name, over
/// everything, and returns what was dropped this frame. An in-app drag ends with its press: dropped where the playlist
/// found a target, cancelled anywhere else.
pub fn end_frame(ctx: &Context, cx: &UiCtx) -> Option<Dropped> {
    let mut s = state(ctx);
    let frame = ctx.cumulative_frame_nr();
    let place = (s.target.take()).filter(|t| t.0 == frame);
    let native = native_hover(ctx).is_some();
    let (hover, dt, mut files, down, pointer) = ctx.input(|i| {
        let p = &i.pointer;
        (
            hovering(i, known) || native,
            i.stable_dt,
            audio_dropped(i),
            p.primary_down(),
            p.latest_pos(),
        )
    });
    // Files dropped from a file manager on Android come through the activity (copied into the cache already).
    files.extend(native_dropped());
    // The curtain says where to drop only while the playlist shows no target of its own: over the playlist the drop target's
    // line shows through, as it does for a browser's file.
    let goal = if hover && place.is_none() { 1.0 } else { 0.0 };
    s.p += (goal - s.p) * (1.0 - (-dt / TAU_S).exp());
    if (goal - s.p).abs() < 1e-3 {
        s.p = goal;
    } else {
        ctx.request_repaint();
    }
    let painter = ctx.layer_painter(LayerId::new(Order::Tooltip, id()));
    let (c, m) = (&cx.theme.colors, cx.m);
    let screen = ctx.content_rect();
    if s.p > 0.0 {
        let fill = c
            .background
            .to_color32()
            .gamma_multiply(CURTAIN_ALPHA * s.p);
        painter.rect_filled(screen.expand(1.0), 0.0, fill);
        let ink = c.text.to_color32().gamma_multiply(s.p);
        let pt = FontSize::Pt18.points() as u8;
        let line = screen.shrink2(vec2(m.u(LABEL_PAD), 0.0));
        widgets::shrink(
            &painter,
            m,
            line,
            Align2::CENTER_CENTER,
            DROP_TO_IMPORT,
            pt,
            ink,
        );
    }
    if let Some((_, _, shapes)) = &place {
        painter.extend(shapes.iter().cloned());
    }
    // In the housing the place is shown by a cap of the playhead's metal.
    let foot = s.pointer.take().filter(|_| place.is_some());
    if let Some(foot) = foot {
        let light = c.accent.to_color32();
        crate::ui::timeline::pointer_cap(&painter, cx, foot, light);
    }
    if let (Some((_, name)), Some(at)) = (&s.dragged, pointer) {
        let font = m.font_id(FontSize::Pt10);
        let ink = match crate::ui::sheet::styled(cx) && crate::ui::contrast::on_light() {
            true => widgets::gear::shade(cx, -0.7),
            false => c.text.to_color32(),
        };
        let galley = painter.layout_no_wrap(name.clone(), font, ink);
        let size = vec2(galley.size().x + 2.0 * m.u(LABEL_PAD), m.u(LABEL_H));
        // Beside the finger, on the side with room, at its height: the drop mark above stays in sight.
        let room_right = screen.right() - at.x > size.x + m.u(LABEL_GAP) + m.u(0.5);
        let dx = match room_right {
            true => m.u(LABEL_GAP) + size.x / 2.0,
            false => -(m.u(LABEL_GAP) + size.x / 2.0),
        };
        let rect = Rect::from_center_size(at + vec2(dx, 0.0), size);
        if crate::ui::sheet::styled(cx) {
            // A small plate of the housing's metal under its shadow.
            let round = m.u(0.16);
            for (d, alpha) in [(1.6, 30), (0.8, 60)] {
                let shadow = Color32::from_black_alpha(alpha);
                painter.rect_filled(rect.expand(d * m.t()), round + d * m.t(), shadow);
            }
            widgets::gear::front(&painter, cx, rect, round);
        } else {
            let fill = c.menu_fill.to_color32();
            let edge = Stroke::new(m.t(), ink);
            painter.rect(rect, m.u(0.15), fill, edge, StrokeKind::Inside);
        }
        painter.galley(rect.center() - galley.size() / 2.0, galley, ink);
    }
    let place = place.map(|t| t.1);
    let drop = if !files.is_empty() {
        Some(Dropped::External(files, place))
    } else if !s.sent.is_empty() {
        Some(Dropped::Sent(std::mem::take(&mut s.sent)))
    } else if !down && s.dragged.is_some() {
        let (path, _) = s.dragged.take().expect("dragged");
        ctx.request_repaint();
        place.map(|place| Dropped::Library(path, place))
    } else {
        None
    };
    keep(ctx, s);
    drop
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::song::ChannelKind;

    /// A drag over the drum editor's rows names the row under it, and nothing past the last row or outside the body.
    #[test]
    fn a_drag_over_the_drum_editor_names_the_pad_row_under_it() {
        use crate::theme::theme_by_id;
        let theme = theme_by_id(0);
        let m =
            crate::metrics::Metrics::from_pixels_per_point(1.0, crate::metrics::DEFAULT_UI_SCALE);
        let cx = UiCtx {
            theme: &theme,
            m: &m,
        };
        let ctx = Context::default();
        start(&ctx, Path::new("kick.wav"), "kick");
        let body = Rect::from_min_size(pos2(0.0, 100.0), vec2(400.0, 300.0));
        // Rows 50 points tall from y 90 (row 0 scrolled 10 up): pointer y 160 is in row 1.
        let target_at = |y: f32, room: bool| {
            // The frame's end takes the target each frame; here it is cleared by hand.
            let mut cleared = state(&ctx);
            cleared.target = None;
            keep(&ctx, cleared);
            let mut found = None;
            for _ in 0..2 {
                let raw = eframe::egui::RawInput {
                    events: vec![eframe::egui::Event::PointerMoved(pos2(50.0, y))],
                    ..Default::default()
                };
                let _ = ctx.run(raw, |ctx| {
                    eframe::egui::CentralPanel::default().show(ctx, |ui| {
                        drum_rows(ui, &cx, 3, body, (90.0, 50.0), (4, room));
                    });
                    found = state(ctx).target.clone().map(|t| t.1);
                });
            }
            found
        };
        assert_eq!(
            target_at(160.0, true),
            Some(Place::Pad { channel: 3, pad: 1 })
        );
        assert_eq!(
            target_at(110.0, true),
            Some(Place::Pad { channel: 3, pad: 0 })
        );
        // Under the four rows (they end at y 290 of the 400 body): the next row is a new pad while the kit has room, and
        // only that one; a full kit has none.
        assert_eq!(
            target_at(320.0, true),
            Some(Place::Pad { channel: 3, pad: 4 })
        );
        assert_eq!(target_at(370.0, true), None);
        assert_eq!(target_at(320.0, false), None);
        // Outside the body: none.
        assert_eq!(target_at(60.0, true), None);
    }

    /// Near the top or bottom edge of the rows a drag scrolls them, faster the closer to the edge; the middle does not scroll.
    #[test]
    fn a_drag_near_the_rows_edge_scrolls_them() {
        let body = Rect::from_min_size(pos2(0.0, 100.0), vec2(400.0, 300.0));
        let at = |y| edge_scroll(y, body, 48.0, 1.0 / 60.0, 32.0);
        assert_eq!(at(250.0), 0.0);
        assert!(at(399.0) > 0.0 && at(101.0) < 0.0);
        // Deeper in the zone is faster, and symmetric at the two edges.
        assert!(at(399.0) > at(380.0));
        assert!((at(399.0) + at(101.0)).abs() < 1e-6);
        // A body shorter than two zones still has a still middle.
        let short = Rect::from_min_size(pos2(0.0, 0.0), vec2(10.0, 40.0));
        assert!((edge_scroll(20.0, short, 48.0, 1.0, 32.0)).abs() < 1e-6);
    }

    #[test]
    fn a_drop_lands_on_an_audio_track_at_the_snapped_beat_or_between_channels_by_the_half() {
        // Master, an Instrument with a second (notes) track, an Audio channel: rows 2 U = 64 points tall from y 0, the
        // grid from x 100 at 32 points a beat.
        let mut song = Song::default();
        song.add_channel(ChannelKind::Instrument);
        song.add_channel(ChannelKind::AudioClip);
        song.channels[1].add_lane(LaneKind::Notes);
        let mut rows = [
            (0, 0, 0.0, 64.0),
            (1, 0, 64.0, 64.0),
            (1, 1, 128.0, 64.0),
            (2, 0, 192.0, 64.0),
        ];
        let axis = TimeAxis {
            origin: 100.0,
            beat_w: 32.0,
        };
        let beat = f64::from(crate::song::PPQ);
        let at = |x, y| place(&song, (&rows, 64.0), pos2(x, y), 100.0, axis, beat);
        // The audio track: beat 2.4 snaps to beat 2; left of the grid, beat 0.
        let track = |tick| Place::Track {
            channel: 2,
            lane: 0,
            tick,
        };
        assert_eq!(at(100.0 + 2.4 * 32.0, 200.0), Some((track(256), 192.0)));
        assert_eq!(at(50.0, 255.0), Some((track(0), 192.0)));
        // The Instrument's two rows: the upper half (its first row) goes before it, the lower after it.
        let insert = |at, tick| Place::Insert { at, tick };
        assert_eq!(at(132.0, 100.0), Some((insert(1, 128), 64.0)));
        assert_eq!(at(132.0, 150.0), Some((insert(2, 128), 192.0)));
        // The master, at the top: before or after it, the new channel goes below it.
        assert_eq!(at(132.0, 10.0), Some((insert(1, 128), 0.0)));
        // Within half a row below the last row: after the last channel; further down, nowhere.
        assert_eq!(at(132.0, 256.0 + 31.0), Some((insert(3, 128), 256.0)));
        assert_eq!(at(132.0, 256.0 + 33.0), None);
        // Just below a collapsed last row (#100): after the last channel, not on it.
        rows[3].3 = 32.0;
        let at = |x, y| place(&song, (&rows, 64.0), pos2(x, y), 100.0, axis, beat);
        assert_eq!(at(132.0, 240.0), Some((insert(3, 128), 224.0)));
    }

    /// The dwell counts from the first frame over its target, in seconds, and starts again once the pointer leaves.
    #[test]
    fn a_dwell_counts_one_second_over_its_target_and_resets_off_it() {
        assert_eq!(dwell_step(None, 5.0, false, 1.0), (None, 0.0));
        assert_eq!(dwell_step(None, 5.0, true, 1.0), (Some(5.0), 0.0));
        assert_eq!(dwell_step(Some(5.0), 5.25, true, 1.0), (Some(5.0), 0.25));
        assert_eq!(dwell_step(Some(5.0), 6.5, true, 1.0), (Some(5.0), 1.0));
        assert_eq!(dwell_step(Some(5.0), 5.5, false, 1.0), (None, 0.0));
    }

    /// Without a drag the dwell stays 0 whatever the pointer does, and a drag over the Slicer's card makes it the drop
    /// target; elsewhere it makes none.
    #[test]
    fn a_drag_over_the_slicer_card_is_its_drop_target() {
        use crate::theme::theme_by_id;
        let theme = theme_by_id(0);
        let m =
            crate::metrics::Metrics::from_pixels_per_point(1.0, crate::metrics::DEFAULT_UI_SCALE);
        let cx = UiCtx {
            theme: &theme,
            m: &m,
        };
        let ctx = Context::default();
        let key = Id::new("header");
        assert_eq!(dwell(&ctx, key, true, 1.0), 0.0, "no drag");
        start(&ctx, Path::new("loop.wav"), "loop");
        let rect = Rect::from_min_size(pos2(0.0, 100.0), vec2(400.0, 300.0));
        let target = |at: Pos2| {
            let _ = ctx.run(
                eframe::egui::RawInput {
                    events: vec![eframe::egui::Event::PointerMoved(at)],
                    ..Default::default()
                },
                |ctx| {
                    eframe::egui::CentralPanel::default().show(ctx, |ui| {
                        slicer_card(ui, &cx, (3, 7), (rect, rect.shrink(10.0)));
                    });
                },
            );
            state(&ctx).target.map(|t| t.1)
        };
        assert_eq!(
            target(pos2(50.0, 150.0)),
            Some(Place::Slicer {
                channel: 3,
                instance_id: 7
            })
        );
        // The frame that found it is the current one: a later frame without it does not keep it (end_frame checks).
        let mut s = state(&ctx);
        s.target = None;
        keep(&ctx, s);
        assert_eq!(target(pos2(50.0, 50.0)), None);
    }

    /// A drag over the Wavetable Osc card makes it the drop target as well.
    #[test]
    fn a_drag_over_the_wavetable_card_is_its_drop_target() {
        use crate::theme::theme_by_id;
        let theme = theme_by_id(0);
        let m =
            crate::metrics::Metrics::from_pixels_per_point(1.0, crate::metrics::DEFAULT_UI_SCALE);
        let cx = UiCtx {
            theme: &theme,
            m: &m,
        };
        let ctx = Context::default();
        start(&ctx, Path::new("table.wav"), "table");
        let rect = Rect::from_min_size(pos2(0.0, 100.0), vec2(400.0, 300.0));
        let _ = ctx.run(
            eframe::egui::RawInput {
                events: vec![eframe::egui::Event::PointerMoved(pos2(50.0, 150.0))],
                ..Default::default()
            },
            |ctx| {
                eframe::egui::CentralPanel::default().show(ctx, |ui| {
                    wavetable_card(ui, &cx, (2, 5), (rect, rect.shrink(10.0)));
                });
            },
        );
        assert_eq!(
            state(&ctx).target.map(|t| t.1),
            Some(Place::Wavetable {
                channel: 2,
                instance_id: 5
            })
        );
    }

    /// A drag held over a track header fires once after a second (returning that header), starts again on another
    /// header, and does nothing off the column or without a drag.
    #[test]
    fn a_drag_over_a_track_header_fires_once_after_a_second() {
        use crate::theme::theme_by_id;
        let theme = theme_by_id(0);
        let m =
            crate::metrics::Metrics::from_pixels_per_point(1.0, crate::metrics::DEFAULT_UI_SCALE);
        let cx = UiCtx {
            theme: &theme,
            m: &m,
        };
        let ctx = Context::default();
        let column = Rect::from_min_size(pos2(0.0, 100.0), vec2(50.0, 400.0));
        let rows = [(0, 0, 100.0, 100.0), (1, 0, 200.0, 100.0)];
        let mut time = 10.0;
        let mut at = |at: Pos2, dt: f64| {
            time += dt;
            let mut fired = None;
            let _ = ctx.run(
                eframe::egui::RawInput {
                    time: Some(time),
                    events: vec![eframe::egui::Event::PointerMoved(at)],
                    ..Default::default()
                },
                |ctx| {
                    eframe::egui::CentralPanel::default().show(ctx, |ui| {
                        fired = header_dwell(ui, &cx, column, &rows);
                    });
                },
            );
            fired
        };
        // No drag: nothing, however long.
        assert_eq!(at(pos2(20.0, 150.0), 0.0), None);
        assert_eq!(at(pos2(20.0, 150.0), 2.0), None);
        start(&ctx, Path::new("a.wav"), "a");
        assert_eq!(at(pos2(20.0, 150.0), 0.1), None);
        assert_eq!(at(pos2(20.0, 150.0), 0.5), None);
        assert_eq!(at(pos2(20.0, 150.0), 0.6), Some((0, 0)));
        assert_eq!(at(pos2(20.0, 150.0), 0.5), None, "once");
        // Another header starts over; off the column resets.
        assert_eq!(at(pos2(20.0, 250.0), 0.1), None);
        assert_eq!(at(pos2(20.0, 250.0), 1.1), Some((1, 0)));
        assert_eq!(at(pos2(300.0, 250.0), 0.1), None);
        assert_eq!(at(pos2(20.0, 250.0), 0.1), None);
        assert_eq!(
            at(pos2(20.0, 250.0), 1.1),
            Some((1, 0)),
            "again after leaving"
        );
    }
}
