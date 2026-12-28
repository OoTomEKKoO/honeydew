//! The Sampler's window: the sound, large, with what plays in it now. START, LOOP and END are flags to take hold of; cut
//! into slices, each slice shows its key, and the chosen one the grips of its fades. A pinch goes closer, a drag moves
//! along, and the strip under it shows the whole sound and the part that is seen. In CYCLES the turns cut out of the sound
//! stand over it, in SPECTRAL its partials. While a knob is turned, the window shows
//! what that knob does instead ([`turned`]).

use std::ops::Range;
use std::sync::Arc;

use eframe::egui::Painter;
use honeydew_audio::sample::SampleData;
use honeydew_audio::sample_edit::peaks;

use super::*;
use crate::audio_engine::slicer::module_data;
use crate::audio_engine::slicer_data::SliceData;
use crate::flm::chunk::ContentPath;
use crate::panels::inst::slicer as old;
use crate::theme::Tint;

/// How near a finger takes hold of a flag, a marker or a grip, in U.
const REACH: f32 = 0.8;
const HEAD_H: f32 = 0.95;
const MAP_H: f32 = 0.75;
const FLAG_H: f32 = 0.6;

/// What the finger has.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Hold {
    /// One of the three flags: its param.
    Flag(usize),
    Marker(usize),
    FadeIn,
    FadeOut,
    /// The sound itself: it moves along.
    Sound,
}

/// What of a sound is found out once and kept while it is loaded.
#[derive(Clone)]
pub(super) struct Known {
    of: usize,
    pub spectrum: Arc<[f32]>,
    pub beats: Option<f64>,
    /// The turns CYCLES plays; none until they are cut.
    pub turns: Arc<[Vec<f32>]>,
    /// The partials over the sound: [`COLUMNS`] by [`s::picture::ROWS`]; none but in SPECTRAL.
    pub partials: Arc<[f32]>,
}

/// The places in the sound its partials are shown at.
pub(super) const COLUMNS: usize = 160;
/// The points of a turn in the pictures.
const POINTS: usize = 112;

/// How many bars the spectrum has.
pub(super) const BANDS: usize = 160;

fn known(ui: &Ui, id: Id, sample: &Arc<SampleData>, mode: usize) -> Known {
    let of = Arc::as_ptr(sample) as usize;
    let id = id.with("known");
    let kept = ui.data(|d| d.get_temp::<Known>(id)).filter(|k| k.of == of);
    let turns = |k: &Known| mode == s::CYCLES && k.turns.is_empty() && s::has_turns(sample);
    let partials = |k: &Known| mode == s::SPECTRAL && k.partials.is_empty();
    if let Some(known) = kept.clone().filter(|k| !turns(k) && !partials(k)) {
        return known;
    }
    let mut new = kept.unwrap_or_else(|| Known {
        of,
        spectrum: s::picture::spectrum(sample, BANDS).into(),
        beats: s::own_beats(sample),
        turns: Arc::new([]),
        partials: Arc::new([]),
    });
    if turns(&new) {
        new.turns = s::turns(sample, POINTS).into();
    }
    if partials(&new) {
        new.partials = s::picture::partials(sample, COLUMNS).into();
    }
    ui.data_mut(|d| d.insert_temp(id, new.clone()));
    new
}

/// Has the turns of every sound of `module` cut, away from the hand; the voices play them once they are there.
fn cut_turns(ui: &Ui, id: Id, module: &ModuleInstance) {
    for path in crate::audio_engine::zones::sounds(module) {
        let posted = ui.data(|d| d.get_temp::<old::Posted>(old::loop_id(&path)));
        let Some(sample) = posted.and_then(|p| p.data.upgrade()) else {
            continue;
        };
        let asked = id.with(("turns", Arc::as_ptr(&sample) as usize));
        if ui.data(|d| d.get_temp::<bool>(asked)).is_some() {
            continue;
        }
        ui.data_mut(|d| d.insert_temp(asked, true));
        if s::has_turns(&sample) {
            continue;
        }
        let ctx = ui.ctx().clone();
        let cut = move || {
            s::turns(&sample, 2);
            ctx.request_repaint();
        };
        #[cfg(any(test, target_arch = "wasm32"))]
        cut();
        #[cfg(not(any(test, target_arch = "wasm32")))]
        std::thread::spawn(cut);
    }
}

/// The lowest and highest the sound goes in each of `n` bars from `from` (a share of it) over `span`.
fn bars(
    sample: &SampleData,
    summary: &[Vec<(f32, f32)>],
    (from, span): (f64, f64),
    n: usize,
) -> Vec<(f32, f32)> {
    let frames = sample.frames() as f64;
    let step = frames * span / n.max(1) as f64;
    let first = from * frames;
    let mut out = vec![(0.0_f32, 0.0_f32); n];
    let sides = std::iter::once(&*sample.left).chain(sample.right.as_deref());
    for (x, summary) in sides.zip(summary) {
        if step < 1.0 {
            for (k, bar) in out.iter_mut().enumerate() {
                let v = old::lerp_sample(x, (first + (k as f64 + 0.5) * step).min(frames - 1.0));
                *bar = (bar.0.min(v), bar.1.max(v));
            }
            continue;
        }
        for (bar, (low, high)) in out.iter_mut().zip(peaks(x, summary, step, first, n)) {
            *bar = (bar.0.min(low), bar.1.max(high));
        }
    }
    out
}

/// The sound over `r`, `ink` and how much of it is heard by the place in it (0 … 1 of `r`).
fn wave(
    painter: &Painter,
    cx: &UiCtx,
    r: Rect,
    values: &[(f32, f32)],
    look: impl Fn(f32) -> (Color32, f32),
) {
    let n = values.len();
    let step = r.width() / n.max(1) as f32;
    let half = 0.47 * r.height();
    for (k, (low, high)) in values.iter().enumerate() {
        let at = (k as f32 + 0.5) / n as f32;
        let (ink, gain) = look(at);
        let x = r.left() + at * r.width();
        let bar = (low * gain, high * gain);
        gear::wave_bar(painter, (x, step), (r.center().y, half), bar, ink);
    }
    let _ = cx;
}

fn count(r: Rect, cx: &UiCtx) -> usize {
    (r.width() / cx.m.u(gear::WAVE_STEP)) as usize
}

/// A line of the window with a small flag at its top.
fn flag_line(painter: &Painter, cx: &UiCtx, x: f32, r: Rect, word: &str, ink: Color32, left: bool) {
    let m = cx.m;
    let line = Rect::from_x_y_ranges(x - 0.5 * m.t()..=x + 0.5 * m.t(), r.y_range());
    painter.rect_filled(line, 0.0, ink);
    let w = gear::width(painter, cx, word, 7.0) + m.u(0.36);
    let from = if left { x - w } else { x };
    let tag = Rect::from_min_size(pos2(from, r.top()), vec2(w, m.u(FLAG_H)));
    painter.rect_filled(tag, m.u(0.08), ink);
    let dark = Color32::from_black_alpha(225);
    gear::label(painter, cx, tag, Align2::CENTER_CENTER, word, 7, dark);
}

/// What the head says of the sound: how long it is, and how fast.
fn told(beats: Option<f64>, seconds: f64) -> String {
    let Some(beats) = beats else {
        return format!("{seconds:.2} s");
    };
    let bpm = (beats * 60.0 / seconds.max(1e-3)).round();
    match (beats / 4.0).fract() == 0.0 {
        true if beats == 4.0 => format!("1 BAR   {bpm} BPM"),
        true => format!("{} BARS   {bpm} BPM", beats / 4.0),
        false => format!("{beats} BEATS   {bpm} BPM"),
    }
}

/// The name of the file `path` without its folder and ending.
pub(super) fn file_name(path: &ContentPath) -> String {
    let (ContentPath::Shorthand { relative: text, .. } | ContentPath::Plain(text)) = path;
    let name = text.rsplit(['/', '\\']).next().unwrap_or(text);
    name.rsplit_once('.').map_or(name, |(n, _)| n).to_owned()
}

pub(super) fn show(
    ui: &mut Ui,
    cx: &UiCtx,
    id: Id,
    rect: Rect,
    module: &mut ModuleInstance,
    state: &mut PanelState,
    ink: Color32,
) -> Vec<usize> {
    if module.params.len() < s::PARAMS {
        return Vec::new();
    }
    let m = cx.m;
    gear::glass(ui.painter(), cx, rect, m.u(0.24));
    let inner = rect.shrink(m.u(0.2));
    zones::follow(ui, id, module, state);
    let zone = zones::seen(module, state);
    let Some(path) = crate::audio_engine::zones::sound(module, zone) else {
        empty(ui, cx, id, inner, state, ink);
        return Vec::new();
    };
    let posted = ui.data(|d| d.get_temp::<old::Posted>(old::loop_id(&path)));
    let found = posted.and_then(|p| Some((p.data.upgrade()?, p.summary)));
    let (sample, summary) = match found {
        Some(found) if found.0.frames() > 0 => found,
        _ => {
            head(ui, cx, id, inner, &file_name(&path), "", state);
            let words = "THE SOUND IS NOT HERE";
            let faint = gear::ink(cx, 0.45);
            gear::label(
                ui.painter(),
                cx,
                inner,
                Align2::CENTER_CENTER,
                words,
                8,
                faint,
            );
            return Vec::new();
        }
    };
    let mode = s::item(module.params[s::MODE], s::MODES.len());
    if mode == s::CYCLES {
        cut_turns(ui, id, module);
    }
    let known = known(ui, id, &sample, mode);
    // Only the first sound has slices.
    let cuts = |ui: &Ui, module: &ModuleInstance| match zone {
        0 => old::shown_slices(ui, id, module, &sample),
        _ => Arc::from([]),
    };
    let slices = cuts(ui, module);
    // A new sound is seen whole, from its first slice.
    let last = id.with("last sound");
    let was = ui.data_mut(|d| {
        let was = d.get_temp::<usize>(last);
        d.insert_temp(last, known.of);
        was
    });
    if was.is_some_and(|was| was != known.of) {
        state.settings.insert(old::VIEW_START, 0.0);
        state.settings.insert(old::VIEW_SPAN, 1.0);
        state.settings.insert(slices::CHOSEN, 0.0);
    }
    slices::follow(ui, id, module, state, slices.len());

    let beats = match s::item(module.params[s::BEATS], s::BEAT_LENGTHS.len()) {
        0 => known.beats,
        k => Some((k as f64 - 1.0).exp2()),
    };
    let seconds = sample.frames() as f64 / f64::from(sample.sample_rate.max(1));
    let name = file_name(&path);
    head(ui, cx, id, inner, &name, &told(beats, seconds), state);
    let field = inner
        .with_min_y(inner.top() + m.u(HEAD_H))
        .with_max_y(inner.bottom() - m.u(MAP_H + 0.15));
    let map = inner.with_min_y(inner.bottom() - m.u(MAP_H));
    // What these two play stands over the sound.
    let (over, field) = match matches!(mode, s::CYCLES | s::SPECTRAL) {
        true => {
            let (over, low) = field.split_top_bottom_at_fraction(0.56);
            (Some(over), low.with_min_y(low.top() + m.u(0.12)))
        }
        false => (None, field),
    };

    let changed = touch(ui, cx, id, (field, map), &sample, &slices, module, state);
    let slices = cuts(ui, module);
    let view = old::view(state, sample.frames());
    let live = crate::panels::live_analysis_fast(ui, module.instance_id);
    let playing = live.map_or_else(s::Playing::default, |l| s::Playing::read(&l, zone));
    let scene = Scene {
        sample: &sample,
        summary: &summary,
        slices: &slices,
        view,
        beats,
        ink,
        playing: &playing,
    };
    sound(ui, cx, field, module, state, &scene);
    if let Some(over) = over {
        let painter = &ui.painter().with_clip_rect(over);
        match mode {
            s::CYCLES => {
                let heads: Vec<f32> = (playing.heads.iter())
                    .map(|(at, _)| turned::passed(&module.params, *at))
                    .collect();
                let at = match heads.is_empty() {
                    true => vec![turned::passed(&module.params, 0.0)],
                    false => heads,
                };
                turned::turns(painter, cx, over, &known.turns, ink, |t| {
                    (at.iter().map(|a| 1.0 - (a - t).abs() * 40.0)).fold(0.0_f32, f32::max)
                });
            }
            _ => turned::partials(painter, cx, over, &known.partials, view, ink),
        }
    }
    strip(ui.painter(), cx, map, &scene, ink);
    turned::run(ui, cx, rect, module, state, ink, &known, &|n| {
        bars(&sample, &summary, view, n)
    });
    changed
}

/// The window before there is a sound: a key that asks for one.
fn empty(ui: &mut Ui, cx: &UiCtx, id: Id, r: Rect, state: &mut PanelState, ink: Color32) {
    let m = cx.m;
    let key = Rect::from_center_size(r.center(), vec2(m.u(6.4), m.u(1.7)));
    let response = ui.interact(r, id.with("load"), Sense::click());
    if response.clicked() {
        state.flags.insert(LOAD, 1);
        crate::haptics::fine(ui.ctx());
    }
    gear::trough(ui.painter(), cx, key.expand(m.u(0.07)));
    let down = response.is_pointer_button_down_on();
    gear::key_cap(ui.painter(), cx, key, None, down);
    let mid = Align2::CENTER_CENTER;
    let light = gear::mix(ink, Color32::WHITE, 0.2);
    gear::label(ui.painter(), cx, key, mid, "LOAD A SOUND", 9, light);
    let low = Rect::from_x_y_ranges(
        r.x_range(),
        key.bottom() + m.u(0.3)..=key.bottom() + m.u(1.1),
    );
    let words = "or drag one here from the browser";
    gear::label(ui.painter(), cx, low, mid, words, 8, gear::ink(cx, 0.45));
}

/// The window's first line: the sound's name and length, and LOAD.
fn head(ui: &mut Ui, cx: &UiCtx, id: Id, r: Rect, name: &str, told: &str, state: &mut PanelState) {
    let m = cx.m;
    let row = r.with_max_y(r.top() + m.u(HEAD_H - 0.15));
    let load = row.with_min_x(row.right() - m.u(2.4));
    // The whole corner of the window is the key.
    let response = ui.interact(load.expand(m.u(0.2)), id.with("load again"), Sense::click());
    if response.clicked() {
        state.flags.insert(LOAD, 1);
        crate::haptics::fine(ui.ctx());
    }
    let down = response.is_pointer_button_down_on();
    gear::key_cap(ui.painter(), cx, load, None, down);
    let painter = ui.painter();
    let mid = Align2::CENTER_CENTER;
    gear::label(
        painter,
        cx,
        load,
        mid,
        "LOAD",
        8,
        gear::key_ink(cx, None, 0.8),
    );
    let left = row.with_max_x(load.left() - m.u(0.3));
    let w = gear::width(painter, cx, told, 8.0);
    let right = left.with_min_x(left.right() - w);
    gear::label(
        painter,
        cx,
        right,
        Align2::RIGHT_CENTER,
        told,
        8,
        gear::ink(cx, 0.55),
    );
    let room = left.with_max_x(right.left() - m.u(0.3));
    gear::label(
        painter,
        cx,
        room,
        Align2::LEFT_CENTER,
        name,
        9,
        gear::ink(cx, 0.95),
    );
}

/// What the window draws the sound from.
struct Scene<'a> {
    sample: &'a Arc<SampleData>,
    summary: &'a [Vec<(f32, f32)>],
    slices: &'a [usize],
    view: (f64, f64),
    beats: Option<f64>,
    ink: Color32,
    playing: &'a s::Playing,
}

impl Scene<'_> {
    fn x(&self, field: Rect, share: f64) -> f32 {
        field.left() + ((share - self.view.0) / self.view.1) as f32 * field.width()
    }

    fn slice(&self, k: usize) -> Range<usize> {
        let end = self.slices.get(k + 1).copied();
        self.slices[k]..end.unwrap_or(self.sample.frames())
    }
}

/// Where the flags stand, as shares of the sound: START, LOOP and END. The loop begins inside what plays.
fn flags(p: &[f32]) -> [f64; 3] {
    let (a, b) = (p[s::START].min(p[s::END]), p[s::START].max(p[s::END]));
    let (a, b) = (f64::from(a), f64::from(b));
    [a, f64::from(p[s::LOOP_START]).clamp(a, b), b]
}

/// The fingers on the window and its strip.
#[allow(clippy::too_many_arguments)]
fn touch(
    ui: &mut Ui,
    cx: &UiCtx,
    id: Id,
    (field, map): (Rect, Rect),
    sample: &Arc<SampleData>,
    slices: &[usize],
    module: &mut ModuleInstance,
    state: &mut PanelState,
) -> Vec<usize> {
    let m = cx.m;
    let frames = sample.frames();
    let (start, span) = old::view(state, frames);
    // Where the view goes in this pass; the fingers stand on the one that was drawn.
    let (mut to, mut wide) = (start, span);
    let place = |x: f32| start + f64::from((x - field.left()) / field.width()) * span;
    let x_of = |share: f64| field.left() + ((share - start) / span) as f32 * field.width();
    let sliced = on(&module.params, s::SLICE) && !slices.is_empty();
    let chosen = slices::chosen(state, slices.len());
    let slice_end = |k: usize| slices.get(k + 1).map_or(frames, |&e| e);
    let mut changed = Vec::new();

    let response = ui.interact(field, id.with("sound"), Sense::click_and_drag());
    let on_map = ui.interact(
        map.expand(m.u(0.1)),
        id.with("map"),
        Sense::click_and_drag(),
    );
    let hold_id = id.with("hold");
    let near = |x: f32, p: f32| (x - p).abs() <= m.u(REACH);
    if response.drag_started()
        && let Some(p) = ui.input(|i| i.pointer.press_origin())
    {
        let share = |frame: usize| frame as f64 / frames as f64;
        let hold = if sliced {
            let set = module_data(module).settings_of(chosen);
            let (from, to) = (slices[chosen] as u32, slice_end(chosen) as u32);
            let (lo, hi, a, b) = old::slice_edges(from, to, &set);
            let grips = [
                (Hold::FadeIn, share(lo as usize + a as usize)),
                (
                    Hold::FadeOut,
                    share((hi as usize).saturating_sub(b as usize)),
                ),
            ];
            let high = p.y < field.top() + m.u(FLAG_H + 1.4);
            let grip = (grips.into_iter())
                .filter(|&(_, at)| high && near(x_of(at), p.x))
                .min_by(|a, b| (x_of(a.1) - p.x).abs().total_cmp(&(x_of(b.1) - p.x).abs()));
            let marker = (0..slices.len())
                .map(|k| (Hold::Marker(k), share(slices[k])))
                .filter(|&(_, at)| near(x_of(at), p.x))
                .min_by(|a, b| (x_of(a.1) - p.x).abs().total_cmp(&(x_of(b.1) - p.x).abs()));
            grip.or(marker).map(|(h, _)| h)
        } else {
            let at = flags(&module.params);
            let looped = s::item(module.params[s::LOOP], s::LOOPS.len()) > 0;
            let all = [(s::LOOP_START, at[1]), (s::START, at[0]), (s::END, at[2])];
            // On its little flag, a flag is taken before the others at the same place.
            let far = |x: f32| (x - p.x).abs();
            (all.into_iter())
                .filter(|&(param, at)| (looped || param != s::LOOP_START) && near(x_of(at), p.x))
                .min_by(|a, b| far(x_of(a.1)).total_cmp(&far(x_of(b.1))))
                .map(|(param, _)| Hold::Flag(param))
        };
        ui.data_mut(|d| d.insert_temp(hold_id, hold.unwrap_or(Hold::Sound)));
    }
    let pinch = ui.input(|i| i.multi_touch().map(|t| (t.zoom_delta, t.center_pos)));
    let held = ui.data(|d| d.get_temp::<Hold>(hold_id));
    if pinch.is_none()
        && response.dragged()
        && let (Some(hold), Some(p)) = (held, response.interact_pointer_pos())
    {
        let share = place(p.x).clamp(0.0, 1.0);
        let frame = (share * frames as f64) as u32;
        match hold {
            Hold::Flag(param) => {
                // It keeps clear of its neighbours: the part never turns around.
                let [a, _, b] = flags(&module.params);
                let least = 0.002;
                let v = match param {
                    s::START => share.min(b - least).max(0.0),
                    s::END => share.max(a + least).min(1.0),
                    _ => share.clamp(a, (b - least).max(a)),
                };
                if module.params[param] != v as f32 {
                    module.params[param] = v as f32;
                    changed.push(param);
                }
            }
            Hold::Marker(k) => {
                let mut data = module_data(module);
                data.take_over(slices);
                if data.move_marker(k, frame, frames as u32).is_some() {
                    old::store(module, &data);
                }
                state.settings.insert(slices::CHOSEN, k as f32);
            }
            Hold::FadeIn | Hold::FadeOut if chosen < slices.len() => {
                let mut data = module_data(module);
                let (from, to) = (slices[chosen] as u32, slice_end(chosen) as u32);
                let (lo, hi, ..) = old::slice_edges(from, to, &data.settings_of(chosen));
                let half = 0.5 * (hi - lo) as f32;
                if let Some(set) = data.settings_mut(chosen) {
                    let long = |d: f32| (d / half.max(1.0)).clamp(0.0, 1.0);
                    match hold {
                        Hold::FadeIn => set.fade_in = long(frame as f32 - lo as f32),
                        _ => set.fade_out = long(hi as f32 - frame as f32),
                    }
                }
                old::store(module, &data);
            }
            Hold::Sound => to -= f64::from(response.drag_delta().x / field.width()) * span,
            _ => {}
        }
    }
    if response.drag_stopped() {
        ui.data_mut(|d| d.remove::<Hold>(hold_id));
    }
    if sliced && let Some(p) = response.interact_pointer_pos() {
        let frame = (place(p.x).clamp(0.0, 1.0) * frames as f64) as u32;
        let starts: Vec<u32> = slices.iter().map(|&k| k as u32).collect();
        if response.double_clicked() {
            // A double tap cuts there.
            let mut data = module_data(module);
            data.take_over(slices);
            if let Some(k) = data.add_marker(frame, frames as u32) {
                old::store(module, &data);
                state.settings.insert(slices::CHOSEN, k as f32);
                crate::haptics::fine(ui.ctx());
            }
        } else if response.clicked()
            && let Some(k) = SliceData::slice_at(&starts, frame)
        {
            state.settings.insert(slices::CHOSEN, k as f32);
            state.settings.insert(old::AUDITION, (k + 1) as f32);
        }
    }
    // Closer and further: two fingers, or the wheel.
    let wheel = response
        .hovered()
        .then(|| ui.input(|i| (i.smooth_scroll_delta.y, i.pointer.hover_pos())));
    let zoom = match (pinch, wheel) {
        (Some((by, at)), _) if field.contains(at) => Some((f64::from(by), at.x)),
        (None, Some((dy, Some(at)))) if dy != 0.0 && cfg!(not(target_os = "android")) => {
            Some((f64::from(dy / 200.0).exp(), at.x))
        }
        _ => None,
    };
    if let Some((by, x)) = zoom {
        let under = place(x);
        let next = (span / by.max(0.01)).clamp(old::min_view(frames), 1.0);
        to = under - (under - start) * next / span;
        wide = next;
    }
    if (on_map.dragged() || on_map.clicked())
        && let Some(p) = on_map.interact_pointer_pos()
    {
        to = f64::from((p.x - map.left()) / map.width()) - 0.5 * wide;
    }
    state
        .settings
        .insert(old::VIEW_START, to.clamp(0.0, 1.0 - wide) as f32);
    state.settings.insert(old::VIEW_SPAN, wide as f32);
    changed
}

/// The sound in its field, with its flags or its cuts and what plays.
fn sound(
    ui: &Ui,
    cx: &UiCtx,
    field: Rect,
    module: &ModuleInstance,
    state: &PanelState,
    scene: &Scene,
) {
    let m = cx.m;
    let p = &module.params;
    let painter = &ui.painter().with_clip_rect(field.expand2(vec2(m.t(), 0.0)));
    let sliced = on(p, s::SLICE) && !scene.slices.is_empty();
    let body = field.with_min_y(field.top() + m.u(FLAG_H));
    let x = |share: f64| scene.x(field, share);
    // The beats, when the sound has any; the bars stronger.
    if let Some(beats) = scene.beats.filter(|&b| b * scene.view.1 <= 64.0) {
        for k in 1..beats.ceil() as usize {
            let strength = if k % 4 == 0 { 0.13 } else { 0.05 };
            let at = x(k as f64 / beats);
            let line = Rect::from_x_y_ranges(at..=at + 0.5 * m.t(), body.y_range());
            painter.rect_filled(line, 0.0, gear::grid(cx, Color32::WHITE, strength));
        }
    }
    let n = count(field, cx);
    let values = bars(scene.sample, scene.summary, scene.view, n);
    let ink = scene.ink;
    let bright = gear::mix(ink, Color32::WHITE, 0.3);
    let share = |at: f32| scene.view.0 + f64::from(at) * scene.view.1;
    if sliced {
        let data = module_data(module);
        let chosen = slices::chosen(state, scene.slices.len());
        cuts(painter, cx, field, module, state, scene, chosen);
        let frames = scene.sample.frames() as f64;
        wave(painter, cx, body, &values, |at| {
            let frame = (share(at) * frames) as usize;
            let k = scene.slices.partition_point(|&s| s <= frame);
            let Some(k) = k.checked_sub(1) else {
                return (ink.gamma_multiply(0.2), 1.0);
            };
            let part = scene.slice(k);
            let set = data.settings_of(k);
            let (lo, hi, a, b) = old::slice_edges(part.start as u32, part.end as u32, &set);
            let f = frame as f32;
            let (lo, hi) = (lo as f32, hi as f32);
            let rise = |d: f32, long: f32| {
                if long <= 0.0 {
                    1.0
                } else {
                    (d / long).clamp(0.0, 1.0)
                }
            };
            let heard = rise(f - lo, a) * rise(hi - f, b);
            let inside = f >= lo && f <= hi;
            let tone = match (k == chosen, inside) {
                (_, false) => ink.gamma_multiply(0.18),
                (true, _) => bright,
                _ => ink.gamma_multiply(0.62),
            };
            (tone, if inside { set.gain * heard } else { 1.0 })
        });
        fades(painter, cx, field, &data, scene, chosen);
    } else {
        let [a, l, b] = flags(p);
        let looped = s::item(p[s::LOOP], s::LOOPS.len()) > 0;
        let yellow = gear::tint(cx, Tint::Ochre);
        if looped {
            let part = Rect::from_x_y_ranges(x(l)..=x(b), body.y_range());
            painter.rect_filled(part, 0.0, yellow.gamma_multiply(0.07));
        }
        wave(painter, cx, body, &values, |at| {
            let inside = (a..=b).contains(&share(at));
            let dim = match inside {
                false => 0.22,
                // The grains stand before the sound they are read from.
                true if !scene.playing.grains.is_empty() => 0.5,
                true => 1.0,
            };
            (ink.gamma_multiply(dim), 1.0)
        });
        let white = gear::ink(cx, 0.95);
        if looped {
            flag_line(painter, cx, x(l), field, "LOOP", yellow, false);
        }
        flag_line(painter, cx, x(a), field, "START", white, false);
        let end = if looped { yellow } else { white };
        flag_line(painter, cx, x(b), field, "END", end, true);
    }
    heads(painter, cx, body, scene);
}

/// The grains that sound now, where they read and as high as their pitch, and a line where each voice is.
fn heads(painter: &Painter, cx: &UiCtx, body: Rect, scene: &Scene) {
    let m = cx.m;
    for [at, long, pitch, level] in &scene.playing.grains {
        let x = scene.x(body, f64::from(*at));
        let w = (f64::from(*long) / scene.view.1) as f32 * body.width();
        let y = body.center().y - (pitch / 24.0).clamp(-0.9, 0.9) * 0.5 * body.height();
        let r = Rect::from_center_size(pos2(x, y), vec2(w.max(m.u(0.26)), m.u(0.26)));
        let ink = gear::mix(scene.ink, Color32::WHITE, 0.7);
        painter.rect_filled(r, m.u(0.1), ink.gamma_multiply((0.35 + level).min(1.0)));
    }
    for (at, level) in &scene.playing.heads {
        let x = scene.x(body, f64::from(*at));
        let line = Rect::from_x_y_ranges(x - 0.5 * m.t()..=x + 0.5 * m.t(), body.y_range());
        let ink = gear::ink(cx, 1.0).gamma_multiply(0.35 + 0.65 * level.clamp(0.0, 1.0));
        painter.rect_filled(line, 0.0, ink);
    }
}

/// The slices behind the sound: each its number and its key, the chosen one in a frame of metal.
fn cuts(
    painter: &Painter,
    cx: &UiCtx,
    field: Rect,
    module: &ModuleInstance,
    state: &PanelState,
    scene: &Scene,
    chosen: usize,
) {
    let m = cx.m;
    let c4 = state.flags.get(flag::OCTAVE_OFFSET) == Some(&1);
    let root = (module.params[s::ROOT] * 127.0).round() as usize;
    let frames = scene.sample.frames() as f64;
    for k in 0..scene.slices.len() {
        let part = scene.slice(k);
        let (a, b) = (
            scene.x(field, part.start as f64 / frames),
            scene.x(field, part.end as f64 / frames),
        );
        if b < field.left() || a > field.right() {
            continue;
        }
        let slot = Rect::from_x_y_ranges(a..=b, field.y_range()).shrink2(vec2(m.u(0.03), 0.0));
        let light = if k == chosen { 26 } else { 8 };
        painter.rect_filled(slot, m.u(0.1), Color32::from_white_alpha(light));
        let tag = slot
            .with_max_y(slot.top() + m.u(FLAG_H))
            .shrink2(vec2(m.u(0.12), 0.0));
        let ink = gear::ink(cx, if k == chosen { 1.0 } else { 0.55 });
        let number = (k + 1).to_string();
        let key = u8::try_from(root + k).ok().filter(|&k| k < 128);
        let key = key.map_or_else(String::new, |key| {
            crate::ui::keyboard::key_name(key, true, c4)
        });
        // As much of it as fits: both, the number, or nothing.
        let wide = |word: &str| gear::width(painter, cx, word, 7.0);
        if wide(&number) <= tag.width() {
            gear::label(painter, cx, tag, Align2::LEFT_CENTER, &number, 7, ink);
        }
        if wide(&number) + wide(&key) + m.u(0.3) <= tag.width() {
            gear::label(painter, cx, tag, Align2::RIGHT_CENTER, &key, 7, ink);
        }
    }
}

/// The chosen slice's frame, and its fades with their grips.
fn fades(
    painter: &Painter,
    cx: &UiCtx,
    field: Rect,
    data: &SliceData,
    scene: &Scene,
    chosen: usize,
) {
    let m = cx.m;
    let frames = scene.sample.frames() as f64;
    let part = scene.slice(chosen);
    let x = |frame: f64| scene.x(field, frame / frames);
    let slot = Rect::from_x_y_ranges(x(part.start as f64)..=x(part.end as f64), field.y_range());
    if slot.width() > m.u(0.3) {
        gear::rim(painter, cx, slot, m.u(0.12), m.u(0.07));
    }
    if slot.width() < m.u(1.0) {
        return;
    }
    let (lo, hi, a, b) = old::slice_edges(
        part.start as u32,
        part.end as u32,
        &data.settings_of(chosen),
    );
    let (lo, hi, a, b) = (f64::from(lo), f64::from(hi), f64::from(a), f64::from(b));
    let (top, low) = (field.top() + m.u(FLAG_H + 0.35), field.bottom());
    let steps = 20;
    let side = |from: f64, long: f64, up: bool| {
        (0..=steps).map(move |q| {
            let t = f64::from(q) / f64::from(steps);
            let v = honeydew_audio::slicer::s_curve(if up { t } else { 1.0 - t }) as f32;
            pos2(x(from + t * long), low + (top - low) * v)
        })
    };
    let line = side(lo, a, true).chain(side(hi - b, b, false)).collect();
    let white = gear::ink(cx, 0.9);
    painter.add(gear::wire(line, 1.1 * m.t(), white));
    for at in [lo + a, hi - b] {
        gear::grip(painter, cx, pos2(x(at), top), m.u(0.24), None);
    }
}

/// The whole sound in a strip, and the part of it that is seen.
fn strip(painter: &Painter, cx: &UiCtx, map: Rect, scene: &Scene, _: Color32) {
    let m = cx.m;
    painter.rect_filled(map, m.u(0.1), Color32::from_white_alpha(8));
    let values = bars(scene.sample, scene.summary, (0.0, 1.0), count(map, cx));
    let faint = gear::ink(cx, 0.4);
    wave(painter, cx, map, &values, |_| (faint, 1.0));
    let (start, span) = scene.view;
    if span < 0.999 {
        let x = |f: f64| map.left() + f as f32 * map.width();
        let seen = Rect::from_x_y_ranges(x(start)..=x(start + span), map.y_range());
        let seen = Rect::from_center_size(
            seen.center(),
            vec2(seen.width().max(m.u(0.5)), seen.height()),
        );
        painter.rect_filled(seen, m.u(0.1), Color32::from_white_alpha(14));
        gear::rim(painter, cx, seen, m.u(0.12), m.u(0.05));
    }
}
