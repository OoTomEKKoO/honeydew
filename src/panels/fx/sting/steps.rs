//! Sting's steps, in the three places they are shown: to be edited (SEQ), to see what DICE made of them, and turned over by
//! FLIP with what is written behind it.
//!
//! On SEQ the chosen row says what a finger does, and the whole field is its target:
//!
//! - RHYTHM: a tap sets a step or takes it away, a swipe does the same to all it passes. What a silent step was comes back.
//! - NOTE: a tap sets a note where the finger is or takes it away; dragged to the side the note gets longer, over its
//!   neighbours, which come back while the finger does; up and down it changes its pitch, a finger's width per note, however
//!   thin the rows are.
//! - ACCENT: bars, as high as the accent is strong.
//! - SLIDE: a tap, or a swipe over several.
//! - ROLL: every tap one hit more, and back to one; a swipe gives its hits to all it passes.

use eframe::egui::{Painter, Pos2, Shape};
use honeydew_audio::sting_line::{self as line, Pattern, STEPS, Step};

use super::*;

/// The names of the notes, in U.
const KEYS_W: f32 = 1.15;
/// The fewest rows shown.
const MIN_ROWS: usize = 9;
/// How far a finger goes for one note of the scale, in U.
const PITCH_STEP: f32 = 0.85;

/// Whether step `i` is held on into the next one, which is the same note.
fn joined(p: &Pattern, length: usize, i: usize) -> bool {
    i + 1 < length && p[i].on && p[i + 1].on && p[i].degree == p[i + 1].degree && p[i].tie
}

/// The first and the last step of the note that sounds in step `i`.
fn run_at(p: &Pattern, length: usize, i: usize) -> Option<(usize, usize)> {
    if i >= length || !p[i].on {
        return None;
    }
    let (mut from, mut to) = (i, i);
    while from > 0 && joined(p, length, from - 1) {
        from -= 1;
    }
    while joined(p, length, to) {
        to += 1;
    }
    Some((from, to))
}

/// Makes the note of steps `from` … `to` end in step `end` instead: steps it gives up fall silent, steps it takes over sound
/// as it does. Its slide stays at its end.
fn resize(p: &mut Pattern, (from, to): (usize, usize), end: usize) {
    if end == to {
        return;
    }
    let (note, last) = (p[from], p[to]);
    for (k, step) in p.iter_mut().enumerate().take(end.max(to) + 1).skip(from) {
        *step = if k > end {
            Step::REST
        } else {
            Step {
                accent: if k == from { note.accent } else { 0 },
                slide: last.slide && k == end,
                tie: k < end,
                hits: if from == end { note.hits } else { 1 },
                ..note
            }
        };
    }
}

/// The lowest degree and how many rows to show for the notes of `patterns`, in a scale with `degrees` notes, `octave` of
/// them in each: all of them, and no fewer than `least`. It begins at a key note, so that the picture does not move under
/// the finger with every note that is set.
fn span(
    patterns: &[&Pattern],
    length: usize,
    (degrees, octave): (usize, usize),
    least: usize,
) -> (usize, usize) {
    let notes = || {
        (patterns.iter().flat_map(|p| &p[..length]))
            .filter(|s| s.on)
            .map(|s| usize::from(s.degree))
    };
    let (low, high) = (notes().min().unwrap_or(0), notes().max().unwrap_or(0));
    if high < least {
        return (0, least);
    }
    let low = low - low % octave.max(1);
    let rows = (high + 1 - low).max(least);
    (low.min(degrees.max(rows) - rows), rows)
}

/// Where the cells lie. The rows are fractions while the picture glides to another range.
#[derive(Clone, Copy)]
struct Field {
    rect: Rect,
    low: f32,
    rows: f32,
}

impl Field {
    fn step_w(&self) -> f32 {
        self.rect.width() / STEPS as f32
    }
    fn row_h(&self) -> f32 {
        self.rect.height() / self.rows
    }
    fn column(&self, x: f32) -> usize {
        (((x - self.rect.left()) / self.step_w()).max(0.0) as usize).min(STEPS - 1)
    }
    fn degree_at(&self, y: f32) -> usize {
        ((self.rect.bottom() - y) / self.row_h() + self.low).max(0.0) as usize
    }
    /// The cell of step `s` (it may lie between two) in `degree`'s row.
    fn cell(&self, s: f32, degree: f32) -> Rect {
        let top = self.rect.bottom() - self.row_h() * (degree - self.low + 1.0);
        let at = pos2(self.rect.left() + self.step_w() * s, top);
        Rect::from_min_size(at, vec2(self.step_w(), self.row_h()))
    }
    fn whole_column(&self, s: usize) -> Rect {
        let left = self.rect.left() + self.step_w() * s as f32;
        Rect::from_x_y_ranges(left..=left + self.step_w(), self.rect.y_range())
    }
}

/// What the finger is doing. The pattern as it was when it went down is kept, so that a note that is drawn over others and
/// back again leaves them as they were.
#[derive(Clone, Copy)]
enum Hold {
    /// NOTE: down on a step, not moved yet.
    Down { at: Pos2, step: usize },
    Note {
        at: Pos2,
        run: (usize, usize),
        start: Pattern,
        /// To the side (the length), or up and down (the pitch); the first move decides.
        sideways: bool,
    },
    /// Another row: every step it passes gets this.
    Paint(u8),
}

/// What step `i` has in `row`.
fn state(p: &Pattern, row: usize, i: usize) -> u8 {
    match row {
        line::RHYTHM => u8::from(p[i].on),
        line::SLIDE => u8::from(p[i].slide),
        line::ACCENT => p[i].accent,
        _ => p[i].hits,
    }
}

/// Gives step `i` `v` in `row`, where that can be heard.
fn paint(p: &mut Pattern, length: usize, row: usize, i: usize, v: u8) {
    if i >= length || row != line::RHYTHM && !p[i].on {
        return;
    }
    match row {
        line::RHYTHM => p[i].on = v > 0,
        line::ACCENT => p[i].accent = v,
        line::SLIDE if v == 0 || p[(i + 1) % length].on => p[i].slide = v > 0,
        line::SLIDE => {}
        _ => {
            p[i].hits = v;
            if v > 1 {
                (p[i].slide, p[i].tie) = (false, false);
            }
        }
    }
    if p[i].slide {
        p[i].hits = 1;
    }
}

/// The pattern to edit, over the whole width.
pub(super) fn edit(
    ui: &mut Ui,
    cx: &UiCtx,
    id: Id,
    rect: Rect,
    module: &mut ModuleInstance,
    st: &mut PanelState,
    ink: Color32,
) -> Vec<usize> {
    if module.params.len() < s::PARAMS {
        return Vec::new();
    }
    let m = cx.m;
    let row = row_now(st);
    let slot = s::slot_of(module.params[s::SLOT]);
    let length = s::length_of(module.params[s::LENGTH]);
    let scale = s::scale_index(module.params[s::SCALE]);
    let (degrees, octave) = (s::degrees(scale), s::notes_in(scale));
    let was = s::read_pattern(&module.params, slot);
    let mut p = was;

    ui.interact(rect, id, Sense::click_and_drag());
    let hold_id = id.with("hold");
    let mut hold: Option<Hold> = ui.data(|d| d.get_temp(hold_id));
    let inner = hole(cx, rect).shrink(m.u(0.1));
    let eased = |ui: &Ui, p: &Pattern| {
        let (low, rows) = span(&[p], length, (degrees, octave), MIN_ROWS);
        let ease =
            |key: &str, v: usize| (ui.ctx()).animate_value_with_time(id.with(key), v as f32, 0.12);
        Field {
            rect: inner.with_min_x(inner.left() + m.u(KEYS_W)),
            low: ease("low", low),
            rows: ease("rows", rows),
        }
    };
    let field = eased(ui, &p);
    let strength = |y: f32| {
        let up = (field.rect.bottom() - y) / field.rect.height();
        (3.0 * up.clamp(0.0, 1.0)).round() as u8
    };
    for touch in touches(ui, id) {
        let before = p;
        match touch {
            Touch::Press(at) => {
                let step = field.column(at.x);
                if step >= length {
                    hold = None;
                    continue;
                }
                hold = Some(match row {
                    line::NOTE => Hold::Down { at, step },
                    line::ACCENT => Hold::Paint(strength(at.y)),
                    line::ROLL => Hold::Paint(p[step].hits % 4 + 1),
                    _ => Hold::Paint(1 - state(&p, row, step)),
                });
                if let Some(Hold::Paint(v)) = hold {
                    paint(&mut p, length, row, step, v);
                    crate::haptics::play(ui.ctx(), crate::haptics::Kind::Key);
                }
                continue;
            }
            Touch::Drag(at, _) => {
                if let Some(Hold::Down { at: from, step }) = hold {
                    let mut start = p;
                    if !start[step].on {
                        // A drag over an empty step draws a new note.
                        start[step] = note(field.degree_at(from.y).min(degrees - 1));
                    }
                    let by = at - from;
                    hold = run_at(&start, length, step).map(|run| Hold::Note {
                        at: from,
                        run,
                        start,
                        sideways: by.x.abs() >= by.y.abs(),
                    });
                    crate::haptics::play(ui.ctx(), crate::haptics::Kind::DragStart);
                }
                match hold {
                    Some(Hold::Paint(v)) => {
                        let v = if row == line::ACCENT {
                            strength(at.y)
                        } else {
                            v
                        };
                        paint(&mut p, length, row, field.column(at.x), v);
                    }
                    Some(Hold::Note {
                        at: from,
                        run,
                        start,
                        sideways: true,
                    }) => {
                        p = start;
                        let by = ((at.x - from.x) / field.step_w()).round() as i32;
                        let end = (run.1 as i32 + by).clamp(run.0 as i32, length as i32 - 1);
                        resize(&mut p, run, end as usize);
                    }
                    Some(Hold::Note {
                        at: from,
                        run,
                        start,
                        ..
                    }) => {
                        p = start;
                        let by = ((from.y - at.y) / m.u(PITCH_STEP)).round() as i32;
                        let to = (i32::from(start[run.0].degree) + by).clamp(0, degrees as i32 - 1);
                        p[run.0..=run.1]
                            .iter_mut()
                            .for_each(|s| s.degree = to as u8);
                    }
                    _ => {}
                }
            }
            Touch::Release { .. } => match hold.take() {
                Some(Hold::Down { at, step }) => {
                    tap(&mut p, length, &field, (at, step), degrees, m.u(0.3));
                    crate::haptics::play(ui.ctx(), crate::haptics::Kind::Key);
                }
                Some(Hold::Note { .. }) => {
                    crate::haptics::play(ui.ctx(), crate::haptics::Kind::DragEnd);
                }
                _ => {}
            },
        }
        if p != before && hold.is_some() {
            crate::haptics::play(ui.ctx(), crate::haptics::Kind::Tick);
        }
    }
    if ui.input(|i| !i.pointer.any_down() && !i.any_touches()) || ui.input(crate::ui::focus_lost) {
        hold = None;
    }
    ui.data_mut(|d| match hold {
        Some(h) => d.insert_temp(hold_id, h),
        None => d.remove::<Hold>(hold_id),
    });
    let changed = write(&mut module.params, slot, &p);

    let playing = playing(ui, module, slot, s::VIEW_WRITTEN);
    window(ui.painter(), cx, rect);
    let painter = ui.painter().with_clip_rect(inner.expand(m.t()));
    if row == line::ACCENT {
        bars(&painter, cx, inner, field.rect, (&p, length), ink);
    } else {
        let field = eased(ui, &p);
        names(&painter, cx, inner, &field, module, ink);
        cells(&painter, cx, &field, length, notes_in(module), 0.6);
        slides(&painter, cx, &field, (&p, length), ink);
        notes(&painter, cx, &field, (&p, length), ink);
    }
    if let Some(s) = playing {
        light(&painter, cx, field.whole_column(s));
    }
    changed
}

fn note(degree: usize) -> Step {
    Step::note(degree as u8, 0)
}

/// A tap on NOTE: on a note it takes it away, beside it in its column it moves it there, on nothing it sets one.
fn tap(
    p: &mut Pattern,
    length: usize,
    field: &Field,
    (at, step): (Pos2, usize),
    degrees: usize,
    finger: f32,
) {
    let degree = field.degree_at(at.y).min(degrees - 1);
    let Some((from, to)) = run_at(p, length, step) else {
        p[step] = note(degree);
        return;
    };
    let cell = field.cell(0.0, f32::from(p[from].degree));
    // A thin row counts as half a finger.
    let near = (at.y - cell.center().y).abs() <= (0.5 * cell.height()).max(finger);
    for s in &mut p[from..=to] {
        if near {
            *s = Step::REST;
        } else {
            s.degree = degree as u8;
        }
    }
}

fn notes_in(module: &ModuleInstance) -> usize {
    s::notes_in(s::scale_index(module.params[s::SCALE]))
}

fn glass(cx: &UiCtx) -> Color32 {
    gear::shade(cx, -0.44)
}

/// What a step of this strength is filled with.
fn fill(cx: &UiCtx, ink: Color32, strength: f32) -> Color32 {
    let (low, high) = (
        gear::mix(glass(cx), ink, 0.55),
        gear::mix(ink, Color32::WHITE, 0.06),
    );
    gear::mix(low, high, strength)
}

/// Every other beat a shade lighter; what is beyond the pattern's end nearly gone.
fn beat(s: usize, length: usize) -> f32 {
    match (s >= length, (s / 4).is_multiple_of(2)) {
        (true, _) => 0.02,
        (_, true) => 0.10,
        _ => 0.15,
    }
}

/// The column that sounds.
fn light(painter: &Painter, cx: &UiCtx, column: Rect) {
    painter.rect_filled(column, cx.m.u(0.08), Color32::from_white_alpha(26));
}

/// The notes' names beside their rows, the key's in the track's colour.
fn names(
    painter: &Painter,
    cx: &UiCtx,
    inner: Rect,
    field: &Field,
    module: &ModuleInstance,
    ink: Color32,
) {
    let of = notes_in(module);
    let first = field.low.round() as usize;
    for degree in first..first + field.rows.round() as usize {
        let cell = field.cell(0.0, degree as f32);
        let at = Rect::from_x_y_ranges(inner.left()..=field.rect.left(), cell.y_range());
        let key = s::sounding_key(&module.params, degree);
        let name = s::ROOTS[key.rem_euclid(12) as usize];
        let root = degree.is_multiple_of(of);
        let color = if root { ink } else { gear::ink(cx, 0.6) };
        // Thinner rows than a word is high: the key's alone.
        if root || cell.height() > cx.m.u(0.5) {
            gear::label(painter, cx, at, Align2::CENTER_CENTER, name, 9, color);
        }
    }
}

fn cells(painter: &Painter, cx: &UiCtx, field: &Field, length: usize, of: usize, gap: f32) {
    let first = field.low.round() as usize;
    for s in 0..STEPS {
        for degree in first..first + field.rows.round() as usize {
            let root = if degree.is_multiple_of(of) && s < length {
                0.05
            } else {
                0.0
            };
            let cell = field.cell(s as f32, degree as f32).shrink(cx.m.t() * gap);
            let color = gear::mix(glass(cx), Color32::WHITE, beat(s, length) + root);
            painter.rect_filled(cell, cx.m.u(0.08), color);
        }
    }
}

/// The bands from a note that slides to the one it slides to, under both.
fn slides(
    painter: &Painter,
    cx: &UiCtx,
    field: &Field,
    (p, length): (&Pattern, usize),
    ink: Color32,
) {
    let stroke = Stroke::new(
        cx.m.u(0.16).min(0.6 * field.row_h()),
        gear::mix(glass(cx), ink, 0.75),
    );
    for s in 0..length.saturating_sub(1) {
        if !(p[s].on && p[s + 1].on && (p[s].slide || p[s].tie)) {
            continue;
        }
        let a = field.cell(s as f32, f32::from(p[s].degree)).center();
        let b = (field.cell(s as f32 + 1.0, f32::from(p[s + 1].degree))).center();
        let points = (0..=20).map(|i| {
            let t = i as f32 / 20.0;
            pos2(
                a.x + (b.x - a.x) * t,
                a.y + (b.y - a.y) * t * t * (3.0 - 2.0 * t),
            )
        });
        painter.add(Shape::line(points.collect(), stroke));
    }
}

fn notes(
    painter: &Painter,
    cx: &UiCtx,
    field: &Field,
    (p, length): (&Pattern, usize),
    ink: Color32,
) {
    let t = cx.m.t();
    for (s, step) in p[..length].iter().enumerate().filter(|(_, s)| s.on) {
        // One that is held on reaches over the gap to the next step; its accent is the whole note's.
        let from = run_at(p, length, s).map_or(s, |r| r.0);
        let mut r = (field.cell(s as f32, f32::from(step.degree))).shrink(0.6 * t);
        if joined(p, length, s) {
            r.max.x += 1.4 * t;
        }
        let color = fill(cx, ink, p[from].strength());
        let hits = step.hits.clamp(1, 4);
        let w = r.width() / f32::from(hits);
        for k in 0..hits {
            let gap = if hits > 1 { t } else { 0.0 };
            let at = pos2(r.left() + w * f32::from(k), r.top());
            let one = Rect::from_min_size(at, vec2(w - gap, r.height()));
            gear::hit(painter, cx, one, cx.m.u(0.08).min(0.3 * r.height()), color);
        }
    }
}

/// ACCENT's bars, as VALUES in the drum editor.
fn bars(
    painter: &Painter,
    cx: &UiCtx,
    inner: Rect,
    field: Rect,
    (p, length): (&Pattern, usize),
    ink: Color32,
) {
    let m = cx.m;
    for (k, word) in ["100", "50", "0"].iter().enumerate() {
        let y = field.top() + m.u(0.3) + (field.height() - m.u(0.6)) * k as f32 / 2.0;
        let at = Rect::from_x_y_ranges(
            inner.left()..=field.left() - m.u(0.05),
            y - m.u(0.3)..=y + m.u(0.3),
        );
        gear::label(
            painter,
            cx,
            at,
            Align2::CENTER_CENTER,
            word,
            9,
            gear::ink(cx, 0.6),
        );
    }
    let w = field.width() / STEPS as f32;
    for (s, step) in p.iter().enumerate() {
        let left = field.left() + w * s as f32;
        let column = Rect::from_x_y_ranges(left..=left + w, field.y_range());
        let column = column.shrink2(vec2(m.u(0.07), 0.0));
        let heard = s < length && step.on;
        let bright = if heard { beat(s, length) } else { 0.03 };
        let color = gear::mix(glass(cx), Color32::WHITE, bright);
        painter.rect_filled(column, m.u(0.08), color);
        if !heard {
            continue;
        }
        let top = column.bottom() - (column.height() * step.strength()).max(m.u(0.16));
        let color = fill(cx, ink, step.strength());
        gear::hit(painter, cx, column.with_min_y(top), m.u(0.08), color);
        let cap = pos2(column.left(), (top - m.u(0.05)).max(column.top()));
        gear::cap(
            painter,
            cx,
            Rect::from_min_size(cap, vec2(column.width(), m.u(0.18))),
        );
    }
}

/// The pattern in small, to look at only.
pub(super) fn small(
    ui: &mut Ui,
    cx: &UiCtx,
    _: Id,
    rect: Rect,
    module: &mut ModuleInstance,
    _: &mut PanelState,
    ink: Color32,
) -> Vec<usize> {
    if module.params.len() < s::PARAMS {
        return Vec::new();
    }
    let slot = s::slot_of(module.params[s::SLOT]);
    let length = s::length_of(module.params[s::LENGTH]);
    let scale = s::scale_index(module.params[s::SCALE]);
    let (degrees, octave) = (s::degrees(scale), s::notes_in(scale));
    let p = s::read_pattern(&module.params, slot);
    let (low, rows) = span(&[&p], length, (degrees, octave), 8);
    let playing = playing(ui, module, slot, s::VIEW_WRITTEN);
    let painter = ui.painter();
    let field = Field {
        rect: window(painter, cx, rect).shrink(cx.m.u(0.12)),
        low: low as f32,
        rows: rows as f32,
    };
    cells(painter, cx, &field, length, notes_in(module), 0.35);
    slides(painter, cx, &field, (&p, length), ink);
    notes(painter, cx, &field, (&p, length), ink);
    if let Some(s) = playing {
        light(painter, cx, field.whole_column(s));
    }
    Vec::new()
}

/// The line as FLIP and the groove have it, and what is written as a shade behind it.
pub(super) fn flipped(
    ui: &mut Ui,
    cx: &UiCtx,
    _: Id,
    rect: Rect,
    module: &mut ModuleInstance,
    _: &mut PanelState,
    ink: Color32,
) -> Vec<usize> {
    if module.params.len() < s::PARAMS {
        return Vec::new();
    }
    let params = &module.params;
    let slot = s::slot_of(params[s::SLOT]);
    let flip = s::flip_of(params);
    let (length, scale) = (flip.length, s::scale_index(params[s::SCALE]));
    let of = (s::degrees(scale), s::notes_in(scale));
    let p = s::read_pattern(params, slot);
    let heard = line::line(&p, &flip);
    let (low, rows) = span(&[&p, &heard], length, of, 8);
    let playing = playing(ui, module, slot, s::VIEW_STEP);
    let painter = ui.painter();
    let field = Field {
        rect: window(painter, cx, rect).shrink(cx.m.u(0.12)),
        low: low as f32,
        rows: rows as f32,
    };
    let (t, round) = (cx.m.t(), cx.m.u(0.06).min(0.3 * field.row_h()));
    for s in 0..STEPS {
        let color = gear::mix(glass(cx), Color32::WHITE, 0.7 * beat(s, length));
        let column = field.whole_column(s).shrink2(vec2(0.6 * t, 0.0));
        painter.rect_filled(column, cx.m.u(0.08), color);
    }
    if let Some(s) = playing {
        light(painter, cx, field.whole_column(s));
    }
    for (s, step) in p[..length].iter().enumerate().filter(|(_, s)| s.on) {
        let r = (field.cell(s as f32, f32::from(step.degree))).shrink(0.5 * t);
        painter.rect_filled(r, round, gear::mix(glass(cx), Color32::WHITE, 0.3));
    }
    for (s, step) in heard[..length].iter().enumerate().filter(|(_, s)| s.on) {
        let feel = s::feel_of(&module.params, s as i64);
        let at = s as f32 + feel.late;
        let mut r = (field.cell(at, f32::from(step.degree))).shrink(0.5 * t);
        r.max.x -= r.width() * (1.0 - 0.8 * feel.long).clamp(0.0, 0.7);
        r.max.x = r.max.x.min(field.rect.right());
        r.min.x = r.min.x.max(field.rect.left());
        let strength = ((step.strength() + feel.accent) * feel.hard).clamp(0.0, 1.0);
        gear::hit(painter, cx, r, round, fill(cx, ink, 0.25 + 0.75 * strength));
    }
    Vec::new()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn line_of(steps: &[(usize, Step)]) -> Pattern {
        let mut p = [Step::REST; STEPS];
        steps.iter().for_each(|&(k, s)| p[k] = s);
        p
    }

    #[test]
    fn a_note_gets_longer_over_its_neighbours_and_shorter_into_silence() {
        let mut p = line_of(&[(2, Step::note(3, 2).slid()), (4, Step::note(7, 0))]);
        resize(&mut p, (2, 2), 5);
        assert_eq!(run_at(&p, 16, 4), Some((2, 5)));
        assert!(p[2..=5].iter().all(|s| s.on && s.degree == 3));
        assert_eq!((p[2].accent, p[3].accent), (2, 0));
        assert!(p[5].slide && !p[5].tie && !p[2].slide);
        resize(&mut p, (2, 5), 2);
        assert_eq!(p, line_of(&[(2, Step::note(3, 2).slid())]));
    }

    #[test]
    fn a_row_takes_only_what_can_be_heard() {
        let mut p = line_of(&[(0, Step::note(0, 0)), (1, Step::note(4, 0))]);
        // No accent on a rest, no slide into one, no roll and slide at once.
        paint(&mut p, 16, line::ACCENT, 5, 3);
        paint(&mut p, 16, line::SLIDE, 1, 1);
        assert_eq!(p, line_of(&[(0, Step::note(0, 0)), (1, Step::note(4, 0))]));
        paint(&mut p, 16, line::SLIDE, 0, 1);
        assert!(p[0].slide);
        paint(&mut p, 16, line::ROLL, 0, 3);
        assert!(!p[0].slide && p[0].hits == 3);
        // A step that is taken away keeps its note for when it comes back.
        paint(&mut p, 16, line::RHYTHM, 1, 0);
        assert!(!p[1].on);
        paint(&mut p, 16, line::RHYTHM, 1, 1);
        assert_eq!(p[1].degree, 4);
    }

    #[test]
    fn the_rows_go_as_far_as_the_notes_and_never_past_the_scale() {
        let p = line_of(&[(0, Step::note(0, 0))]);
        assert_eq!(span(&[&p], 16, (21, 7), 9), (0, 9));
        let p = line_of(&[(0, Step::note(18, 0))]);
        assert_eq!(span(&[&p], 16, (21, 7), 9), (12, 9));
        let p = line_of(&[(0, Step::note(1, 0)), (3, Step::note(20, 0))]);
        assert_eq!(span(&[&p], 16, (21, 7), 9), (0, 21));
    }

    /// A finger on SEQ's field: down in the middle of step `step`, `height` up (0 … 1), and by each of `moves` from there
    /// (to the side in steps, up and down in U).
    fn finger(
        module: &mut ModuleInstance,
        row: usize,
        (step, height): (usize, f32),
        moves: &[(f32, f32)],
    ) {
        let mut rig = crate::ui::offscreen::Offscreen::new();
        let m = crate::ui::offscreen::metrics();
        let u = m.u(1.0);
        let rect = Rect::from_min_size(pos2(10.0, 10.0), vec2(17.6 * u, 8.0 * u));
        let mut state = PanelState::default();
        state.flags.insert(ROW, row);
        let mut at = pos2(0.0, 0.0);
        let mut w = 0.0;
        let id = Id::new("steps");
        rig.frame(Vec::new(), &mut |_, cx| {
            let inner = hole(cx, rect).shrink(m.u(0.1));
            let left = inner.left() + m.u(KEYS_W);
            w = (inner.right() - left) / STEPS as f32;
            at = pos2(
                left + (step as f32 + 0.5) * w,
                inner.bottom() - height * inner.height(),
            );
        });
        let offsets: Vec<_> = moves.iter().map(|&(x, y)| vec2(x * w, y * u)).collect();
        let mut frame = |ui: &mut Ui, cx: &UiCtx| {
            let _ = edit(ui, cx, id, rect, module, &mut state, Color32::RED);
        };
        frame_twice(&mut rig, &mut frame);
        rig.drag(at, &offsets, &mut frame);
        rig.frame(Vec::new(), &mut frame);
    }

    fn frame_twice(
        rig: &mut crate::ui::offscreen::Offscreen,
        frame: &mut dyn FnMut(&mut Ui, &UiCtx),
    ) {
        rig.frame(Vec::new(), frame);
        rig.frame(Vec::new(), frame);
    }

    fn sting(steps: &[(usize, Step)]) -> ModuleInstance {
        let mut module = ModuleInstance::new(s::STING, 4);
        write(&mut module.params, 0, &line_of(steps));
        module
    }

    fn of(module: &ModuleInstance) -> Pattern {
        s::read_pattern(&module.params, 0)
    }

    #[test]
    fn a_tap_sets_a_note_and_another_takes_it_away() {
        let mut module = sting(&[]);
        // The third of nine rows.
        finger(&mut module, line::NOTE, (4, 2.5 / 9.0), &[]);
        assert_eq!(of(&module), line_of(&[(4, Step::note(2, 0))]));
        finger(&mut module, line::NOTE, (4, 2.5 / 9.0), &[]);
        assert_eq!(of(&module), line_of(&[]));
    }

    /// The owner's wish: a note's length is set by drawing it out, and what it was drawn over comes back when the finger
    /// does.
    #[test]
    fn a_finger_draws_a_note_longer_and_back() {
        let notes = [(2, Step::note(0, 0)), (4, Step::note(3, 0))];
        let mut module = sting(&notes);
        finger(
            &mut module,
            line::NOTE,
            (2, 0.05),
            &[(1.0, 0.0), (2.0, 0.0), (3.0, 0.0)],
        );
        assert_eq!(run_at(&of(&module), 16, 2), Some((2, 5)));
        let mut module = sting(&notes);
        finger(
            &mut module,
            line::NOTE,
            (2, 0.05),
            &[(1.0, 0.0), (3.0, 0.0), (1.0, 0.0)],
        );
        assert_eq!(run_at(&of(&module), 16, 2), Some((2, 3)));
        assert_eq!(of(&module)[4].degree, 3, "the note it passed over is back");
    }

    /// Up is higher, a finger's width per note, on past the rows that were in the picture.
    #[test]
    fn a_finger_lifts_a_note_out_of_the_picture() {
        let mut module = sting(&[(2, Step::note(0, 0))]);
        let up = -12.0 * PITCH_STEP;
        let moves = [(0.0, -1.0), (0.0, up / 2.0), (0.0, up)];
        finger(&mut module, line::NOTE, (2, 0.05), &moves);
        assert_eq!(of(&module), line_of(&[(2, Step::note(12, 0))]));
    }

    #[test]
    fn a_swipe_paints_the_chosen_row() {
        let all: Vec<_> = (0..16).map(|k| (k, Step::note(0, 0))).collect();
        let swipe = [(1.0, 0.0), (2.0, 0.0), (3.0, 0.0)];
        let mut module = sting(&all);
        finger(&mut module, line::RHYTHM, (4, 0.5), &swipe);
        let on: Vec<usize> = (0..16).filter(|&k| !of(&module)[k].on).collect();
        assert_eq!(on, [4, 5, 6, 7]);
        let mut module = sting(&all);
        finger(&mut module, line::ACCENT, (4, 0.97), &swipe);
        assert!(of(&module)[4..8].iter().all(|s| s.accent == 3) && of(&module)[8].accent == 0);
        let mut module = sting(&all);
        finger(&mut module, line::SLIDE, (4, 0.5), &swipe[..1]);
        assert!(of(&module)[4].slide && of(&module)[5].slide && !of(&module)[6].slide);
        let mut module = sting(&all);
        finger(&mut module, line::ROLL, (9, 0.5), &[]);
        finger(&mut module, line::ROLL, (9, 0.5), &[]);
        assert_eq!(of(&module)[9].hits, 3);
    }
}
