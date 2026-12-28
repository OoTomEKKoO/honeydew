//! The Slicer panel (type 33), card 8.5 U, no tab strip.
//! Ids: the control's `#n` number in four digits (`3.6` is 3600).
//!
//! - The card wiring ([`wire`]) sets `sample_loaded` while the module's `CSTM` `PATH` names a loop:
//!   The waveform then takes the `LOAD SAMPLE` button's slot.
//! - `LOAD SAMPLE`, or a tap on the waveform (the button is hidden once a loop is loaded), asks for the
//!   module's sample picker ([`asks_for_loop`]). `AUTO` asks for AUTO's clip once ([`auto_pressed`]).
//! - The waveform ([`waveform`]), a graph display: the controlFill rect, the loop on top in the channel colour, and its
//!   slice lines.
//!   The rack hands it the loop the sample cache holds, with its min/max summary, made once per loop ([`post_loop`]).
//!
//! Details:
//! - The loop is drawn whole across the display by the audio clip editor's waveform law: one column a device pixel
//!   from min/max peaks, mono centred, stereo in halves, a column under a pixel a pixel line.
//! - Over it, each slice's start (the engine's slices at the module's Sensitivity) is a `text` line t wide over the
//!   display's height, in the column that holds that frame; a slice in the first column has none, the edge shows it.
//! - `sample_loaded` follows `PATH`, so a loop that is missing shows an empty waveform, which a tap replaces.

use std::sync::{Arc, Weak};

use eframe::egui::ecolor::Hsva;
use eframe::egui::{Color32, Context, Id, Mesh, Rect, Sense, Shape, Stroke, Ui, pos2};
use honeydew_audio::sample::SampleData;
use honeydew_audio::sample_edit::peaks;
use honeydew_audio::slicer::{MAX_SLICE_GAIN, MAX_SLICE_PITCH, SliceMode};

use crate::audio_engine::slicer::{loop_path, module_data, module_slices, module_slices_soon};
use crate::audio_engine::slicer_data::SliceData;
use crate::flm::chunk::ContentPath;
use crate::panels::build::*;
use crate::params::Display;
use crate::sample_cache::{SampleCache, SampleKey, Waveform};
use crate::ui::UiCtx;
use crate::ui::audio_editor::{add_column, pixel_columns, wave_rows};

/// The Slicer's module type.
pub const TYPE_ID: u16 = 33;
/// The card height in U once a loop is loaded: a tall waveform over five rows of controls.
pub const LOADED_HEIGHT: f32 = crate::panels::DOUBLE_BLOCK;

/// Whether `module` has a loop (its `CSTM` `PATH` names one).
pub fn has_loop(module: &ModuleInstance) -> bool {
    loop_path(module).is_some()
}

/// `LOAD SAMPLE`.
const LOAD: u32 = 1000;
/// `LOAD`, the button that replaces the loop once one is loaded (it takes the place of the waveform's old tap).
const LOAD_AGAIN: u32 = 4040;
/// The momentary `AUTO`.
const AUTO: u32 = 3700;
/// The waveform.
const WAVE: u32 = 2000;

// The rebuilt Slicer's controls (fork). None has a param. The first group is screen state only; the per-slice knobs
// show the selected slice's settings, which live in the module's `HDSl` chunk (the hook keeps both in step).
/// The selected slice, as its index. Screen only.
pub const SEL: u32 = 4000;
/// The waveform's view: the first visible frame as a fraction of the loop, and the visible fraction. Screen only.
pub(in crate::panels) const VIEW_START: u32 = 4010;
pub(in crate::panels) const VIEW_SPAN: u32 = 4011;
/// `GRID`: the parts of the grid split (an item index, see [`GRID_PARTS`]); `SPLIT` applies it.
const GRID: u32 = 4030;
const SPLIT: u32 = 4031;
/// `JOIN`: removes the selected slice's start marker. `DETECT`: back to the detector's slices.
const JOIN: u32 = 4032;
const DETECT: u32 = 4033;
/// `RESET`: the selected slice's settings back to the defaults.
const RESET: u32 = 4034;
/// `ZERO`: markers snap to the nearest zero crossing (screen only).
const ZERO: u32 = 4050;
/// The module's own Sustain, MONO and AUTO as the loaded card shows them (the drop down row and the button row); the
/// unloaded card keeps the ids 3500, 3600 and 3700.
const SUSTAIN_L: u32 = 4060;
const MONO_L: u32 = 4061;
const AUTO_L: u32 = 4062;
/// `FOCUS`: the view fits the selected slice (and follows the selection); off, it is the whole sample again. Screen only.
const FOCUS: u32 = 4053;
/// `NORM`: the selected slice's gain is set so that its loudest point reaches full level (at most +6 dB).
const NORM: u32 = 4052;
/// A tap on a slice asks for it to play once: the slice index + 1, taken by the rack ([`take_audition`]). Screen only.
pub(in crate::panels) const AUDITION: u32 = 4051;
/// The selected slice's controls: Gain, Attack (its fade in, an S curve), Decay (its fade out, an S curve), Start trim,
/// End trim, Mode, Reverse, Pan, Pitch (semitones) and Fine (cents).
const GAIN: u32 = 4100;
const ATTACK: u32 = 4101;
const DECAY: u32 = 4102;
const TRIM_START: u32 = 4105;
const TRIM_END: u32 = 4106;
const MODE: u32 = 4107;
const REVERSE: u32 = 4108;
const S_PAN: u32 = 4109;
const S_PITCH: u32 = 4110;
const S_FINE: u32 = 4111;
/// Every key that belongs to the slice data (the engine rebuilds when one is edited, see [`is_slice_key`]).
const SLICE_KEYS: [u32; 10] = [
    GAIN, ATTACK, DECAY, TRIM_START, TRIM_END, MODE, REVERSE, S_PAN, S_PITCH, S_FINE,
];
/// The grid's parts by `GRID` item.
/// The first six `GRID` items are that many equal parts; the rest are note values: slices as long as that note at the
/// loop's tempo ([`NOTE_BEATS`]).
const GRID_PARTS: [usize; 6] = [2, 4, 8, 16, 32, 64];
const GRID_ITEMS: &[&str] = &[
    "2", "4", "8", "16", "32", "64", "1/4", "1/8", "1/16", "1/32",
];
/// The beats of each note-value item after the parts: a quarter, an eighth, a sixteenth, a thirty-second.
const NOTE_BEATS: [f64; 4] = [1.0, 0.5, 0.25, 0.125];
const MODE_ITEMS: &[&str] = &["Global", "Shot", "Gate", "Loop"];
/// The most a trim knob reaches, as a fraction of the slice.
const TRIM_MAX: f32 = 0.9;
/// The marker handle's reach, in U, either side of its line.
const GRAB_U: f32 = 1.0;

/// Whether `key` is one of the per-slice controls: their edits rebuild the engine (which reads the settings at build)
/// without a re-detect.
pub fn is_slice_key(key: u32) -> bool {
    SLICE_KEYS.contains(&key)
}

/// Takes the tap-to-hear request the waveform left in `state`: the slice to play once.
pub fn take_audition(state: &mut PanelState) -> Option<usize> {
    let v = state.settings.remove(&AUDITION)?;
    (v >= 1.0).then(|| v as usize - 1)
}

/// Slice `k`'s colour: hues spread by the golden ratio so that neighbours differ, the same for the bands, the markers
/// and the chip of the selected slice.
pub fn slice_color(k: usize) -> Color32 {
    let hue = (k as f32 * 0.618_034 + 0.08).fract();
    Hsva::new(hue, 0.55, 0.9, 1.0).into()
}

/// The card wiring: `sample_loaded` while `module`'s `CSTM` `PATH` names a loop.
pub fn wire(module: &ModuleInstance, state: &mut PanelState) {
    let loaded = loop_path(module).is_some();
    state.flags.insert(flag::SAMPLE_LOADED, usize::from(loaded));
}

/// Whether the user asked for a loop this pass: `LOAD SAMPLE` pressed (`edited`, the controls without a param edited,
/// [`crate::panels::Edits::settings`]), or a tap on the waveform in the card's `content` rect (`u` per U, in its units;
/// `id` is the tap's).
pub fn asks_for_loop(
    _ui: &Ui,
    _id: Id,
    _module: &ModuleInstance,
    state: &PanelState,
    _content: Rect,
    _u: f32,
    edited: &[u32],
) -> bool {
    pressed(state, edited, LOAD) || pressed(state, edited, LOAD_AGAIN)
}

/// The rect the drop highlight marks (points): the waveform window, or, before a loop is loaded, the `LOAD SAMPLE`
/// button. `u` is the card's point per U, `content` its content rect, as [`asks_for_loop`]'s.
pub fn drop_window(
    module: &ModuleInstance,
    state: &PanelState,
    content: Rect,
    u: f32,
) -> Option<Rect> {
    let panel = crate::panels::panel_for(TYPE_ID)?;
    let placed = crate::panels::place(panel, module, state, content, u);
    let found = |id| placed.iter().find(|(l, _)| l.id == id).map(|(_, r)| *r);
    found(WAVE).or_else(|| found(LOAD))
}

/// Whether `AUTO` went down this pass (`edited` as [`asks_for_loop`]'s): the wiring rewrites the current clip with
/// The slices once, whatever the `SENS` AUTO flag says .
pub fn auto_pressed(state: &PanelState, edited: &[u32]) -> bool {
    pressed(state, edited, AUTO) || pressed(state, edited, AUTO_L)
}

/// Whether the momentary button `n` went down this pass.
fn pressed(state: &PanelState, edited: &[u32], n: u32) -> bool {
    edited.contains(&n) && state.settings.get(&n).is_some_and(|&v| v >= 0.5)
}

/// Where the rack posts a loop for the waveforms that draw it.
pub(in crate::panels) fn loop_id(path: &ContentPath) -> Id {
    Id::new(("slicer loop", path))
}

/// A posted loop: its frames, kept weakly so a loop the cache drops is freed, and its summary ([`Waveform`]).
#[derive(Clone)]
pub(in crate::panels) struct Posted {
    pub data: Weak<SampleData>,
    pub summary: Arc<[Vec<(f32, f32)>]>,
}

/// Hands the waveforms of the Slicer or Sampler `module` (another module is skipped) the sounds it names, as `samples` holds
/// them: the rack calls it each frame before drawing the card. A summary is made when its sound is new.
pub fn post_loop(ctx: &Context, module: &ModuleInstance, samples: &SampleCache) {
    for path in crate::audio_engine::zones::sounds(module) {
        post_path(ctx, &path, samples);
    }
}

fn post_path(ctx: &Context, path: &ContentPath, samples: &SampleCache) {
    let sample = samples.get(&SampleKey::of_path(path));
    let id = loop_id(path);
    let posted = ctx.data(|d| d.get_temp::<Posted>(id));
    if sample.is_none() && posted.is_some() {
        return;
    }
    let ptr = sample.as_ref().map_or(std::ptr::null(), Arc::as_ptr);
    if posted.is_some_and(|p| p.data.as_ptr() == ptr) {
        return;
    }
    let posted = match sample {
        Some(sample) => {
            let w = Waveform::new(sample);
            Posted {
                data: Arc::downgrade(&w.data),
                summary: w.summary,
            }
        }
        None => Posted {
            data: Weak::new(),
            summary: Arc::new([]),
        },
    };
    ctx.data_mut(|d| d.insert_temp(id, posted));
}

/// Hands the waveforms of `module` the one sound `sample`, for the pictures of a card ([`crate::ui::snapshot`]).
#[cfg(test)]
pub(crate) fn post_sound(ctx: &Context, module: &ModuleInstance, sample: &Arc<SampleData>) {
    let w = Waveform::new(sample.clone());
    let posted = Posted {
        data: Arc::downgrade(&w.data),
        summary: w.summary,
    };
    for path in crate::audio_engine::zones::sounds(module) {
        ctx.data_mut(|d| d.insert_temp(loop_id(&path), posted.clone()));
    }
}

/// The waveform display (see the module docs), with the rebuilt Slicer's editing:
/// - every slice is a band in its [`slice_color`] behind the waveform (the selected one stronger), its start a marker line;
/// - a tap selects the slice under the finger, a double tap adds a marker there, dragging a marker (within
///   [`GRAB_U`]) moves it, dragging elsewhere scrolls a zoomed view, a pinch (or the mouse wheel) zooms;
/// - the first marker edit takes the slices over as manual markers ([`SliceData::take_over`]); the module's `HDSl` chunk
///   is written at once, and the rack sees the blob change (`rack.rs`) and rebuilds the engine when the pointer is up.
fn waveform(
    ui: &mut Ui,
    cx: &UiCtx,
    id: Id,
    rect: Rect,
    module: &mut ModuleInstance,
    state: &mut PanelState,
    ink: Color32,
) -> Vec<usize> {
    let painter = ui.painter().clone();
    let round = cx.m.u(crate::ui::file_drag::WINDOW_ROUND_U);
    painter.rect_filled(rect, round, cx.theme.colors.control_fill.to_color32());
    let posted = loop_path(module).and_then(|p| ui.data(|d| d.get_temp::<Posted>(loop_id(&p))));
    let Some((sample, posted)) = posted.and_then(|p| Some((p.data.upgrade()?, p))) else {
        return Vec::new();
    };
    let frames = sample.frames();
    let starts: Vec<u32> = shown_slices(ui, id, module, &sample)
        .iter()
        .map(|&s| s as u32)
        .collect();
    // A new loop starts from the whole sample: no zoom, the first slice, no focus.
    let loop_key = Arc::as_ptr(&sample) as usize;
    let last_loop = id.with("loop key");
    if ui
        .data(|d| d.get_temp::<usize>(last_loop))
        .is_some_and(|k| k != loop_key)
    {
        for key in [VIEW_START, SEL, FOCUS] {
            state.settings.insert(key, 0.0);
        }
        state.settings.insert(VIEW_SPAN, 1.0);
    }
    ui.data_mut(|d| d.insert_temp(last_loop, loop_key));
    let selected = state.settings.get(&SEL).map_or(0, |&v| v as usize);
    let selected = selected.min(starts.len().saturating_sub(1));

    // The view this pass starts from: the mapping x ↔ frame below uses it; the new view is made on the way.
    let (start0, span0) = view(state, frames);
    let (mut view_start, mut view_span) = (start0, span0);
    let at =
        |x: f32| (start0 + f64::from((x - rect.left()) / rect.width()) * span0) * frames as f64;
    let response = ui.interact(rect, id.with("wave"), Sense::click_and_drag());
    let mut data = module_data(module);
    let mut edited = false;

    // The per-slice knobs hold what the last pass pushed into them: a knob that differs now was moved by the user.
    // The buttons act on their press (the first pass they read down).
    let pushed = ui.data(|d| d.get_temp::<usize>(id.with("pushed")));
    if pushed == Some(selected) {
        let start_shown = start_value(&starts, selected, frames);
        for (key, shown) in controls_of(&data, selected, start_shown) {
            let now = state.settings.get(&key).copied().unwrap_or(shown);
            if (now - shown).abs() <= 1e-4 {
                continue;
            }
            if key == TRIM_START {
                // The Start knob moves the slice's start marker itself (between its neighbours), not a shaded part.
                data.take_over(&shown_slices(ui, id, module, &sample));
                let (low, next) = marker_span(&starts, selected, frames);
                let frame = f64::from(low) + f64::from(now.clamp(0.0, 1.0)) * f64::from(next - low);
                edited |= data
                    .move_marker(selected, frame as u32, frames as u32)
                    .is_some();
            } else if let Some(slice) = data.settings_mut(selected) {
                apply(slice, key, now);
                edited = true;
            }
        }
    }
    let press = |key| rising(ui, id, state, key);
    if press(RESET)
        && let Some(slice) = data.settings_mut(selected)
    {
        *slice = Default::default();
        edited = true;
    }
    if press(NORM)
        && let Some(&start) = starts.get(selected)
    {
        let end = starts.get(selected + 1).map_or(frames as u32, |&e| e);
        let (lo, hi, ..) = slice_edges(start, end, &data.settings_of(selected));
        if let Some(gain) = normalize_gain(&sample, lo as usize, hi as usize)
            && let Some(slice) = data.settings_mut(selected)
        {
            slice.gain = gain;
            edited = true;
        }
    }
    if press(SPLIT) {
        let item = state.settings.get(&GRID).map_or(1, |&v| v as usize);
        let parts = match item.checked_sub(GRID_PARTS.len()) {
            None => GRID_PARTS[item.min(GRID_PARTS.len() - 1)],
            // A note value: slices that long at the loop's tempo (its marker, else detected, else 120).
            Some(note) => {
                let bpm = (sample.meta.tempo.map(f64::from))
                    .or_else(|| honeydew_audio::slicer::tempo(&sample))
                    .unwrap_or(120.0);
                note_parts(
                    frames,
                    sample.sample_rate,
                    bpm,
                    NOTE_BEATS[note.min(NOTE_BEATS.len() - 1)],
                )
            }
        };
        data.set_grid(frames, parts);
        edited = true;
    }
    if press(JOIN) {
        data.take_over(&shown_slices(ui, id, module, &sample));
        edited |= data.remove_marker(selected);
    }
    if press(DETECT) && data.manual {
        data.manual = false;
        edited = true;
    }

    // Pinch and wheel zoom, keeping the frame under the pointer where it is.
    if let Some(pointer) = response.hover_pos() {
        let zoom = f64::from(ui.input(|i| i.zoom_delta()));
        if (zoom - 1.0).abs() > 1e-6 {
            let share = f64::from((pointer.x - rect.left()) / rect.width());
            let anchor = start0 + share * span0;
            view_span = (span0 / zoom).clamp(min_view(frames), 1.0);
            view_start = anchor - share * view_span;
        }
    }

    // Dragging: a marker within reach moves, else the view scrolls.
    let grab = cx.m.u(GRAB_U);
    let x_of =
        |frame: f64| rect.left() + ((frame / frames as f64 - start0) / span0) as f32 * rect.width();
    // ZERO: a marker settles on the nearest zero crossing within a few pixels' worth of frames.
    let zero = state.settings.get(&ZERO).is_some_and(|&v| v >= 0.5);
    let reach =
        ((span0 * frames as f64 / f64::from(rect.width().max(1.0))) * 14.0).max(32.0) as usize;
    let snap = |frame: u32| {
        if zero {
            nearest_zero_crossing(&sample.left, frame as usize, reach) as u32
        } else {
            frame
        }
    };
    let drag_id = id.with("marker");
    if response.drag_started() {
        let near = response.interact_pointer_pos().and_then(|p| {
            let marks = starts.iter().enumerate();
            let near = marks.map(|(k, &m)| (k, (x_of(f64::from(m)) - p.x).abs()));
            near.filter(|&(_, d)| d <= grab)
                .min_by(|a, b| a.1.total_cmp(&b.1))
        });
        ui.data_mut(|d| d.insert_temp(drag_id, near.map(|(k, _)| k)));
    }
    if response.dragged() {
        let marker = ui.data(|d| d.get_temp::<Option<usize>>(drag_id)).flatten();
        match (marker, response.interact_pointer_pos()) {
            (Some(k), Some(p)) => {
                data.take_over(&shown_slices(ui, id, module, &sample));
                let frame = at(p.x).clamp(0.0, frames as f64) as u32;
                let frame = snap(frame);
                // A light tick each time the marker settles on another zero crossing.
                let last = id.with("zero last");
                if zero && ui.data(|d| d.get_temp::<u32>(last)) != Some(frame) {
                    crate::haptics::fine(ui.ctx());
                }
                ui.data_mut(|d| d.insert_temp(last, frame));
                edited |= data.move_marker(k, frame, frames as u32).is_some();
                state.settings.insert(SEL, k as f32);
            }
            _ => view_start -= f64::from(response.drag_delta().x / rect.width()) * span0,
        }
    }
    if (response.clicked() || response.double_clicked())
        && let Some(p) = response.interact_pointer_pos()
    {
        let frame = at(p.x).clamp(0.0, frames as f64) as u32;
        if let Some(k) = SliceData::slice_at(&starts, frame) {
            state.settings.insert(SEL, k as f32);
            // The tap plays the slice once, so that it can be heard (the rack sends the note).
            if response.clicked() {
                state.settings.insert(AUDITION, (k + 1) as f32);
            }
        }
        if response.double_clicked() {
            data.take_over(&shown_slices(ui, id, module, &sample));
            if let Some(k) = data.add_marker(snap(frame), frames as u32) {
                state.settings.insert(SEL, k as f32);
                edited = true;
            }
        }
    }
    // The scroll bar along the bottom edge, while zoomed in: drag its thumb, or tap the track to put the view there.
    let bar = scroll_bar(rect, cx.m);
    if span0 < 0.999 {
        let touch = ui.interact(
            bar.expand2(eframe::egui::vec2(0.0, cx.m.u(0.25))),
            id.with("scroll"),
            Sense::click_and_drag(),
        );
        if let Some(p) = touch.interact_pointer_pos() {
            let on_thumb =
                (start0..=start0 + span0).contains(&f64::from((p.x - bar.left()) / bar.width()));
            if touch.dragged() && on_thumb {
                view_start += f64::from(touch.drag_delta().x / bar.width());
            } else if touch.clicked() || touch.drag_started() || touch.dragged() {
                view_start = f64::from((p.x - bar.left()) / bar.width()) - span0 / 2.0;
            }
        }
    }
    // FOCUS: switched on, and while on whenever another slice is selected, the view fits the selected slice; switched off,
    // it is the whole sample again.
    let focus = state.settings.get(&FOCUS).is_some_and(|&v| v >= 0.5);
    let now_selected = state.settings.get(&SEL).map_or(0, |&v| v as usize);
    let last_focus = id.with("focus last");
    let (was_on, was_selected) = ui
        .data(|d| d.get_temp::<(bool, usize)>(last_focus))
        .unwrap_or((false, now_selected));
    if focus && (!was_on || was_selected != now_selected) {
        (view_start, view_span) = focus_view(
            &starts,
            now_selected.min(starts.len().saturating_sub(1)),
            frames,
        );
    } else if !focus && was_on {
        (view_start, view_span) = (0.0, 1.0);
    }
    ui.data_mut(|d| d.insert_temp(last_focus, (focus, now_selected)));
    // Keep the view inside the loop and remember it.
    view_start = view_start.clamp(0.0, 1.0 - view_span);
    state.settings.insert(VIEW_START, view_start as f32);
    state.settings.insert(VIEW_SPAN, view_span as f32);
    if edited {
        store(module, &data);
    }
    let starts: Vec<u32> = shown_slices(ui, id, module, &sample)
        .iter()
        .map(|&s| s as u32)
        .collect();
    let selected = state.settings.get(&SEL).map_or(selected, |&v| v as usize);
    let selected = selected.min(starts.len().saturating_sub(1));
    // The knobs show the selected slice's settings from here on.
    let data = module_data(module);
    let start_shown = start_value(&starts, selected, frames);
    for (key, shown) in controls_of(&data, selected, start_shown) {
        state.settings.insert(key, shown);
    }
    ui.data_mut(|d| d.insert_temp(id.with("pushed"), selected));

    // The bands, then the waveform over them.
    let clip = painter.with_clip_rect(rect);
    let x_of = |frame: f64| {
        rect.left() + ((frame / frames as f64 - view_start) / view_span) as f32 * rect.width()
    };
    for (k, &start) in starts.iter().enumerate() {
        let end = starts.get(k + 1).map_or(frames as f64, |&e| f64::from(e));
        let (x0, x1) = (x_of(f64::from(start)), x_of(end));
        let band =
            Rect::from_x_y_ranges(x0.max(rect.left())..=x1.min(rect.right()), rect.y_range());
        if band.width() > 0.0 {
            let alpha = if k == selected { 0.38 } else { 0.16 };
            clip.rect_filled(band, 0.0, slice_color(k).gamma_multiply(alpha));
        }
    }
    let (x0, width) = pixel_columns(rect, cx.m);
    let px = 1.0 / cx.m.ppp();
    let per_column = frames as f64 * view_span / width.max(1) as f64;
    let first = view_start * frames as f64;
    let channels = (std::iter::once(&sample.left).chain(&sample.right)).zip(posted.summary.iter());
    let mut mesh = Mesh::default();
    let text = cx.theme.colors.text.to_color32();
    // A faint zero line through each channel, under the waveform.
    for row in wave_rows(rect, sample.right.is_some()) {
        let line = [pos2(rect.left(), row.0), pos2(rect.right(), row.0)];
        clip.line_segment(line, Stroke::new(cx.m.t(), text.gamma_multiply(0.16)));
    }
    // The slices as drawn: frames, the gain they play at (the waveform's height follows it, so that NORM shows) and whether
    // they play backwards (the waveform is mirrored). A stretch before the first marker is drawn as it is.
    let mut segments: Vec<(f64, f64, f32, bool)> = Vec::new();
    if let Some(&first_marker) = starts.first()
        && first_marker > 0
    {
        segments.push((0.0, f64::from(first_marker), 1.0, false));
    }
    for (k, &start) in starts.iter().enumerate() {
        let end = starts.get(k + 1).map_or(frames as f64, |&e| f64::from(e));
        let set = data.settings_of(k);
        segments.push((f64::from(start), end, set.gain, set.reverse));
    }
    for ((samples, summary), row) in channels.zip(wave_rows(rect, sample.right.is_some())) {
        for &(a, b, gain, reversed) in &segments {
            // The columns this slice covers.
            let c0 = ((a - first) / per_column).floor().max(0.0) as usize;
            let c1 = (((b - first) / per_column).ceil().max(0.0) as usize).min(width);
            if c1 <= c0 {
                continue;
            }
            let n = c1 - c0;
            let seg_first = first + c0 as f64 * per_column;
            let scaled =
                |(lo, hi): (f32, f32)| ((lo * gain).clamp(-1.0, 1.0), (hi * gain).clamp(-1.0, 1.0));
            if per_column < 1.0 {
                // Zoomed in past a frame a column: each column is the span the interpolated curve covers across it (and
                // a sample inside it), so that it is the same bars as at any zoom, drawn through the samples.
                let source = |f: f64| {
                    let f = if reversed { a + b - f } else { f };
                    f.clamp(0.0, (frames - 1) as f64)
                };
                for i in 0..n {
                    let (pa, pb) = (
                        source(seg_first + i as f64 * per_column),
                        source(seg_first + (i + 1) as f64 * per_column),
                    );
                    let (va, vb) = (lerp_sample(samples, pa), lerp_sample(samples, pb));
                    let (mut lo, mut hi) = (va.min(vb), va.max(vb));
                    let inside = pa.max(pb).floor();
                    if inside > pa.min(pb) {
                        let v = samples[(inside as usize).min(frames - 1)];
                        (lo, hi) = (lo.min(v), hi.max(v));
                    }
                    add_column(
                        &mut mesh,
                        x0 + (c0 + i) as f32 * px,
                        scaled((lo, hi)),
                        row,
                        px,
                        ink,
                    );
                }
                continue;
            }
            // A reversed slice shows the source from the other end: the peaks of its mirror image, columns in turn.
            let from = if reversed {
                a + b - (seg_first + n as f64 * per_column)
            } else {
                seg_first
            };
            let mut columns = peaks(samples, summary, per_column, from, n);
            if reversed {
                columns.reverse();
            }
            for (i, peak) in columns.into_iter().enumerate() {
                add_column(
                    &mut mesh,
                    x0 + (c0 + i) as f32 * px,
                    scaled(peak),
                    row,
                    px,
                    ink,
                );
            }
        }
    }
    clip.add(mesh);
    // The markers: a line in the slice's colour, wider on the selected slice.
    for (k, &start) in starts.iter().enumerate() {
        // On the device pixel column that holds the frame, as before.
        let x = x0 + ((x_of(f64::from(start)) - x0) / px).floor() * px;
        if (rect.left()..rect.right()).contains(&x) {
            let t = if k == selected {
                cx.m.t() * 3.0
            } else {
                cx.m.t()
            };
            let line = Rect::from_x_y_ranges(x..=x + t, rect.y_range());
            clip.rect_filled(line, 0.0, slice_color(k));
        }
    }
    // Every slice's trims (shaded) and fades (thin S curves) stay in the window, the selected slice's stronger; the slice
    // controls take the selected slice's colour.
    let colour = slice_color(selected);
    let marker = cx.m.t() * 3.0;
    for (k, &start) in starts.iter().enumerate() {
        let end = starts.get(k + 1).map_or(frames as u32, |&e| e);
        let set = data.settings_of(k);
        let (lo, hi, fade_in, fade_out) = slice_edges(start, end, &set);
        let strength = if k == selected { 1.0 } else { 0.55 };
        // Nothing of this slice is drawn left of its own marker.
        let band = Rect::from_x_y_ranges(
            (x_of(f64::from(start)) + marker).max(rect.left())
                ..=x_of(f64::from(end)).min(rect.right()),
            rect.y_range(),
        );
        if band.width() <= 0.0 {
            continue;
        }
        let paint = painter.with_clip_rect(band);
        let shade = cx
            .theme
            .colors
            .background
            .to_color32()
            .gamma_multiply(0.6 * strength);
        for (a, b) in [(start, lo), (hi, end)] {
            if b > a {
                let cut =
                    Rect::from_x_y_ranges(x_of(f64::from(a))..=x_of(f64::from(b)), rect.y_range());
                paint.rect_filled(cut, 0.0, shade);
            }
        }
        // Flush with the window's top and bottom edges.
        let (top, bottom) = (rect.top(), rect.bottom());
        let stroke = Stroke::new(
            cx.m.t() * if k == selected { 0.7 } else { 0.5 },
            slice_color(k).gamma_multiply(strength),
        );
        // A fade is an S curve from silence to full level (in) or back (out), over its frames.
        let curve = |from: f64, len: f64, rising: bool| {
            let points = (0..=S_CURVE_POINTS).map(|j| {
                let t = j as f64 / S_CURVE_POINTS as f64;
                let level = honeydew_audio::slicer::s_curve(if rising { t } else { 1.0 - t });
                pos2(x_of(from + t * len), bottom - level as f32 * (bottom - top))
            });
            Shape::line(points.collect(), stroke)
        };
        if fade_in > 0.0 {
            paint.add(curve(f64::from(lo), f64::from(fade_in), true));
        }
        if fade_out > 0.0 {
            paint.add(curve(
                f64::from(hi) - f64::from(fade_out),
                f64::from(fade_out),
                false,
            ));
        }
    }
    state.tints = vec![
        (GAIN..=S_FINE, colour),
        (RESET..=RESET, colour),
        (NORM..=NORM, colour),
    ];
    // The playheads: one thin line per sounding voice, in its slice's colour, from where it started.
    if let Some(slab) = crate::panels::live_analysis_fast(ui, module.instance_id) {
        let count = slab.first().map_or(0, |&n| n as usize);
        for voice in 0..count.min(honeydew_audio::slicer::LIVE_VOICES) {
            let (Some(&k), Some(&at)) = (slab.get(1 + 2 * voice), slab.get(2 + 2 * voice)) else {
                break;
            };
            let x = x_of(f64::from(at) * frames as f64);
            if (rect.left()..=rect.right()).contains(&x) {
                let line = Rect::from_x_y_ranges(x..=x + cx.m.t() * 0.5, rect.y_range());
                clip.rect_filled(line, 0.0, Color32::WHITE);
                clip.circle_filled(
                    pos2(x, rect.top() + cx.m.t() * 2.0),
                    cx.m.t() * 2.0,
                    slice_color(k as usize),
                );
            }
        }
    }
    // The scroll bar (while zoomed in): a faint track with the visible part as its thumb.
    if span0 < 0.999 || view_span < 0.999 {
        let thumb = Rect::from_x_y_ranges(
            bar.left() + (view_start as f32) * bar.width()
                ..=bar.left() + ((view_start + view_span) as f32) * bar.width(),
            bar.y_range(),
        );
        let r = bar.height() / 2.0;
        clip.rect_filled(bar, r, text.gamma_multiply(0.12));
        clip.rect_filled(thumb, r, text.gamma_multiply(0.45));
    }
    // The window's rounded corners and its light frame, over everything: the module fill takes back what the square
    // corners drew outside the curve.
    let (round, back) = (
        cx.m.u(crate::ui::file_drag::WINDOW_ROUND_U),
        cx.theme.colors.module_fill.to_color32(),
    );
    corner_masks(&painter, rect, round, back);
    painter.rect_stroke(
        rect,
        round,
        Stroke::new(cx.m.t(), text.gamma_multiply(0.22)),
        eframe::egui::StrokeKind::Inside,
    );
    Vec::new()
}

/// The scroll bar's track: a thin strip inside the bottom edge of the window `rect`.
fn scroll_bar(rect: Rect, m: &crate::metrics::Metrics) -> Rect {
    let (inset, h) = (m.u(0.2), m.u(0.22));
    Rect::from_min_max(
        pos2(rect.left() + inset, rect.bottom() - inset - h),
        pos2(rect.right() - inset, rect.bottom() - inset),
    )
}

/// Paints `fill` over the four corners of `rect` outside a corner radius `round`: what is left of the square corners once
/// the window is rounded. Each is a fan of triangles from the corner point to points on the arc.
fn corner_masks(painter: &eframe::egui::Painter, rect: Rect, round: f32, fill: Color32) {
    use std::f32::consts::FRAC_PI_2;
    let corners = [
        (
            rect.left_top(),
            pos2(rect.left() + round, rect.top() + round),
            2.0,
        ),
        (
            rect.right_top(),
            pos2(rect.right() - round, rect.top() + round),
            3.0,
        ),
        (
            rect.right_bottom(),
            pos2(rect.right() - round, rect.bottom() - round),
            0.0,
        ),
        (
            rect.left_bottom(),
            pos2(rect.left() + round, rect.bottom() - round),
            1.0,
        ),
    ];
    for (corner, centre, quarter) in corners {
        let mut mesh = Mesh::default();
        mesh.colored_vertex(corner, fill);
        let steps = 6;
        for j in 0..=steps {
            let angle = (quarter + j as f32 / steps as f32) * FRAC_PI_2;
            mesh.colored_vertex(
                centre + eframe::egui::vec2(angle.cos(), angle.sin()) * round,
                fill,
            );
        }
        for j in 0..steps as u32 {
            mesh.add_triangle(0, j + 1, j + 2);
        }
        painter.add(mesh);
    }
}

/// The frames slice `k`'s start marker moves between: its neighbour's start before it (0 for the first slice) and the next
/// slice's start (the loop's end for the last).
fn marker_span(starts: &[u32], k: usize, frames: usize) -> (u32, u32) {
    let low = k
        .checked_sub(1)
        .and_then(|p| starts.get(p))
        .copied()
        .unwrap_or(0);
    let next = starts.get(k + 1).copied().unwrap_or(frames as u32);
    (low, next.max(low + 1))
}

/// The Start knob's value for slice `k`: where its start marker stands between its neighbours, 0 … 1.
fn start_value(starts: &[u32], k: usize, frames: usize) -> f32 {
    let Some(&start) = starts.get(k) else {
        return 0.0;
    };
    let (low, next) = marker_span(starts, k, frames);
    ((start.saturating_sub(low)) as f32 / (next - low) as f32).clamp(0.0, 1.0)
}

/// The view that fits slice `k` with a little room either side: (first visible share, visible share) of the loop.
fn focus_view(starts: &[u32], k: usize, frames: usize) -> (f64, f64) {
    let Some(&start) = starts.get(k) else {
        return (0.0, 1.0);
    };
    let end = starts.get(k + 1).map_or(frames as u32, |&e| e);
    let (a, b) = (f64::from(start), f64::from(end.max(start + 1)));
    let room = (b - a) * 0.04;
    let span = (((b - a) + 2.0 * room) / frames.max(1) as f64).clamp(min_view(frames), 1.0);
    (
        ((a - room) / frames.max(1) as f64).clamp(0.0, 1.0 - span),
        span,
    )
}

/// How many segments a fade's S curve is drawn with.
const S_CURVE_POINTS: usize = 24;

/// The zero crossing of `x` nearest to `frame` within `reach` frames: the frame whose sample is zero, or the first of two
/// neighbours of opposite sign (the nearer one to zero). `frame` itself when there is none in reach.
fn nearest_zero_crossing(x: &[f32], frame: usize, reach: usize) -> usize {
    let last = x.len().saturating_sub(1);
    let crosses = |i: usize| i < last && (x[i] == 0.0 || (x[i] < 0.0) != (x[i + 1] < 0.0));
    let frame = frame.min(last);
    for d in 0..=reach {
        for i in [frame.checked_sub(d), frame.checked_add(d)]
            .into_iter()
            .flatten()
        {
            if crosses(i) {
                // The neighbour nearer to zero is the better point.
                return if x[i].abs() <= x[i + 1].abs() {
                    i
                } else {
                    i + 1
                };
            }
        }
    }
    frame
}

/// How many slices of `beats` beats a loop of `frames` at `rate` has at `bpm`: its length in beats over theirs, at least 1
/// and at most [`honeydew_audio::slicer::MAX_SLICES`].
fn note_parts(frames: usize, rate: u32, bpm: f64, beats: f64) -> usize {
    let loop_beats = frames as f64 / f64::from(rate.max(1)) * bpm / 60.0;
    ((loop_beats / beats).round() as usize).clamp(1, honeydew_audio::slicer::MAX_SLICES)
}

/// The slices to show for `module`: the current ones, and while the detector is still finding them (a Sensitivity knob
/// dragging) the last ones shown, with a repaint asked for until they are in.
pub(in crate::panels) fn shown_slices(
    ui: &Ui,
    id: Id,
    module: &ModuleInstance,
    sample: &Arc<SampleData>,
) -> Arc<[usize]> {
    let last = id.with("last slices");
    match module_slices_soon(module, sample) {
        Some(slices) => {
            ui.data_mut(|d| d.insert_temp(last, slices.clone()));
            slices
        }
        None => {
            ui.ctx()
                .request_repaint_after(std::time::Duration::from_millis(30));
            ui.data(|d| d.get_temp::<Arc<[usize]>>(last))
                .unwrap_or_else(|| module_slices(module, sample))
        }
    }
}

/// A slice's played edges after its trims and its fades, in frames: `(lo, hi, fade_in, fade_out)`, the same arithmetic the
/// engine plays ([`honeydew_audio::slicer::SliceSettings`]: trims as fractions of the slice, together at most 0.95, fades
/// as fractions of half the trimmed slice).
pub(in crate::panels) fn slice_edges(
    start: u32,
    end: u32,
    set: &honeydew_audio::slicer::SliceSettings,
) -> (u32, u32, f32, f32) {
    let clean = |v: f32| {
        if v.is_finite() {
            v.clamp(0.0, 0.9)
        } else {
            0.0
        }
    };
    let (a, b) = (clean(set.trim_start), clean(set.trim_end));
    let scale = (0.95 / (a + b)).min(1.0);
    let whole = end.saturating_sub(start) as f32;
    let lo = start + (whole * a * scale) as u32;
    let hi = end.saturating_sub((whole * b * scale) as u32).max(lo + 1);
    let len = (hi - lo) as f32 * 0.5;
    (
        lo,
        hi,
        set.fade_in.clamp(0.0, 1.0) * len,
        set.fade_out.clamp(0.0, 1.0) * len,
    )
}

/// The gain that brings the loudest point of `sample`'s frames `lo..hi` (every channel) to full level: 1 over the peak, at
/// most [`MAX_SLICE_GAIN`]. `None` for a silent (or empty) range, which has nothing to scale.
pub(in crate::panels) fn normalize_gain(sample: &SampleData, lo: usize, hi: usize) -> Option<f32> {
    let hi = hi.min(sample.frames());
    let peak = (std::iter::once(&sample.left).chain(&sample.right))
        .filter_map(|c| c.get(lo..hi))
        .flat_map(|c| c.iter())
        .fold(0.0_f32, |peak, v| peak.max(v.abs()));
    (peak > 1e-4).then(|| (1.0 / peak).clamp(0.0, MAX_SLICE_GAIN))
}

/// The sample `x` at fractional frame `at`, interpolated linearly.
pub(in crate::panels) fn lerp_sample(x: &[f32], at: f64) -> f32 {
    let i = (at as usize).min(x.len().saturating_sub(1));
    let (a, b) = (x[i], x.get(i + 1).copied().unwrap_or(x[i]));
    a + (b - a) * (at - i as f64) as f32
}

/// The fewest frames the view shows: zoomed this far a slice is a few samples wide and the waveform is its curve.
const MIN_FRAMES: f64 = 64.0;

/// The smallest visible share of a loop of `frames` ([`MIN_FRAMES`] of them).
pub(in crate::panels) fn min_view(frames: usize) -> f64 {
    (MIN_FRAMES / frames.max(1) as f64).clamp(1e-7, 1.0)
}

/// The waveform's view from `state`: the first visible share of the loop and the visible share (all of it when unset).
pub(in crate::panels) fn view(state: &PanelState, frames: usize) -> (f64, f64) {
    let get = |key, default| state.settings.get(&key).map_or(default, |&v| f64::from(v));
    let span = get(VIEW_SPAN, 1.0).clamp(min_view(frames), 1.0);
    (get(VIEW_START, 0.0).clamp(0.0, 1.0 - span), span)
}

/// Writes `data` into `module`'s `CSTM` (the blob a loaded loop always has).
pub(in crate::panels) fn store(module: &mut ModuleInstance, data: &SliceData) {
    let blob = module.file.custom_data.as_deref().unwrap_or_default();
    module.file.custom_data = Some(data.write_into(blob));
}

/// Whether the momentary button `key` went down since the last pass (its first pass read down).
fn rising(ui: &Ui, id: Id, state: &PanelState, key: u32) -> bool {
    let down = state.settings.get(&key).is_some_and(|&v| v >= 0.5);
    let memory = id.with(("down", key));
    let was = ui.data(|d| d.get_temp::<bool>(memory)).unwrap_or(false);
    ui.data_mut(|d| d.insert_temp(memory, down));
    down && !was
}

/// What the per-slice knobs show for slice `k`: `(key, value)` for each. Attack and Decay are the slice's own fades
/// (S curves, as long as that share of half the slice).
fn controls_of(data: &SliceData, k: usize, start_knob: f32) -> [(u32, f32); 10] {
    let s = data.settings_of(k);
    let semitones = s.pitch.round();
    [
        (GAIN, s.gain / MAX_SLICE_GAIN),
        (ATTACK, s.fade_in),
        (DECAY, s.fade_out),
        // The Start knob is where the slice's start marker stands between its neighbours ([`start_value`]).
        (TRIM_START, start_knob),
        // The End knob counts back from its top (nothing cut), against the Start knob.
        (TRIM_END, 1.0 - s.trim_end / TRIM_MAX),
        (MODE, mode_index(s.mode) as f32),
        (REVERSE, f32::from(u8::from(s.reverse))),
        (S_PAN, (s.pan + 1.0) * 0.5),
        // Pitch is whole semitones over ±24, Fine the cents (±50) between them.
        (
            S_PITCH,
            (semitones + MAX_SLICE_PITCH) / (2.0 * MAX_SLICE_PITCH),
        ),
        (S_FINE, s.pitch - semitones + 0.5),
    ]
}

pub(in crate::panels) fn mode_index(mode: SliceMode) -> usize {
    match mode {
        SliceMode::Global => 0,
        SliceMode::OneShot => 1,
        SliceMode::Gate => 2,
        SliceMode::Loop => 3,
    }
}

/// Sets the per-slice control `key` of `slice` to the knob value `v`.
fn apply(slice: &mut honeydew_audio::slicer::SliceSettings, key: u32, v: f32) {
    let unit = v.clamp(0.0, 1.0);
    match key {
        GAIN => slice.gain = unit * MAX_SLICE_GAIN,
        ATTACK => slice.fade_in = unit,
        DECAY => slice.fade_out = unit,
        S_PAN => slice.pan = unit * 2.0 - 1.0,
        S_PITCH => {
            let semitones = (unit * 2.0 * MAX_SLICE_PITCH - MAX_SLICE_PITCH).round();
            slice.pitch = semitones + (slice.pitch - slice.pitch.round());
        }
        S_FINE => slice.pitch = slice.pitch.round() + (unit - 0.5),
        TRIM_END => slice.trim_end = (1.0 - unit) * TRIM_MAX,
        MODE => {
            slice.mode = match v.round() as i32 {
                1 => SliceMode::OneShot,
                2 => SliceMode::Gate,
                3 => SliceMode::Loop,
                _ => SliceMode::Global,
            }
        }
        REVERSE => slice.reverse = v >= 0.5,
        _ => {}
    }
}

/// The `LOAD SAMPLE` button until a loop is loaded, then the waveform in its slot.
const LOADED: Show = Show::Flag(flag::SAMPLE_LOADED, 1);

/// A per-slice knob's value text: the share of its range, `0%` … `100%`.
pub(in crate::panels) fn percent_text(v: f32) -> String {
    format!("{}%", (v.clamp(0.0, 1.0) * 100.0).round() as i32)
}

/// The Pan knob's text: `C`, or the side and the percent.
pub(in crate::panels) fn pan_text(v: f32) -> String {
    let pan = ((v.clamp(0.0, 1.0) * 2.0 - 1.0) * 100.0).round() as i32;
    match pan {
        0 => "C".to_owned(),
        p if p < 0 => format!("L{}", -p),
        p => format!("R{p}"),
    }
}

/// The Pitch knob's text: whole semitones.
pub(in crate::panels) fn pitch_text(v: f32) -> String {
    let semitones = (v.clamp(0.0, 1.0) * 2.0 * MAX_SLICE_PITCH - MAX_SLICE_PITCH).round() as i32;
    format!("{semitones:+} st")
}

/// The Fine knob's text: cents.
pub(in crate::panels) fn fine_text(v: f32) -> String {
    format!(
        "{:+} ct",
        ((v.clamp(0.0, 1.0) - 0.5) * 100.0).round() as i32
    )
}

/// The Gain knob's text: the slice's gain in dB (the knob's middle is unity).
pub(in crate::panels) fn gain_text(v: f32) -> String {
    let gain = v.clamp(0.0, 1.0) * MAX_SLICE_GAIN;
    if gain < 0.001 {
        "-inf dB".to_owned()
    } else {
        format!("{:+.1} dB", 20.0 * gain.log10())
    }
}

/// The `Sensitivity` knob has no param: the generic `v × 100`, truncated; 0 shows `M`, the file's markers.
fn sensitivity_text(v: f32) -> String {
    if v <= 0.0 {
        "M".to_owned()
    } else {
        Display::Generic.text(v)
    }
}

pub fn panel() -> Option<Panel> {
    // Under the waveform, top to bottom: the drop downs (dark boxes with one arrow, spread evenly), the buttons as plain
    // text in two rows, the slice's knobs, the module's own. Before a loop is loaded the card is as it was: `LOAD SAMPLE`
    // over one row of the module's own controls.
    let (loaded, unloaded) = (LOADED, Show::Not(&LOADED));
    Some(Panel::new(vstack([
        text_toggle(LOAD, "LOAD SAMPLE")
            .momentary()
            .mt(0.3)
            .mr(0.5)
            .ml(0.5)
            .show(unloaded),
        display(WAVE)
            .mt(0.3)
            .mr(0.5)
            .ml(0.5)
            .show(loaded)
            .draw(waveform),
        hstack([
            spinner(GRID, "Grid")
                .items(GRID_ITEMS)
                .default(1.0)
                .compact(),
            spinner(MODE, "Mode").items(MODE_ITEMS).compact(),
            spinner(SUSTAIN_L, "Sustain").p(5).compact(),
        ])
        .h(Size::U(2.25))
        // Flush with the waveform window's sides.
        .ml(0.5)
        .mr(0.5)
        .show(loaded),
        hstack([
            text_toggle(SPLIT, "SPLIT").momentary(),
            text_toggle(JOIN, "JOIN").momentary(),
            text_toggle(DETECT, "DETECT").momentary(),
            text_toggle(LOAD_AGAIN, "LOAD").momentary(),
            text_toggle(ZERO, "ZERO"),
        ])
        .h(Size::U(1.5))
        .show(loaded),
        hstack([
            text_toggle(FOCUS, "FOCUS"),
            text_toggle(REVERSE, "REVERSE"),
            text_toggle(RESET, "RESET").momentary(),
            text_toggle(NORM, "NORM").momentary(),
            text_toggle(MONO_L, "MONO").p(6),
            text_toggle(AUTO_L, "AUTO").momentary(),
        ])
        .h(Size::U(1.5))
        .show(loaded),
        // The selected slice: level, tune, envelope and range.
        hstack([
            knob(GAIN, "Gain").default(0.5).value_fn(gain_text),
            knob(S_PAN, "Pan").default(0.5).value_fn(pan_text),
            knob(S_PITCH, "Pitch").default(0.5).value_fn(pitch_text),
            knob(S_FINE, "Fine").default(0.5).value_fn(fine_text),
            knob(ATTACK, "Attack").value_fn(percent_text),
            knob(DECAY, "Decay").value_fn(percent_text),
            knob(TRIM_START, "Start").value_fn(percent_text),
            knob(TRIM_END, "End").default(1.0).value_fn(percent_text),
        ])
        .h(Size::U(2.75))
        .show(loaded),
        // The module's own, for every slice.
        hstack([
            // The slice detector's sensitivity: CSTM `SENS`, 0.25 for a new module.
            knob(3100, "Sensitivity")
                .default(0.25)
                .value_fn(sensitivity_text),
            knob(3200, "Pitch").p(1),
            knob(3300, "Attack").p(3),
            knob(3400, "Decay").p(4),
            spinner(3500, "Sustain").p(5).show(unloaded),
            text_toggle(3600, "MONO").p(6).mt(0.5).show(unloaded),
            text_toggle(AUTO, "AUTO").momentary().mt(0.5).show(unloaded),
        ])
        .h(Size::U(2.75)),
    ])))
}

#[cfg(test)]
pub const REFERENCE: Reference = Reference {
    size: [16.96, 6.49],
    settings: &[
        (1000, 0.0),
        (3100, 0.25),
        (3700, 0.0),
        (4030, 1.0),
        (4031, 0.0),
        (4032, 0.0),
        (4033, 0.0),
        (4034, 0.0),
        (4040, 0.0),
        (4050, 0.0),
        (4052, 0.0),
        (4053, 0.0),
        (4062, 0.0),
        (4100, 0.5),
        (4101, 0.0),
        (4102, 0.0),
        (4105, 0.0),
        (4106, 1.0),
        (4107, 0.0),
        (4108, 0.0),
        (4109, 0.5),
        (4110, 0.5),
        (4111, 0.5),
    ],
    cases: &[
        Case {
            name: "no sample",
            rows: &[
                row(
                    1000,
                    Widget::TextToggle,
                    "LOAD SAMPLE",
                    [0.50, 0.30, 15.96, 3.44],
                )
                .margins(0.3, 0.5, 0.0, 0.5)
                .momentary(),
                row(3100, Widget::Knob, "Sensitivity", [0.00, 3.74, 2.42, 2.75]).value("25"),
                row(3200, Widget::Knob, "Pitch", [2.42, 3.74, 2.42, 2.75]).p(1),
                row(3300, Widget::Knob, "Attack", [4.84, 3.74, 2.42, 2.75]).p(3),
                row(3400, Widget::Knob, "Decay", [7.26, 3.74, 2.43, 2.75]).p(4),
                row(3500, Widget::Spinner, "Sustain", [9.69, 3.74, 2.42, 2.75]).p(5),
                row(3600, Widget::TextToggle, "MONO", [12.11, 4.24, 2.42, 2.25])
                    .p(6)
                    .margins(0.5, 0.0, 0.0, 0.0),
                row(3700, Widget::TextToggle, "AUTO", [14.53, 4.24, 2.43, 2.25])
                    .margins(0.5, 0.0, 0.0, 0.0)
                    .momentary(),
            ],
            ..Case::DEFAULT
        },
        // The waveform takes the button's slot.
        Case {
            name: "sample loaded",
            flags: &[(flag::SAMPLE_LOADED, 1)],
            rows: &[
                row(2000, Widget::Display, "", [0.50, 0.30, 15.96, 4.95])
                    .margins(0.3, 0.5, 0.0, 0.5),
                row(4030, Widget::Spinner, "Grid", [0.50, 5.25, 5.32, 2.25])
                    .items("2 · 4 · 8 · 16 · 32 · 64 · 1/4 · 1/8 · 1/16 · 1/32"),
                row(4107, Widget::Spinner, "Mode", [5.82, 5.25, 5.32, 2.25])
                    .items("Global · Shot · Gate · Loop"),
                row(4060, Widget::Spinner, "Sustain", [11.14, 5.25, 5.32, 2.25]).p(5),
                row(4031, Widget::TextToggle, "SPLIT", [0.00, 7.50, 3.39, 1.50]).momentary(),
                row(4032, Widget::TextToggle, "JOIN", [3.39, 7.50, 3.39, 1.50]).momentary(),
                row(4033, Widget::TextToggle, "DETECT", [6.78, 7.50, 3.39, 1.50]).momentary(),
                row(4040, Widget::TextToggle, "LOAD", [10.17, 7.50, 3.39, 1.50]).momentary(),
                row(4050, Widget::TextToggle, "ZERO", [13.56, 7.50, 3.40, 1.50]),
                row(4053, Widget::TextToggle, "FOCUS", [0.00, 9.00, 2.82, 1.50]),
                row(
                    4108,
                    Widget::TextToggle,
                    "REVERSE",
                    [2.82, 9.00, 2.83, 1.50],
                ),
                row(4034, Widget::TextToggle, "RESET", [5.65, 9.00, 2.83, 1.50]).momentary(),
                row(4052, Widget::TextToggle, "NORM", [8.48, 9.00, 2.82, 1.50]).momentary(),
                row(4061, Widget::TextToggle, "MONO", [11.30, 9.00, 2.83, 1.50]).p(6),
                row(4062, Widget::TextToggle, "AUTO", [14.13, 9.00, 2.82, 1.50]).momentary(),
                row(4100, Widget::Knob, "Gain", [0.00, 10.50, 2.12, 2.75]).value("+0.0 dB"),
                row(4109, Widget::Knob, "Pan", [2.12, 10.50, 2.12, 2.75]).value("C"),
                row(4110, Widget::Knob, "Pitch", [4.24, 10.50, 2.12, 2.75]).value("+0 st"),
                row(4111, Widget::Knob, "Fine", [6.36, 10.50, 2.12, 2.75]).value("+0 ct"),
                row(4101, Widget::Knob, "Attack", [8.48, 10.50, 2.12, 2.75]).value("0%"),
                row(4102, Widget::Knob, "Decay", [10.60, 10.50, 2.12, 2.75]).value("0%"),
                row(4105, Widget::Knob, "Start", [12.72, 10.50, 2.12, 2.75]).value("0%"),
                row(4106, Widget::Knob, "End", [14.84, 10.50, 2.12, 2.75]).value("100%"),
                row(3100, Widget::Knob, "Sensitivity", [0.00, 13.25, 4.24, 2.75]).value("25"),
                row(3200, Widget::Knob, "Pitch", [4.24, 13.25, 4.24, 2.75]).p(1),
                row(3300, Widget::Knob, "Attack", [8.48, 13.25, 4.24, 2.75]).p(3),
                row(3400, Widget::Knob, "Decay", [12.72, 13.25, 4.24, 2.75]).p(4),
            ],
            height: Some(16.0),
            ..Case::DEFAULT
        },
    ],
};

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::*;
    use crate::flm::chunk::{ChunkWriter, ContentRoot};

    /// Sensitivity 0 shows `M`, the file's markers.
    #[test]
    fn sensitivity_0_shows_m() {
        let panel = panel().unwrap();
        let leaves = panel.root.leaves();
        let knob = leaves.iter().find(|leaf| leaf.id == 3100).unwrap();
        let text = knob.value_fn.unwrap();
        assert_eq!([text(0.0), text(0.25), text(1.0)], ["M", "25", "100"]);
    }

    #[test]
    fn the_waveform_shows_while_the_cstm_names_a_loop() {
        let mut state = PanelState::new(&panel().unwrap());
        let mut module = ModuleInstance::new(TYPE_ID, 2);
        let loaded = |module: &ModuleInstance, state: &mut PanelState| {
            wire(module, state);
            state.flags.get(flag::SAMPLE_LOADED).copied()
        };
        assert_eq!(loaded(&module, &mut state), Some(0));
        // `SENS` alone names no loop.
        let mut sens = ChunkWriter::default();
        sens.chunk(*b"SENS", |w| w.raw(&[0, 0, 0, 0, 1])).unwrap();
        module.file.custom_data = Some(sens.into_bytes());
        assert_eq!(loaded(&module, &mut state), Some(0));
        let path = ContentPath::Shorthand {
            root: ContentRoot::App,
            relative: "Built-in/Loops/Dust Break 84.wav".into(),
        };
        crate::project_files::load_pick(&mut module, Path::new("a.wav"), &[], Some(path)).unwrap();
        assert_eq!(loaded(&module, &mut state), Some(1));
    }

    /// Issue #36: a line t wide over the display's height at each slice's start, in `text`, in the waveform column
    /// that holds it; none at the left edge.
    #[test]
    fn the_waveform_draws_a_line_at_each_slice_start() {
        use crate::metrics::{DEFAULT_UI_SCALE, Metrics};
        use eframe::egui::{CentralPanel, Shape};
        let mut song = crate::song::Song::default();
        song.add_channel(crate::song::ChannelKind::Synth(
            crate::song::SynthKind::Slicer,
        ));
        let module = &mut song.channels.last_mut().unwrap().rack.modules[0];
        let path = ContentPath::Shorthand {
            root: ContentRoot::App,
            relative: "Built-in/Loops/Relay Roll 140.wav".into(),
        };
        crate::project_files::load_pick(module, Path::new("a.wav"), &[], Some(path.clone()))
            .unwrap();
        let mut module = module.clone();
        let mut samples = SampleCache::default();
        samples.load(&song, &|_| None);
        let sample = samples.get(&SampleKey::of_path(&path)).unwrap();
        let slices = crate::audio_engine::slicer::slices(
            &sample,
            crate::audio_engine::slicer::sensitivity(&module),
        );
        assert!(slices.len() > 2, "{slices:?}");
        let (theme, m) = (
            crate::theme::theme_by_id(0),
            Metrics::from_pixels_per_point(1.0, DEFAULT_UI_SCALE),
        );
        let cx = UiCtx {
            theme: &theme,
            m: &m,
        };
        let rect = Rect::from_min_size(
            eframe::egui::pos2(10.0, 20.0),
            eframe::egui::vec2(400.0, 100.0),
        );
        let ctx = Context::default();
        let mut state = PanelState::new(&panel().unwrap());
        let mut lines = Vec::new();
        for _ in 0..2 {
            post_loop(&ctx, &module, &samples);
            let out = ctx.run(Default::default(), |ctx| {
                CentralPanel::default().show(ctx, |ui| {
                    waveform(
                        ui,
                        &cx,
                        Id::NULL,
                        rect,
                        &mut module,
                        &mut state,
                        Color32::RED,
                    );
                });
            });
            // The markers are the opaque rects in a slice's colour (the bands are see-through).
            lines = (out.shapes.into_iter())
                .filter_map(|s| match s.shape {
                    Shape::Rect(r) => (0..slices.len())
                        .find(|&k| r.fill == slice_color(k))
                        .map(|k| (k, r.rect)),
                    _ => None,
                })
                .collect();
        }
        // 400 columns of a device pixel from x = 10.
        let per_column = sample.frames() as f64 / 400.0;
        // Slice 0 is the selected one: its line is three times as wide.
        let want: Vec<(usize, Rect)> = (slices.iter().enumerate())
            .map(|(k, &f)| (k, (f as f64 / per_column).floor() as f32))
            .map(|(k, column)| {
                let t = if k == 0 { 3.0 * m.t() } else { m.t() };
                (
                    k,
                    Rect::from_x_y_ranges(10.0 + column..=10.0 + column + t, rect.y_range()),
                )
            })
            .collect();
        assert!(want.len() > 1);
        assert_eq!(lines, want);
    }

    /// The rebuilt Slicer's editing in the waveform: a tap selects the slice, a double tap adds a marker (taking the
    /// detector's slices over first), SPLIT makes the grid, JOIN removes a marker, the per-slice knobs write the selected
    /// slice's settings and show them again when it is selected, and DETECT hands the slices back to the detector.
    #[test]
    fn the_waveform_selects_splits_and_edits_slices() {
        use crate::metrics::{DEFAULT_UI_SCALE, Metrics};
        use eframe::egui::{CentralPanel, Event, Modifiers, PointerButton, RawInput, pos2, vec2};
        let mut song = crate::song::Song::default();
        song.add_channel(crate::song::ChannelKind::Synth(
            crate::song::SynthKind::Slicer,
        ));
        let module = &mut song.channels.last_mut().unwrap().rack.modules[0];
        let path = ContentPath::Shorthand {
            root: ContentRoot::App,
            relative: "Built-in/Loops/Relay Roll 140.wav".into(),
        };
        crate::project_files::load_pick(module, Path::new("a.wav"), &[], Some(path.clone()))
            .unwrap();
        let mut module = module.clone();
        let mut samples = SampleCache::default();
        samples.load(&song, &|_| None);
        let sample = samples.get(&SampleKey::of_path(&path)).unwrap();
        let frames = sample.frames();
        let detected = module_slices(&module, &sample).to_vec();
        assert!(detected.len() > 3);
        let (theme, m) = (
            crate::theme::theme_by_id(0),
            Metrics::from_pixels_per_point(1.0, DEFAULT_UI_SCALE),
        );
        let cx = UiCtx {
            theme: &theme,
            m: &m,
        };
        let rect = Rect::from_min_size(pos2(10.0, 20.0), vec2(400.0, 100.0));
        let ctx = Context::default();
        let mut state = PanelState::new(&panel().unwrap());
        let mut time = 0.0;
        let mut pass = |module: &mut ModuleInstance, state: &mut PanelState, events: Vec<Event>| {
            time += 0.05;
            post_loop(&ctx, module, &samples);
            let input = RawInput {
                time: Some(time),
                events,
                ..Default::default()
            };
            let _ = ctx.run(input, |ctx| {
                CentralPanel::default().show(ctx, |ui| {
                    waveform(ui, &cx, Id::NULL, rect, module, state, Color32::RED);
                });
            });
        };
        let button = |at, pressed| Event::PointerButton {
            pos: at,
            button: PointerButton::Primary,
            pressed,
            modifiers: Modifiers::NONE,
        };
        let click = |at| [Event::PointerMoved(at), button(at, true)];
        let x_of = |frame: usize| 10.0 + frame as f32 / frames as f32 * 400.0;
        // The middle of slice 2.
        let middle = pos2(x_of((detected[2] + detected[3]) / 2), 70.0);
        let selected = |state: &PanelState| state.settings.get(&SEL).map(|&v| v as usize);

        // Draw once so the first pass has a loop; a tap selects the slice under the finger.
        pass(&mut module, &mut state, vec![]);
        pass(&mut module, &mut state, click(middle).to_vec());
        pass(&mut module, &mut state, vec![button(middle, false)]);
        assert_eq!(selected(&state), Some(2));
        assert!(!module_data(&module).manual, "a tap edits nothing");

        // A double tap adds a marker there and selects the new slice 3.
        pass(&mut module, &mut state, click(middle).to_vec());
        pass(&mut module, &mut state, vec![button(middle, false)]);
        let data = module_data(&module);
        assert!(data.manual);
        assert_eq!(data.markers.len(), detected.len() + 1);
        assert_eq!(selected(&state), Some(3));

        // A per-slice knob moved by the user writes the selected slice's settings; selecting another slice shows its own.
        state.settings.insert(GAIN, 0.25);
        pass(&mut module, &mut state, vec![]);
        pass(&mut module, &mut state, vec![]);
        assert_eq!(module_data(&module).settings_of(3).gain, 0.5);
        let first = pos2(x_of(detected[0]) + 3.0, 70.0);
        pass(&mut module, &mut state, click(first).to_vec());
        pass(&mut module, &mut state, vec![button(first, false)]);
        pass(&mut module, &mut state, vec![]);
        assert_eq!(selected(&state), Some(0));
        assert_eq!(state.settings[&GAIN], 0.5, "slice 0 has unity gain");

        // JOIN removes the selected slice's marker (slice 0's: the first marker goes, the next slice becomes the first).
        state.settings.insert(JOIN, 1.0);
        pass(&mut module, &mut state, vec![]);
        state.settings.insert(JOIN, 0.0);
        assert_eq!(module_data(&module).markers.len(), detected.len());

        // SPLIT with GRID 8 makes eight equal slices; DETECT gives the slices back to the detector.
        state.settings.insert(GRID, 2.0);
        state.settings.insert(SPLIT, 1.0);
        pass(&mut module, &mut state, vec![]);
        state.settings.insert(SPLIT, 0.0);
        pass(&mut module, &mut state, vec![]);
        assert_eq!(module_slices(&module, &sample).len(), 8);
        state.settings.insert(DETECT, 1.0);
        pass(&mut module, &mut state, vec![]);
        assert_eq!(module_slices(&module, &sample).to_vec(), detected);
        // The slice controls are drawn in the selected slice's colour.
        assert!(!state.tints.is_empty());
    }

    /// The End knob counts back from its top (nothing cut), and the knob texts are percents and dB.
    #[test]
    fn the_end_knob_counts_back_from_its_top() {
        use honeydew_audio::slicer::SliceSettings;
        let mut slice = SliceSettings::default();
        let data = SliceData::default();
        let shown = |k| {
            controls_of(&data, 0, 0.0)
                .into_iter()
                .find(|c| c.0 == k)
                .unwrap()
                .1
        };
        assert_eq!(shown(TRIM_END), 1.0, "a new slice is not cut at the end");
        assert_eq!(
            shown(TRIM_START),
            0.0,
            "the Start knob is the marker's place, given to controls_of"
        );
        apply(&mut slice, TRIM_END, 0.5);
        assert!((slice.trim_end - 0.45).abs() < 1e-6);
        apply(&mut slice, TRIM_END, 1.0);
        assert_eq!(slice.trim_end, 0.0);
        assert_eq!(percent_text(0.5), "50%");
        assert_eq!(gain_text(0.5), "+0.0 dB");
        assert_eq!(gain_text(0.0), "-inf dB");
        assert_eq!(gain_text(1.0), "+6.0 dB");
    }

    /// The edges the window shades and the fade ramps it draws are the ones the engine plays; the view can go down to a
    /// few frames.
    #[test]
    fn slice_edges_and_the_deepest_zoom() {
        use honeydew_audio::slicer::SliceSettings;
        let set = SliceSettings {
            trim_start: 0.1,
            trim_end: 0.2,
            fade_in: 1.0,
            fade_out: 0.5,
            ..Default::default()
        };
        assert_eq!(slice_edges(0, 1000, &set), (100, 800, 350.0, 175.0));
        assert_eq!(
            slice_edges(500, 1500, &SliceSettings::default()),
            (500, 1500, 0.0, 0.0)
        );
        // Cut to nothing, it still plays a frame.
        let all = SliceSettings {
            trim_start: 0.9,
            trim_end: 0.9,
            ..Default::default()
        };
        let (lo, hi, ..) = slice_edges(0, 1000, &all);
        assert!(hi > lo);
        assert_eq!(min_view(64_000), 64.0 / 64_000.0);
        assert_eq!(min_view(10), 1.0);
        assert_eq!(lerp_sample(&[0.0, 1.0], 0.25), 0.25);
    }

    /// Pitch is whole semitones and Fine the cents between them, kept together as one pitch; Pan runs -1 … 1 over the knob.
    #[test]
    fn pitch_fine_and_pan_knobs_map_to_the_slice_settings() {
        use honeydew_audio::slicer::SliceSettings;
        let mut s = SliceSettings::default();
        apply(&mut s, S_PITCH, 0.75); // +12 semitones
        assert_eq!(s.pitch, 12.0);
        apply(&mut s, S_FINE, 0.75); // +25 cents
        assert!((s.pitch - 12.25).abs() < 1e-6, "{}", s.pitch);
        apply(&mut s, S_PITCH, 0.5); // back to 0 semitones, the cents stay
        assert!((s.pitch - 0.25).abs() < 1e-6, "{}", s.pitch);
        apply(&mut s, S_PAN, 0.0);
        assert_eq!(s.pan, -1.0);
        apply(&mut s, S_PAN, 1.0);
        assert_eq!(s.pan, 1.0);
        let data = SliceData {
            settings: vec![s],
            ..Default::default()
        };
        let shown = |k| {
            controls_of(&data, 0, 0.0)
                .into_iter()
                .find(|c| c.0 == k)
                .unwrap()
                .1
        };
        assert!((shown(S_PITCH) - 0.5).abs() < 1e-6 && (shown(S_FINE) - 0.75).abs() < 1e-6);
        assert_eq!(shown(S_PAN), 1.0);
        assert_eq!(
            (
                pitch_text(0.75),
                fine_text(0.75),
                pan_text(0.0),
                pan_text(0.5),
                pan_text(0.9)
            ),
            (
                "+12 st".into(),
                "+25 ct".into(),
                "L100".into(),
                "C".into(),
                "R80".into()
            )
        );
    }

    /// ZERO finds the zero crossing nearest to the frame, within reach, and leaves the frame alone without one.
    #[test]
    fn markers_snap_to_the_nearest_zero_crossing() {
        let x = [0.5, 0.3, 0.1, -0.2, -0.4, -0.1, 0.2, 0.6, 0.9];
        // Between index 2 (0.1) and 3 (-0.2): the nearer to zero is 2.
        assert_eq!(nearest_zero_crossing(&x, 3, 4), 2);
        assert_eq!(nearest_zero_crossing(&x, 2, 4), 2);
        // From the right side: the next crossing is between 5 (-0.1) and 6 (0.2): 5.
        assert_eq!(nearest_zero_crossing(&x, 7, 4), 5);
        // Out of reach, and no crossing at all: the frame stays.
        assert_eq!(nearest_zero_crossing(&x, 8, 1), 8);
        assert_eq!(nearest_zero_crossing(&[0.5, 0.6, 0.7], 1, 9), 1);
        assert_eq!(nearest_zero_crossing(&[], 5, 9), 0);
        // An exact zero counts.
        assert_eq!(nearest_zero_crossing(&[0.3, 0.0, 0.3], 2, 3), 1);
    }

    /// The note-value split: a loop of 4 beats cut in quarters, eighths and sixteenths.
    #[test]
    fn note_values_cut_the_loop_to_the_tempo() {
        // Two seconds at 120 BPM is 4 beats.
        assert_eq!(note_parts(88_200, 44_100, 120.0, 1.0), 4);
        assert_eq!(note_parts(88_200, 44_100, 120.0, 0.5), 8);
        assert_eq!(note_parts(88_200, 44_100, 120.0, 0.25), 16);
        assert_eq!(note_parts(88_200, 44_100, 120.0, 0.125), 32);
        // A very long loop is held at the most slices; a very short one has at least one.
        assert_eq!(note_parts(44_100 * 600, 44_100, 120.0, 0.125), 128);
        assert_eq!(note_parts(10, 44_100, 120.0, 1.0), 1);
        assert_eq!(GRID_ITEMS.len(), GRID_PARTS.len() + NOTE_BEATS.len());
    }

    /// NORM scales a slice to full level, never past +6 dB, and leaves silence alone.
    #[test]
    fn normalize_scales_a_slice_to_full_level() {
        let sample = SampleData {
            sample_rate: 44_100,
            left: vec![0.0, 0.25, -0.5, 0.1, 0.0, 0.0].into(),
            right: Some(vec![0.0, 0.0, 0.0, 0.8, 0.0, 0.0].into()),
            meta: Default::default(),
        };
        assert_eq!(
            normalize_gain(&sample, 0, 3),
            Some(2.0),
            "peak 0.5: x2 (+6 dB)"
        );
        assert_eq!(
            normalize_gain(&sample, 0, 4),
            Some(1.25),
            "the right channel's 0.8"
        );
        assert_eq!(normalize_gain(&sample, 4, 6), None, "silence");
        assert_eq!(normalize_gain(&sample, 5, 99), None);
        let quiet = SampleData {
            left: vec![0.01; 10].into(),
            right: None,
            ..sample
        };
        assert_eq!(normalize_gain(&quiet, 0, 10), Some(2.0), "held at +6 dB");
    }

    /// The waveform shows each slice as it plays: its height follows the slice's gain (so NORM is seen), and a reversed slice
    /// is mirrored.
    #[test]
    fn the_waveform_shows_each_slices_gain_and_reverse() {
        use crate::metrics::{DEFAULT_UI_SCALE, Metrics};
        use eframe::egui::{CentralPanel, RawInput, pos2, vec2};
        let mut song = crate::song::Song::default();
        song.add_channel(crate::song::ChannelKind::Synth(
            crate::song::SynthKind::Slicer,
        ));
        let module = &mut song.channels.last_mut().unwrap().rack.modules[0];
        let path = ContentPath::Shorthand {
            root: ContentRoot::App,
            relative: "Built-in/Loops/Relay Roll 140.wav".into(),
        };
        crate::project_files::load_pick(module, Path::new("a.wav"), &[], Some(path.clone()))
            .unwrap();
        let module = module.clone();
        let mut samples = SampleCache::default();
        samples.load(&song, &|_| None);
        let sample = samples.get(&SampleKey::of_path(&path)).unwrap();
        let starts = module_slices(&module, &sample);
        let (theme, m) = (
            crate::theme::theme_by_id(0),
            Metrics::from_pixels_per_point(1.0, DEFAULT_UI_SCALE),
        );
        let cx = UiCtx {
            theme: &theme,
            m: &m,
        };
        let rect = Rect::from_min_size(pos2(10.0, 20.0), vec2(400.0, 100.0));
        // The quads of the waveform's columns of slice 0, as (x, height), drawn with `settings` on it.
        let draw = |settings: honeydew_audio::slicer::SliceSettings| {
            let mut module = module.clone();
            let data = SliceData {
                manual: false,
                markers: vec![],
                settings: vec![settings],
                fx: Vec::new(),
            };
            store(&mut module, &data);
            let ctx = Context::default();
            let mut state = PanelState::new(&panel().unwrap());
            let mut quads = Vec::new();
            for _ in 0..2 {
                post_loop(&ctx, &module, &samples);
                let out = ctx.run(RawInput::default(), |ctx| {
                    CentralPanel::default().show(ctx, |ui| {
                        waveform(
                            ui,
                            &cx,
                            Id::NULL,
                            rect,
                            &mut module,
                            &mut state,
                            Color32::RED,
                        );
                    });
                });
                quads = crate::ui::audio_editor::mesh_quads(out.shapes.iter().map(|s| &s.shape));
            }
            let end = 10.0 + starts[1] as f32 / sample.frames() as f32 * 400.0;
            let mut columns: Vec<(f32, f32)> = (quads.iter())
                .filter(|(r, c)| *c == Color32::RED && r.right() < end - 1.0 && r.left() > 12.0)
                .map(|(r, _)| (r.left(), r.height()))
                .collect();
            columns.sort_by(|a, b| a.0.total_cmp(&b.0));
            columns
        };
        let plain = draw(Default::default());
        assert!(plain.len() > 10, "{}", plain.len());
        // Half the gain: the columns are half as tall (to the pixel).
        let quiet = draw(honeydew_audio::slicer::SliceSettings {
            gain: 0.5,
            ..Default::default()
        });
        assert_eq!(quiet.len(), plain.len());
        let (tall, short): (f32, f32) = (
            plain.iter().map(|c| c.1).sum(),
            quiet.iter().map(|c| c.1).sum(),
        );
        assert!(short < tall * 0.7, "{short} vs {tall}");
        // Reversed: the same columns the other way round.
        let back = draw(honeydew_audio::slicer::SliceSettings {
            reverse: true,
            ..Default::default()
        });
        assert_eq!(back.len(), plain.len());
        let heights = |c: &[(f32, f32)]| c.iter().map(|c| c.1).collect::<Vec<_>>();
        let (same, got) = (heights(&plain), heights(&back));
        let mut mirrored = same.clone();
        mirrored.reverse();
        // The columns need not match to the pixel (the slice's edges fall between columns), but the mirrored shape is
        // far nearer to what is drawn than the unmirrored one.
        let distance =
            |a: &[f32], b: &[f32]| a.iter().zip(b).map(|(a, b)| (a - b).abs()).sum::<f32>();
        let (mirror, straight) = (distance(&mirrored, &got), distance(&same, &got));
        assert!(
            mirror * 1.5 < straight,
            "mirrored {mirror} vs straight {straight}"
        );
    }

    /// While zoomed in the window has a scroll bar along its bottom edge: dragging its thumb scrolls the view, tapping the
    /// track puts the view there; zoomed out there is no bar and the view stays whole.
    #[test]
    fn the_scroll_bar_scrolls_a_zoomed_view() {
        use crate::metrics::{DEFAULT_UI_SCALE, Metrics};
        use eframe::egui::{CentralPanel, Event, Modifiers, PointerButton, RawInput, pos2, vec2};
        let mut song = crate::song::Song::default();
        song.add_channel(crate::song::ChannelKind::Synth(
            crate::song::SynthKind::Slicer,
        ));
        let module = &mut song.channels.last_mut().unwrap().rack.modules[0];
        let path = ContentPath::Shorthand {
            root: ContentRoot::App,
            relative: "Built-in/Loops/Relay Roll 140.wav".into(),
        };
        crate::project_files::load_pick(module, Path::new("a.wav"), &[], Some(path.clone()))
            .unwrap();
        let mut module = module.clone();
        let mut samples = SampleCache::default();
        samples.load(&song, &|_| None);
        let (theme, m) = (
            crate::theme::theme_by_id(0),
            Metrics::from_pixels_per_point(1.0, DEFAULT_UI_SCALE),
        );
        let cx = UiCtx {
            theme: &theme,
            m: &m,
        };
        let rect = Rect::from_min_size(pos2(10.0, 20.0), vec2(400.0, 100.0));
        let ctx = Context::default();
        let mut state = PanelState::new(&panel().unwrap());
        let mut time = 0.0;
        let mut pass = |module: &mut ModuleInstance, state: &mut PanelState, events: Vec<Event>| {
            time += 0.05;
            post_loop(&ctx, module, &samples);
            let input = RawInput {
                time: Some(time),
                events,
                ..Default::default()
            };
            let _ = ctx.run(input, |ctx| {
                CentralPanel::default().show(ctx, |ui| {
                    waveform(ui, &cx, Id::NULL, rect, module, state, Color32::RED);
                });
            });
        };
        let button = |at, pressed| Event::PointerButton {
            pos: at,
            button: PointerButton::Primary,
            pressed,
            modifiers: Modifiers::NONE,
        };
        let bar = scroll_bar(rect, &m);
        // Zoomed out: a press on the bottom edge scrolls nothing.
        pass(&mut module, &mut state, vec![]);
        let at = pos2(bar.left() + 20.0, bar.center().y);
        pass(
            &mut module,
            &mut state,
            vec![Event::PointerMoved(at), button(at, true)],
        );
        pass(
            &mut module,
            &mut state,
            vec![Event::PointerMoved(at + vec2(60.0, 0.0))],
        );
        pass(
            &mut module,
            &mut state,
            vec![button(at + vec2(60.0, 0.0), false)],
        );
        assert_eq!(state.settings.get(&VIEW_START).copied().unwrap_or(0.0), 0.0);
        // Zoomed to a quarter: the thumb is the first quarter of the track; dragging it a quarter of the track along
        // moves the view by a quarter.
        state.settings.insert(VIEW_SPAN, 0.25);
        state.settings.insert(VIEW_START, 0.0);
        pass(&mut module, &mut state, vec![]);
        let thumb = pos2(bar.left() + 0.125 * bar.width(), bar.center().y);
        let quarter = 0.25 * bar.width();
        pass(
            &mut module,
            &mut state,
            vec![Event::PointerMoved(thumb), button(thumb, true)],
        );
        pass(
            &mut module,
            &mut state,
            vec![Event::PointerMoved(thumb + vec2(quarter * 0.5, 0.0))],
        );
        pass(
            &mut module,
            &mut state,
            vec![Event::PointerMoved(thumb + vec2(quarter, 0.0))],
        );
        pass(
            &mut module,
            &mut state,
            vec![button(thumb + vec2(quarter, 0.0), false)],
        );
        let start = state.settings[&VIEW_START];
        assert!((start - 0.25).abs() < 0.03, "{start}");
        assert_eq!(state.settings[&VIEW_SPAN], 0.25);
        // A tap on the track far from the thumb puts the view's middle there.
        let far = pos2(bar.left() + 0.9 * bar.width(), bar.center().y);
        pass(
            &mut module,
            &mut state,
            vec![Event::PointerMoved(far), button(far, true)],
        );
        pass(&mut module, &mut state, vec![button(far, false)]);
        let start = state.settings[&VIEW_START];
        assert!(
            (start - 0.75).abs() < 0.03,
            "the view ends at the track's end: {start}"
        );
    }

    /// The Start knob moves the slice's start marker between its neighbours (no shaded part), FOCUS fits the selected slice
    /// and follows the selection, off it is the whole sample again, and a new loop starts from the whole sample.
    #[test]
    fn the_start_knob_moves_the_marker_and_focus_fits_the_slice() {
        use crate::metrics::{DEFAULT_UI_SCALE, Metrics};
        use eframe::egui::{CentralPanel, Event, Modifiers, PointerButton, RawInput, pos2, vec2};
        let mut song = crate::song::Song::default();
        song.add_channel(crate::song::ChannelKind::Synth(
            crate::song::SynthKind::Slicer,
        ));
        let module = &mut song.channels.last_mut().unwrap().rack.modules[0];
        let path = |name: &str| ContentPath::Shorthand {
            root: ContentRoot::App,
            relative: format!("Built-in/Loops/{name}.wav"),
        };
        crate::project_files::load_pick(
            module,
            Path::new("a.wav"),
            &[],
            Some(path("Relay Roll 140")),
        )
        .unwrap();
        let mut module = module.clone();
        let mut samples = SampleCache::default();
        samples.load(&song, &|_| None);
        let sample = samples
            .get(&SampleKey::of_path(&path("Relay Roll 140")))
            .unwrap();
        let frames = sample.frames();
        let detected = module_slices(&module, &sample).to_vec();
        let (theme, m) = (
            crate::theme::theme_by_id(0),
            Metrics::from_pixels_per_point(1.0, DEFAULT_UI_SCALE),
        );
        let cx = UiCtx {
            theme: &theme,
            m: &m,
        };
        let rect = Rect::from_min_size(pos2(10.0, 20.0), vec2(400.0, 100.0));
        let ctx = Context::default();
        let mut state = PanelState::new(&panel().unwrap());
        let mut time = 0.0;
        let mut pass = |module: &mut ModuleInstance,
                        state: &mut PanelState,
                        samples: &SampleCache,
                        events: Vec<Event>| {
            time += 0.05;
            post_loop(&ctx, module, samples);
            let input = RawInput {
                time: Some(time),
                events,
                ..Default::default()
            };
            let _ = ctx.run(input, |ctx| {
                CentralPanel::default().show(ctx, |ui| {
                    waveform(ui, &cx, Id::NULL, rect, module, state, Color32::RED);
                });
            });
        };
        let button = |at, pressed| Event::PointerButton {
            pos: at,
            button: PointerButton::Primary,
            pressed,
            modifiers: Modifiers::NONE,
        };
        let x_of = |frame: usize| 10.0 + frame as f32 / frames as f32 * 400.0;
        // Select slice 2, then turn Start to the middle of its room between slice 1's start and slice 3's.
        pass(&mut module, &mut state, &samples, vec![]);
        let middle = pos2(x_of((detected[2] + detected[3]) / 2), 70.0);
        pass(
            &mut module,
            &mut state,
            &samples,
            vec![Event::PointerMoved(middle), button(middle, true)],
        );
        pass(
            &mut module,
            &mut state,
            &samples,
            vec![button(middle, false)],
        );
        assert_eq!(state.settings[&SEL], 2.0);
        let (low, next) = (detected[1] as f64, detected[3] as f64);
        let shown = (detected[2] as f64 - low) / (next - low);
        assert!(
            (f64::from(state.settings[&TRIM_START]) - shown).abs() < 1e-3,
            "the knob shows where the marker is"
        );
        state.settings.insert(TRIM_START, 0.5);
        pass(&mut module, &mut state, &samples, vec![]);
        pass(&mut module, &mut state, &samples, vec![]);
        let data = module_data(&module);
        assert!(data.manual);
        let moved = f64::from(data.markers[2]);
        assert!((moved - (low + 0.5 * (next - low))).abs() <= 1.0, "{moved}");
        assert_eq!(data.settings_of(2).trim_start, 0.0, "no shaded part");
        assert_eq!(data.markers[1], detected[1] as u32, "the neighbours stay");

        // FOCUS fits the selected slice, follows another selection, and off it is the whole sample again.
        state.settings.insert(FOCUS, 1.0);
        pass(&mut module, &mut state, &samples, vec![]);
        pass(&mut module, &mut state, &samples, vec![]);
        let starts = data.markers.clone();
        let (want_start, want_span) = focus_view(&starts, 2, frames);
        let (got_start, got_span) = (
            f64::from(state.settings[&VIEW_START]),
            f64::from(state.settings[&VIEW_SPAN]),
        );
        assert!(
            got_span < 0.5
                && (got_span - want_span).abs() < 1e-4
                && (got_start - want_start).abs() < 1e-4,
            "{got_start} {got_span}"
        );
        // Another slice is tapped in the zoomed view: the focus follows it.
        let first = pos2(10.0 + 200.0, 70.0);
        pass(
            &mut module,
            &mut state,
            &samples,
            vec![Event::PointerMoved(first), button(first, true)],
        );
        pass(
            &mut module,
            &mut state,
            &samples,
            vec![button(first, false)],
        );
        pass(&mut module, &mut state, &samples, vec![]);
        let tapped = state.settings[&SEL] as usize;
        let (_, span_now) = focus_view(&starts, tapped, frames);
        assert!((f64::from(state.settings[&VIEW_SPAN]) - span_now).abs() < 1e-4);
        state.settings.insert(FOCUS, 0.0);
        pass(&mut module, &mut state, &samples, vec![]);
        pass(&mut module, &mut state, &samples, vec![]);
        assert_eq!(
            (state.settings[&VIEW_START], state.settings[&VIEW_SPAN]),
            (0.0, 1.0)
        );

        // A new loop: zoomed and focused before, the whole sample, the first slice and no focus after.
        state.settings.insert(FOCUS, 1.0);
        pass(&mut module, &mut state, &samples, vec![]);
        assert!(state.settings[&VIEW_SPAN] < 1.0);
        crate::project_files::load_pick(
            &mut module,
            Path::new("b.wav"),
            &[],
            Some(path("Dust Break 84")),
        )
        .unwrap();
        let mut with_other = SampleCache::default();
        let mut song2 = song.clone();
        song2.channels.last_mut().unwrap().rack.modules[0] = module.clone();
        with_other.load(&song2, &|_| None);
        pass(&mut module, &mut state, &with_other, vec![]);
        pass(&mut module, &mut state, &with_other, vec![]);
        assert_eq!(
            (
                state.settings[&VIEW_START],
                state.settings[&VIEW_SPAN],
                state.settings[&SEL],
                state.settings[&FOCUS]
            ),
            (0.0, 1.0, 0.0, 0.0)
        );
    }

    #[test]
    fn a_posted_loop_is_summarized_once_and_held_weakly() {
        let mut song = crate::song::Song::default();
        song.add_channel(crate::song::ChannelKind::Synth(
            crate::song::SynthKind::Slicer,
        ));
        let module = &mut song.channels.last_mut().unwrap().rack.modules[0];
        let path = ContentPath::Shorthand {
            root: ContentRoot::App,
            relative: "Built-in/Loops/Relay Roll 140.wav".into(),
        };
        crate::project_files::load_pick(module, Path::new("a.wav"), &[], Some(path.clone()))
            .unwrap();
        let module = module.clone();
        let mut samples = SampleCache::default();
        samples.load(&song, &|_| None);
        let ctx = Context::default();
        let posted_in = |ctx: &Context| ctx.data(|d| d.get_temp::<Posted>(loop_id(&path))).unwrap();
        let posted = || posted_in(&ctx);
        post_loop(&ctx, &module, &samples);
        let first = posted();
        assert_eq!(first.summary.len(), 1, "mono");
        post_loop(&ctx, &module, &samples);
        assert!(Arc::ptr_eq(&first.summary, &posted().summary));
        // The cache drops it (a rewritten file, a new song's cache): the waveform lets it go.
        samples.forget(&SampleKey::of_path(&path));
        assert!(first.data.upgrade().is_none());
        // A missing loop posts nothing new: the old entry draws nothing.
        post_loop(&ctx, &module, &samples);
        assert!(Arc::ptr_eq(&first.summary, &posted().summary));
        // Nor does a loop that was never there.
        let ctx = Context::default();
        post_loop(&ctx, &module, &samples);
        assert!(posted_in(&ctx).summary.is_empty());
        post_loop(&ctx, &module, &samples);
        assert!(posted_in(&ctx).data.upgrade().is_none());
    }
}
