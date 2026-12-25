//! The roll's lower block (owner, `prototypes/midi/7_block.png`), in the look and with the parts of the drum editor's
//! ([`crate::ui::block`]): `EDIT` works on the chosen notes (on all of them while none is chosen), `VALUES` shows every
//! note's velocity or pan under the grid's columns, `GENERATE` writes new ones ([`super::ideas`]).
//!
//! **`EDIT`.** The window shows the notes' velocities; its three handles raise and lower the beginning, the middle and the
//! end of the chosen ones, each fading into the others, so that what they had among each other stays. The knobs move the
//! notes as they were when the first of them was turned ([`Shape`]): turned back, everything is back; each turn is one
//! undo step. They stand at rest again once other notes are chosen or anything else changed the clip.

use eframe::egui::{Color32, Id, Pos2, Rect, Sense, Stroke, Ui, pos2, vec2};

use super::notes::{
    Humanize, humanize, project_scale, quantize_selected, remove_selected, shift_notes, sort,
    stretch_notes, targets, toggle_slide, transpose_range,
};
use super::{
    BEAT, Menu, PianoRoll, PianoRollAction, edited, look, note, note_clipboard, set_note_clipboard,
};
use crate::haptics;
use crate::song::{Event, Song};
use crate::ui::UiCtx;
use crate::ui::block::{self, Key, Knob};

/// The pages, by their place in the tabs.
pub(super) const EDIT: usize = 0;
pub(super) const VALUES: usize = 1;
pub(super) const GENERATE: usize = 2;
pub(super) const TABS: [&str; 3] = ["EDIT", "VALUES", "GENERATE"];

/// `EDIT`'s knobs, in their order.
const VELOCITY: usize = 0;
const PAN: usize = 1;
const PITCH: usize = 2;
const LENGTH: usize = 3;
const TIMING: usize = 4;
const HUMAN: usize = 5;
/// Their rest.
const REST: [f32; 6] = [0.5, 0.5, 0.5, 0.5, 0.5, 0.0];
/// How far `PITCH` reaches, in semitones; `LENGTH`, in steps of [`LENGTH_STEP`] ticks; and `TIMING`, in ticks.
const PITCH_REACH: f32 = 24.0;
const LENGTH_REACH: f32 = 32.0;
const LENGTH_STEP: f64 = 16.0;
const TIMING_REACH: f32 = 64.0;

/// What `EDIT`'s knobs and handles do to the notes, from the notes as they found them.
#[derive(Clone, Debug)]
pub(super) struct Shape {
    base: Vec<Event>,
    sel: Vec<bool>,
    /// The clip and the selection as it left them: anything else ends it.
    left: (Vec<Event>, Vec<bool>),
    knobs: [f32; 6],
    /// How far each handle raised the velocities, −1…1.
    bend: [f32; 3],
    seed: u64,
}

impl Shape {
    fn new(events: &[Event], sel: &[bool], seed: u64) -> Self {
        Self {
            base: events.to_vec(),
            sel: sel.to_vec(),
            left: (events.to_vec(), sel.to_vec()),
            knobs: REST,
            bend: [0.0; 3],
            seed,
        }
    }

    /// The notes and their selection as the knobs and the handles say.
    fn shaped(&self) -> (Vec<Event>, Vec<bool>) {
        let which = targets(&self.base, &self.sel);
        let k = &self.knobs;
        let mut events = stretch_notes(&self.base, &which, length_ticks(k[LENGTH]), 1.0);
        // A note never shorter than a 1/32 for it, but one that already was stays as it is.
        for ((e, was), _) in (events.iter_mut().zip(&self.base))
            .zip(&which)
            .filter(|p| *p.1)
        {
            if let (Event::Note { len_beats, .. }, Event::Note { len_beats: was, .. }) = (e, was) {
                *len_beats = len_beats.max(was.min(LENGTH_STEP / BEAT));
            }
        }
        let mut events = shift_notes(&events, &which, timing_ticks(k[TIMING]), semis(k[PITCH]));
        let span = span(&self.base, &which);
        let (dv, dp) = (510.0 * (k[VELOCITY] - 0.5), 254.0 * (k[PAN] - 0.5));
        for ((e, was), _) in (events.iter_mut().zip(&self.base))
            .zip(&which)
            .filter(|p| *p.1)
        {
            let at = note(was).map_or(0.0, |n| place(n.0, span));
            let bend: f32 = (self.bend.iter().zip(weights(at)))
                .map(|(b, w)| b * w)
                .sum();
            if let Event::Note { velocity, pan, .. } = e {
                let v = f32::from(*velocity) + dv + 255.0 * bend;
                if dv != 0.0 || bend != 0.0 {
                    *velocity = v.round().clamp(1.0, 255.0) as u8;
                }
                if dp != 0.0 {
                    *pan = (f32::from(*pan) + dp).round().clamp(0.0, 254.0) as u8;
                }
            }
        }
        if k[HUMAN] > 0.0 {
            let a = f64::from(k[HUMAN]);
            let s = Humanize {
                timing: 0.06 * a,
                length: 0.2 * a,
                velocity: 0.16 * a,
                ..Humanize::default()
            };
            events = humanize(&events, &which, &s, self.seed);
        }
        let mut sel = self.sel.clone();
        sort(&mut events, &mut sel);
        (events, sel)
    }
}

fn semis(v: f32) -> i32 {
    ((v - 0.5) * 2.0 * PITCH_REACH).round() as i32
}

fn length_ticks(v: f32) -> f64 {
    f64::from(((v - 0.5) * 2.0 * LENGTH_REACH).round()) * LENGTH_STEP
}

fn timing_ticks(v: f32) -> f64 {
    f64::from(((v - 0.5) * 2.0 * TIMING_REACH).round())
}

/// The flagged notes' first and last start, in ticks.
fn span(events: &[Event], which: &[bool]) -> (f64, f64) {
    let at = || {
        (events.iter().zip(which))
            .filter(|p| *p.1)
            .filter_map(|(e, _)| note(e).map(|n| n.0))
    };
    let (lo, hi) = (at().fold(f64::MAX, f64::min), at().fold(f64::MIN, f64::max));
    if lo <= hi { (lo, hi) } else { (0.0, 0.0) }
}

/// Where tick `at` lies in `span`, 0…1; one start alone is its middle.
fn place(at: f64, (lo, hi): (f64, f64)) -> f32 {
    match hi > lo {
        true => ((at - lo) / (hi - lo)) as f32,
        false => 0.5,
    }
}

/// How much each handle moves a note at `t`: they fade into each other and always add up to 1.
fn weights(t: f32) -> [f32; 3] {
    [
        (1.0 - 2.0 * t).max(0.0),
        1.0 - (2.0 * t - 1.0).abs(),
        (2.0 * t - 1.0).max(0.0),
    ]
}

/// The velocities the handles stand at, 0…1: the notes' means round their places.
fn stands(events: &[Event], which: &[bool]) -> Option<[f32; 3]> {
    let span = span(events, which);
    let mut sums = [[0.0f32; 2]; 3];
    for (e, _) in events.iter().zip(which).filter(|p| *p.1) {
        if let (Some((pos, ..)), &Event::Note { velocity, .. }) = (note(e), e) {
            for (sum, w) in sums.iter_mut().zip(weights(place(pos, span))) {
                sum[0] += w * f32::from(velocity) / 255.0;
                sum[1] += w;
            }
        }
    }
    let all: f32 = sums.iter().map(|s| s[1]).sum();
    let mean = sums.iter().map(|s| s[0]).sum::<f32>() / all;
    (all > 0.0).then(|| sums.map(|[v, w]| if w > 0.05 { v / w } else { mean }))
}

/// `ticks` as notes read them: `1/8`, `3/16`, whole bars of four beats as `1`.
fn fraction(ticks: f64) -> String {
    let (mut n, mut d) = ((ticks.abs() / LENGTH_STEP).round() as u32, 32u32);
    while d > 1 && n % 2 == 0 && n > 0 {
        (n, d) = (n / 2, d / 2);
    }
    match (n, d) {
        (0, _) => "0".into(),
        (n, 1) => n.to_string(),
        (n, d) => format!("{n}/{d}"),
    }
}

fn signed(v: f64, text: String) -> String {
    match v {
        v if v > 0.0 => format!("+{text}"),
        v if v < 0.0 => format!("-{text}"),
        _ => text,
    }
}

impl PianoRoll {
    /// The chosen notes' count and all notes', for the block's label.
    pub(super) fn counted(&self, events: &[Event]) -> String {
        let all = events.iter().filter(|e| note(e).is_some()).count();
        let chosen = self.selected.iter().filter(|s| **s).count();
        let s = if all == 1 { "" } else { "s" };
        match chosen {
            0 => format!("{all} note{s}"),
            n => format!("{n} of {all} note{s}"),
        }
    }

    /// The `EDIT` page in `page`; `grid` is the snap grid in ticks, `ink` the channel's calm colour.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn edit_page(
        &mut self,
        ui: &mut Ui,
        cx: &UiCtx,
        (id, page): (Id, Rect),
        grid: f64,
        now: Option<f64>,
        ink: Color32,
        song: &mut Song,
        actions: &mut Vec<PianoRollAction>,
    ) {
        let m = cx.m;
        let events = self.clip(song).map_or(Vec::new(), |c| c.events.clone());
        let kept = |s: &Shape| s.left.0 == events && s.left.1 == self.selected;
        if !self.shape.as_ref().is_some_and(kept) {
            self.shape = None;
        }
        let mut room = block::area(page, m);
        let keys = block::row(&mut room, block::KEYS_H, m);
        let knobs = block::row(&mut room, block::KNOBS_H, m);
        let none = !events.iter().any(|e| note(e).is_some()) || self.recording;

        // What a finger asks of the notes: a new shape, and whether it let go.
        let mut asked: Option<Shape> = None;
        let mut done = false;
        let seed = ui.input(|i| i.time).to_bits();
        let fresh = |roll: &Self| {
            (roll.shape.clone()).unwrap_or_else(|| Shape::new(&events, &roll.selected, seed))
        };
        block::window(ui, cx, room, |ui, inner| {
            let out = self.velocities(ui, cx, (id, inner), (&events, none), now, ink, song);
            if let Some((k, bend)) = out.0 {
                let mut shape = fresh(self);
                shape.bend[k] = bend;
                asked = Some(shape);
            }
            done |= out.1;
        });

        let at = self.shape.as_ref().map_or(REST, |s| s.knobs);
        let which = targets(&events, &self.selected);
        let base = self.shape.as_ref().map_or(&events, |s| &s.base);
        let reach = transpose_range(base, &targets(base, &self.selected));
        let tick_ms = 60_000.0 / song.tempo_bpm.max(1.0) / BEAT;
        let velocity = |v: f32| format!("{:+.0} %", 200.0 * (v - 0.5)).replace("+0 %", "0 %");
        let pan = |v: f32| match (200.0 * (v - 0.5)).round() as i32 {
            0 => "center".to_owned(),
            p if p < 0 => format!("{} L", -p),
            p => format!("{p} R"),
        };
        let pitch = |v: f32| super::offset_label(semis(v).clamp(reach.0.min(0), reach.1.max(0)));
        let length = |v: f32| signed(length_ticks(v), fraction(length_ticks(v)));
        let timing = |v: f32| {
            let ms = timing_ticks(v) * tick_ms;
            signed(ms, format!("{:.0} ms", ms.abs()))
        };
        let human = |v: f32| format!("{:.0} %", 100.0 * v);
        let texts: [&dyn Fn(f32) -> String; 6] =
            [&velocity, &pan, &pitch, &length, &timing, &human];
        const NAMES: [&str; 6] = ["VELOCITY", "PAN", "PITCH", "LENGTH", "TIMING", "HUMAN"];
        let cells: [Knob; 6] = std::array::from_fn(|k| Knob {
            name: NAMES[k],
            value: at[k],
            default: REST[k],
            text: texts[k],
            steps: None,
            off: false,
        });
        let turned = block::knobs(ui, cx, (id.with("edit knobs"), knobs), &cells, ink, none);
        if let Some((k, v)) = turned.to {
            let mut shape = asked.take().unwrap_or_else(|| fresh(self));
            // A step of the notes' own is felt.
            let step = |v: f32| match k {
                PITCH => f64::from(semis(v)),
                LENGTH => length_ticks(v),
                _ => 0.0,
            };
            if step(v) != step(shape.knobs[k]) {
                haptics::fine(ui.ctx());
            }
            shape.knobs[k] = v;
            asked = Some(shape);
        }
        done |= turned.done;
        if let Some(mut shape) = asked
            && let Some(clip) = self.clip_mut(song)
        {
            let (events, sel) = shape.shaped();
            if clip.events != events {
                clip.events.clone_from(&events);
                edited(actions, false);
            }
            self.selected.clone_from(&sel);
            shape.left = (events, sel);
            self.shape = Some(shape);
        }
        if done && self.shape.is_some() {
            let bpb = song.time_sig.bar_beats();
            if let Some(clip) = self.clip_mut(song) {
                clip.fit_loop(bpb);
            }
            edited(actions, true);
        }

        let slides = (events.iter().zip(&which))
            .filter(|p| *p.1)
            .all(|(e, _)| matches!(e, Event::Note { slide: true, .. }));
        let clipboard = !note_clipboard(ui.ctx()).is_empty();
        let chosen = self.selected.contains(&true);
        let key = |name, disabled| Key {
            disabled,
            ..Key::new(name)
        };
        let row = [
            key("QUANT", none),
            key("SCALE", none),
            key("SLICE", none),
            Key {
                on: slides && !none,
                ..key("SLIDE", none)
            },
            key("COPY", none),
            key("PASTE", !clipboard || self.recording),
            key("DELETE", !chosen || self.recording),
            key("MORE", none),
        ];
        let tapped = block::keys(ui, cx, (id.with("edit keys"), keys), &row, ink);
        if let Some((k, at)) = tapped {
            self.edit_key(ui, row[k].name, at, grid, now, song, actions);
        }
    }

    /// A tap on one of `EDIT`'s keys, at `at`.
    #[allow(clippy::too_many_arguments)]
    fn edit_key(
        &mut self,
        ui: &Ui,
        name: &str,
        at: Pos2,
        grid: f64,
        now: Option<f64>,
        song: &mut Song,
        actions: &mut Vec<PianoRollAction>,
    ) {
        match name {
            "SCALE" => return self.menu = Some(Menu::Scale(at)),
            "SLICE" => return self.menu = Some(Menu::Slice(at)),
            "MORE" => return self.menu = Some(Menu::More(at)),
            "PASTE" => {
                // At the playhead, where the copied notes' lowest first note keeps its key.
                let notes = note_clipboard(ui.ctx());
                let first = (notes.iter().filter_map(note))
                    .min_by(|a, b| a.0.total_cmp(&b.0).then(a.2.cmp(&b.2)));
                if let Some((.., key)) = first {
                    self.cursor = (now.unwrap_or(0.0), key);
                    let snap = self.snap.on.then_some(grid);
                    self.paste(ui.ctx(), song, snap, 1.0, actions);
                }
                return;
            }
            _ => {}
        }
        let bpb = song.time_sig.bar_beats();
        let chosen = self.selected.clone();
        let Some(clip) = self.clip_mut(song) else {
            return;
        };
        let before = clip.events.clone();
        let mut which = targets(&clip.events, &chosen);
        match name {
            "QUANT" => {
                quantize_selected(&mut clip.events, &mut which, grid);
                // All of them were meant while none was chosen: none is after it.
                self.selected = match chosen.contains(&true) {
                    true => which,
                    false => vec![false; clip.events.len()],
                };
                clip.fit_loop(bpb);
                actions.push(PianoRollAction::Resync);
                return;
            }
            "SLIDE" => {
                // All of them get the flag of the first, turned.
                let first = (before.iter().zip(&which)).find(|p| *p.1).map(|p| p.0);
                let on = matches!(first, Some(Event::Note { slide: true, .. }));
                for (e, w) in before.iter().zip(which.iter_mut()) {
                    *w &= matches!(e, Event::Note { slide, .. } if *slide == on);
                }
                toggle_slide(&mut clip.events, &which);
                self.remembered.slide = !on;
            }
            "COPY" => {
                let copied: Vec<Event> = (before.iter().zip(&which))
                    .filter(|(e, w)| **w && note(e).is_some())
                    .map(|(e, _)| *e)
                    .collect();
                set_note_clipboard(ui.ctx(), copied);
                return;
            }
            _ => {
                let mut sel = chosen;
                remove_selected(&mut clip.events, &mut sel);
                self.selected = sel;
                clip.fit_loop(bpb);
            }
        }
        let clip_events = self.clip(song).map_or(&[][..], |c| &c.events);
        if clip_events != before {
            edited(actions, true);
        }
    }

    /// The window of `EDIT`: every note of the clip as a bar as high as its velocity, the chosen ones bright, with the
    /// three handles over them. Returns the handle a finger moves with the bend it gives, and whether it let go.
    #[allow(clippy::too_many_arguments)]
    fn velocities(
        &mut self,
        ui: &mut Ui,
        cx: &UiCtx,
        (id, inner): (Id, Rect),
        (events, none): (&[Event], bool),
        now: Option<f64>,
        ink: Color32,
        song: &Song,
    ) -> (Option<(usize, f32)>, bool) {
        let m = cx.m;
        let sig = song.time_sig;
        let bar = BEAT * f64::from(sig.bar_beats());
        let end = (self.clip(song)).map_or(bar, |c| (c.loop_len_beats * BEAT).max(1.0));
        let x = |tick: f64| inner.left() + (tick / end) as f32 * inner.width();
        let y = |v: f32| inner.bottom() - v * inner.height();
        let painter = ui.painter().clone();
        let faint = Color32::from_white_alpha(9);
        painter.rect_filled(inner, 0.0, faint);
        let step = [1.0, 2.0, 4.0, 8.0, 16.0, 32.0, 64.0]
            .map(|n| n * BEAT)
            .into_iter()
            .find(|s| (s / end) as f32 * inner.width() > m.u(1.2))
            .unwrap_or(bar);
        let lines = (1..).map(|k| f64::from(k) * step).take_while(|t| *t < end);
        for tick in lines {
            let line = Stroke::new(m.t() * 0.5, Color32::from_white_alpha(28));
            painter.vline(x(tick), inner.y_range(), line);
        }
        let which = targets(events, &self.selected);
        for (e, on) in events.iter().zip(&which) {
            let (Some((pos, len, _)), &Event::Note { velocity, .. }) = (note(e), e) else {
                continue;
            };
            let w = ((len / end) as f32 * inner.width() - m.t()).clamp(m.u(0.1), m.u(0.45));
            let v = f32::from(velocity) / 255.0;
            let r = Rect::from_x_y_ranges(x(pos)..=x(pos) + w, y(v)..=inner.bottom());
            let sounds = now.is_some_and(|now| (pos..pos + len).contains(&now));
            let light = cx.theme.colors.text.to_color32();
            let fill = match (on, sounds) {
                (_, true) => crate::ui::widgets::gear::mix(ink, light, 0.6),
                (true, _) => ink,
                (false, _) => look::tone(cx, ink, 20),
            };
            painter.rect_filled(r.intersect(inner), m.t(), fill);
        }
        let Some(stands) = stands(events, &which).filter(|_| !none) else {
            return (None, false);
        };
        let span = span(events, &which);
        let ends = [x(span.0), x((span.0 + span.1) / 2.0), x(span.1)];
        // Never on each other, wherever the chosen notes are.
        let gap = m.u(1.5);
        let half = ((ends[2] - ends[0]) / 2.0).max(gap);
        let mid = ends[1].clamp(
            inner.left() + half,
            (inner.right() - half).max(inner.left() + half),
        );
        let xs = [mid - half, mid, mid + half];
        // While one is held it stays under its finger, though the notes' mean has met their limit.
        let hold = id.with("held handle");
        let mut held: Option<(usize, f32, f32)> = ui.data(|d| d.get_temp(hold));
        let area = ui.interact(
            inner.expand(m.u(0.3)),
            id.with("bend"),
            Sense::click_and_drag(),
        );
        let (mut out, mut done) = (None, false);
        let finger = area.interact_pointer_pos();
        if area.drag_started()
            && let Some(p) = ui.input(|i| i.pointer.press_origin())
        {
            let k = (0..3).min_by(|a, b| (xs[*a] - p.x).abs().total_cmp(&(xs[*b] - p.x).abs()));
            let k = k.unwrap_or(1);
            let bend = self.shape.as_ref().map_or(0.0, |s| s.bend[k]);
            held = Some((k, p.y, bend));
            haptics::play(ui.ctx(), haptics::Kind::DragStart);
        }
        if let (Some((k, from, bend)), Some(p)) = (held, finger)
            && area.dragged()
        {
            let to = bend + (from - p.y) / inner.height().max(1.0);
            out = Some((k, to.clamp(-1.0, 1.0)));
        }
        if held.is_some() && !area.is_pointer_button_down_on() {
            (held, done) = (None, true);
            haptics::play(ui.ctx(), haptics::Kind::DragEnd);
        }
        ui.data_mut(|d| match held {
            Some(h) => d.insert_temp(hold, h),
            None => d.remove::<(usize, f32, f32)>(hold),
        });
        let points: Vec<Pos2> = (xs.iter().zip(stands))
            .map(|(&x, v)| pos2(x, y(v)))
            .collect();
        let line = Stroke::new(m.u(0.06), crate::ui::widgets::gear::ink(cx, 0.85));
        painter.add(eframe::egui::Shape::line(points.clone(), line));
        for (k, p) in points.into_iter().enumerate() {
            block::handle(ui, cx, p, ink, held.is_some_and(|h| h.0 == k));
        }
        (out, done)
    }

    /// The project's scale by its name, over `SCALE`'s menu.
    pub(super) fn scale_note(song: &Song) -> String {
        let (root, _) = project_scale(song);
        let name = crate::song::scales::SCALES
            .get(crate::song::scales::scale_from_stored(song.key_scale))
            .copied()
            .unwrap_or_default();
        format!("{} {name}", super::compose::KEYS[usize::from(root % 12)])
    }
}

/// A row's room as the window's margin leaves it, for the pages that share the grid's columns.
pub(super) fn sunk(page: Rect, m: &crate::metrics::Metrics) -> Rect {
    page.shrink2(vec2(0.0, m.u(0.12)))
}
