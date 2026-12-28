//! ROUNDS (owner, 28.12.): what was played over the running clip, pass by pass, kept without recording it. The page in the
//! lower block of the note and the drum editor shows the last passes in four wells. A tap on one lets it be heard with the
//! clip and shows its notes pale in the grid; nothing is written until `KEEP` (it takes the place of the clip's notes) or
//! `ON TOP` (it goes with them); `LET GO` drops it. The app plays and writes (`app/rounds.rs`); the two talk through the
//! [`Context`]'s data, as the page is deep inside three editors.

use std::sync::Arc;

use eframe::egui::{
    Align2, Color32, Context, Id, Painter, Rect, Sense, Stroke, StrokeKind, Ui, vec2,
};

use crate::song::{Event, PPQ};
use crate::ui::block::{self, Key};
use crate::ui::widgets::gear;
use crate::ui::{UiCtx, focus};

pub(crate) const WELLS: usize = 4;

/// One pass over the clip.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Round {
    /// Counted from the first one of its clip.
    pub n: u32,
    pub events: Vec<Event>,
    /// It is being played now.
    pub now: bool,
}

/// What the page shows.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Shelf {
    /// The last passes, oldest first.
    pub rounds: Vec<Round>,
    /// The one heard with the clip, by its number.
    pub pick: Option<u32>,
    /// The clip's loop in ticks, and the playhead in it.
    pub long: f64,
    pub at: Option<f64>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Ask {
    /// Hear it, or stop hearing it.
    Hear(u32),
    Keep,
    OnTop,
    LetGo,
}

fn shelf_id() -> Id {
    Id::new("rounds shelf")
}

fn ask_id() -> Id {
    Id::new("rounds ask")
}

/// The app's: what the page shows from now on.
pub(crate) fn put(ctx: &Context, shelf: Shelf) {
    ctx.data_mut(|d| d.insert_temp(shelf_id(), Arc::new(shelf)));
}

/// The app's: what the page asked.
pub(crate) fn asked(ctx: &Context) -> Option<Ask> {
    let ask: Option<Option<Ask>> = ctx.data_mut(|d| d.remove_temp(ask_id()));
    ask.flatten()
}

fn shelf(ctx: &Context) -> Arc<Shelf> {
    ctx.data(|d| d.get_temp(shelf_id())).unwrap_or_default()
}

/// The notes to show pale in the grid: the chosen round's, else what is being played.
pub(crate) fn pale(ctx: &Context) -> Vec<Event> {
    let shelf = shelf(ctx);
    let round = match shelf.pick {
        Some(n) => shelf.rounds.iter().find(|r| r.n == n),
        None => shelf.rounds.iter().find(|r| r.now),
    };
    round.map_or(Vec::new(), |r| r.events.clone())
}

/// A pale note in the grid.
pub(crate) fn pale_note(painter: &Painter, cx: &UiCtx, r: Rect, ink: Color32) {
    if !painter.clip_rect().intersects(r) {
        return;
    }
    let r = r.shrink(0.5 * cx.m.t());
    let round = cx.m.u(0.08).min(0.3 * r.width().min(r.height()));
    painter.rect_filled(r, round, ink.gamma_multiply(0.2));
    let ring = Stroke::new(1.1 * cx.m.t(), gear::mix(ink, Color32::WHITE, 0.4));
    painter.rect_stroke(r, round, ring, StrokeKind::Inside);
}

/// Where an event lies: its start and length in ticks, and its row.
fn place(e: &Event) -> Option<(f64, f64, u8)> {
    let beat = f64::from(PPQ);
    match *e {
        Event::Note {
            pos,
            len_beats,
            key,
            ..
        } => Some((pos.into(), len_beats * beat, key)),
        Event::Drum { pos, pad, .. } => Some((pos.into(), beat / 5.0, 127 - pad.min(127))),
        _ => None,
    }
}

/// The page in `page`.
pub(crate) fn page(ui: &mut Ui, cx: &UiCtx, page: Rect, ink: Color32) {
    let (m, id) = (cx.m, Id::new("rounds"));
    let shelf = shelf(ui.ctx());
    let (wells, keys) = block::parts(block::area(page, m), m);
    let mut ask = None;
    let painter = ui.painter().clone();
    let painter = &painter;
    // All wells share their rows, so that two rounds can be told apart.
    let rows = shelf.rounds.iter().flat_map(|r| &r.events);
    let (low, high) = (rows.filter_map(place)).fold((127, 0), |(a, b), p| (p.2.min(a), p.2.max(b)));
    let span = f32::from(high.saturating_sub(low).max(7)) + 1.0;
    for (k, r) in gear::key_rects(wells, &[1.0; WELLS])
        .into_iter()
        .enumerate()
    {
        let well = r.shrink(m.u(0.08));
        gear::glass(painter, cx, well, m.u(0.24));
        let Some(round) = shelf.rounds.get(k) else {
            if k == 0 && shelf.rounds.is_empty() {
                let all = wells.shrink(m.u(0.2));
                let word = "play along while the song runs";
                let ink = gear::ink(cx, 0.55);
                gear::label(painter, cx, all, Align2::CENTER_CENTER, word, 9, ink);
            }
            continue;
        };
        let on = shelf.pick == Some(round.n);
        let bright = on || (round.now && shelf.pick.is_none());
        let word = well
            .with_max_y(well.top() + m.u(0.75))
            .shrink2(vec2(m.u(0.24), 0.0));
        let tone = gear::ink(cx, if bright { 1.0 } else { 0.55 });
        let name = format!("ROUND {}", round.n);
        gear::label(painter, cx, word, Align2::LEFT_CENTER, &name, 7, tone);
        let state = match (on, round.now) {
            (true, _) => "HEARD",
            (_, true) => "NOW",
            _ => "",
        };
        gear::label(painter, cx, word, Align2::RIGHT_CENTER, state, 7, ink);
        let pic = well
            .with_min_y(word.bottom())
            .shrink2(vec2(m.u(0.24), m.u(0.2)));
        for q in 1..4 {
            let x = pic.left() + pic.width() * q as f32 / 4.0;
            let line = Rect::from_x_y_ranges(x..=x + 0.4 * m.t(), pic.y_range());
            painter.rect_filled(line, 0.0, Color32::from_white_alpha(14));
        }
        let long = shelf.long.max(1.0);
        let x = |tick: f64| pic.left() + (tick / long).min(1.0) as f32 * pic.width();
        for (at, len, row) in round.events.iter().filter_map(place) {
            let y = pic.bottom() - (f32::from(row - low) + 1.0) / span * pic.height();
            let h = (0.75 * pic.height() / span).max(m.u(0.08));
            // One under a finger still grows with the playhead.
            let len = match (round.now && len == 0.0, shelf.at) {
                (true, Some(now)) => (now - at).max(0.0),
                _ => len,
            };
            let right = x(at + len).max(x(at) + m.u(0.1));
            let r = Rect::from_x_y_ranges(x(at)..=right, y..=y + h);
            let tone = ink.gamma_multiply(if bright { 1.0 } else { 0.5 });
            painter.rect_filled(r, m.u(0.04), tone);
        }
        if let Some(at) = shelf.at.filter(|_| bright) {
            let line = Rect::from_x_y_ranges(x(at)..=x(at) + 0.8 * m.t(), pic.y_range());
            painter.rect_filled(line, 0.0, Color32::from_white_alpha(190));
        }
        if on {
            gear::rim(painter, cx, well.shrink(m.u(0.03)), m.u(0.22), m.u(0.07));
        }
        let touch = focus::interact(ui, well, id.with(("well", k)), Sense::click());
        crate::haptics::pressed(ui.ctx(), &touch, crate::haptics::Kind::Detent);
        // The one under way is not heard back.
        if touch.clicked() && !round.now {
            ask = Some(Ask::Hear(round.n));
        }
    }
    let none = !shelf.rounds.iter().any(|r| !r.now);
    let row = ["LET GO", "ON TOP", "KEEP"].map(|name| Key {
        disabled: none,
        ..Key::new(name)
    });
    if let Some((k, _)) = block::keys(ui, cx, (id.with("keys"), keys), &row, ink) {
        ask = Some([Ask::LetGo, Ask::OnTop, Ask::Keep][k]);
    }
    if let Some(ask) = ask {
        page_ask(ui.ctx(), ask);
    }
}

/// The page asks the app.
pub(crate) fn page_ask(ctx: &Context, ask: Ask) {
    ctx.data_mut(|d| d.insert_temp(ask_id(), Some(ask)));
    ctx.request_repaint();
}
