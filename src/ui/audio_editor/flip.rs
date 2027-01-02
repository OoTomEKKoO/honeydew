//! `FLIP`, the block's page that makes something new of a loop (owner, 28.12.: "it is fundamental"). `FLIP` rolls a take of
//! the slices ([`clip_ops::flip`]) as far as its six knobs let it; four takes stay in the wells beside it, to be compared as
//! the song plays, and with the clip in its song ([`crate::song::flips`]). Before them stands the ORIGINAL, which every take
//! is made of and nothing but a new cut changes (owner, 2.1.). `KEEP` holds the take that plays, so that no new one takes its
//! well. A take is pulled out of its well to wherever a sound can go, as a sample of its own (owner, 2.1.). A slice held is
//! locked and stays as it is.
//!
//! With a slice in focus ([`super::Tools::focus`]) the page is the same and works on that one alone: `FLIP` throws it anew in
//! the take that plays, and `ORIGINAL` brings back only it.

use std::sync::Arc;

use eframe::egui::{Align2, Id, Rect, Sense, Ui, pos2, vec2};
use honeydew_audio::clip_edit::{ClipEdit, Slice};
use honeydew_audio::sample::SampleData;

use super::{At, AudioEditor};
use crate::icons::{IconId, draw_icon};
use crate::song::{clip_ops, flips};
use crate::ui::UiCtx;
use crate::ui::block::{self, Key, Knob};
use crate::ui::sample_row::{Ctl, RowAction, SliceRow};
use crate::ui::widgets::gear;
use crate::ui::{file_drag, focus};
use eframe::egui::Color32;

pub(crate) use crate::song::flips::TAKES;
/// The knobs, in [`clip_ops::Flip`]'s order.
const NAMES: [&str; 6] = ["ORDER", "REVERSE", "ROLL", "PITCH", "TAPE", "GATE"];
/// Bars in a take's picture, and the sound's peaks they are made of.
const BARS: usize = 36;
const PEAKS: usize = 256;

/// The takes of the clip that is shown.
#[derive(Clone, Debug, Default)]
pub struct Flips {
    pub(crate) kept: flips::Flips,
    /// As the song has them: other ones there (an undo, a file just opened) are taken over.
    stored: Option<Box<flips::Flips>>,
    /// Something changed that no sound came of: the song is still to get it.
    dirty: bool,
    owner: Option<At>,
    /// What each take sounds like and, first, the ORIGINAL, with the slices it was drawn of.
    pictures: [Option<Picture>; TAKES + 1],
    peaks: (usize, Vec<f32>),
}

type Picture = (Vec<Slice>, [f32; BARS]);

impl Flips {
    /// Goes on with clip `at`, whose slices are `plan`'s (`cut`: the song holds them) and whose takes `stored`. As long as
    /// there is no take its slices are the ORIGINAL.
    pub(super) fn follow(
        &mut self,
        at: At,
        plan: &ClipEdit,
        cut: bool,
        sample: &Arc<SampleData>,
        stored: Option<&flips::Flips>,
    ) {
        let id = Arc::as_ptr(sample) as usize;
        let other = self.owner != Some(at) || self.peaks.0 != id;
        if other || self.stored.as_deref() != stored {
            let amounts = self.kept.amounts;
            self.kept = stored.cloned().unwrap_or(flips::Flips {
                amounts,
                ..flips::Flips::default()
            });
            self.stored = stored.cloned().map(Box::new);
            (self.owner, self.dirty) = (Some(at), false);
            if other {
                self.peaks = (id, peaks(sample));
                self.pictures = Default::default();
            }
        }
        if !self.kept.any() && (self.kept.base != plan.slices || self.kept.cut != cut) {
            (self.kept.base, self.kept.cut) = (plan.slices.clone(), cut);
            self.kept.locks.retain(|&i| i < plan.slices.len());
        }
        let takes = (self.kept.takes.iter()).map(|t| t.as_ref().map(|t| &t.slices));
        let all = [Some(&self.kept.base)].into_iter().chain(takes);
        for (shown, slices) in self.pictures.iter_mut().zip(all) {
            let Some(slices) = slices else {
                *shown = None;
                continue;
            };
            if shown.as_ref().is_none_or(|(of, _)| of != slices) {
                let edit = ClipEdit {
                    slices: slices.clone(),
                    ..plan.clone()
                };
                *shown = Some((slices.clone(), picture(&edit, &self.peaks.1)));
            }
        }
    }

    pub(super) fn is_locked(&self, i: usize) -> bool {
        self.kept.locked(i)
    }

    pub(super) fn lock(&mut self, i: usize) {
        self.kept.lock(i);
        self.dirty = true;
    }

    /// The take that plays.
    pub(super) fn playing(&self) -> Option<usize> {
        self.kept.now
    }

    /// The takes as the song is to have them, where it has not.
    pub(crate) fn store(&mut self) -> Option<Box<flips::Flips>> {
        self.dirty = false;
        if self.stored.as_deref() == Some(&self.kept) {
            return None;
        }
        self.stored = Some(Box::new(self.kept.clone()));
        self.stored.clone()
    }

    /// `edit` as the page shows it: a whole clip cut as the ORIGINAL is.
    pub(crate) fn shown(&self, edit: &ClipEdit) -> ClipEdit {
        let mut edit = edit.clone();
        if edit.slices.is_empty() {
            edit.slices.clone_from(&self.kept.base);
        }
        edit
    }

    /// The slices of take `k`.
    pub(crate) fn slices(&self, k: usize) -> Option<&Vec<Slice>> {
        Some(&self.kept.takes.get(k)?.as_ref()?.slices)
    }

    /// `KEEP`: the one that plays is held, or let go.
    pub(crate) fn keep(&mut self) {
        if let Some(take) = self.kept.now.and_then(|k| self.kept.takes[k].as_mut()) {
            take.held ^= true;
        }
    }
}

/// How loud `sample` is along its way, [`PEAKS`] of them, the loudest 1; read here and there in a long one.
fn peaks(sample: &SampleData) -> Vec<f32> {
    let n = sample.frames();
    let all: Vec<f32> = (0..PEAKS)
        .map(|k| {
            let (a, b) = (k * n / PEAKS, (k + 1) * n / PEAKS);
            let every = ((b - a) / 256).max(1);
            (sample.left[a..b].iter().step_by(every)).fold(0.0, |p: f32, v| p.max(v.abs()))
        })
        .collect();
    let top = all.iter().fold(1e-6, |p: f32, v| p.max(*v));
    all.into_iter().map(|v| v / top).collect()
}

/// What `edit` sounds like, as the heights of [`BARS`] bars.
fn picture(edit: &ClipEdit, peaks: &[f32]) -> [f32; BARS] {
    let spans = edit.spans();
    std::array::from_fn(|k| {
        let d = (k as f64 + 0.5) / BARS as f64;
        let Some(s) = spans.iter().find(|s| (s.out.0..s.out.1).contains(&d)) else {
            return 0.0;
        };
        let t = (d - s.out.0) / (s.out.1 - s.out.0);
        let at = (s.src.0 + t * (s.src.1 - s.src.0)) * peaks.len() as f64;
        let peak = peaks.get(at as usize).copied().unwrap_or(0.0);
        (peak * s.level_at(t as f32)).min(1.0)
    })
}

impl AudioEditor {
    /// The page: six knobs, and under them `FLIP`, the takes in their wells and `KEEP`.
    pub(super) fn flip_page(
        &mut self,
        ui: &mut Ui,
        cx: &UiCtx,
        (id, rect): (Id, Rect),
        row: SliceRow,
        ink: Color32,
    ) {
        let m = cx.m;
        let id = id.with("flip");
        let (turn, foot) = block::parts(block::area(rect, m), m);
        let flips = &self.tools.flips;
        let says = |v: f32| format!("{:.0} %", v * 100.0);
        let standard = clip_ops::Flip::default().0;
        let cells: Vec<Knob> = (NAMES.iter().enumerate())
            .map(|(k, name)| Knob {
                name,
                value: flips.kept.amounts.0[k],
                default: standard[k],
                text: &says,
                steps: None,
                marks: &[],
                off: false,
            })
            .collect();
        let turned = block::knobs(ui, cx, (id.with("knobs"), turn), &cells, ink, false);
        // What changed without a sound goes into the song too.
        let mut asked = self.tools.flips.dirty.then_some(Ctl::FlipStore);
        if let Some((k, v)) = turned.to {
            self.tools.flips.kept.amounts.0[k] = v;
        }
        if turned.done {
            asked = Some(Ctl::FlipAgain);
        }
        let focus = self.tools.focus();
        let flips = &self.tools.flips;
        let seats = block::cells(
            foot,
            &[1.3, 1.25, 0.9, 0.9, 0.9, 0.9, 1.1],
            block::KEYS_H,
            m,
        );
        let held = |k: usize| flips.kept.takes[k].as_ref().is_some_and(|t| t.held);
        let mut key = |ui: &mut Ui, name: &'static str, rect: Rect, (off, on), ctl: Ctl| {
            let key = Key {
                disabled: off,
                on,
                ..Key::new(name)
            };
            if block::keys(ui, cx, (id.with(name), rect), &[key], ink).is_some() {
                asked = Some(ctl);
            }
        };
        let full = flips.kept.free().is_none();
        let off = match focus {
            // Into the take that plays, else into a well of its own; a locked one stays as it is.
            Some(i) => {
                let idle = flips.kept.amounts.0.iter().all(|&v| v == 0.0);
                idle || flips.kept.locked(i) || (flips.kept.open().is_none() && full)
            }
            None => row.count < 2 || full,
        };
        key(ui, "FLIP", seats[0], (off, false), Ctl::Flip);
        let now = flips.kept.now;
        let keeps = (now.is_none(), now.is_some_and(held));
        key(ui, "KEEP", seats[TAKES + 2], keeps, Ctl::Keep);
        for (n, shown) in flips.pictures.iter().enumerate() {
            let take = n.checked_sub(1);
            let well = seats[n + 1].shrink2(vec2(m.u(0.05), 0.0));
            let painter = ui.painter();
            gear::glass(painter, cx, well, m.u(0.2));
            let Some((_, shown)) = shown else {
                let dash = Rect::from_center_size(well.center(), vec2(m.u(0.4), m.u(0.05)));
                painter.rect_filled(dash, 0.0, gear::ink(cx, 0.2));
                continue;
            };
            // Something by hand while all wells are held is neither a take nor the ORIGINAL.
            let on = now == take && (take.is_some() || !self.tools.astray);
            let mut room = well.shrink2(vec2(m.u(0.2), m.u(0.28)));
            if take.is_none() {
                let word = Rect::from_x_y_ranges(
                    well.x_range(),
                    well.top() + m.u(0.18)..=well.top() + m.u(0.53),
                );
                let (mid, tone) = (Align2::CENTER_CENTER, gear::ink(cx, 0.85));
                gear::label(painter, cx, word, mid, "ORIGINAL", 7, tone);
                room.min.y = word.bottom() + m.u(0.1);
            }
            let step = room.width() / BARS as f32;
            let tone = if on { ink } else { ink.gamma_multiply(0.42) };
            for (b, level) in shown.iter().enumerate() {
                let x = room.left() + (b as f32 + 0.5) * step;
                let h = (room.height() * level.powf(0.7)).max(m.u(0.04));
                let bar = Rect::from_center_size(pos2(x, room.center().y), vec2(0.58 * step, h));
                painter.rect_filled(bar, 0.0, tone);
            }
            if on {
                gear::rim(painter, cx, well.shrink(m.u(0.03)), m.u(0.18), m.u(0.06));
            }
            if take.is_some_and(held) {
                let at = pos2(well.right() - m.u(0.3), well.top() + m.u(0.32));
                let seat = Rect::from_center_size(at, vec2(m.u(0.2), m.u(0.2)));
                draw_icon(painter, seat, IconId::Locked, gear::ink(cx, 0.9), 0.5, m);
            }
            let (id, sense) = match take {
                Some(k) => (id.with(("take", k)), Sense::click_and_drag()),
                None => (id.with("original"), Sense::click()),
            };
            let touch = focus::interact(ui, well, id, sense);
            crate::haptics::pressed(ui.ctx(), &touch, crate::haptics::Kind::Detent);
            if touch.clicked() {
                asked = Some(take.map_or(Ctl::Original, |k| Ctl::Take(k as u8)));
            } else if touch.drag_started()
                && let Some(k) = take
            {
                file_drag::pull(ui.ctx(), file_drag::Pull::Take(k));
            }
        }
        if let Some(ctl) = asked {
            self.desk.asked = Some(RowAction::Tap(ctl));
        }
    }

    /// What the block says beside the tabs on this page.
    pub(super) fn flip_says(&self, count: usize) -> String {
        match self.tools.flips.kept.locks.len() {
            0 if count < 2 => "1 slice".to_owned(),
            0 => "hold to lock".to_owned(),
            n => format!("{n} locked"),
        }
    }
}
