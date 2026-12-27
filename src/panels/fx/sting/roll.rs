//! The Sting's pattern as a roll: one row per note of the scale, so that every row a finger lands on is a note that fits.
//! The rows shown follow the pattern (an octave at least, all of it at most): a jump of three octaves is always in the
//! picture. A note is one bar however many steps it lasts, and is edited as one:
//!
//! - a tap sets a note or takes it away,
//! - a drag to the side makes the note longer or shorter, over its neighbours, which come back while the finger does,
//! - a drag up or down changes its pitch, always a finger's width per note, however thin the rows are.
//!
//! In the song a long note is what it always was: steps of one pitch whose gate the tie holds open.

use eframe::egui::{Mesh, Painter, Pos2, Shape};

use super::*;

/// The keys on the left, a strip under the grid, in U.
const KEYS_W: f32 = 1.1;
const STRIP: f32 = 0.78;
/// The fewest rows shown.
const MIN_ROWS: usize = 9;
/// How far a finger goes for one note of the scale, in U.
const PITCH_STEP: f32 = 0.85;

/// The share of a row that is free above the highest and below the lowest one, so that no note touches the frame.
const EDGE: f32 = 0.45;

type Pattern = [s::Step; s::STEPS];

/// Whether step `i` goes on into the next one without a new strike: the same note, held by a tie or a slide.
fn joined(pattern: &Pattern, ties: u16, length: usize, i: usize) -> bool {
    if i + 1 >= length {
        return false;
    }
    let (a, b) = (pattern[i], pattern[i + 1]);
    !a.rest && !b.rest && a.degree == b.degree && (a.slide || ties >> i & 1 == 1)
}

/// The first and the last step of the note that sounds in step `i`.
fn run_at(pattern: &Pattern, ties: u16, length: usize, i: usize) -> Option<(usize, usize)> {
    if i >= length || pattern[i].rest {
        return None;
    }
    let (mut from, mut to) = (i, i);
    while from > 0 && joined(pattern, ties, length, from - 1) {
        from -= 1;
    }
    while joined(pattern, ties, length, to) {
        to += 1;
    }
    Some((from, to))
}

/// Makes the note of steps `from` … `to` end in step `end` instead: steps it gives up fall silent, steps it takes over sound
/// as it does. Its slide stays at its end.
fn resize(pattern: &mut Pattern, ties: &mut u16, (from, to): (usize, usize), end: usize) {
    let (note, last) = (pattern[from], pattern[to]);
    if end == to {
        return;
    }
    for (k, step) in pattern
        .iter_mut()
        .enumerate()
        .take(end.max(to) + 1)
        .skip(from)
    {
        if k > end {
            *step = s::Step::REST;
            *ties &= !(1 << k);
            continue;
        }
        *step = s::Step {
            accent: note.accent && k == from,
            slide: last.slide && k == end,
            ..note
        };
        // Held into the next step, but not out of the last one.
        *ties = *ties & !(1 << k) | u16::from(k < end) << k;
    }
}

/// The rows to show: the lowest degree and how many, for a pattern whose scale has `degrees` notes over its three octaves.
fn window(pattern: &Pattern, length: usize, degrees: usize) -> (usize, usize) {
    let notes = || pattern[..length].iter().filter(|p| !p.rest);
    let low = notes().map(|p| usize::from(p.degree)).min().unwrap_or(0);
    let high = notes().map(|p| usize::from(p.degree)).max().unwrap_or(0);
    // A row of air over and under the notes, as far as the scale goes.
    let top = (high + 1).min(degrees.saturating_sub(1)).max(high);
    let bottom = low.saturating_sub(1);
    let rows = (top + 1 - bottom).max(MIN_ROWS);
    // Too few: the rows are filled up above first (basses live low), below when the scale ends.
    let bottom = bottom.min((top + 1).max(degrees).saturating_sub(rows));
    (bottom, rows)
}

/// Where the parts lie: the keys, the grid, the strips (accent, slide, tie), and the rows the grid shows. The rows are
/// fractions while the picture glides to a new range.
struct Layout {
    keys: Rect,
    grid: Rect,
    strips: [Rect; 3],
    low: f32,
    rows: f32,
}

impl Layout {
    fn new(rect: Rect, m: &crate::metrics::Metrics, low: f32, rows: f32) -> Self {
        let left = rect.left() + m.u(KEYS_W);
        let bottom = rect.bottom() - m.u(3.0 * STRIP + 0.1);
        let strip = |k: usize| {
            let top = bottom + m.u(0.1 + STRIP * k as f32);
            Rect::from_x_y_ranges(left..=rect.right(), top..=top + m.u(STRIP))
        };
        Self {
            keys: Rect::from_x_y_ranges(rect.left()..=left, rect.top()..=bottom),
            grid: Rect::from_x_y_ranges(left..=rect.right(), rect.top()..=bottom),
            strips: [strip(0), strip(1), strip(2)],
            low,
            rows,
        }
    }

    fn step_w(&self) -> f32 {
        self.grid.width() / s::STEPS as f32
    }

    fn row_h(&self) -> f32 {
        self.grid.height() / self.rows
    }

    /// The middle of `degree`'s row.
    fn y(&self, degree: f32) -> f32 {
        self.grid.bottom() - (degree - self.low + 0.5) * self.row_h()
    }

    fn degree_at(&self, y: f32) -> usize {
        ((self.grid.bottom() - y) / self.row_h() + self.low).max(0.0) as usize
    }

    fn column(&self, x: f32) -> usize {
        (((x - self.grid.left()) / self.step_w()).max(0.0) as usize).min(s::STEPS - 1)
    }

    fn strip_at(&self, y: f32) -> Option<usize> {
        (self.strips.iter()).position(|r| y >= r.top() && y < r.bottom())
    }
}

/// What the finger is doing. The pattern as it was when the finger went down is kept, so that a note that is drawn over
/// others and back again leaves them as they were.
#[derive(Clone, Copy)]
enum Hold {
    /// Down on step `i`, not moved yet.
    Down { at: Pos2, step: usize },
    /// Over a strip: every note it passes gets this state.
    Paint { strip: usize, on: bool },
    Note {
        at: Pos2,
        run: (usize, usize),
        pattern: Pattern,
        ties: u16,
        /// To the side (the length), or up and down (the pitch); the first move decides.
        sideways: bool,
    },
}

/// The pattern's roll with the accent, slide and tie strips under it.
pub(super) fn show(
    ui: &mut Ui,
    cx: &UiCtx,
    id: Id,
    rect: Rect,
    module: &mut ModuleInstance,
    _: &mut PanelState,
    ink: Color32,
) -> Vec<usize> {
    if module.params.len() < s::PARAMS {
        return Vec::new();
    }
    let m = cx.m;
    let slot = s::slot_of(module.params[s::SLOT]);
    let scale = s::scale_index(module.params[s::SCALE]);
    let length = s::length_of(module.params[s::LENGTH]);
    let degrees = s::degrees(scale);
    let mut pattern = s::read_pattern(&module.params, slot);
    let mut ties = s::tie_mask(&module.params, slot);
    let (was, ties_were) = (pattern, ties);

    ui.interact(rect, id, Sense::click_and_drag());
    let hold_id = id.with("hold");
    let mut hold: Option<Hold> = ui.data(|d| d.get_temp(hold_id));
    let eased = |ui: &Ui, pattern: &Pattern| {
        let (low, rows) = window(pattern, length, degrees);
        let ease =
            |key: &str, v: usize| (ui.ctx()).animate_value_with_time(id.with(key), v as f32, 0.12);
        Layout::new(
            rect,
            m,
            ease("low", low) - EDGE,
            ease("rows", rows) + 2.0 * EDGE,
        )
    };
    let layout = eased(ui, &pattern);
    for touch in touches(ui, id) {
        match touch {
            Touch::Press(at) => {
                let step = layout.column(at.x);
                hold = match layout.strip_at(at.y) {
                    Some(strip) => {
                        let on = !marked(&pattern, ties, strip, step);
                        paint(ui, &mut pattern, &mut ties, length, strip, step, on, true);
                        Some(Hold::Paint { strip, on })
                    }
                    None if step < length => Some(Hold::Down { at, step }),
                    None => None,
                };
            }
            Touch::Drag(at, _) => {
                if let Some(Hold::Down { at: from, step }) = hold {
                    let mut start = pattern;
                    if start[step].rest {
                        // A drag over an empty step draws a new note.
                        start[step] = note(layout.degree_at(from.y).min(degrees - 1));
                    }
                    let delta = at - from;
                    hold = run_at(&start, ties, length, step).map(|run| Hold::Note {
                        at: from,
                        run,
                        pattern: start,
                        ties,
                        sideways: delta.x.abs() >= delta.y.abs(),
                    });
                    crate::haptics::play(ui.ctx(), crate::haptics::Kind::DragStart);
                }
                match hold {
                    Some(Hold::Paint { strip, on }) => {
                        let step = layout.column(at.x);
                        paint(ui, &mut pattern, &mut ties, length, strip, step, on, false);
                    }
                    Some(Hold::Note {
                        at: from,
                        run,
                        pattern: start,
                        ties: tied,
                        sideways,
                    }) => {
                        let before = (pattern, ties);
                        (pattern, ties) = (start, tied);
                        if sideways {
                            let by = ((at.x - from.x) / layout.step_w()).round() as i32;
                            let end = (run.1 as i32 + by).clamp(run.0 as i32, length as i32 - 1);
                            resize(&mut pattern, &mut ties, run, end as usize);
                        } else {
                            let by = ((from.y - at.y) / m.u(PITCH_STEP)).round() as i32;
                            let top = degrees as i32 - 1;
                            let to = (i32::from(start[run.0].degree) + by).clamp(0, top);
                            for step in &mut pattern[run.0..=run.1] {
                                step.degree = to as u8;
                            }
                        }
                        if before != (pattern, ties) {
                            crate::haptics::play(ui.ctx(), crate::haptics::Kind::Tick);
                        }
                    }
                    _ => {}
                }
            }
            Touch::Release { .. } => {
                match hold.take() {
                    Some(Hold::Down { at, step }) => {
                        let degree = layout.degree_at(at.y).min(degrees - 1);
                        match run_at(&pattern, ties, length, step) {
                            // On the note itself (a thin row counts as a finger's half): it goes. Beside it: it moves there.
                            Some((from, to)) => {
                                let y = layout.y(f32::from(pattern[from].degree));
                                let near = (at.y - y).abs() <= (layout.row_h() * 0.5).max(m.u(0.3));
                                for step in &mut pattern[from..=to] {
                                    if near {
                                        *step = s::Step::REST;
                                    } else {
                                        step.degree = degree as u8;
                                    }
                                }
                                if near {
                                    (from..=to).for_each(|k| ties &= !(1 << k));
                                }
                            }
                            None => pattern[step] = note(degree),
                        }
                        // A note set or taken away is struck like a key.
                        crate::haptics::play(ui.ctx(), crate::haptics::Kind::Key);
                    }
                    Some(_) => crate::haptics::play(ui.ctx(), crate::haptics::Kind::DragEnd),
                    None => {}
                }
            }
        }
    }
    if ui.input(|i| !i.pointer.any_down() && !i.any_touches()) || ui.input(crate::ui::focus_lost) {
        hold = None;
    }
    ui.data_mut(|d| match hold {
        Some(h) => d.insert_temp(hold_id, h),
        None => d.remove::<Hold>(hold_id),
    });
    let mut written = Vec::new();
    for i in (0..s::STEPS).filter(|&i| pattern[i] != was[i]) {
        let at = s::PATTERN0 + slot * s::STEPS + i;
        module.params[at] = s::encode(pattern[i]);
        written.push(at);
    }
    if ties != ties_were {
        module.params[s::TIE0 + slot] = s::tie_value(ties);
        written.push(s::TIE0 + slot);
    }
    let layout = eased(ui, &pattern);
    let held = match hold {
        Some(Hold::Note { run, sideways, .. }) => Some((run.0, sideways)),
        _ => None,
    };
    let view = View {
        pattern: &pattern,
        ties,
        length,
        held,
    };
    draw(ui, cx, &layout, &view, module, ink);
    written
}

fn note(degree: usize) -> s::Step {
    s::Step {
        rest: false,
        degree: degree as u8,
        accent: false,
        slide: false,
    }
}

/// Whether strip `strip` (accent, slide, tie) is on at step `i`.
fn marked(pattern: &Pattern, ties: u16, strip: usize, i: usize) -> bool {
    !pattern[i].rest && [pattern[i].accent, pattern[i].slide, ties >> i & 1 == 1][strip]
}

/// Sets a strip at a step, if there is a note (and for a slide or a tie, a step to lead into).
#[allow(clippy::too_many_arguments)]
fn paint(
    ui: &Ui,
    pattern: &mut Pattern,
    ties: &mut u16,
    length: usize,
    strip: usize,
    i: usize,
    on: bool,
    first: bool,
) {
    if i >= length || pattern[i].rest || strip > 0 && i + 1 >= length {
        return;
    }
    if marked(pattern, *ties, strip, i) == on {
        return;
    }
    match strip {
        0 => pattern[i].accent = on,
        1 => pattern[i].slide = on,
        _ => *ties = *ties & !(1 << i) | u16::from(on) << i,
    }
    // The first mark of a swipe grabs, each further one ticks.
    let kind = if first {
        crate::haptics::Kind::DragStart
    } else {
        crate::haptics::Kind::Tick
    };
    crate::haptics::play(ui.ctx(), kind);
}

/// What there is to draw.
struct View<'a> {
    pattern: &'a Pattern,
    ties: u16,
    length: usize,
    /// The first step of the note a finger holds, and whether it changes the length (else the pitch).
    held: Option<(usize, bool)>,
}

/// The key a degree plays, with the pattern's key, octave and transposition.
fn key(params: &[f32], degree: usize) -> i32 {
    let scale = s::scale_index(params[s::SCALE]);
    s::sounding_key(params, scale, degree)
}

fn key_name(key: i32) -> String {
    format!(
        "{}{}",
        s::ROOTS[key.rem_euclid(12) as usize],
        key.div_euclid(12) - 1
    )
}

fn draw(ui: &Ui, cx: &UiCtx, layout: &Layout, view: &View, module: &ModuleInstance, ink: Color32) {
    let m = cx.m;
    let View {
        pattern,
        ties,
        length,
        held,
    } = *view;
    let grid = layout.grid;
    let whole = grid.union(layout.keys).union(layout.strips[2]);
    gear::glass(ui.painter(), cx, whole, m.u(0.24));
    let (w, rh) = (layout.step_w(), layout.row_h());
    let painter = ui.painter().with_clip_rect(ui.clip_rect().intersect(whole));
    let inside = painter.with_clip_rect(painter.clip_rect().intersect(grid.union(layout.keys)));
    let text = |t: f32| gear::ink(cx, t);
    let notes = s::notes_in(s::scale_index(module.params[s::SCALE]));

    // The rows: the keys on the left as a keyboard has them, the root's row a little lighter, with its name.
    let first = layout.low.ceil().max(0.0) as usize;
    for degree in first..first + (layout.rows - 2.0 * EDGE).round() as usize {
        let y = layout.y(degree as f32);
        let row = Rect::from_x_y_ranges(grid.x_range(), y - rh / 2.0..=y + rh / 2.0);
        let key = key(&module.params, degree);
        let black = matches!(key.rem_euclid(12), 1 | 3 | 6 | 8 | 10);
        let cap = Rect::from_x_y_ranges(
            layout.keys.left() + m.u(0.1)..=layout.keys.right() - m.u(0.12),
            row.y_range(),
        )
        .shrink2(vec2(0.0, (rh * 0.06).min(m.u(0.04))));
        let root = degree % notes == 0;
        inside.rect_filled(cap, m.u(0.05), text(if black { 0.1 } else { 0.4 }));
        // A row of flat metal in the dark bed, as the drum editor's: the root's the lightest, a black key's the deepest.
        let gap = (rh * 0.05).min(0.35 * m.t());
        let plate = row.shrink2(vec2(0.0, gap));
        let tone = match (root, black) {
            (true, _) => -0.1,
            (_, true) => -0.32,
            _ => -0.23,
        };
        inside.rect_filled(plate, 0.0, gear::pane(cx, tone));
        let edge = plate.with_max_y(plate.top() + 0.3 * m.t());
        inside.rect_filled(edge, 0.0, text(0.05));
        // Named where there is room for a name: every row, or only the roots, over the thin rows above them.
        let room = if root && rh < m.u(0.45) {
            Rect::from_x_y_ranges(cap.x_range(), cap.bottom() - m.u(0.5)..=cap.bottom())
        } else {
            cap
        };
        if root {
            inside.rect_filled(room, m.u(0.05), text(0.85));
            let color = Color32::from_black_alpha(220);
            let slim = room.shrink2(vec2(m.u(0.06), 0.0));
            gear::label(
                &inside,
                cx,
                slim,
                Align2::CENTER_CENTER,
                &key_name(key),
                7,
                color,
            );
        }
    }
    // Every other beat is a shade lighter, and dark gaps part the steps, a wider one the beats.
    for beat in (1..s::STEPS / 4).step_by(2) {
        let x = grid.left() + beat as f32 * 4.0 * w;
        let band = Rect::from_x_y_ranges(x..=x + 4.0 * w, grid.y_range());
        painter.rect_filled(band, 0.0, Color32::from_white_alpha(5));
    }
    for i in 0..=s::STEPS {
        let x = grid.left() + i as f32 * w;
        let wide = m.t() * if i % 4 == 0 { 0.9 } else { 0.45 };
        painter.vline(x, grid.y_range(), Stroke::new(wide, gear::floor(cx)));
    }
    let playing = playing_step(ui, module);
    if let Some((step, fill)) = playing {
        if fill {
            // A fill plays: the whole roll takes the colour, so that the variation is easy to see.
            painter.rect_filled(grid, 0.0, ink.gamma_multiply(0.12));
        }
        let x = grid.left() + step as f32 * w;
        let column = Rect::from_x_y_ranges(x..=x + w, grid.top()..=layout.strips[2].bottom());
        painter.rect_filled(column, 0.0, text(0.09));
    }

    let high = m.u(0.3).max(rh * 0.76);
    // Bright on the dark field; the accented ones brighter still.
    let dark = gear::mix(ink, Color32::BLACK, 0.12);
    let light = gear::mix(ink, Color32::WHITE, 0.32);
    let colour = |i: usize| if pattern[i].accent { light } else { dark };
    let y = |i: usize| layout.y(f32::from(pattern[i].degree));
    // The slides lie under the notes, so that they grow out of one and melt into the next.
    for i in 0..length.saturating_sub(1) {
        let (a, b) = (pattern[i], pattern[i + 1]);
        if a.rest || b.rest || a.degree == b.degree {
            continue;
        }
        let x = grid.left() + (i + 1) as f32 * w;
        if a.slide {
            let (from, to) = (pos2(x - w * 0.5, y(i)), pos2(x + w * 0.5, y(i + 1)));
            ribbon(&inside, from, to, high, dark);
        } else if ties >> i & 1 == 1 {
            // Tied to another pitch: held on without a new strike, drawn as a thin step up or down.
            let line = [pos2(x, y(i)), pos2(x, y(i + 1))];
            inside.line_segment(line, Stroke::new(m.t(), dark));
        }
    }
    let mut i = 0;
    while i < length {
        let Some((from, to)) = run_at(pattern, ties, length, i) else {
            i += 1;
            continue;
        };
        i = to + 1;
        let x = |step: usize| grid.left() + step as f32 * w;
        let bar = Rect::from_x_y_ranges(
            x(from) + w * 0.06..=x(to + 1) - w * 0.06,
            y(from) - high / 2.0..=y(from) + high / 2.0,
        );
        let sounds = playing.is_some_and(|(step, _)| (from..=to).contains(&step));
        let touched = held.is_some_and(|(step, _)| step == from);
        let face = if sounds || touched {
            gear::mix(ink, Color32::WHITE, 0.6)
        } else {
            colour(from)
        };
        let glow = m.u(0.2);
        let round = (high * 0.25).min(m.u(0.12));
        if sounds || touched {
            gear::glow(&inside, bar, round, glow, face);
        }
        gear::hit(&inside, cx, bar, round, face);
        if to > from {
            // A long note shows the steps it lasts, and a grip at its end.
            for step in from + 1..=to {
                let notch = [pos2(x(step), bar.center().y), pos2(x(step), bar.bottom())];
                inside.line_segment(
                    notch,
                    Stroke::new(m.t() * 0.3, Color32::from_black_alpha(70)),
                );
            }
        }
        if bar.width() > m.u(0.7) {
            let grip = Rect::from_center_size(
                pos2(bar.right() - m.u(0.16), bar.center().y),
                vec2(m.u(0.07), high * 0.5),
            );
            inside.rect_filled(grip, grip.width() / 2.0, Color32::from_black_alpha(120));
        }
    }
    for (strip, (rect, name)) in layout.strips.iter().zip(["ACC", "SLD", "TIE"]).enumerate() {
        let head = Rect::from_x_y_ranges(whole.left()..=rect.left(), rect.y_range());
        let head = head.shrink2(vec2(m.u(0.08), 0.0));
        gear::label(
            &painter,
            cx,
            head,
            Align2::CENTER_CENTER,
            name,
            7,
            text(0.55),
        );
        for i in 0..length {
            let x = rect.left() + i as f32 * w;
            let cell = Rect::from_x_y_ranges(x..=x + w, rect.y_range()).shrink(m.u(0.05));
            let on = marked(pattern, ties, strip, i);
            // A flat key as the drum editor's steps, deeper where the step rests.
            let lift = if i / 4 % 2 == 1 { 0.08 } else { 0.0 };
            let quiet = if pattern[i].rest { -0.32 } else { -0.16 + lift };
            painter.rect_filled(cell, m.u(0.06), gear::pane(cx, quiet));
            let lit = cell.x_range().shrink(m.u(0.06));
            let edge = Rect::from_x_y_ranges(lit, cell.top()..=cell.top() + 0.3 * m.t());
            painter.rect_filled(edge, 0.0, text(0.09));
            if on {
                mark(&painter, cx, strip, cell, w, ink);
            }
        }
    }
    if length < s::STEPS {
        // The steps past the length are dimmed.
        let past = Rect::from_min_max(
            pos2(grid.left() + length as f32 * w, grid.top()),
            whole.right_bottom(),
        );
        painter.rect_filled(past, 0.0, Color32::from_black_alpha(80));
    }
    if let Some((step, sideways)) = held
        && let Some((from, to)) = run_at(pattern, ties, length, step)
    {
        let words = if sideways {
            let steps = to + 1 - from;
            format!("{steps} {}", if steps == 1 { "STEP" } else { "STEPS" })
        } else {
            key_name(key(&module.params, usize::from(pattern[from].degree)))
        };
        // Beside the note, on the side with more room, so that the finger does not cover it.
        let size = vec2(m.u(3.0), m.u(1.1));
        let middle = grid.left() + (from + to + 1) as f32 * 0.5 * w;
        let up = y(from) > grid.center().y;
        let at = pos2(
            middle.clamp(grid.left() + size.x / 2.0, grid.right() - size.x / 2.0),
            y(from) + m.u(if up { -1.3 } else { 1.3 }),
        );
        let tag = Rect::from_center_size(at, size);
        gear::plate(ui.painter(), cx, tag, m.u(0.2));
        let room = tag.shrink(m.u(0.1));
        gear::label(
            ui.painter(),
            cx,
            room,
            Align2::CENTER_CENTER,
            &words,
            10,
            text(1.0),
        );
    }
}

/// The mark of a strip that is on: a block (accent), a rise (slide), a bridge to the next step (tie).
fn mark(painter: &Painter, cx: &UiCtx, strip: usize, cell: Rect, step_w: f32, ink: Color32) {
    let m = cx.m;
    match strip {
        0 => gear::hit(painter, cx, cell, m.u(0.06), ink),
        1 => {
            gear::hit(
                painter,
                cx,
                cell,
                m.u(0.06),
                gear::mix(gear::floor(cx), ink, 0.4),
            );
            let line = cell.shrink2(vec2(cell.width() * 0.16, cell.height() * 0.26));
            ribbon(painter, line.left_bottom(), line.right_top(), m.u(0.2), ink);
        }
        _ => {
            gear::hit(
                painter,
                cx,
                cell,
                m.u(0.06),
                gear::mix(gear::floor(cx), ink, 0.4),
            );
            let y = cell.center().y;
            let from = cell.center().x;
            let bridge = Rect::from_x_y_ranges(from..=from + step_w, y - m.u(0.06)..=y + m.u(0.06));
            painter.rect_filled(bridge, m.u(0.06), ink);
            for x in [from, from + step_w] {
                painter.circle_filled(pos2(x, y), m.u(0.13), ink);
            }
        }
    }
}

/// The step that sounds and whether it is a fill's. While the chain plays, the pattern that sounds is the chain's: there is
/// one only if that is the pattern shown (a fill takes the pattern of the closest entry before it).
fn playing_step(ui: &Ui, module: &ModuleInstance) -> Option<(usize, bool)> {
    let slab = super::super::live_analysis_fast(ui, module.instance_id)?;
    let at = slab.first().copied().filter(|&at| at >= 0.0)?;
    if let Some(&idx) = slab.get(s::VIEW_STEP).filter(|&&v| v >= 0.0) {
        let sounding = (0..=idx as usize)
            .rev()
            .map(|i| s::chain_entry(&module.params, i))
            .find(|&e| (1..=4).contains(&e));
        if sounding.is_some_and(|e| usize::from(e) - 1 != s::slot_of(module.params[s::SLOT])) {
            return None;
        }
    }
    Some((at as usize, slab.get(2).is_some_and(|&f| f > 0.5)))
}

/// A slide between two notes: an S-shaped ribbon that leaves the first note and flows into the second, as thick as the
/// notes at both ends and thinner in between (like the glide of the sound), so it melts into the notes.
fn ribbon(painter: &Painter, from: Pos2, to: Pos2, thick: f32, colour: Color32) {
    const STEPS: usize = 16;
    let mut mesh = Mesh::default();
    for i in 0..=STEPS {
        let u = i as f32 / STEPS as f32;
        // Smoothstep: flat at both ends, so the ribbon runs level into each note.
        let e = u * u * (3.0 - 2.0 * u);
        let centre = pos2(from.x + (to.x - from.x) * u, from.y + (to.y - from.y) * e);
        let half = thick * 0.5 * (0.3 + 0.7 * (2.0 * u - 1.0).powi(2));
        // The ribbon's width lies across its direction, so a steep slide keeps its body (not just a hairline).
        let tangent = vec2(to.x - from.x, (to.y - from.y) * 6.0 * u * (1.0 - u));
        let normal = vec2(-tangent.y, tangent.x) / tangent.length().max(1e-3);
        mesh.colored_vertex(centre - normal * half, colour);
        mesh.colored_vertex(centre + normal * half, colour);
    }
    for i in 0..STEPS as u32 {
        mesh.add_triangle(2 * i, 2 * i + 1, 2 * i + 2);
        mesh.add_triangle(2 * i + 1, 2 * i + 3, 2 * i + 2);
    }
    painter.add(Shape::mesh(mesh));
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pattern(degrees: &[(usize, u8)]) -> Pattern {
        let mut p = [s::Step::REST; s::STEPS];
        for &(i, d) in degrees {
            p[i] = note(usize::from(d));
        }
        p
    }

    /// Drawn out over its neighbours a note is one run with one strike; its slide moves along to its end.
    #[test]
    fn a_longer_note_is_one_run_of_tied_steps() {
        let mut p = pattern(&[(2, 5), (4, 1), (5, 1)]);
        (p[2].accent, p[2].slide) = (true, true);
        let mut ties = 0b10_0000;
        resize(&mut p, &mut ties, (2, 2), 5);
        assert_eq!(run_at(&p, ties, 16, 4), Some((2, 5)));
        assert_eq!(ties, 0b01_1100, "held into 3, 4 and 5 and not out of 5");
        assert!(p[2].accent && !p[3].accent, "struck once");
        assert!(!p[2].slide && p[5].slide, "the slide is at the end");
    }

    /// A shorter note leaves silence, no loose notes.
    #[test]
    fn a_shorter_note_leaves_rests() {
        let mut p = pattern(&[(0, 3), (1, 3), (2, 3), (3, 3), (4, 7)]);
        let mut ties = 0b0111;
        resize(&mut p, &mut ties, (0, 3), 1);
        assert_eq!(run_at(&p, ties, 16, 0), Some((0, 1)));
        assert!(p[2].rest && p[3].rest && !p[4].rest);
        assert_eq!(ties, 0b0001);
    }

    /// Only steps of one pitch with a tie or a slide between them are one note, and none reaches past the length.
    #[test]
    fn a_run_ends_at_another_pitch_a_new_strike_and_the_length() {
        let p = pattern(&[(0, 3), (1, 3), (2, 4), (3, 4), (4, 4)]);
        assert_eq!(run_at(&p, 0b1_1111, 16, 0), Some((0, 1)));
        assert_eq!(run_at(&p, 0b0_0100, 16, 4), Some((4, 4)));
        assert_eq!(run_at(&p, 0b1_1111, 4, 3), Some((2, 3)));
        assert_eq!(run_at(&p, 0b1_1111, 4, 4), None);
    }

    /// Every note of every pattern is in the rows shown, however far it jumps, and a small one gets an octave's room.
    #[test]
    fn the_rows_hold_every_note() {
        for scale in 0..s::SCALES.len() {
            let degrees = s::degrees(scale);
            for low in 0..32u8 {
                for high in low..32 {
                    let (from, rows) = window(&pattern(&[(0, low), (9, high)]), 16, degrees);
                    assert!(rows >= MIN_ROWS);
                    assert!(from <= usize::from(low) && usize::from(high) < from + rows);
                }
            }
        }
        // A note past the length is silent and does not count.
        assert_eq!(window(&pattern(&[(0, 0), (12, 31)]), 8, 21), (0, MIN_ROWS));
    }

    /// Drags on the roll from the middle of step `step` at height `height` (0 … 1 of the grid) by each of `moves` (U).
    fn dragged(module: &mut ModuleInstance, step: usize, height: f32, moves: &[(f32, f32)]) {
        let mut rig = crate::ui::offscreen::Offscreen::new();
        let u = crate::ui::offscreen::metrics().u(1.0);
        let rect = Rect::from_min_size(pos2(10.0, 10.0), vec2(17.0 * u, 7.0 * u));
        let layout = Layout::new(rect, &crate::ui::offscreen::metrics(), 0.0, 9.0);
        let from = pos2(
            layout.grid.left() + (step as f32 + 0.5) * layout.step_w(),
            layout.grid.bottom() - height * layout.grid.height(),
        );
        let w = layout.step_w();
        // Sideways in steps, up and down in U.
        let offsets: Vec<_> = moves.iter().map(|&(x, y)| vec2(x * w, y * u)).collect();
        let mut state = PanelState::default();
        let mut frame = |ui: &mut Ui, cx: &UiCtx| {
            let _ = show(
                ui,
                cx,
                Id::new("roll"),
                rect,
                module,
                &mut state,
                Color32::RED,
            );
        };
        rig.drag(from, &offsets, &mut frame);
        rig.frame(Vec::new(), &mut frame);
    }

    fn sting(degrees: &[(usize, u8)]) -> ModuleInstance {
        let mut module = ModuleInstance::new(s::STING, 4);
        for (i, step) in pattern(degrees).iter().enumerate() {
            module.params[s::PATTERN0 + i] = s::encode(*step);
        }
        module.params[s::TIE0] = 0.0;
        module
    }

    /// The owner's wish: a note's length is set by drawing it out, and what it was drawn over comes back when the finger
    /// does.
    #[test]
    fn a_finger_draws_a_note_longer_and_back() {
        let mut module = sting(&[(2, 1), (4, 3)]);
        dragged(&mut module, 2, 0.1, &[(1.0, 0.0), (2.0, 0.0), (3.0, 0.0)]);
        let (p, ties) = (
            s::read_pattern(&module.params, 0),
            s::tie_mask(&module.params, 0),
        );
        assert_eq!(run_at(&p, ties, 16, 2), Some((2, 5)));
        let mut module = sting(&[(2, 1), (4, 3)]);
        dragged(&mut module, 2, 0.1, &[(1.0, 0.0), (3.0, 0.0), (1.0, 0.0)]);
        let (p, ties) = (
            s::read_pattern(&module.params, 0),
            s::tie_mask(&module.params, 0),
        );
        assert_eq!(run_at(&p, ties, 16, 2), Some((2, 3)));
        assert_eq!(p[4].degree, 3, "the note it passed over is back");
    }

    /// Up is higher, a finger's width per note, on past the rows that were in the picture.
    #[test]
    fn a_finger_lifts_a_note_out_of_the_picture() {
        let mut module = sting(&[(2, 1)]);
        let up = -12.0 * PITCH_STEP;
        dragged(
            &mut module,
            2,
            0.1,
            &[(0.0, -1.0), (0.0, up / 2.0), (0.0, up)],
        );
        let p = s::read_pattern(&module.params, 0);
        assert_eq!((p[2].degree, p[2].rest), (13, false));
        assert!(p.iter().enumerate().all(|(i, step)| i == 2 || step.rest));
    }
}
