//! `FLIP`, the block's page that makes something new of a loop (owner, 28.12.: "it is fundamental"). `FLIP` rolls a take of
//! the slices ([`clip_ops::flip`]) as far as its six knobs let it; the last four takes stay in the wells beside it, to be
//! compared as the song plays. A take is always made of the slices as they were, hand's work and all: a tap on the take
//! that plays brings those back, and `KEEP` goes on from the take. A slice held is locked and stays as it is.

use std::sync::Arc;

use eframe::egui::{Id, Rect, Sense, Ui, pos2, vec2};
use honeydew_audio::clip_edit::{ClipEdit, Slice};
use honeydew_audio::sample::SampleData;

use super::{At, AudioEditor};
use crate::song::clip_ops;
use crate::ui::UiCtx;
use crate::ui::block::{self, Key, Knob};
use crate::ui::focus;
use crate::ui::sample_row::{Ctl, RowAction, SliceRow};
use crate::ui::widgets::gear;
use eframe::egui::Color32;

/// How many takes there are to compare.
pub(crate) const TAKES: usize = 4;
/// The knobs, in [`clip_ops::Flip`]'s order.
const NAMES: [&str; 6] = ["ORDER", "REVERSE", "REPEAT", "PITCH", "GATE", "DROP"];
/// Bars in a take's picture, and the sound's peaks they are made of.
const BARS: usize = 36;
const PEAKS: usize = 256;

#[derive(Clone, Debug)]
struct Take {
    seed: u64,
    slices: Vec<Slice>,
    picture: [f32; BARS],
}

/// The takes of one clip.
#[derive(Clone, Debug)]
pub struct Flips {
    pub(crate) amounts: clip_ops::Flip,
    owner: Option<At>,
    /// The slices the takes are made of, and whether the song held them: else the clip was whole.
    base: Vec<Slice>,
    cut: bool,
    takes: [Option<Take>; TAKES],
    /// The one that plays, and the well the next one goes to.
    now: Option<usize>,
    next: usize,
    /// Where the locked slices start in the source.
    locks: Vec<f64>,
    peaks: (usize, Vec<f32>),
}

impl Default for Flips {
    fn default() -> Self {
        Self {
            amounts: clip_ops::Flip::default(),
            owner: None,
            base: Vec::new(),
            cut: false,
            takes: Default::default(),
            now: None,
            next: 0,
            locks: Vec::new(),
            peaks: (0, Vec::new()),
        }
    }
}

impl Flips {
    /// Goes on with clip `at`, whose slices are `plan`'s (`cut`: the song holds them). Slices that are no take's, by hand or
    /// by an undo, are what the next takes are made of.
    pub(super) fn follow(&mut self, at: At, plan: &ClipEdit, cut: bool, sample: &Arc<SampleData>) {
        let id = Arc::as_ptr(sample) as usize;
        if self.owner != Some(at) || self.peaks.0 != id {
            *self = Self {
                amounts: self.amounts,
                owner: Some(at),
                peaks: (id, peaks(sample)),
                ..Self::default()
            };
        }
        let holds = |t: &Option<Take>| t.as_ref().is_some_and(|t| t.slices == plan.slices);
        if self.now.is_some_and(|k| holds(&self.takes[k])) {
            return;
        }
        self.now = self.takes.iter().position(holds);
        if self.now.is_none() && self.base != plan.slices {
            (self.base, self.cut) = (plan.slices.clone(), cut);
            (self.takes, self.next) = (Default::default(), 0);
        }
    }

    fn locked(&self, s: &Slice) -> bool {
        self.locks.contains(&s.start)
    }

    pub(super) fn is_locked(&self, s: &Slice) -> bool {
        self.locked(s)
    }

    /// Locks `s`, or lets it go.
    pub(super) fn lock(&mut self, s: &Slice) {
        match self.locks.iter().position(|&l| l == s.start) {
            Some(i) => drop(self.locks.swap_remove(i)),
            None => self.locks.push(s.start),
        }
    }

    /// A new take of `edit`'s slices.
    pub(crate) fn roll(&mut self, edit: &mut ClipEdit, seed: u64) {
        let k = self.next;
        self.make(edit, k, seed);
        (self.now, self.next) = (Some(k), (k + 1) % TAKES);
    }

    /// The take that plays, made again as the knobs stand now. Whether there is one.
    pub(crate) fn again(&mut self, edit: &mut ClipEdit) -> bool {
        let Some((k, seed)) = (self.now).and_then(|k| Some((k, self.takes[k].as_ref()?.seed)))
        else {
            return false;
        };
        self.make(edit, k, seed);
        true
    }

    fn make(&mut self, edit: &mut ClipEdit, k: usize, seed: u64) {
        edit.slices.clone_from(&self.base);
        let slices = clip_ops::flip(edit, &self.amounts, |s| self.locked(s), seed);
        edit.slices.clone_from(&slices);
        self.takes[k] = Some(Take {
            seed,
            slices,
            picture: picture(edit, &self.peaks.1),
        });
    }

    /// Plays take `k`, or what it was made of where it plays already. Whether there is such a take.
    pub(crate) fn pick(&mut self, edit: &mut ClipEdit, k: usize) -> bool {
        let Some(take) = self.takes.get(k).and_then(Option::as_ref) else {
            return false;
        };
        if self.now == Some(k) {
            self.now = None;
            edit.slices = match self.cut {
                true => self.base.clone(),
                false => Vec::new(),
            };
        } else {
            self.now = Some(k);
            edit.slices.clone_from(&take.slices);
        }
        true
    }

    /// `KEEP`: the next takes are made of the one that plays.
    pub(crate) fn keep(&mut self) {
        if let Some(take) = self.now.take().and_then(|k| self.takes[k].take()) {
            (self.base, self.cut) = (take.slices, true);
            (self.takes, self.next) = (Default::default(), 0);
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
    let places = edit.places();
    std::array::from_fn(|k| {
        let d = (k as f64 + 0.5) / BARS as f64;
        let Some(i) = places.iter().position(|p| (p.0..p.1).contains(&d)) else {
            return 0.0;
        };
        let (s, (a, b)) = (&edit.slices[i], places[i]);
        if s.mute {
            return 0.0;
        }
        let times = f64::from(s.repeat.max(1));
        let t = (d - a) / (b - a) * times;
        // Only its start repeats, and only so much of it rings.
        let t = t.fract() / times;
        if t * times > f64::from(s.decay) {
            return 0.0;
        }
        let t = if s.reverse { 1.0 - t } else { t };
        let at = (s.start + t * (s.end - s.start)) * peaks.len() as f64;
        let peak = peaks.get(at as usize).copied().unwrap_or(0.0);
        (peak * s.gain).min(1.0)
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
                value: flips.amounts.0[k],
                default: standard[k],
                text: &says,
                steps: None,
                off: false,
            })
            .collect();
        let turned = block::knobs(ui, cx, (id.with("knobs"), turn), &cells, ink, false);
        let mut asked = None;
        if let Some((k, v)) = turned.to {
            self.tools.flips.amounts.0[k] = v;
        }
        if turned.done {
            asked = Some(Ctl::FlipAgain);
        }
        let flips = &self.tools.flips;
        let seats = block::cells(foot, &[1.5, 1.0, 1.0, 1.0, 1.0, 1.2], block::KEYS_H, m);
        let mut key = |ui: &mut Ui, name: &'static str, rect: Rect, off: bool, ctl: Ctl| {
            let key = Key {
                disabled: off,
                ..Key::new(name)
            };
            if block::keys(ui, cx, (id.with(name), rect), &[key], ink).is_some() {
                asked = Some(ctl);
            }
        };
        key(ui, "FLIP", seats[0], row.count < 2, Ctl::Flip);
        key(ui, "KEEP", seats[TAKES + 1], flips.now.is_none(), Ctl::Keep);
        for (k, take) in flips.takes.iter().enumerate() {
            let well = seats[k + 1].shrink2(vec2(m.u(0.05), 0.0));
            let painter = ui.painter();
            gear::glass(painter, cx, well, m.u(0.2));
            let Some(take) = take else {
                let dash = Rect::from_center_size(well.center(), vec2(m.u(0.4), m.u(0.05)));
                painter.rect_filled(dash, 0.0, gear::ink(cx, 0.2));
                continue;
            };
            let on = flips.now == Some(k);
            let room = well.shrink2(vec2(m.u(0.2), m.u(0.28)));
            let step = room.width() / BARS as f32;
            let tone = if on { ink } else { ink.gamma_multiply(0.42) };
            for (b, level) in take.picture.iter().enumerate() {
                let x = room.left() + (b as f32 + 0.5) * step;
                let h = (room.height() * level.powf(0.7)).max(m.u(0.04));
                let bar = Rect::from_center_size(pos2(x, room.center().y), vec2(0.58 * step, h));
                painter.rect_filled(bar, 0.0, tone);
            }
            if on {
                gear::rim(painter, cx, well.shrink(m.u(0.03)), m.u(0.18), m.u(0.06));
            }
            let touch = focus::interact(ui, well, id.with(("take", k)), Sense::click());
            crate::haptics::pressed(ui.ctx(), &touch, crate::haptics::Kind::Detent);
            if touch.clicked() {
                asked = Some(Ctl::Take(k as u8));
            }
        }
        if let Some(ctl) = asked {
            self.desk.asked = Some(RowAction::Tap(ctl));
        }
    }

    /// What the block says beside the tabs on this page.
    pub(super) fn flip_says(&self, count: usize) -> String {
        match self.tools.flips.locks.len() {
            0 if count < 2 => "1 slice".to_owned(),
            0 => "hold to lock".to_owned(),
            n => format!("{n} locked"),
        }
    }
}
