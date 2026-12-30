//! The Sampler's window: over it a rail with the grips, in it the sound as this way of playing has it, and what plays now.
//! SAMPLE is the sound with what START, LOOP and END leave of it, GRAINS lights in it the piece each grain plays, CYCLES is
//! the landscape of the turns as WARP and the others bend them, SPECTRAL what comes out, by its height. Cut, the slices lie
//! under the sound; on AMP its envelope over it, true to scale. A knob shows itself in these or in the sound alone: nothing
//! comes over them.

use std::ops::Range;
use std::sync::Arc;

use eframe::egui::{Align2, Mesh, Painter, Pos2, Shape, Stroke, StrokeKind, pos2};
use honeydew_audio::sample::SampleData;
use honeydew_audio::sample_edit::peaks;
use honeydew_audio::wavetable_osc::envelope_seconds;

use super::*;
use crate::audio_engine::slicer::module_data;
use crate::audio_engine::slicer_data::SliceData;
use crate::flm::chunk::ContentPath;
use crate::panels::inst::slicer as old;
use crate::ui::timeline::slim_grip;

const LEFT: Align2 = Align2::LEFT_CENTER;
const RIGHT: Align2 = Align2::RIGHT_CENTER;
const MID: Align2 = Align2::CENTER_CENTER;

/// How near a finger takes hold of a grip, in U.
const REACH: f32 = 0.9;
/// How near a needle, in U, a double tap is meant for it.
const ON_NEEDLE: f32 = 0.5;
const RAIL_H: f32 = 0.95;
/// The line with the name, over the sound.
const NAME_H: f32 = 0.7;

/// What the finger has.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Hold {
    /// A grip that is a param.
    Grip(usize),
    /// A cut.
    Marker(usize),
    /// Where the grains or the turns are taken from, wherever it is touched.
    Place,
    /// The sound itself: it moves along.
    Sound,
}

/// What the window is.
#[derive(Clone, Copy, PartialEq)]
enum Look {
    Sound,
    Cuts,
    Turns,
    Spectrum,
    Grains,
}

fn look(p: &[f32], page: usize, cuts: usize) -> Look {
    let sliced = on(p, s::SLICE) && cuts > 0;
    match s::item(p[s::MODE], s::MODES.len()) {
        _ if sliced && page == SLICE => Look::Cuts,
        s::REPITCH if sliced => Look::Cuts,
        _ if page == AMP => Look::Sound,
        s::CYCLES => Look::Turns,
        s::SPECTRAL => Look::Spectrum,
        s::GRAINS => Look::Grains,
        _ => Look::Sound,
    }
}

/// What of a sound is found out once and kept while it is loaded.
#[derive(Clone)]
struct Known {
    of: usize,
    spectrum: Arc<[f32]>,
    beats: Option<f64>,
    /// The turns CYCLES plays; none until they are cut.
    turns: Arc<[Vec<f32>]>,
}

/// The points of a turn in the picture.
const POINTS: usize = 112;
/// How many bars the sound's own spectrum has.
const BANDS: usize = 160;

fn known(ui: &Ui, id: Id, sample: &Arc<SampleData>, mode: usize) -> Known {
    let of = Arc::as_ptr(sample) as usize;
    let id = id.with("known");
    let kept = ui.data(|d| d.get_temp::<Known>(id)).filter(|k| k.of == of);
    let turns = |k: &Known| mode == s::CYCLES && k.turns.is_empty() && s::has_turns(sample);
    if let Some(known) = kept.clone().filter(|k| !turns(k)) {
        return known;
    }
    let mut new = kept.unwrap_or_else(|| Known {
        of,
        spectrum: s::picture::spectrum(sample, BANDS).into(),
        beats: s::own_beats(sample),
        turns: Arc::new([]),
    });
    if turns(&new) {
        new.turns = s::turns(sample, POINTS).into();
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
fn wave(p: &Painter, r: Rect, values: &[(f32, f32)], look: impl Fn(f32) -> (Color32, f32)) {
    let n = values.len();
    let step = r.width() / n.max(1) as f32;
    let half = 0.47 * r.height();
    for (k, (low, high)) in values.iter().enumerate() {
        let at = (k as f32 + 0.5) / n as f32;
        let (ink, gain) = look(at);
        let x = r.left() + at * r.width();
        let bar = (low * gain, high * gain);
        gear::wave_bar(p, (x, step), (r.center().y, half), bar, ink);
    }
}

fn count(r: Rect, cx: &UiCtx) -> usize {
    (r.width() / cx.m.u(gear::WAVE_STEP)) as usize
}

/// The area between `line` and `floor`.
fn area(p: &Painter, line: &[Pos2], floor: f32, ink: Color32) {
    let mut mesh = Mesh::default();
    for (k, q) in line.iter().enumerate() {
        mesh.colored_vertex(*q, ink);
        mesh.colored_vertex(pos2(q.x, floor), ink);
        if k > 0 {
            let i = 2 * k as u32;
            mesh.add_triangle(i - 2, i - 1, i);
            mesh.add_triangle(i - 1, i, i + 1);
        }
    }
    p.add(Shape::mesh(mesh));
}

/// What the right side says of the sound: how long it is, and how fast.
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
fn file_name(path: &ContentPath) -> String {
    let (ContentPath::Shorthand { relative: text, .. } | ContentPath::Plain(text)) = path;
    let name = text.rsplit(['/', '\\']).next().unwrap_or(text);
    name.rsplit_once('.').map_or(name, |(n, _)| n).to_owned()
}

/// Where the grips stand, as shares of the sound: START, LOOP and END. The loop begins inside what plays.
fn flags(p: &[f32]) -> [f64; 3] {
    let (a, b) = (p[s::START].min(p[s::END]), p[s::START].max(p[s::END]));
    let (a, b) = (f64::from(a), f64::from(b));
    [a, f64::from(p[s::LOOP_START]).clamp(a, b), b]
}

fn looped(p: &[f32]) -> bool {
    s::item(p[s::LOOP], s::LOOPS.len()) > 0
}

/// Where the knob POSITION, standing at `by`, sets the head: so far into what plays.
fn placed(p: &[f32], by: f32) -> f64 {
    let [a, _, b] = flags(p);
    a + f64::from(by) * (b - a)
}

/// The knob POSITION of the way to play that has one.
fn position(look: Look) -> Option<usize> {
    match look {
        Look::Turns => Some(s::C_POSITION),
        Look::Grains => Some(s::G_POSITION),
        Look::Spectrum => Some(s::X_POSITION),
        _ => None,
    }
}

/// The envelope of the level over the sound, in its own time: the key is held as long as the sound lets it.
struct Envelope {
    /// Seconds of attack, hold, decay and release, and how long the key is held.
    parts: [f32; 4],
    held: f32,
    sustain: f32,
}

impl Envelope {
    fn of(p: &[f32], seconds: f32) -> Self {
        let long = |i: usize| {
            if p[i] > 0.0 {
                envelope_seconds(p[i])
            } else {
                0.0
            }
        };
        let parts = [s::ATTACK, s::HOLD, s::DECAY, s::RELEASE].map(long);
        let [a, h, d, r] = parts;
        let held = (seconds - r).max((a + h + d).min(0.6 * seconds));
        Self {
            parts,
            held,
            sustain: p[s::SUSTAIN],
        }
    }

    /// Its level at `t` seconds, by the voice's own laws: up in a line, down as sounds fade.
    fn at(&self, t: f32) -> f32 {
        let [a, h, d, r] = self.parts;
        let down = |t: f32, long: f32| (-4.6 * t / long.max(1e-4)).exp();
        let held = |t: f32| match t {
            t if t < 0.0 => 0.0,
            t if t < a => t / a,
            t if t < a + h => 1.0,
            t => self.sustain + (1.0 - self.sustain) * down(t - a - h, d),
        };
        match t > self.held {
            true => held(self.held) * down(t - self.held, r),
            false => held(t),
        }
    }
}

/// How fast the sound goes by on its own key.
fn speed(p: &[f32]) -> f32 {
    let speed = match s::item(p[s::MODE], s::MODES.len()) {
        s::REPITCH => s::tape_speed(p[s::SPEED]),
        s::TEXTURE => s::texture_speed(p[s::T_SPEED]),
        s::SPECTRAL => s::spectral_speed(p).abs(),
        s::GRAINS => s::grains_speed(p).abs(),
        _ => s::cycles_speed(p).abs(),
    };
    // While the head stands, a slice lasts as long as it is.
    if speed == 0.0 { 1.0 } else { speed.max(0.05) }
}

/// The parts of the window.
struct Places {
    rail: Rect,
    /// The sound with the line of its name over it.
    field: Rect,
}

impl Places {
    fn of(rect: Rect, cx: &UiCtx) -> Self {
        let m = cx.m;
        let inner = rect.shrink(m.u(0.16));
        let (rail, rest) = inner.split_top_bottom_at_y(inner.top() + m.u(RAIL_H));
        Self {
            rail: rail.with_max_y(rail.bottom() - m.u(0.1)),
            field: rest.with_max_y(rest.bottom() - m.u(0.05)),
        }
    }

    /// Where the sound itself is.
    fn body(&self, cx: &UiCtx) -> Rect {
        let f = self.field;
        f.with_min_y(f.top() + cx.m.u(0.45))
    }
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
    // What the browser and a drop give a sound to: the first one.
    module.file.table_target = 0;
    let Some(path) = crate::audio_engine::slicer::loop_path(module) else {
        empty(ui, cx, id, rect, state, ink);
        return Vec::new();
    };
    let at = Places::of(rect, cx);
    // The grips' trough, milled as the audio editor's.
    gear::glass(ui.painter(), cx, at.rail, m.u(0.14));
    let name = file_name(&path);
    let posted = ui.data(|d| d.get_temp::<old::Posted>(old::loop_id(&path)));
    let found = posted.and_then(|p| Some((p.data.upgrade()?, p.summary)));
    let Some((sample, summary)) = found.filter(|f| f.0.frames() > 0) else {
        head(ui, cx, id, at.field, &name, "", state);
        let faint = gear::ink(cx, 0.45);
        let words = "THE SOUND IS NOT HERE";
        gear::label(ui.painter(), cx, rect, MID, words, 8, faint);
        return Vec::new();
    };
    let mode = mode_of(module);
    if mode == s::CYCLES {
        cut_turns(ui, id, module);
    }
    let known = known(ui, id, &sample, mode);
    let slices = old::shown_slices(ui, id, module, &sample);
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
    let page = page_of(state);
    let look = look(&module.params, page, slices.len());
    let changed = touch(
        ui, cx, id, &at, &sample, &slices, beats, look, module, state,
    );

    let slices = old::shown_slices(ui, id, module, &sample);
    // The whole sound is always in the rail of these two.
    let small = matches!(look, Look::Turns | Look::Spectrum);
    let view = match small {
        true => (0.0, 1.0),
        false => old::view(state, sample.frames()),
    };
    let live = crate::panels::live_analysis_fast(ui, module.instance_id);
    let playing = live.map_or_else(s::Playing::default, |l| s::Playing::read(&l, 0));
    let scene = Scene {
        sample: &sample,
        summary: &summary,
        slices: &slices,
        view,
        beats,
        ink,
        playing: &playing,
        seconds: sample.frames() as f32 / sample.sample_rate.max(1) as f32,
        chosen: slices::chosen(state, slices.len()),
    };
    let clipped = ui.painter().with_clip_rect(rect.shrink(m.u(0.1)));
    let mut says = told(beats, f64::from(scene.seconds));
    let body = at.body(cx);
    match look {
        Look::Sound => {
            let envelope = (page == AMP).then(|| {
                let [a, _, b] = flags(&module.params);
                scene.envelope(&module.params, a..b)
            });
            if envelope.is_some() {
                says.clear();
            }
            match envelope {
                None => sound(&clipped, cx, body, &module.params, &scene, None),
                Some(_) => shape(&clipped, cx, body, &module.params, &scene),
            }
        }
        Look::Cuts => {
            let part = scene.slice(scene.chosen);
            let frames = sample.frames() as f64;
            let envelope = (page == AMP).then(|| {
                let set = module_data(module).settings_of(scene.chosen);
                let (lo, hi, ..) = old::slice_edges(part.start as u32, part.end as u32, &set);
                let part = f64::from(lo) / frames..f64::from(hi) / frames;
                scene.envelope(&module.params, part)
            });
            cuts(
                &clipped,
                cx,
                (at.field, body),
                module,
                state,
                &scene,
                envelope,
            );
        }
        Look::Turns => {
            let p = &module.params;
            let heads = playing.heads.iter();
            let all: Vec<f32> = heads.map(|h| h.0).collect();
            let still = placed(p, p[s::C_POSITION]) as f32;
            let first = all.first().copied().unwrap_or(still);
            let n = known.turns.len();
            says = match n {
                0 => String::new(),
                n => format!(
                    "TURN {} OF {n}",
                    1 + (first * (n - 1) as f32).round() as usize
                ),
            };
            turning(&clipped, cx, body, &known.turns, p, first, ink);
        }
        Look::Spectrum => {
            if !playing.bars.is_empty() {
                "LIVE".clone_into(&mut says);
            }
            spectrum(&clipped, cx, body, &known.spectrum, &playing.bars, ink);
        }
        Look::Grains => {
            if !playing.grains.is_empty() {
                says = format!("{} GRAINS", playing.grains.len());
            }
            grains(&clipped, cx, body, &module.params, &scene);
        }
    }
    if view.1 < 0.999 {
        // Seen from near: where in the whole sound this is.
        let foot = at.field.with_min_y(at.field.bottom() - m.u(0.1));
        let x = |v: f64| foot.left() + v as f32 * foot.width();
        let seen = Rect::from_x_y_ranges(x(view.0)..=x(view.0 + view.1), foot.y_range());
        clipped.rect_filled(foot, m.u(0.05), Color32::from_white_alpha(10));
        clipped.rect_filled(seen, m.u(0.05), gear::ink(cx, 0.45));
    }
    rail(&clipped, cx, at.rail, look, module, &scene);
    head(ui, cx, id, at.field, &name, &says, state);
    changed
}

/// The window before there is a sound: a quiet wave in the glass and what to do. A tap anywhere asks for one.
fn empty(ui: &mut Ui, cx: &UiCtx, id: Id, r: Rect, state: &mut PanelState, ink: Color32) {
    let m = cx.m;
    let response = ui.interact(r, id.with("load"), Sense::click());
    if response.clicked() {
        state.flags.insert(LOAD, 1);
        crate::haptics::fine(ui.ctx());
    }
    let down = response.is_pointer_button_down_on();
    let p = ui.painter().with_clip_rect(r.shrink(m.u(0.1)));
    // The place of a sound: bars that swell towards the middle, as faint as a grid.
    let room = r.shrink2(vec2(m.u(0.5), m.u(0.7)));
    let n = 72;
    for k in 0..n {
        let t = (k as f32 + 0.5) / n as f32;
        let swell = (std::f32::consts::PI * t).sin().powi(2);
        let v = 0.05 + swell * (0.35 + 0.5 * (k as f32 * 2.7).sin().abs());
        let bar = Rect::from_center_size(
            pos2(room.left() + t * room.width(), room.center().y),
            vec2(0.5 * room.width() / n as f32, v * room.height()),
        );
        p.rect_filled(
            bar,
            0.5 * bar.width(),
            ink.gamma_multiply(if down { 0.3 } else { 0.16 }),
        );
    }
    let light = gear::ink(cx, 0.95);
    let line =
        |y: f32| Rect::from_center_size(r.center() + vec2(0.0, m.u(y)), vec2(r.width(), m.u(0.8)));
    gear::label(&p, cx, line(-0.35), MID, "TAP TO LOAD A SOUND", 10, light);
    let words = "or drag one here from the browser";
    gear::label(&p, cx, line(0.5), MID, words, 8, gear::ink(cx, 0.6));
}

/// The line over the sound: the name between its arrows, and what there is to say at the right.
fn head(ui: &mut Ui, cx: &UiCtx, id: Id, r: Rect, name: &str, says: &str, state: &mut PanelState) {
    let m = cx.m;
    let line =
        Rect::from_min_size(r.min, vec2(r.width(), m.u(NAME_H))).shrink2(vec2(m.u(0.1), 0.0));
    let painter = ui.painter().clone();
    let told = gear::width(&painter, cx, says, 8.0);
    let arrow = m.u(0.9);
    let most = line.width() - told - 2.0 * arrow - m.u(0.4);
    let wide = gear::width(&painter, cx, name, 8.0).min(most).max(m.u(1.0));
    let x = line.left();
    let cell = |from: f32, w: f32| Rect::from_x_y_ranges(x + from..=x + from + w, line.y_range());
    let cells = [
        cell(0.0, arrow),
        cell(arrow, wide),
        cell(arrow + wide, arrow),
    ];
    // For the finger they go a good way down into the sound.
    let reach = |r: Rect| r.with_max_y(r.bottom() + m.u(0.45));
    let key = |part: &str, r: Rect| {
        let response = ui.interact(reach(r), id.with(part), Sense::click());
        if response.clicked() {
            crate::haptics::fine(ui.ctx());
        }
        (response.clicked(), response.is_pointer_button_down_on())
    };
    let [back, load, on] = [
        key("sound before", cells[0]),
        key("load again", cells[1]),
        key("sound after", cells[2]),
    ];
    if load.0 {
        state.flags.insert(LOAD, 1);
    }
    if back.0 || on.0 {
        state.flags.insert(STEP, usize::from(on.0));
    }
    let ink = |down: bool| gear::ink(cx, if down { 1.0 } else { 0.92 });
    gear::label(&painter, cx, cells[0], MID, "<", 10, ink(back.1));
    gear::label(&painter, cx, cells[1], LEFT, name, 8, ink(load.1));
    gear::label(&painter, cx, cells[2], MID, ">", 10, ink(on.1));
    gear::label(&painter, cx, line, RIGHT, says, 8, gear::ink(cx, 0.55));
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
    seconds: f32,
    chosen: usize,
}

impl Scene<'_> {
    fn x(&self, field: Rect, share: f64) -> f32 {
        field.left() + ((share - self.view.0) / self.view.1) as f32 * field.width()
    }

    /// The place in the sound at `t`, 0 … 1 of what is seen.
    fn share(&self, t: f32) -> f64 {
        self.view.0 + f64::from(t) * self.view.1
    }

    fn slice(&self, k: usize) -> Range<usize> {
        let end = self.slices.get(k + 1).copied();
        self.slices[k]..end.unwrap_or(self.sample.frames())
    }

    fn values(&self, r: Rect, cx: &UiCtx) -> Vec<(f32, f32)> {
        bars(self.sample, self.summary, self.view, count(r, cx))
    }

    /// The envelope over the `part` of the sound that plays, and how many seconds after its start a place in it is heard.
    fn envelope(&self, p: &[f32], part: Range<f64>) -> (Envelope, Range<f64>, f32) {
        let per_share = self.seconds / speed(p);
        let long = (part.end - part.start) as f32 * per_share;
        (Envelope::of(p, long), part, per_share)
    }
}

type Shaped = Option<(Envelope, Range<f64>, f32)>;

/// How loud the envelope leaves the place `share`.
fn left_by(e: &Shaped, share: f64) -> f32 {
    e.as_ref()
        .map_or(1.0, |(e, part, per_share)| match part.contains(&share) {
            true => e.at((share - part.start) as f32 * per_share),
            false => 0.0,
        })
}

/// The line of the envelope over the sound it shapes. It keeps clear of the ends of its part, as thick as it is: it never
/// reaches over the slice's frame, nor out of the window.
fn line_of(painter: &Painter, cx: &UiCtx, body: Rect, scene: &Scene, e: &Shaped) {
    let Some((_, part, _)) = e else {
        return;
    };
    let m = cx.m;
    let (a, b) = (scene.x(body, part.start), scene.x(body, part.end));
    let clear = (m.u(0.05) + 1.6 * m.t()).min(0.3 * (b - a));
    let (a, b) = (a + clear, b - clear);
    let points = (0..=320).map(|k| f64::from(k) / 320.0);
    let line = points
        .map(|t| {
            // The very last place is still heard.
            let share = part.start + (part.end - part.start) * t;
            let v = left_by(e, share.min(part.end - 1e-9));
            let y = body.center().y - 0.47 * body.height() * v;
            pos2(a + (b - a) * t as f32, y)
        })
        .collect();
    let painter = painter.with_clip_rect(painter.clip_rect().intersect(body));
    painter.add(gear::wire(line, 1.2 * m.t(), gear::ink(cx, 0.95)));
}

/// Where the window is on its way to after a double tap: the first place seen and how much, as shares of the sound.
type Going = (f32, f32);

/// What a double tap at `share` comes close to: the slice it is in, what START and END leave where that is little, or as
/// much around it as shows its hits.
fn closer(look: Look, p: &[f32], (slices, frames): (&[usize], usize), share: f64) -> Going {
    let [a, _, b] = flags(p);
    let (from, to) = match look {
        Look::Cuts => {
            let k = slices.partition_point(|&s| s as f64 <= share * frames as f64);
            let at = |k: usize| slices.get(k).map_or(1.0, |&s| s as f64 / frames as f64);
            let (a, b) = (at(k.saturating_sub(1)), at(k.max(1)));
            let air = 0.15 * (b - a);
            (a - air, b + air)
        }
        // All the grains that may fall, and a little to either side.
        Look::Grains => {
            let by = (2.5 * spray(p)).clamp(0.07, 0.2);
            (share - by, share + by)
        }
        _ if b - a < 0.4 => (a - 0.1 * (b - a), b + 0.1 * (b - a)),
        _ => (share - 0.1, share + 0.1),
    };
    let least = old::min_view(frames);
    let span = (to - from).clamp(least, 1.0);
    let from = (0.5 * (from + to) - 0.5 * span).clamp(0.0, 1.0 - span);
    (from as f32, span as f32)
}

/// The fingers on the window.
#[allow(clippy::too_many_arguments)]
fn touch(
    ui: &mut Ui,
    cx: &UiCtx,
    id: Id,
    at: &Places,
    sample: &Arc<SampleData>,
    slices: &[usize],
    beats: Option<f64>,
    look: Look,
    module: &mut ModuleInstance,
    state: &mut PanelState,
) -> Vec<usize> {
    let m = cx.m;
    let field = at.field;
    let frames = sample.frames();
    let whole = matches!(look, Look::Turns | Look::Spectrum);
    let (start, span) = if whole {
        (0.0, 1.0)
    } else {
        old::view(state, frames)
    };
    // Where the view goes in this pass; the fingers stand on the one that was drawn.
    let (mut to, mut wide) = (start, span);
    let place = |x: f32| start + f64::from((x - field.left()) / field.width()) * span;
    let x_of = |share: f64| field.left() + ((share - start) / span) as f32 * field.width();
    let share_of = |frame: usize| frame as f64 / frames as f64;
    let mut changed = Vec::new();
    let sense = Sense::click_and_drag();
    let on_sound = ui.interact(field, id.with("sound"), sense);
    let seen = at.rail.expand2(vec2(m.u(0.1), m.u(0.2)));
    let on_rail = ui.interact(seen, id.with("rail"), sense);
    let hold_id = id.with("hold");
    if on_rail.drag_started() || on_sound.drag_started() {
        let p = ui.input(|i| i.pointer.press_origin()).unwrap_or_default();
        let near = |grips: Vec<(Hold, f64)>| {
            let far = |g: &(Hold, f64)| (x_of(g.1) - p.x).abs();
            (grips.into_iter())
                .filter(|g| far(g) <= m.u(REACH))
                .min_by(|a, b| far(a).total_cmp(&far(b)))
                .map(|g| g.0)
        };
        let p = &module.params;
        let hold = match look {
            _ if on_sound.drag_started() => match look {
                Look::Turns | Look::Grains => Some(Hold::Place),
                // It shows pitches: nothing in it is a place in the sound.
                Look::Spectrum => None,
                _ => Some(Hold::Sound),
            },
            Look::Cuts => {
                let cut = |k: usize| (Hold::Marker(k), share_of(slices[k]));
                near((0..slices.len()).map(cut).collect())
            }
            Look::Turns => Some(Hold::Place),
            Look::Grains => {
                let mid = placed(p, p[s::G_POSITION]);
                let by = spray(p);
                let sides = [mid - by, mid + by].map(|x| (Hold::Grip(s::G_SPREAD), x));
                let grips = [(Hold::Place, mid), sides[0], sides[1]];
                near(grips.to_vec()).or(Some(Hold::Place))
            }
            _ => {
                let [a, l, b] = flags(p);
                let mut grips = vec![(Hold::Grip(s::START), a), (Hold::Grip(s::END), b)];
                if looped(p) {
                    grips.insert(0, (Hold::Grip(s::LOOP_START), l));
                }
                if look == Look::Spectrum {
                    let at = placed(p, p[s::X_POSITION]);
                    // At rest it stands on START and is what one sees there: it comes first.
                    grips.insert(0, (Hold::Place, at));
                    near(grips).or(Some(Hold::Place))
                } else {
                    near(grips)
                }
            }
        };
        if hold.is_some_and(|h| h != Hold::Sound) {
            crate::haptics::fine(ui.ctx());
        }
        ui.data_mut(|d| d.insert_temp(hold_id, hold.unwrap_or(Hold::Sound)));
    }
    let pinch = ui.input(|i| i.multi_touch().map(|t| (t.zoom_delta, t.center_pos)));
    let held = ui.data(|d| d.get_temp::<Hold>(hold_id));
    // START, END and the cuts keep to the sixteenths they come near, unless SNAP is off.
    let snapped = |share: f64| {
        let steps = 4.0
            * beats
                .filter(|_| state.flags.get(FREE) != Some(&1))
                .unwrap_or(0.0);
        let to = (share * steps).round() / steps.max(1.0);
        match steps > 0.0 && (x_of(to) - x_of(share)).abs() < m.u(0.22) {
            true => to,
            false => share,
        }
    };
    let dragged = [&on_rail, &on_sound].into_iter().find(|r| r.dragged());
    if pinch.is_none()
        && let Some(response) = dragged
        && let (Some(hold), Some(p)) = (held, response.interact_pointer_pos())
    {
        let share = place(p.x).clamp(0.0, 1.0);
        let mut set = |module: &mut ModuleInstance, param: usize, v: f64| {
            if module.params[param] != v as f32 {
                module.params[param] = v as f32;
                changed.push(param);
            }
        };
        let [a, _, b] = flags(&module.params);
        match hold {
            Hold::Grip(s::G_SPREAD) => {
                let mid = placed(&module.params, module.params[s::G_POSITION]);
                let v = 2.0 * (share - mid).abs() / (b - a).max(1e-3);
                set(module, s::G_SPREAD, v.min(1.0).sqrt());
            }
            Hold::Grip(param) => {
                // It keeps clear of its neighbours: the part never turns around.
                let least = 0.002;
                let to = snapped(share);
                let v = match param {
                    s::START => to.min(b - least).max(0.0),
                    s::END => to.max(a + least).min(1.0),
                    _ => to.clamp(a, (b - least).max(a)),
                };
                set(module, param, v);
            }
            Hold::Place => {
                if let Some(param) = position(look) {
                    let v = (share - a) / (b - a).max(1e-3);
                    set(module, param, v.clamp(0.0, 1.0));
                }
            }
            Hold::Marker(k) => {
                let mut data = module_data(module);
                data.take_over(slices);
                let frame = (snapped(share) * frames as f64) as u32;
                if data.move_marker(k, frame, frames as u32).is_some() {
                    old::store(module, &data);
                }
                state.settings.insert(slices::CHOSEN, k as f32);
            }
            Hold::Sound => to -= f64::from(response.drag_delta().x / field.width()) * span,
        }
    }
    if on_rail.drag_stopped() || on_sound.drag_stopped() {
        ui.data_mut(|d| d.remove::<Hold>(hold_id));
    }
    // A double tap comes close, the next one goes back.
    let page = page_of(state);
    let going_id = id.with("going");
    let mut going: Option<Going> = ui.data(|d| d.get_temp(going_id));
    let before_id = id.with("position before");
    let cuts = look == Look::Cuts && page == SLICE;
    let zooms = !whole;
    let double = on_sound.double_clicked();
    if zooms
        && double
        && let Some(p) = on_sound.interact_pointer_pos()
    {
        going = Some(match span < 0.999 {
            true => (0.0, 1.0),
            false => {
                let share = place(p.x).clamp(0.0, 1.0);
                closer(look, &module.params, (slices, frames), share)
            }
        });
        crate::haptics::fine(ui.ctx());
        // Its first tap was none for the grains.
        if let Some(param) = position(look)
            && let Some(was) = ui.data(|d| d.get_temp::<f32>(before_id))
            && module.params[param] != was
        {
            module.params[param] = was;
            changed.push(param);
        }
    }
    // Up in the rail of the slices a double tap makes a needle, and on a needle it takes that one away.
    if cuts
        && on_rail.double_clicked()
        && let Some(p) = on_rail.interact_pointer_pos()
    {
        use crate::haptics::{Kind, play};
        let far = |k: &usize| (x_of(share_of(slices[*k])) - p.x).abs();
        let on = (0..slices.len())
            .filter(|k| far(k) <= m.u(ON_NEEDLE))
            .min_by(|a, b| far(a).total_cmp(&far(b)));
        let mut data = module_data(module);
        data.take_over(slices);
        let frame = (snapped(place(p.x).clamp(0.0, 1.0)) * frames as f64) as u32;
        let now = match on {
            Some(k) => data.remove_marker(k).then(|| k.saturating_sub(1)),
            None => data.add_marker(frame, frames as u32),
        };
        match now {
            Some(k) => {
                old::store(module, &data);
                state.settings.insert(slices::CHOSEN, k as f32);
                play(ui.ctx(), Kind::Confirm);
            }
            None => play(ui.ctx(), Kind::Reject),
        }
    }
    if look == Look::Cuts
        && let Some(p) = on_sound.interact_pointer_pos()
    {
        let frame = (place(p.x).clamp(0.0, 1.0) * frames as f64) as u32;
        let starts: Vec<u32> = slices.iter().map(|&k| k as u32).collect();
        if on_sound.clicked()
            && !double
            && let Some(k) = SliceData::slice_at(&starts, frame)
        {
            state.settings.insert(slices::CHOSEN, k as f32);
            state.settings.insert(old::AUDITION, (k + 1) as f32);
        }
    } else if on_sound.clicked()
        && !double
        && look != Look::Spectrum
        && let Some(param) = position(look)
        && let Some(p) = on_sound.interact_pointer_pos()
    {
        let [a, _, b] = flags(&module.params);
        let v = (place(p.x) - a) / (b - a).max(1e-3);
        ui.data_mut(|d| d.insert_temp(before_id, module.params[param]));
        module.params[param] = v.clamp(0.0, 1.0) as f32;
        changed.push(param);
    }
    if whole {
        return changed;
    }
    // Closer and further: two fingers, or the wheel.
    let wheel = on_sound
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
    if zoom.is_some() || dragged.is_some() {
        going = None;
    }
    if let Some((from, much)) = going {
        // On its way in a sixth of a second, quick at first; closer and further by the same factor each time.
        let t = 1.0 - (-ui.input(|i| i.stable_dt).min(0.05) / 0.045).exp();
        let near = |now: f64, to: f64| now + (to - now) * f64::from(t);
        let ends = [f64::from(from), f64::from(from + much)];
        let (a, b) = (near(start, ends[0]), near(start + span, ends[1]));
        (to, wide) = (a, b - a);
        if (a - ends[0]).abs() + (b - ends[1]).abs() < 0.002 * f64::from(much) {
            (to, wide) = (ends[0], f64::from(much));
            going = None;
        }
        ui.ctx().request_repaint();
    }
    ui.data_mut(|d| match going {
        Some(going) => d.insert_temp(going_id, going),
        None => d.remove::<Going>(going_id),
    });
    let first = to.clamp(0.0, 1.0 - wide) as f32;
    state.settings.insert(old::VIEW_START, first);
    state.settings.insert(old::VIEW_SPAN, wide as f32);
    changed
}

/// How far to either side SPRAY strews the grains, as a share of the sound.
fn spray(p: &[f32]) -> f64 {
    let [a, _, b] = flags(p);
    f64::from(s::spray(p[s::G_SPREAD])) * (b - a)
}

/// The rail over the window: the grips, and the whole sound small where the window shows something else.
fn rail(p: &Painter, cx: &UiCtx, r: Rect, look: Look, module: &ModuleInstance, scene: &Scene) {
    let m = cx.m;
    let params = &module.params;
    let x = |share: f64| scene.x(r, share);
    // What is out of sight has no grip.
    let grip = |share: f64, lit: Option<Color32>| {
        let x = x(share);
        if (r.left() - 1.0..=r.right() + 1.0).contains(&x) {
            // Whole, at the ends too.
            let x = x.clamp(r.left() + m.u(0.16), r.right() - m.u(0.16));
            slim_grip(p, cx, r, x, lit);
        }
    };
    if matches!(look, Look::Turns | Look::Spectrum) {
        let small = r.shrink2(vec2(0.0, m.u(0.06)));
        let [a, _, b] = flags(params);
        wave(p, small, &scene.values(small, cx), |t| {
            let inside = (a..=b).contains(&f64::from(t));
            (gear::ink(cx, if inside { 0.32 } else { 0.14 }), 1.0)
        });
    }
    match look {
        Look::Cuts => {
            let frames = scene.sample.frames() as f64;
            for (k, &cut) in scene.slices.iter().enumerate() {
                let own = k == scene.chosen || k == scene.chosen + 1;
                grip(cut as f64 / frames, own.then_some(scene.ink));
            }
        }
        Look::Turns => grip(placed(params, params[s::C_POSITION]), Some(scene.ink)),
        Look::Grains => {
            let mid = placed(params, params[s::G_POSITION]);
            let by = spray(params);
            if by > 1e-4 {
                grip((mid - by).max(0.0), None);
                grip((mid + by).min(1.0), None);
            }
            grip(mid, Some(scene.ink));
        }
        _ => {
            let [a, l, b] = flags(params);
            if looped(params) {
                let yellow = crate::ui::main_screen::deck::loop_ink();
                let band = Rect::from_x_y_ranges(x(l)..=x(b), r.y_range());
                let band = band.intersect(r).shrink2(vec2(0.0, m.u(0.2)));
                p.rect_filled(band, m.u(0.08), yellow.gamma_multiply(0.55));
                if band.width() > m.u(2.4) {
                    gear::label(p, cx, band, MID, "LOOP", 6, Color32::from_black_alpha(220));
                }
                grip(l, Some(yellow));
            }
            grip(a, None);
            grip(b, None);
        }
    }
    if look == Look::Spectrum {
        grip(placed(params, params[s::X_POSITION]), Some(scene.ink));
        heads(p, cx, r, scene);
    }
}

/// The sound, with what START and END leave out of it dim.
fn sound(p: &Painter, cx: &UiCtx, body: Rect, params: &[f32], scene: &Scene, e: Shaped) {
    beats(p, cx, body, scene);
    let [a, _, b] = flags(params);
    // TEXTURE's grains light it, as those of GRAINS.
    let lit = lights(scene, body);
    let hot = gear::mix(scene.ink, Color32::WHITE, 0.75);
    wave(p, body, &scene.values(body, cx), |t| {
        let share = scene.share(t);
        let ink = match (a..=b).contains(&share) {
            false => scene.ink.gamma_multiply(0.25),
            true => gear::mix(scene.ink, hot, lit(t)),
        };
        (ink, if e.is_some() { left_by(&e, share) } else { 1.0 })
    });
    line_of(p, cx, body, scene, &e);
    heads(p, cx, body, scene);
}

/// The envelope of the level as the Wavetable Osc has it: its stages large and named, the sound faint behind it.
fn shape(p: &Painter, cx: &UiCtx, body: Rect, params: &[f32], scene: &Scene) {
    let m = cx.m;
    let base = body.bottom() - m.u(0.55);
    let r = body.with_min_y(body.top() + m.u(0.2)).with_max_y(base);
    wave(p, r, &scene.values(r, cx), |_| {
        (scene.ink.gamma_multiply(0.11), 1.0)
    });
    let e = Envelope::of(params, 60.0);
    let [a, h, d, rel] = e.parts;
    let sustain = e.sustain.clamp(0.0, 1.0);
    // Squeezed by square roots, so that a short attack and a long release both show.
    let held = 0.4 * (a + h + d + rel).max(0.05).sqrt();
    let wide = [a, h, d].map(f32::sqrt);
    let wide = [wide[0], wide[1], wide[2], held, rel.sqrt()];
    let total: f32 = wide.iter().sum();
    let mut ends = [0.0_f32; 6];
    for k in 0..5 {
        ends[k + 1] = ends[k] + wide[k] / total;
    }
    let at = |x: f32, v: f32| pos2(r.left() + x * r.width(), base - v * (r.height() - m.u(0.1)));
    let mut line = vec![at(0.0, 0.0), at(ends[1], 1.0), at(ends[2], 1.0)];
    let down = |t: f32| (-4.6 * t).exp();
    let steps = (1..=32).map(|k| k as f32 / 32.0);
    line.extend(steps.clone().map(|t| {
        at(
            ends[2] + t * (ends[3] - ends[2]),
            sustain + (1.0 - sustain) * down(t),
        )
    }));
    line.push(at(ends[4], sustain));
    line.extend(steps.map(|t| {
        let v = sustain * (down(t) - down(1.0)) / (1.0 - down(1.0));
        at(ends[4] + t * (1.0 - ends[4]), v)
    }));
    area(p, &line, base, scene.ink.gamma_multiply(0.3));
    let bright = gear::mix(scene.ink, Color32::WHITE, 0.6);
    p.add(gear::wire(line, 1.6 * m.t(), bright));
    let faint = Stroke::new(0.5 * m.t(), gear::ink(cx, 0.16));
    for (k, name) in ["A", "H", "D", "S", "R"].into_iter().enumerate() {
        let (from, to) = (at(ends[k], 0.0).x, at(ends[k + 1], 0.0).x);
        if k > 0 && to - from > 1.0 {
            p.vline(from, r.y_range(), faint);
        }
        if to - from > m.u(0.35) {
            let cell = Rect::from_x_y_ranges(from..=to, base..=body.bottom());
            gear::label(p, cx, cell, MID, name, 8, gear::ink(cx, 0.7));
        }
    }
}

/// The beats, when the sound has any; the bars stronger.
fn beats(p: &Painter, cx: &UiCtx, r: Rect, scene: &Scene) {
    let Some(beats) = scene.beats.filter(|&b| b * scene.view.1 <= 64.0) else {
        return;
    };
    for k in 1..beats.ceil() as usize {
        let strength = if k % 4 == 0 { 0.13 } else { 0.05 };
        let at = scene.x(r, k as f64 / beats);
        let line = Rect::from_x_y_ranges(at..=at + 0.5 * cx.m.t(), r.y_range());
        p.rect_filled(line, 0.0, gear::grid(cx, Color32::WHITE, strength));
    }
}

/// A line where each voice is.
fn heads(p: &Painter, cx: &UiCtx, r: Rect, scene: &Scene) {
    let m = cx.m;
    for (at, level) in &scene.playing.heads {
        let x = scene.x(r, f64::from(*at));
        let line = Rect::from_x_y_ranges(x - 0.5 * m.t()..=x + 0.5 * m.t(), r.y_range());
        let ink = gear::ink(cx, 1.0).gamma_multiply(0.35 + 0.65 * level.clamp(0.0, 1.0));
        p.rect_filled(line, 0.0, ink);
    }
}

/// How brightly the grains that sound light the bar at a place: each the piece it plays, as loud as it is now.
fn lights<'a>(scene: &'a Scene, r: Rect) -> impl Fn(f32) -> f32 + use<'a> {
    let least = 2.5 / f64::from(r.width());
    move |t: f32| {
        let mut most = 0.0_f32;
        for [at, long, _, level] in &scene.playing.grains {
            let x = (f64::from(*at) - scene.view.0) / scene.view.1;
            let half = (0.5 * f64::from(*long) / scene.view.1).max(least);
            let d = ((f64::from(t) - x) / half) as f32;
            if d.abs() < 1.0 {
                let shape = (0.5 + 0.5 * (std::f32::consts::PI * d).cos()).sqrt();
                most = most.max(shape * (0.4 + 0.6 * level.clamp(0.0, 1.0)));
            }
        }
        most
    }
}

/// GRAINS: the sound, brighter where grains may fall, and each that sounds lit in it.
fn grains(p: &Painter, cx: &UiCtx, body: Rect, params: &[f32], scene: &Scene) {
    let (mid, by) = (placed(params, params[s::G_POSITION]), spray(params));
    let [a, _, b] = flags(params);
    let deep = gear::shade(cx, -0.45);
    let hot = gear::mix(scene.ink, Color32::WHITE, 0.75);
    let lit = lights(scene, body);
    // Gone on by themselves, they are where the head has got to.
    let on = (scene.playing.heads.iter())
        .map(|h| f64::from(h.0))
        .collect::<Vec<_>>();
    wave(p, body, &scene.values(body, cx), |t| {
        let share = scene.share(t);
        let near = |at: f64| (share - at).abs() <= by.max(0.002);
        let base = match (a..=b).contains(&share) {
            false => 0.14,
            true if near(mid) || on.iter().any(|&at| near(at)) => 0.55,
            true => 0.28,
        };
        (
            gear::mix(gear::mix(deep, scene.ink, base), hot, lit(t)),
            1.0,
        )
    });
}

/// CYCLES: the drive through the turns, as the Wavetable Osc's: the one that is heard in front.
fn turning(
    p: &Painter,
    cx: &UiCtx,
    r: Rect,
    all: &[Vec<f32>],
    params: &[f32],
    at: f32,
    ink: Color32,
) {
    if all.is_empty() {
        return;
    }
    let last = all.len() - 1;
    let peak = (all.iter().flatten()).fold(1e-3_f32, |a, v| a.max(v.abs()));
    let wave = |z: f32| -> Vec<f32> {
        let at = z.clamp(0.0, 1.0) * last as f32;
        let (low, high) = (&all[at as usize], &all[(at.ceil() as usize).min(last)]);
        let read = |x: f32| {
            let x = x.rem_euclid(1.0) * POINTS as f32;
            let (i, f) = (x as usize % POINTS, x.fract());
            let of = |t: &[f32]| t[i] + (t[(i + 1) % POINTS] - t[i]) * f;
            of(low) + (of(high) - of(low)) * at.fract()
        };
        (0..=168)
            .map(|q| s::picture::turn(params, &read, q as f32 / 168.0) / peak)
            .collect()
    };
    let r = r.with_min_y(r.top() + cx.m.u(0.2));
    super::super::wavetable_osc::drive(p, cx, r, &wave, at, ink);
}

/// SPECTRAL: what comes out of the voices now, by its height; the sound's own dim behind it, and alone while nothing plays.
fn spectrum(p: &Painter, cx: &UiCtx, r: Rect, own: &[f32], live: &[f32], ink: Color32) {
    let n = count(r, cx);
    let step = r.width() / n.max(1) as f32;
    let [low, high] = s::BARS_HZ;
    let place = |hz: f32| (hz / low).ln() / (high / low).ln();
    let read = |of: &[f32], at: f32| {
        let at = at.clamp(0.0, (of.len() - 1) as f32);
        let (i, f) = (at as usize, at.fract());
        of[i] + (of[(i + 1).min(of.len() - 1)] - of[i]) * f
    };
    for k in 0..n {
        let t = (k as f32 + 0.5) / n as f32;
        let x = (r.left() + t * r.width(), step);
        let floor = (r.bottom(), 0.86 * r.height());
        let hz = low * (high / low).powf(t);
        let still = read(own, (hz / 20.0).log(1000.0) * own.len() as f32 - 0.5);
        let dim = if live.is_empty() { 0.4 } else { 0.13 };
        gear::wave_bar(p, x, floor, (0.0, 0.8 * still), ink.gamma_multiply(dim));
        if !live.is_empty() {
            let v = read(live, t * live.len() as f32 - 0.5).max(1e-5);
            let v = ((20.0 * v.log10() + 60.0) / 60.0).clamp(0.0, 1.0);
            gear::wave_bar(p, x, floor, (0.0, v), ink);
        }
    }
    for (hz, word) in [(100.0, "100"), (1000.0, "1K"), (10_000.0, "10K")] {
        let mid = pos2(r.left() + place(hz) * r.width(), r.top() + cx.m.u(0.55));
        let at = Rect::from_center_size(mid, vec2(cx.m.u(1.6), cx.m.u(0.5)));
        gear::label(p, cx, at, MID, word, 6, gear::ink(cx, 0.35));
    }
}

/// The slices: each a field with its number and its key under the sound, the chosen one lit in a frame.
fn cuts(
    p: &Painter,
    cx: &UiCtx,
    (field, body): (Rect, Rect),
    module: &ModuleInstance,
    state: &PanelState,
    scene: &Scene,
    e: Shaped,
) {
    let m = cx.m;
    let ink = scene.ink;
    let white = gear::ink(cx, 0.95);
    let c4 = state.flags.get(flag::OCTAVE_OFFSET) == Some(&1);
    let root = (module.params[s::ROOT] * 127.0).round() as usize;
    let data = module_data(module);
    let frames = scene.sample.frames() as f64;
    // The slices that sound light up.
    let sounding = |part: &Range<usize>| {
        let inside = |at: f32| part.contains(&((f64::from(at) * frames) as usize));
        (scene.playing.heads.iter())
            .filter(|(at, _)| inside(*at))
            .fold(0.0_f32, |a, (_, level)| a.max(level.clamp(0.0, 1.0)))
    };
    // Under the line with the name.
    let field = field.with_min_y(field.top() + m.u(NAME_H + 0.05));
    let body = body
        .with_min_y(field.top() + m.u(0.1))
        .with_max_y(field.bottom() - m.u(0.5));
    for k in 0..scene.slices.len() {
        let part = scene.slice(k);
        let (a, b) = (
            scene.x(field, part.start as f64 / frames),
            scene.x(field, part.end as f64 / frames),
        );
        if b < field.left() || a > field.right() {
            continue;
        }
        let gap = m.u(0.05).min(0.2 * (b - a));
        let slot = Rect::from_x_y_ranges(a + gap..=b - gap, field.y_range());
        let own = k == scene.chosen;
        let light = if own { 0.32 } else { 0.1 } + 0.25 * sounding(&part);
        p.rect_filled(slot, m.u(0.14), ink.gamma_multiply(light));
        if own {
            let line = Stroke::new(m.t(), white);
            p.rect_stroke(slot, m.u(0.14), line, StrokeKind::Inside);
        }
    }
    let share_of = |frame: f64| frame / frames;
    wave(p, body, &scene.values(body, cx), |t| {
        let share = scene.share(t);
        let frame = (share * frames) as usize;
        let k = scene.slices.partition_point(|&s| s <= frame);
        let Some(k) = k.checked_sub(1) else {
            return (ink.gamma_multiply(0.2), 1.0);
        };
        let part = scene.slice(k);
        let set = data.settings_of(k);
        let (lo, hi, a, b) = old::slice_edges(part.start as u32, part.end as u32, &set);
        let (f, lo, hi) = (frame as f32, lo as f32, hi as f32);
        let rise = |d: f32, long: f32| match long <= 0.0 {
            true => 1.0,
            false => (d / long).clamp(0.0, 1.0),
        };
        let own = k == scene.chosen;
        if f < lo || f > hi || data.fx_of(k).chance <= 0.0 {
            return (ink.gamma_multiply(0.18), 1.0);
        }
        let heard = rise(f - lo, a) * rise(hi - f, b) * set.gain;
        let heard = if own && e.is_some() {
            heard * left_by(&e, share)
        } else {
            heard
        };
        (
            if own {
                gear::mix(ink, Color32::WHITE, 0.3)
            } else {
                ink
            },
            heard,
        )
    });
    line_of(p, cx, body, scene, &e);
    // Numbers, keys and what is done to them lie over the sound, as much of it as there is room for.
    for k in 0..scene.slices.len() {
        let part = scene.slice(k);
        let (a, b) = (
            scene.x(field, share_of(part.start as f64)),
            scene.x(field, share_of(part.end as f64)),
        );
        if b < field.left() || a > field.right() {
            continue;
        }
        let slot = Rect::from_x_y_ranges(a..=b, field.y_range()).shrink2(vec2(m.u(0.13), 0.0));
        let own = k == scene.chosen;
        let number = (k + 1).to_string();
        let tag = Rect::from_min_size(
            slot.min + vec2(0.0, m.u(0.08)),
            vec2(
                m.u(0.62).max(gear::width(p, cx, &number, 7.0) + m.u(0.2)),
                m.u(0.58),
            ),
        );
        if tag.width() <= slot.width() {
            let ground = if own { ink } else { gear::shade(cx, 0.12) };
            p.rect_filled(tag, m.u(0.1), ground);
            let ink = if own {
                Color32::from_black_alpha(220)
            } else {
                white
            };
            gear::label(p, cx, tag, MID, &number, 7, ink);
        }
        if let Some(mark) = slices::mark(&data.settings_of(k), &data.fx_of(k)) {
            let right = tag
                .with_min_x(tag.right() + m.u(0.1))
                .with_max_x(slot.right());
            if gear::width(p, cx, &mark, 7.0) <= right.width() {
                gear::label(p, cx, right, RIGHT, &mark, 7, gear::ink(cx, 0.8));
            }
        }
        let key = u8::try_from(root + k).ok().filter(|&k| k < 128);
        let key = key.map_or_else(String::new, |key| {
            crate::ui::keyboard::key_name(key, true, c4)
        });
        let foot = slot.with_min_y(slot.bottom() - m.u(0.6));
        if gear::width(p, cx, &key, 6.0) <= foot.width() {
            let ink = gear::ink(cx, if own { 0.95 } else { 0.6 });
            gear::label(p, cx, foot, MID, &key, 6, ink);
        }
    }
    heads(p, cx, body, scene);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The envelope stands over the sound in its own time: a second of attack is a second of the sound.
    #[test]
    fn the_envelope_is_true_to_scale() {
        let mut p = s::DEFAULTS;
        (p[s::ATTACK], p[s::SUSTAIN], p[s::DECAY]) = (0.6, 0.5, 0.3);
        let attack = envelope_seconds(0.6);
        let e = Envelope::of(&p, 20.0);
        assert!((e.at(0.5 * attack) - 0.5).abs() < 1e-3);
        assert!((e.at(attack) - 1.0).abs() < 1e-3);
        assert!((e.at(10.0) - 0.5).abs() < 0.02);
        let release = envelope_seconds(p[s::RELEASE]);
        assert!((e.held + release - 20.0).abs() < 1e-3);
        assert!(e.at(20.0) < 0.01);
    }

    /// Which window belongs to a way to play, and to the pages that have their own.
    #[test]
    fn every_way_has_its_window() {
        let mut p = s::DEFAULTS;
        let mut of = |mode: usize, page: usize, cut: f32| {
            p[s::MODE] = s::place(mode, s::MODES.len());
            p[s::SLICE] = cut;
            look(&p, page, 8)
        };
        assert!(of(s::REPITCH, PLAY, 0.0) == Look::Sound);
        assert!(of(s::CYCLES, FORM, 0.0) == Look::Turns);
        assert!(of(s::SPECTRAL, PITCH, 0.0) == Look::Spectrum);
        assert!(of(s::GRAINS, FILTER, 0.0) == Look::Grains);
        assert!(of(s::GRAINS, AMP, 0.0) == Look::Sound);
        assert!(of(s::GRAINS, SLICE, 1.0) == Look::Cuts);
        assert!(of(s::REPITCH, PLAY, 1.0) == Look::Cuts);
        assert!(of(s::GRAINS, PLAY, 1.0) == Look::Grains);
    }
}
