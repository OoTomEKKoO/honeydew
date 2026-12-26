//! The audio editor's `WARP` and `SLICE` pages, the last two entries of its lane list: the same waveform, with markers or
//! slices over it in place of the envelope. What they do is a [`ClipEdit`], a plan that leaves the file alone; the
//! controls under the transport bar work on it too ([`crate::ui::sample_row`]).
//!
//! - **Hits.** The onsets of the clip's sample, found on a worker once per sample ([`Tools::follow`]), at the page's
//!   Sensitivity: the places to pin and to cut.
//! - **`SLICE`.** The clip shows cut at its hits (or at the grid) as soon as the page opens; the song takes the slices
//!   with the first thing done to one. A tap on a slice picks and plays it; its flag drags its start, onto a hit or a
//!   line where one is near; held, the slice lifts off and drops between two others.
//! - **`WARP`.** The band over the waveform holds the markers. A dot is a hit: a tap pins it, a drag pins it and moves
//!   it at once. A tap on an empty place of the band sets a marker there. A marker near a line of the grid is drawn to
//!   it; while one moves, a loupe beside the finger shows it eight times as wide, and how early or late it is.
//! - Everywhere else one finger scrolls, as on the envelope lanes.
//! - Positions are shares of the clip (`dst` where it sounds, `src` in its source); a reversed clip shows them mirrored.

use std::sync::mpsc::{Receiver, TryRecvError};
use std::sync::{Arc, Weak};

use honeydew_audio::clip_edit::{ClipEdit, MAX_ITEMS, Slice, WarpMode};
use honeydew_audio::sample::SampleData;
use honeydew_audio::sample_edit::peaks;
use honeydew_audio::slicer::Onsets;

use super::*;
use crate::metrics::FontSize;
use crate::song::clip_ops::{self, Steps};
use crate::ui::sample_row::{CUT_STEPS, DEFAULT_SENS, Page, SliceRow, WarpRow, on_ink};
use crate::ui::widgets;

/// The marker band's height, and how far under it a touch still counts for it, U.
const BAND: f32 = 2.0;
const BAND_REACH: f32 = 0.5;
/// A slice's flag, U.
const FLAG: egui::Vec2 = egui::vec2(1.0, 1.4);
/// How near (U) a touch finds a marker or a flag, and a dragged one a line or a hit.
const NEAR: f32 = 0.75;
const MAGNET: f32 = 0.35;
/// The loupe: its size, U, and how much wider it shows the waveform.
const LENS: egui::Vec2 = egui::vec2(9.0, 7.0);
const LENS_ZOOM: f32 = 8.0;

/// The two pages.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tool {
    Warp,
    Slice,
}

/// What a press on the waveform took.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Grab {
    /// A marker, by its place in the list.
    Pin(usize),
    /// A hit that has no marker, at this source place.
    Hit(f64),
    /// An empty place of the band.
    Band(f64),
    /// The start of this slice.
    Cut(usize),
    Slice(usize),
    Nothing,
}

#[derive(Debug, Default)]
enum Touch {
    #[default]
    Idle,
    Press {
        at: Pos2,
        since: f64,
        grab: Grab,
    },
    /// The scroller has it.
    Pan,
    /// Marker `index` of the preview moves; the finger went down `from` it.
    Pin {
        index: usize,
        from: f32,
    },
    /// The start of slice `index` of `plan` moves.
    Cut {
        index: usize,
        from: f32,
        plan: ClipEdit,
    },
    /// Slice `index` is in the air at `at`.
    Lift {
        index: usize,
        at: Pos2,
    },
}

type Finding = (Weak<SampleData>, Receiver<Onsets>);

/// The pages' state: what is picked and how the clip is cut, for the clip the editor shows.
pub struct Tools {
    /// Cut at the grid, every [`CUT_STEPS`] `step`, not at the hits.
    pub grid: bool,
    pub step: usize,
    /// The Sensitivity of the hits.
    pub sens: f32,
    /// The picked slice or marker.
    pub picked: Option<usize>,
    /// A slice to play as soon as its render is there: its place in the clip.
    pub audition: Option<(f64, f64)>,
    /// How long that has waited for its render, in seconds.
    pub waited: f32,
    /// The slice that sounds alone: its place in the picture, and since when.
    pub lit: Option<((f64, f64), f64)>,
    owner: Option<(At, Tool)>,
    onsets: Option<(Weak<SampleData>, Onsets)>,
    finding: Option<Finding>,
    /// The hits at `sens` (its bits), as shares of the source.
    hits: Vec<f64>,
    hits_at: Option<u32>,
    touch: Touch,
    /// The plan as a drag would leave it.
    preview: Option<ClipEdit>,
}

impl Default for Tools {
    fn default() -> Self {
        Self {
            grid: false,
            step: 3,
            sens: DEFAULT_SENS,
            waited: 0.0,
            picked: None,
            audition: None,
            lit: None,
            owner: None,
            onsets: None,
            finding: None,
            hits: Vec::new(),
            hits_at: None,
            touch: Touch::Idle,
            preview: None,
        }
    }
}

/// How the shares of a clip lie on the screen.
#[derive(Clone, Copy)]
pub(super) struct Scale {
    axis: TimeAxis,
    /// The clip's length in beats.
    end: f64,
    rev: bool,
}

impl Scale {
    pub(super) fn new(axis: TimeAxis, wave: Wave) -> Self {
        Self {
            axis,
            end: wave.end(),
            rev: wave.reversed,
        }
    }

    fn x(self, dst: f64) -> f32 {
        let d = if self.rev { 1.0 - dst } else { dst };
        self.axis.x(d * self.end * f64::from(PPQ))
    }

    fn dst(self, x: f32) -> f64 {
        let d = self.axis.tick(x) / f64::from(PPQ) / self.end;
        if self.rev { 1.0 - d } else { d }
    }

    /// The part `place` of the clip, left to right.
    fn span(self, place: (f64, f64)) -> (f32, f32) {
        let (a, b) = (self.x(place.0), self.x(place.1));
        (a.min(b), a.max(b))
    }

    /// The line of a grid of `beats` nearest to `dst`.
    fn line(self, dst: f64, beats: f64) -> f64 {
        let d = if self.rev { 1.0 - dst } else { dst };
        let line = (d * self.end / beats).round() * beats / self.end;
        if self.rev { 1.0 - line } else { line }
    }
}

/// The waveform columns of an edited sample, as [`columns`] of a plain one: each from the part of the source that plays
/// there, at the level of its slice.
pub fn edit_columns(
    samples: &[f32],
    summary: &[(f32, f32)],
    wave: Wave,
    edit: &ClipEdit,
    left: f64,
    beats_per_px: f64,
    width: usize,
) -> Vec<(f32, f32)> {
    let mut cols = vec![(0.0, 0.0); width];
    let end = wave.end();
    let step = beats_per_px / end;
    // A reversed clip plays the render backwards: its columns are the mirrored range's, in reverse.
    let first = match wave.reversed {
        true => 1.0 - left / end - width as f64 * step,
        false => left / end,
    };
    if !(step.is_finite() && step > 0.0) {
        return cols;
    }
    for span in edit.spans() {
        let (o0, o1) = span.out;
        let column = |o: f64| (((o - first) / step).ceil().max(0.0) as usize).min(width);
        let (a, b) = (column(o0), column(o1));
        if a >= b || o1 <= o0 {
            continue;
        }
        let slope = (span.src.1 - span.src.0) / (o1 - o0) * wave.frames as f64;
        let src = |o: f64| span.src.0 * wave.frames as f64 + (o - o0) * slope;
        let at = |i: usize| first + i as f64 * step;
        let fpp = slope.abs() * step;
        let mut part = if slope >= 0.0 {
            peaks(samples, summary, fpp, src(at(a)), b - a)
        } else {
            let mut part = peaks(samples, summary, fpp, src(at(b)).max(0.0), b - a);
            part.reverse();
            part
        };
        for (i, p) in part.iter_mut().enumerate() {
            let t = ((at(a + i) - o0) / (o1 - o0)) as f32;
            let level = span.level.0 + (span.level.1 - span.level.0) * t;
            *p = (p.0 * level, p.1 * level);
        }
        cols[a..b].copy_from_slice(&part);
    }
    if wave.reversed {
        cols.reverse();
    }
    cols
}

/// So many hits make a sample a beat.
const BEAT_HITS: usize = 3;

/// Whether `slot` plays its sample stretched or pitched as a whole.
pub fn stretched(slot: &SamplerSlot) -> bool {
    let f = &slot.file;
    f.stretch_mode != 0 && f.stretch_ratio != 1.0 || f.pitch_semitones != 0.0
}

/// The plan `edit` as a slot keeps it: none where it does nothing.
pub fn kept(edit: ClipEdit) -> Option<Box<ClipEdit>> {
    let idle = edit.pins.is_empty()
        && edit.slices.is_empty()
        && edit.mode == WarpMode::default()
        // Tones picked for a beat.
        && edit.hits.len() < BEAT_HITS
        && edit.tighten == 0.0
        && edit.swing == 0.0;
    (!idle).then(|| Box::new(edit))
}

impl Tools {
    /// Which page the lane list's entry `lane` is.
    pub fn of(lane: usize) -> Option<Tool> {
        match lane {
            3 => Some(Tool::Warp),
            4 => Some(Tool::Slice),
            _ => None,
        }
    }

    /// Goes on with clip `at` on `tool`: another clip or page drops what was picked and any gesture. Finds the hits of its
    /// `sample` on a worker the first time, and at a new Sensitivity.
    pub fn follow(&mut self, at: At, tool: Tool, sample: &Arc<SampleData>, ctx: &egui::Context) {
        if self.owner != Some((at, tool)) {
            self.owner = Some((at, tool));
            self.picked = None;
            self.audition = None;
            self.end_touch();
        }
        let is = |w: &Weak<SampleData>| std::ptr::eq(w.as_ptr(), Arc::as_ptr(sample));
        if !self.onsets.as_ref().is_some_and(|(w, _)| is(w)) {
            self.hits_at = None;
            self.hits.clear();
            if !self.finding.as_ref().is_some_and(|(w, _)| is(w)) {
                let of = sample.clone();
                let job = move || Onsets::of(&of);
                let found = crate::ui::views::preset_picker::spawn(job);
                self.finding = Some((Arc::downgrade(sample), found));
            }
            if let Some((w, found)) = self.finding.take() {
                match found.try_recv() {
                    Ok(onsets) => self.onsets = Some((w, onsets)),
                    Err(TryRecvError::Empty) => {
                        self.finding = Some((w, found));
                        ctx.request_repaint();
                    }
                    // Its worker died: no hits, rather than one after the other.
                    Err(TryRecvError::Disconnected) => {}
                }
            }
        }
        if let Some((_, onsets)) = self.onsets.as_ref().filter(|(w, _)| is(w))
            && self.hits_at != Some(self.sens.to_bits())
        {
            self.hits_at = Some(self.sens.to_bits());
            let frames = sample.frames().max(1) as f64;
            let starts = onsets.starts(sample, f64::from(self.sens.max(0.01)), MAX_ITEMS - 1);
            self.hits = starts.into_iter().map(|f| f as f64 / frames).collect();
        }
    }

    /// The hits are found (of the sample last followed).
    pub fn ready(&self) -> bool {
        self.hits_at.is_some()
    }

    pub fn hits(&self) -> &[f64] {
        &self.hits
    }

    /// A drag ends without a result (a pinch, a lost focus, the editor closing).
    pub(super) fn end_touch(&mut self) {
        self.touch = Touch::Idle;
        self.preview = None;
    }

    /// The plan the page works on: `slot`'s, with the hits found, and on `SLICE` the slices the clip would be cut into
    /// where the song holds none yet.
    pub fn plan(&self, slot: &SamplerSlot, tool: Tool, end_beats: f64) -> ClipEdit {
        let mut edit = slot.file.edit.as_deref().cloned().unwrap_or_default();
        if self.ready() {
            edit.hits.clone_from(&self.hits);
        }
        // A clip nothing was done to yet is warped as what it is: a beat keeps its attacks.
        if slot.file.edit.is_none() && !stretched(slot) && edit.hits.len() >= BEAT_HITS {
            edit.mode = WarpMode::Beats;
        }
        if tool == Tool::Slice && edit.slices.is_empty() {
            self.cut(&mut edit, end_beats);
        }
        edit
    }

    /// Cuts `edit` as the page is set: at the hits, or at the grid.
    pub fn cut(&self, edit: &mut ClipEdit, end_beats: f64) {
        if !self.grid {
            return clip_ops::cut_at(edit, &self.hits);
        }
        let step = CUT_STEPS[self.step.min(CUT_STEPS.len() - 1)].0 / end_beats;
        if !(step.is_finite() && step > 0.0) {
            return;
        }
        let lines = (1..MAX_ITEMS).map(|k| k as f64 * step);
        let cuts: Vec<f64> = (lines.take_while(|&d| d < 1.0))
            .map(|d| edit.unwarped(d))
            .collect();
        clip_ops::cut_at(edit, &cuts);
    }

    /// The grid `TIGHTEN` pulls to: sixteenths, or the grid size set.
    pub fn steps(snap: Snap, end_beats: f64) -> Steps {
        let ticks = snap.size.ticks().unwrap_or(f64::from(PPQ) / 4.0);
        Steps {
            step: ticks / f64::from(PPQ) / end_beats,
        }
    }

    /// What the panel shows of the page `tool`.
    pub fn page(&self, slot: &SamplerSlot, tool: Tool, end_beats: f64, tempo: f64) -> Page {
        let plan = self.plan(slot, tool, end_beats);
        match tool {
            Tool::Warp => Page::Warp(WarpRow {
                picked: self.picked.is_some_and(|i| i < plan.pins.len()),
                pins: plan.pins.iter().filter(|p| p.hand).count(),
                warped: !plan.pins.is_empty() || plan.tighten > 0.0 || plan.swing > 0.0,
                mode: plan.mode,
                bpm: (stretch_of(slot) * tempo) as f32,
                tighten: plan.tighten,
                swing: plan.swing,
                sens: self.sens,
                hits: self.hits.len(),
            }),
            Tool::Slice => Page::Slice(SliceRow {
                grid: self.grid,
                step: self.step,
                sens: self.sens,
                count: plan.slices.len(),
                edited: slot
                    .file
                    .edit
                    .as_ref()
                    .is_some_and(|e| !e.slices.is_empty()),
                picked: self.picked.and_then(|i| plan.slices.get(i)).copied(),
            }),
        }
    }

    /// The plan to draw, a drag's while one goes on.
    pub(super) fn shown(&self, plan: &ClipEdit) -> ClipEdit {
        self.preview.as_ref().unwrap_or(plan).clone()
    }

    /// What a press at `p` takes.
    fn grab(&self, tool: Tool, plan: &ClipEdit, s: Scale, f: &Frame, p: Pos2, m: &Metrics) -> Grab {
        let near = m.u(NEAR);
        let nearest = |xs: &mut dyn Iterator<Item = (usize, f32)>| {
            xs.map(|(i, x)| (i, (x - p.x).abs()))
                .filter(|(_, d)| *d <= near)
                .min_by(|a, b| a.1.total_cmp(&b.1))
        };
        match tool {
            Tool::Warp => {
                if p.y > f.grid.top() + m.u(BAND + BAND_REACH) {
                    return Grab::Nothing;
                }
                let pin = nearest(&mut plan.pins.iter().map(|q| s.x(q.dst)).enumerate());
                let hit = nearest(&mut plan.hits.iter().map(|&h| s.x(plan.warped(h))).enumerate());
                match (pin, hit) {
                    // A marker covers the hit it sits on.
                    (Some((i, a)), Some((_, b))) if a <= b + m.u(0.1) => Grab::Pin(i),
                    (Some((i, _)), None) => Grab::Pin(i),
                    (_, Some((i, _))) if plan.hits[i] > 0.0 => Grab::Hit(plan.hits[i]),
                    _ => {
                        let d = s.dst(p.x);
                        match (0.0..=1.0).contains(&d) {
                            true => Grab::Band(plan.unwarped(d)),
                            false => Grab::Nothing,
                        }
                    }
                }
            }
            Tool::Slice => {
                let places = plan.places();
                if p.y <= f.grid.top() + m.u(FLAG.y + BAND_REACH) {
                    // The flag stands right of the slice's left edge, which is its start (its end on a reversed clip).
                    let flag = places.iter().enumerate().rev().find(|(_, place)| {
                        let x = s.span(**place).0;
                        p.x >= x - near / 2.0 && p.x <= x + m.u(FLAG.x)
                    });
                    if let Some((i, _)) = flag {
                        return Grab::Cut(i);
                    }
                }
                let d = s.dst(p.x);
                let at = |place: &(f64, f64)| (place.0..place.1).contains(&d);
                (places.iter().position(at)).map_or(Grab::Nothing, Grab::Slice)
            }
        }
    }

    /// `dst` drawn to the nearest of the grid's lines (`snap` ticks, if on) and of `others` that is [`MAGNET`] near.
    fn drawn(
        dst: f64,
        s: Scale,
        snap: Option<f64>,
        others: &mut dyn Iterator<Item = f64>,
        m: &Metrics,
    ) -> f64 {
        let line = snap.map(|g| s.line(dst, g / f64::from(PPQ)));
        others
            .chain(line)
            .map(|d| (d, (s.x(d) - s.x(dst)).abs()))
            .filter(|(_, far)| *far <= m.u(MAGNET))
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map_or(dst, |(d, _)| d)
    }

    /// Where a slice dropped at `x` goes: before this one of the list.
    fn slot_at(plan: &ClipEdit, s: Scale, x: f32) -> usize {
        let d = s.dst(x);
        let places = plan.places();
        (places.iter())
            .position(|&(a, b)| d < (a + b) / 2.0)
            .unwrap_or(places.len())
    }

    /// Touches on the waveform (module docs). Returns the new plan of a finished gesture.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn input(
        &mut self,
        ui: &Ui,
        grid: &Response,
        scroller: &mut Scroller,
        tool: Tool,
        plan: &ClipEdit,
        (s, f): (Scale, &Frame),
        snap: Option<f64>,
        m: &Metrics,
    ) -> Option<ClipEdit> {
        let now = ui.input(|i| i.time);
        let down = primary_down_live(ui, grid.id);
        let (pressed, pos, multi) = ui.input(|i| {
            let p = &i.pointer;
            (
                p.primary_pressed(),
                p.interact_pos(),
                i.multi_touch().is_some(),
            )
        });
        let stale = !down && ui.input(|i| i.pointer.primary_down());
        if multi || stale || ui.input(|i| !i.focused || crate::ui::focus_lost(i)) {
            self.end_touch();
            return None;
        }
        if pressed
            && grid.is_pointer_button_down_on()
            && let Some(at) = pos
        {
            let grab = self.grab(tool, plan, s, f, at, m);
            self.touch = Touch::Press {
                at,
                since: now,
                grab,
            };
            // A marker and a cut are the finger's at once; anything else scrolls until it is held.
            if !matches!(grab, Grab::Pin(_) | Grab::Hit(_) | Grab::Cut(_)) {
                scroller.claim();
            }
        }
        if !matches!(self.touch, Touch::Idle) {
            ui.ctx().request_repaint();
        }
        let u = m.u(1.0);
        if down {
            let p = pos?;
            if let Touch::Press { at, since, grab } = self.touch {
                let moved = gesture::left_calm(at, Some(p), u);
                let long = gesture::is_long(now - since);
                match grab {
                    Grab::Pin(_) | Grab::Hit(_) if moved => {
                        let mut edit = plan.clone();
                        let index = match grab {
                            Grab::Pin(i) => Some(i),
                            Grab::Hit(src) => clip_ops::pin(&mut edit, src),
                            _ => None,
                        };
                        self.touch = match index {
                            Some(index) => {
                                self.picked = Some(index);
                                let from = at.x - s.x(edit.pins[index].dst);
                                self.preview = Some(edit);
                                Touch::Pin { index, from }
                            }
                            None => Touch::Pan,
                        };
                    }
                    Grab::Cut(index) if moved => {
                        let plan = plan.clone();
                        let from = at.x - s.span(plan.places()[index]).0;
                        self.touch = Touch::Cut { index, from, plan };
                    }
                    Grab::Cut(index) | Grab::Slice(index) if long && plan.slices.len() > 1 => {
                        scroller.yield_touch();
                        crate::haptics::step(ui.ctx(), true);
                        self.picked = None;
                        self.touch = Touch::Lift { index, at: p };
                    }
                    _ if moved => self.touch = Touch::Pan,
                    _ => {}
                }
            }
            match &mut self.touch {
                Touch::Pin { index, from } => {
                    let (index, x) = (*index, p.x - *from);
                    if let Some(edit) = &mut self.preview {
                        let was = edit.pins[index].dst;
                        let dst = Self::drawn(s.dst(x), s, snap, &mut std::iter::empty(), m);
                        clip_ops::move_pin(edit, index, dst);
                        // A tick as it lands on a line.
                        let now = edit.pins[index].dst;
                        if now != was && dst != s.dst(x) {
                            crate::haptics::step(ui.ctx(), false);
                        }
                    }
                }
                Touch::Cut { index, from, plan } => {
                    let x = p.x - *from;
                    self.preview = Some(moved_cut(plan, *index, x, s, snap, m));
                }
                Touch::Lift { at, .. } => *at = p,
                _ => {}
            }
            return None;
        }
        let touch = std::mem::take(&mut self.touch);
        let preview = self.preview.take();
        match touch {
            Touch::Press { grab, .. } => match grab {
                Grab::Slice(i) | Grab::Cut(i) => {
                    self.picked = Some(i);
                    self.audition = plan.places().get(i).copied();
                    None
                }
                Grab::Pin(i) => {
                    self.picked = (self.picked != Some(i)).then_some(i);
                    None
                }
                Grab::Hit(src) | Grab::Band(src) => {
                    let mut edit = plan.clone();
                    self.picked = clip_ops::pin(&mut edit, src);
                    self.picked.map(|_| edit)
                }
                Grab::Nothing => {
                    self.picked = None;
                    None
                }
            },
            Touch::Pin { .. } | Touch::Cut { .. } => preview.filter(|e| e != plan),
            Touch::Lift { index, at } => {
                let before = Self::slot_at(plan, s, at.x);
                let mut edit = plan.clone();
                let to = clip_ops::reorder(&mut edit, index, before);
                self.picked = Some(to);
                (edit.slices != plan.slices).then_some(edit)
            }
            Touch::Pan | Touch::Idle => None,
        }
    }

    /// The page's parts over the waveform: the slices with their flags, or the band with its markers.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn paint(
        &self,
        painter: &Painter,
        cx: &UiCtx,
        tool: Tool,
        plan: &ClipEdit,
        (s, f): (Scale, &Frame),
        (source, wave): (&Waveform, Wave),
        snap: Option<f64>,
        (ink, tempo): (Color32, f64),
    ) {
        match tool {
            Tool::Slice => self.paint_slices(painter, cx, plan, (s, f), (source, wave), ink),
            Tool::Warp => {
                self.paint_pins(painter, cx, plan, (s, f), ink);
                if let Touch::Pin { index, .. } = self.touch
                    && let Some(pin) = plan.pins.get(index)
                {
                    let at = (s, f, pin.dst, snap);
                    paint_lens(painter, cx, plan, at, (source, wave), ink, tempo);
                }
            }
        }
    }

    fn paint_slices(
        &self,
        painter: &Painter,
        cx: &UiCtx,
        plan: &ClipEdit,
        (s, f): (Scale, &Frame),
        (source, wave): (&Waveform, Wave),
        ink: Color32,
    ) {
        let (m, colors) = (cx.m, &cx.theme.colors);
        let (u, g) = (m.u(1.0), f.grid);
        let (text, back) = (colors.text.to_color32(), colors.background.to_color32());
        let lifted = match self.touch {
            Touch::Lift { index, at } => Some((index, at)),
            _ => None,
        };
        let places = plan.places();
        let gear = crate::ui::sheet::styled(cx);
        // Numbered as they lie on the screen.
        let n = places.len();
        let shown = places.iter().zip(&plan.slices).enumerate();
        for (i, (place, slice)) in shown {
            let (x0, x1) = s.span(*place);
            if x1 < g.left() || x0 > g.right() {
                continue;
            }
            let number = if s.rev { n - i } else { i + 1 };
            let r = Rect::from_x_y_ranges(x0..=x1, g.y_range());
            let picked = self.picked == Some(i);
            if lifted.is_some_and(|(l, _)| l == i) {
                painter.rect_filled(r, 0.0, back);
                continue;
            }
            if gear {
                // Plates beside each other: the picked one lit, with a light rim.
                let air = (0.04 * u).min(r.width() * 0.2);
                let plate = r.shrink2(egui::vec2(air, 0.12 * u));
                let round = (0.2 * u).min(plate.width() * 0.3);
                let (fill, rim) = match picked {
                    true => (ink.gamma_multiply(0.24), text),
                    false => (
                        text.gamma_multiply(if number % 2 == 1 { 0.04 } else { 0.08 }),
                        text.gamma_multiply(0.1),
                    ),
                };
                painter.rect_filled(plate, round, fill);
                let rim = Stroke::new(m.u(if picked { 0.06 } else { 0.03 }).max(1.0), rim);
                painter.rect_stroke(plate, round, rim, egui::StrokeKind::Inside);
            } else if picked {
                painter.rect_filled(r, 0.0, ink.gamma_multiply(0.28));
            } else if number % 2 == 1 {
                painter.rect_filled(r, 0.0, text.gamma_multiply(0.05));
            }
            // A repeat's restarts.
            for k in 1..slice.repeat {
                let x = x0 + (x1 - x0) * f32::from(k) / f32::from(slice.repeat);
                let line = [pos2(x, g.top() + 1.6 * u), pos2(x, g.bottom())];
                let stroke = Stroke::new(m.u(0.04).max(1.0), ink);
                painter.extend(Shape::dashed_line(&line, stroke, 0.2 * u, 0.2 * u));
            }
            let (fill, on) = if picked {
                (ink, on_ink(ink))
            } else if slice.mute {
                (text.gamma_multiply(0.35), back)
            } else {
                (text, back)
            };
            if gear {
                // Its number in a small plate, where it has the room.
                let tag = Rect::from_min_size(
                    pos2(x0 + 0.2 * u, g.top() + 0.3 * u),
                    egui::vec2(0.85 * u, 0.75 * u),
                );
                if tag.right() + 0.1 * u < x1 {
                    let plate = match picked {
                        true => ink,
                        false => widgets::gear::shade(cx, 0.12),
                    };
                    painter.rect_filled(tag, 0.14 * u, plate);
                    let strong = if slice.mute { 0.35 } else { 0.9 };
                    let color = if picked {
                        on
                    } else {
                        text.gamma_multiply(strong)
                    };
                    let font = m.font_id_pt(if number > 99 { 6.0 } else { 8.0 });
                    let center = egui::Align2::CENTER_CENTER;
                    painter.text(tag.center(), center, number, font, color);
                }
            } else {
                painter.vline(x0, g.y_range(), Stroke::new(m.u(0.06).max(1.0), fill));
            }
            // A flag no wider than its slice, its number only where it has the room.
            let flag = Rect::from_min_size(
                pos2(x0, g.top()),
                egui::vec2(FLAG.x * u, FLAG.y * u).min(egui::vec2(x1 - x0, f32::INFINITY)),
            );
            if !gear {
                painter.rect_filled(flag, 0.12 * u, fill);
            }
            if !gear && flag.width() > 0.55 * u {
                let font = m.font_id_pt(if number > 99 { 6.0 } else { 8.0 });
                let center = egui::Align2::CENTER_CENTER;
                painter.text(flag.center(), center, number, font, on);
            }
            let notes = notes(slice);
            if !notes.is_empty() && x1 - x0 > 0.8 * u {
                let font = m.font_id(FontSize::Pt8);
                let galley = painter.layout_no_wrap(notes, font, text);
                if galley.size().x < x1 - x0 {
                    let at = pos2(
                        (x0 + x1 - galley.size().x) / 2.0,
                        g.bottom() - 0.4 * u - galley.size().y,
                    );
                    let tag = Rect::from_min_size(at, galley.size()).expand(0.15 * u);
                    painter.rect_filled(tag, 0.15 * u, back.gamma_multiply(0.75));
                    painter.galley(at, galley, text);
                }
            }
        }
        let Some((index, at)) = lifted else {
            return;
        };
        // The place it drops to, and the slice itself under the finger.
        let before = Self::slot_at(plan, s, at.x);
        let edge = places.get(before).map_or(1.0, |p| p.0);
        painter.vline(s.x(edge), g.y_range(), Stroke::new(m.u(0.2), ink));
        let Some(&place) = places.get(index) else {
            return;
        };
        let (x0, x1) = s.span(place);
        let size = egui::vec2((x1 - x0).clamp(1.5 * u, 8.0 * u), g.height() * 0.6);
        let air = Rect::from_center_size(pos2(at.x, g.center().y), size);
        let corner = 0.3 * u;
        let shade = Color32::from_black_alpha(130);
        painter.rect_filled(air.translate(egui::vec2(0.2, 0.3) * u), corner, shade);
        let body = mix(colors.background, colors.menu_fill, 0.6).to_color32();
        painter.rect_filled(air, corner, body);
        painter.rect_filled(air, corner, ink.gamma_multiply(0.35));
        let inner = air.shrink(0.15 * u);
        let left = if s.rev { 1.0 - place.1 } else { place.0 } * s.end;
        let beats = (place.1 - place.0) * s.end;
        paint_part(painter, plan, (source, wave), (left, beats), inner, text, m);
        painter.rect_stroke(
            air,
            corner,
            Stroke::new(m.u(0.08), ink),
            egui::StrokeKind::Outside,
        );
    }

    fn paint_pins(
        &self,
        painter: &Painter,
        cx: &UiCtx,
        plan: &ClipEdit,
        (s, f): (Scale, &Frame),
        ink: Color32,
    ) {
        let (m, colors) = (cx.m, &cx.theme.colors);
        let (u, g) = (m.u(1.0), f.grid);
        let text = colors.text.to_color32();
        let band = g.with_max_y(g.top() + BAND * u);
        let gear = crate::ui::sheet::styled(cx);
        if gear {
            let well = band.shrink2(egui::vec2(0.1 * u, 0.15 * u));
            widgets::gear::glass(painter, cx, well, 0.2 * u);
        } else {
            painter.rect_filled(band, 0.0, Color32::from_black_alpha(110));
        }
        let y = band.center().y;
        let seen = |x: f32| x > g.left() - u && x < g.right() + u;
        let dim = text.gamma_multiply(0.6);
        for &hit in &plan.hits {
            let x = s.x(plan.warped(hit));
            if seen(x) {
                painter.circle_filled(pos2(x, y), 0.17 * u, dim);
                let tick = band.bottom()..=band.bottom() + 0.5 * u;
                painter.vline(x, tick, Stroke::new(m.u(0.05).max(1.0), dim));
            }
        }
        // How much each part is stretched, where there is room to say so.
        if !plan.pins.is_empty() {
            let ends = [(1.0, 1.0)];
            let mut last = (0.0, 0.0);
            for (src, dst) in plan.pins.iter().map(|p| (p.src, p.dst)).chain(ends) {
                let (x0, x1) = s.span((last.1, dst));
                let percent = (dst - last.1) / (src - last.0) * 100.0;
                let visible = (x0.max(g.left()), x1.min(g.right()));
                if visible.1 - visible.0 > 2.4 * u && (percent - 100.0).abs() >= 0.5 {
                    let at = pos2((visible.0 + visible.1) / 2.0, band.bottom() + 0.9 * u);
                    let font = m.font_id(FontSize::Pt8);
                    let center = egui::Align2::CENTER_CENTER;
                    painter.text(at, center, format!("{percent:.0} %"), font, text);
                }
                last = (src, dst);
            }
        }
        for (i, pin) in plan.pins.iter().enumerate() {
            let x = s.x(pin.dst);
            if !seen(x) {
                continue;
            }
            let picked = self.picked == Some(i);
            // A marker of `TIGHTEN`'s is smaller and paler than the hand's.
            let (color, r, w) = match (picked, pin.hand) {
                (true, _) => (ink, 0.55, 0.09),
                (_, true) => (text, 0.42, 0.07),
                _ => (text.gamma_multiply(0.75), 0.28, 0.04),
            };
            if gear {
                // A flag standing on its line; `TIGHTEN`'s are smaller and quiet.
                let k = if pin.hand || picked { 1.0 } else { 0.7 };
                let line = text.gamma_multiply(if picked { 1.0 } else { 0.6 * k });
                painter.vline(x, y..=g.bottom(), Stroke::new(m.u(0.045).max(1.0), line));
                let (half, top, low) = (0.4 * k * u, y - 0.55 * k * u, y + 0.2 * k * u);
                let points = vec![
                    pos2(x - half, top),
                    pos2(x + half, top),
                    pos2(x + half, low),
                    pos2(x, low + 0.45 * k * u),
                    pos2(x - half, low),
                ];
                let fill = match pin.hand || picked {
                    true => ink,
                    false => widgets::gear::shade(cx, 0.2),
                };
                let rim = Stroke::new(m.u(if picked { 0.09 } else { 0.045 }), line);
                painter.add(Shape::convex_polygon(points, fill, rim));
                continue;
            }
            painter.vline(x, y..=g.bottom(), Stroke::new(m.u(w).max(1.0), color));
            painter.circle_filled(pos2(x, y), r * u, color);
        }
    }
}

/// What is done to a slice, as it is written on it.
fn notes(s: &Slice) -> String {
    let mut notes = Vec::new();
    if s.mute {
        return "MUTE".to_owned();
    }
    if s.repeat > 1 {
        notes.push(format!("x{}", s.repeat));
    }
    if s.pitch != 0.0 {
        notes.push(format!("{:+.0}", s.pitch));
    }
    if s.reverse {
        notes.push("REV".to_owned());
    }
    notes.join(" ")
}

/// `plan` with the left edge of slice `index` dragged to `x`: the cut between it and the slice of the source before it.
fn moved_cut(
    plan: &ClipEdit,
    index: usize,
    x: f32,
    s: Scale,
    snap: Option<f64>,
    m: &Metrics,
) -> ClipEdit {
    let mut edit = plan.clone();
    let (place, slice) = (plan.places()[index], plan.slices[index]);
    // The left edge on the screen is the slice's start, on a reversed clip its end. It moves as far as the finger does,
    // wherever the slice plays: a way in the clip's time is the same way in the warped source.
    let (edge, own) = match s.rev {
        true => (place.1, plan.warped(slice.end)),
        false => (place.0, plan.warped(slice.start)),
    };
    let hits = |h: &f64| edge + plan.warped(*h) - own;
    let dst = Tools::drawn(s.dst(x), s, snap, &mut plan.hits.iter().map(hits), m);
    let to = plan.unwarped((own + dst - edge).clamp(0.0, 1.0));
    // The cut at a slice's end is the start of the source's next one.
    let cut = match s.rev {
        true => plan.slices.iter().position(|o| o.start == slice.end),
        false => Some(index),
    };
    if let Some(cut) = cut {
        clip_ops::move_cut(&mut edit, cut, to);
    }
    edit
}

/// The clip's `beats` from beat `left` on as a waveform filling `area`.
fn paint_part(
    painter: &Painter,
    plan: &ClipEdit,
    (source, wave): (&Waveform, Wave),
    (left, beats): (f64, f64),
    area: Rect,
    ink: Color32,
    m: &Metrics,
) {
    let px = 1.0 / m.ppp();
    let width = (area.width() * m.ppp()).floor().max(0.0) as usize;
    let step = beats / width.max(1) as f64;
    let mut mesh = Mesh::default();
    let rows = wave_rows(area, source.data.right.is_some());
    for ((samples, summary), &row) in source.channels().zip(&rows) {
        let cols = edit_columns(samples, summary, wave, plan, left, step, width);
        for (i, peak) in cols.into_iter().enumerate() {
            let x = m.round_px(area.left()) + i as f32 * px;
            add_column(&mut mesh, x, peak, row, px, ink);
        }
    }
    painter.add(mesh);
}

/// The loupe beside the finger: the waveform about the marker at `dst`, the grid's line it is nearest to, and how early
/// or late the marker is.
fn paint_lens(
    painter: &Painter,
    cx: &UiCtx,
    plan: &ClipEdit,
    (s, f, dst, snap): (Scale, &Frame, f64, Option<f64>),
    source: (&Waveform, Wave),
    ink: Color32,
    tempo: f64,
) {
    let (m, colors) = (cx.m, &cx.theme.colors);
    let (u, g, text) = (m.u(1.0), f.grid, colors.text.to_color32());
    let x = s.x(dst);
    let size = (LENS * u).min(egui::vec2(g.width() * 0.6, g.height() - (BAND + 1.0) * u));
    if size.y < 3.0 * u {
        return;
    }
    // On the side with more room.
    let left = if x - g.left() > g.right() - x {
        (x - u - size.x).max(g.left() + 0.2 * u)
    } else {
        (x + u).min(g.right() - 0.2 * u - size.x)
    };
    let lens = Rect::from_min_size(pos2(left, g.top() + (BAND + 0.7) * u), size);
    let corner = 0.4 * u;
    let shade = Color32::from_black_alpha(130);
    painter.rect_filled(lens.translate(egui::vec2(0.15, 0.25) * u), corner, shade);
    painter.rect_filled(lens, corner, colors.menu_fill.to_color32());
    let inner = lens.shrink2(egui::vec2(0.15 * u, 1.2 * u));
    painter.rect_filled(inner, 0.0, colors.background.to_color32());
    let beat = |dst: f64| if s.rev { 1.0 - dst } else { dst } * s.end;
    let width = f64::from(inner.width() / (s.axis.beat_w * LENS_ZOOM));
    let from = beat(dst) - width / 2.0;
    let wave_ink = mix(colors.text, colors.background, 0.35).to_color32();
    paint_part(painter, plan, source, (from, width), inner, wave_ink, m);
    let step = snap.map_or(0.25, |g| g / f64::from(PPQ));
    let line = beat(s.line(dst, step));
    let at = |b: f64| inner.left() + inner.width() * ((b - from) / width) as f32;
    if (from..=from + width).contains(&line) {
        let x = at(line);
        let stroke = Stroke::new(m.u(0.07).max(1.0), text);
        let line = [pos2(x, inner.top()), pos2(x, inner.bottom())];
        painter.extend(Shape::dashed_line(&line, stroke, 0.25 * u, 0.2 * u));
    }
    let mark = Stroke::new(m.u(0.1).max(1.0), ink);
    painter.vline(at(beat(dst)), inner.y_range(), mark);
    let ms = (beat(dst) - line) * 60_000.0 / tempo;
    let says = match ms.round() {
        0.0 => "ON THE LINE".to_owned(),
        ms if ms > 0.0 => format!("{ms:.0} ms LATE"),
        ms => format!("{:.0} ms EARLY", -ms),
    };
    painter.text(
        pos2(lens.center().x, lens.bottom() - 0.6 * u),
        egui::Align2::CENTER_CENTER,
        says,
        m.font_id(FontSize::Pt10),
        text,
    );
    let line_beat = (line + 1e-6).max(0.0);
    let named = format!(
        "BEAT {:.0}.{:.0}",
        line_beat.floor() + 1.0,
        (line_beat.fract() * 4.0).floor() + 1.0
    );
    painter.text(
        pos2(lens.center().x, lens.top() + 0.6 * u),
        egui::Align2::CENTER_CENTER,
        named,
        m.font_id(FontSize::Pt8),
        text.gamma_multiply(0.7),
    );
}
