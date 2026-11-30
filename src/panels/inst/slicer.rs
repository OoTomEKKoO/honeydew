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
use honeydew_audio::slicer::{MAX_SLICE_GAIN, SliceMode};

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
/// The card height in U once a loop is loaded: the waveform over four rows of controls; and with `EXPAND` on, the
/// waveform four times as tall.
pub const LOADED_HEIGHT: f32 = 17.0;
pub const EXPANDED_HEIGHT: f32 = 24.0;

/// Whether `module` has a loop (its `CSTM` `PATH` names one).
pub fn has_loop(module: &ModuleInstance) -> bool {
    loop_path(module).is_some()
}

/// Whether `state` has the card expanded.
pub fn expanded(state: &PanelState) -> bool {
    state.settings.get(&EXPANDED).is_some_and(|&v| v >= 0.5)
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
const VIEW_START: u32 = 4010;
const VIEW_SPAN: u32 = 4011;
/// `EXPAND`: the card grows, and its waveform with it (screen only).
const EXPANDED: u32 = 4020;
/// `GRID`: the parts of the grid split (an item index, see [`GRID_PARTS`]); `SPLIT` applies it.
const GRID: u32 = 4030;
const SPLIT: u32 = 4031;
/// `JOIN`: removes the selected slice's start marker. `DETECT`: back to the detector's slices.
const JOIN: u32 = 4032;
const DETECT: u32 = 4033;
/// `RESET`: the selected slice's settings back to the defaults.
const RESET: u32 = 4034;
/// The selected slice's controls: Gain, Fade in, Fade out, Attack, Decay, Start trim, End trim, Mode, Reverse.
const GAIN: u32 = 4100;
const FADE_IN: u32 = 4101;
const FADE_OUT: u32 = 4102;
const S_ATTACK: u32 = 4103;
const S_DECAY: u32 = 4104;
const TRIM_START: u32 = 4105;
const TRIM_END: u32 = 4106;
const MODE: u32 = 4107;
const REVERSE: u32 = 4108;
/// Every key that belongs to the slice data (the engine rebuilds when one is edited, see [`is_slice_key`]).
const SLICE_KEYS: [u32; 9] = [
    GAIN, FADE_IN, FADE_OUT, S_ATTACK, S_DECAY, TRIM_START, TRIM_END, MODE, REVERSE,
];
/// The grid's parts by `GRID` item.
const GRID_PARTS: [usize; 6] = [2, 4, 8, 16, 32, 64];
const GRID_ITEMS: &[&str] = &["2", "4", "8", "16", "32", "64"];
const MODE_ITEMS: &[&str] = &["Global", "One-shot", "Gate", "Loop"];
/// The most a trim knob reaches, as a fraction of the slice.
const TRIM_MAX: f32 = 0.9;
/// The marker handle's reach, in U, either side of its line.
const GRAB_U: f32 = 1.0;

/// Whether `key` is one of the per-slice controls: their edits rebuild the engine (which reads the settings at build)
/// without a re-detect.
pub fn is_slice_key(key: u32) -> bool {
    SLICE_KEYS.contains(&key)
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

/// Whether `AUTO` went down this pass (`edited` as [`asks_for_loop`]'s): the wiring rewrites the current clip with
/// The slices once, whatever the `SENS` AUTO flag says .
pub fn auto_pressed(state: &PanelState, edited: &[u32]) -> bool {
    pressed(state, edited, AUTO)
}

/// Whether the momentary button `n` went down this pass.
fn pressed(state: &PanelState, edited: &[u32], n: u32) -> bool {
    edited.contains(&n) && state.settings.get(&n).is_some_and(|&v| v >= 0.5)
}

/// Where the rack posts a loop for the waveforms that draw it.
fn loop_id(path: &ContentPath) -> Id {
    Id::new(("slicer loop", path))
}

/// A posted loop: its frames, kept weakly so a loop the cache drops is freed, and its summary ([`Waveform`]).
#[derive(Clone)]
struct Posted {
    data: Weak<SampleData>,
    summary: Arc<[Vec<(f32, f32)>]>,
}

/// Hands the waveform of the Slicer `module` (another module is skipped) the loop its `PATH` names, as `samples` holds
/// it: the rack calls it each frame before drawing the card. The summary is made when the loop is new.
pub fn post_loop(ctx: &Context, module: &ModuleInstance, samples: &SampleCache) {
    let Some(path) = loop_path(module) else {
        return;
    };
    let sample = samples.get(&SampleKey::of_path(&path));
    let id = loop_id(&path);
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
    painter.rect_filled(rect, 0.0, cx.theme.colors.control_fill.to_color32());
    let posted = loop_path(module).and_then(|p| ui.data(|d| d.get_temp::<Posted>(loop_id(&p))));
    let Some((sample, posted)) = posted.and_then(|p| Some((p.data.upgrade()?, p))) else {
        return Vec::new();
    };
    let frames = sample.frames();
    let starts: Vec<u32> = shown_slices(ui, id, module, &sample)
        .iter()
        .map(|&s| s as u32)
        .collect();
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
        for (key, shown) in controls_of(&data, selected, module) {
            let now = state.settings.get(&key).copied().unwrap_or(shown);
            if (now - shown).abs() > 1e-4
                && let Some(slice) = data.settings_mut(selected)
            {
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
    if press(SPLIT) {
        let parts = state.settings.get(&GRID).map_or(1, |&v| v as usize);
        data.set_grid(frames, GRID_PARTS[parts.min(GRID_PARTS.len() - 1)]);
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
        }
        if response.double_clicked() {
            data.take_over(&shown_slices(ui, id, module, &sample));
            if let Some(k) = data.add_marker(frame, frames as u32) {
                state.settings.insert(SEL, k as f32);
                edited = true;
            }
        }
    }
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
    for (key, shown) in controls_of(&data, selected, module) {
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
    let mut curves = Vec::new();
    for ((samples, summary), row) in channels.zip(wave_rows(rect, sample.right.is_some())) {
        if per_column < 1.0 {
            // Zoomed in past a frame a column: the waveform is a curve through the samples (interpolated between them),
            // not blocks of one sample.
            let at = |i: usize| (first + i as f64 * per_column).clamp(0.0, (frames - 1) as f64);
            let line = (0..=width).map(|i| {
                let v = lerp_sample(samples, at(i));
                pos2(x0 + i as f32 * px, row.0 - v * row.1)
            });
            curves.push(Shape::line(
                line.collect(),
                Stroke::new(1.5 * cx.m.t(), ink),
            ));
            continue;
        }
        for (i, peak) in peaks(samples, summary, per_column, first, width)
            .into_iter()
            .enumerate()
        {
            add_column(&mut mesh, x0 + i as f32 * px, peak, row, px, ink);
        }
    }
    clip.add(mesh);
    clip.extend(curves);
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
    // The selected slice's trims (shaded), fades (ramps) and the controls take its colour.
    let colour = slice_color(selected);
    if let Some(&start) = starts.get(selected) {
        let end = starts.get(selected + 1).map_or(frames as u32, |&e| e);
        let set = data.settings_of(selected);
        let (lo, hi, fade_in, fade_out) = slice_edges(start, end, &set);
        let shade = cx.theme.colors.background.to_color32().gamma_multiply(0.6);
        for (a, b) in [(start, lo), (hi, end)] {
            let band = Rect::from_x_y_ranges(
                x_of(f64::from(a)).max(rect.left())..=x_of(f64::from(b)).min(rect.right()),
                rect.y_range(),
            );
            if band.width() > 0.0 {
                clip.rect_filled(band, 0.0, shade);
            }
        }
        let (top, bottom) = (rect.top() + cx.m.t(), rect.bottom() - cx.m.t());
        let ramp = Stroke::new(2.0 * cx.m.t(), colour);
        if fade_in > 0.0 {
            let (a, b) = (
                x_of(f64::from(lo)),
                x_of(f64::from(lo) + f64::from(fade_in)),
            );
            clip.add(Shape::line(vec![pos2(a, bottom), pos2(b, top)], ramp));
        }
        if fade_out > 0.0 {
            let (a, b) = (
                x_of(f64::from(hi) - f64::from(fade_out)),
                x_of(f64::from(hi)),
            );
            clip.add(Shape::line(vec![pos2(a, top), pos2(b, bottom)], ramp));
        }
    }
    state.tints = vec![(GAIN..=REVERSE, colour), (RESET..=RESET, colour)];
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
    Vec::new()
}

/// The slices to show for `module`: the current ones, and while the detector is still finding them (a Sensitivity knob
/// dragging) the last ones shown, with a repaint asked for until they are in.
fn shown_slices(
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
fn slice_edges(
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

/// The sample `x` at fractional frame `at`, interpolated linearly.
fn lerp_sample(x: &[f32], at: f64) -> f32 {
    let i = (at as usize).min(x.len().saturating_sub(1));
    let (a, b) = (x[i], x.get(i + 1).copied().unwrap_or(x[i]));
    a + (b - a) * (at - i as f64) as f32
}

/// The fewest frames the view shows: zoomed this far a slice is a few samples wide and the waveform is its curve.
const MIN_FRAMES: f64 = 64.0;

/// The smallest visible share of a loop of `frames` ([`MIN_FRAMES`] of them).
fn min_view(frames: usize) -> f64 {
    (MIN_FRAMES / frames.max(1) as f64).clamp(1e-7, 1.0)
}

/// The waveform's view from `state`: the first visible share of the loop and the visible share (all of it when unset).
fn view(state: &PanelState, frames: usize) -> (f64, f64) {
    let get = |key, default| state.settings.get(&key).map_or(default, |&v| f64::from(v));
    let span = get(VIEW_SPAN, 1.0).clamp(min_view(frames), 1.0);
    (get(VIEW_START, 0.0).clamp(0.0, 1.0 - span), span)
}

/// Writes `data` into `module`'s `CSTM` (the blob a loaded loop always has).
fn store(module: &mut ModuleInstance, data: &SliceData) {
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

/// What the per-slice knobs show for slice `k`: `(key, value)` for each. A slice without its own Attack or Decay shows
/// the module's knob.
fn controls_of(data: &SliceData, k: usize, module: &ModuleInstance) -> [(u32, f32); 9] {
    let s = data.settings_of(k);
    let module_param = |i| module.param(i).unwrap_or_default();
    [
        (GAIN, s.gain / MAX_SLICE_GAIN),
        (FADE_IN, s.fade_in),
        (FADE_OUT, s.fade_out),
        (S_ATTACK, s.attack.unwrap_or_else(|| module_param(3))),
        (S_DECAY, s.decay.unwrap_or_else(|| module_param(4))),
        (TRIM_START, s.trim_start / TRIM_MAX),
        // The End knob counts back from its top (nothing cut), against the Start knob.
        (TRIM_END, 1.0 - s.trim_end / TRIM_MAX),
        (MODE, mode_index(s.mode) as f32),
        (REVERSE, f32::from(u8::from(s.reverse))),
    ]
}

fn mode_index(mode: SliceMode) -> usize {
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
        FADE_IN => slice.fade_in = unit,
        FADE_OUT => slice.fade_out = unit,
        S_ATTACK => slice.attack = Some(unit),
        S_DECAY => slice.decay = Some(unit),
        TRIM_START => slice.trim_start = unit * TRIM_MAX,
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
fn percent_text(v: f32) -> String {
    format!("{}%", (v.clamp(0.0, 1.0) * 100.0).round() as i32)
}

/// The Gain knob's text: the slice's gain in dB (the knob's middle is unity).
fn gain_text(v: f32) -> String {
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
    Some(Panel::new(vstack([
        text_toggle(LOAD, "LOAD SAMPLE")
            .momentary()
            .mr(0.5)
            .ml(0.5)
            .show(Show::Not(&LOADED)),
        display(WAVE).mr(0.5).ml(0.5).show(LOADED).draw(waveform),
        hstack([
            // The slice detector's sensitivity: CSTM `SENS`, 0.25 for a new module.
            knob(3100, "Sensitivity")
                .default(0.25)
                .value_fn(sensitivity_text),
            knob(3200, "Pitch").p(1),
            knob(3300, "Attack").p(3),
            knob(3400, "Decay").p(4),
            spinner(3500, "Sustain").p(5),
            text_toggle(3600, "MONO").p(6).mt(0.5),
            text_toggle(AUTO, "AUTO").momentary().mt(0.5),
        ])
        .h(Size::U(2.75)),
        // Slicing: the grid split, markers, and back to the detector.
        hstack([
            spinner(GRID, "Grid").items(GRID_ITEMS).default(1.0),
            text_toggle(SPLIT, "SPLIT").momentary().mt(0.5),
            text_toggle(JOIN, "JOIN").momentary().mt(0.5),
            text_toggle(DETECT, "DETECT").momentary().mt(0.5),
            text_toggle(LOAD_AGAIN, "LOAD").momentary().mt(0.5),
            text_toggle(EXPANDED, "EXPAND").mt(0.5),
        ])
        .h(Size::U(2.75))
        .show(LOADED),
        // The selected slice (its colour is on the waveform).
        hstack([
            knob(GAIN, "Gain").default(0.5).value_fn(gain_text),
            knob(FADE_IN, "Fade in").value_fn(percent_text),
            knob(FADE_OUT, "Fade out").value_fn(percent_text),
            knob(S_ATTACK, "S.Attack").value_fn(percent_text),
            knob(S_DECAY, "S.Decay").value_fn(percent_text),
            knob(TRIM_START, "Start").value_fn(percent_text),
            knob(TRIM_END, "End").default(1.0).value_fn(percent_text),
        ])
        .h(Size::U(2.75))
        .show(LOADED),
        hstack([
            spinner(MODE, "Mode").items(MODE_ITEMS),
            text_toggle(REVERSE, "REVERSE").mt(0.5),
            text_toggle(RESET, "RESET").momentary().mt(0.5),
        ])
        .h(Size::U(2.75))
        .show(LOADED),
    ])))
}

#[cfg(test)]
pub const REFERENCE: Reference = Reference {
    size: [16.96, 6.49],
    settings: &[
        (1000, 0.0),
        (3100, 0.25),
        (3700, 0.0),
        (4020, 0.0),
        (4030, 1.0),
        (4031, 0.0),
        (4032, 0.0),
        (4033, 0.0),
        (4034, 0.0),
        (4040, 0.0),
        (4100, 0.5),
        (4101, 0.0),
        (4102, 0.0),
        (4103, 0.0),
        (4104, 0.0),
        (4105, 0.0),
        (4106, 1.0),
        (4107, 0.0),
        (4108, 0.0),
    ],
    cases: &[
        Case {
            name: "no sample",
            rows: &[
                row(
                    1000,
                    Widget::TextToggle,
                    "LOAD SAMPLE",
                    [0.50, 0.00, 15.96, 3.74],
                )
                .margins(0.0, 0.5, 0.0, 0.5)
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
                row(2000, Widget::Display, "", [0.50, 0.00, 15.96, 3.99])
                    .margins(0.0, 0.5, 0.0, 0.5),
                row(3100, Widget::Knob, "Sensitivity", [0.00, 3.99, 2.42, 2.75]).value("25"),
                row(3200, Widget::Knob, "Pitch", [2.42, 3.99, 2.42, 2.75]).p(1),
                row(3300, Widget::Knob, "Attack", [4.84, 3.99, 2.42, 2.75]).p(3),
                row(3400, Widget::Knob, "Decay", [7.26, 3.99, 2.43, 2.75]).p(4),
                row(3500, Widget::Spinner, "Sustain", [9.69, 3.99, 2.42, 2.75]).p(5),
                row(3600, Widget::TextToggle, "MONO", [12.11, 4.49, 2.42, 2.25])
                    .p(6)
                    .margins(0.5, 0.0, 0.0, 0.0),
                row(3700, Widget::TextToggle, "AUTO", [14.53, 4.49, 2.43, 2.25])
                    .margins(0.5, 0.0, 0.0, 0.0)
                    .momentary(),
                row(4030, Widget::Spinner, "Grid", [0.00, 6.74, 2.82, 2.75])
                    .items("2 · 4 · 8 · 16 · 32 · 64"),
                row(4031, Widget::TextToggle, "SPLIT", [2.82, 7.24, 2.83, 2.25])
                    .margins(0.5, 0.0, 0.0, 0.0)
                    .momentary(),
                row(4032, Widget::TextToggle, "JOIN", [5.65, 7.24, 2.83, 2.25])
                    .margins(0.5, 0.0, 0.0, 0.0)
                    .momentary(),
                row(4033, Widget::TextToggle, "DETECT", [8.48, 7.24, 2.82, 2.25])
                    .margins(0.5, 0.0, 0.0, 0.0)
                    .momentary(),
                row(4040, Widget::TextToggle, "LOAD", [11.30, 7.24, 2.83, 2.25])
                    .margins(0.5, 0.0, 0.0, 0.0)
                    .momentary(),
                row(
                    4020,
                    Widget::TextToggle,
                    "EXPAND",
                    [14.13, 7.24, 2.82, 2.25],
                )
                .margins(0.5, 0.0, 0.0, 0.0),
                row(4100, Widget::Knob, "Gain", [0.00, 9.49, 2.42, 2.75]).value("+0.0 dB"),
                row(4101, Widget::Knob, "Fade in", [2.42, 9.49, 2.42, 2.75]).value("0%"),
                row(4102, Widget::Knob, "Fade out", [4.84, 9.49, 2.42, 2.75]).value("0%"),
                row(4103, Widget::Knob, "S.Attack", [7.26, 9.49, 2.43, 2.75]).value("0%"),
                row(4104, Widget::Knob, "S.Decay", [9.69, 9.49, 2.42, 2.75]).value("0%"),
                row(4105, Widget::Knob, "Start", [12.11, 9.49, 2.42, 2.75]).value("0%"),
                row(4106, Widget::Knob, "End", [14.53, 9.49, 2.43, 2.75]).value("100%"),
                row(4107, Widget::Spinner, "Mode", [0.00, 12.24, 5.65, 2.75])
                    .items("Global · One-shot · Gate · Loop"),
                row(
                    4108,
                    Widget::TextToggle,
                    "REVERSE",
                    [5.65, 12.74, 5.65, 2.25],
                )
                .margins(0.5, 0.0, 0.0, 0.0),
                row(
                    4034,
                    Widget::TextToggle,
                    "RESET",
                    [11.30, 12.74, 5.66, 2.25],
                )
                .margins(0.5, 0.0, 0.0, 0.0)
                .momentary(),
            ],
            height: Some(14.99),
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
        let mut song = crate::song::Song::default();
        song.add_channel(crate::song::ChannelKind::Synth(
            crate::song::SynthKind::Slicer,
        ));
        let module = song.channels.last().unwrap().rack.modules[0].clone();
        let data = SliceData::default();
        let shown = |k| {
            controls_of(&data, 0, &module)
                .into_iter()
                .find(|c| c.0 == k)
                .unwrap()
                .1
        };
        assert_eq!(shown(TRIM_END), 1.0, "a new slice is not cut at the end");
        assert_eq!(shown(TRIM_START), 0.0);
        apply(&mut slice, TRIM_END, 0.5);
        assert!((slice.trim_end - 0.45).abs() < 1e-6);
        apply(&mut slice, TRIM_END, 1.0);
        assert_eq!(slice.trim_end, 0.0);
        apply(&mut slice, TRIM_START, 0.5);
        assert!((slice.trim_start - 0.45).abs() < 1e-6);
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
