//! The Analyzer (`honeydew_audio::analyzer`), one block high: five pages, all built alike (the owner's choice from pictures,
//! 1.1. and 2.1.). Over everything the window; under it the pages, two knobs beside three answers in words and numbers, and
//! a foot with what the page is held against, what it spans and what can be done. What is set once and then left alone is in
//! the card's ≡ menu ([`sheet`]).
//!
//! The window is drawn by [`Screen`], which a card and the window pulled out of it ([`crate::ui::pinned`]) share. Only the
//! page in sight is worked out, by the audio as here.

use std::sync::{Arc, Mutex};

use eframe::egui::{
    Align2, Color32, Context, Id, Mesh, Painter, Pos2, Rect, Sense, Ui, pos2, vec2,
};
use honeydew_audio::analysis::analyzer::{self as heard, Seen};
use honeydew_audio::analyzer as a;
use honeydew_audio::eq_one::find::{Clash, clash, overlap};
use honeydew_audio::filter::view as ear;

use super::display as shown;
use super::live_analysis_fast;
use crate::metrics::FontSize;
use crate::panels::build::*;
use crate::panels::{Ink, PanelState, text_env};
use crate::song::ModuleInstance;
use crate::ui::UiCtx;
use crate::ui::widgets::gear::{self, Key};
use crate::ui::widgets::{pick, picture};

/// The page, for the knobs that are its own (screen only).
const PAGE: &str = "analyzer page";
/// The engine's own page, sent whenever the song's is another: to look at another page is no edit.
pub(crate) const PAGE_NOW: u32 = a::PAGE_NOW;

/// The window of the spectrum, dB, and its bars.
const TOP: f32 = 20.0;
const BOTTOM: f32 = -48.0;
const BARS: usize = 170;
/// The strips PHASE shows before the beat: how a sound begins is seen only with what is before it (owner, 2.1.). The
/// picture goes round, so these are the last ones of the span.
const LEAD: usize = heard::STRIPS / 8;
/// The window of the loudness, and how far a level may be off and still be right.
const LOUD: f32 = 3.0;
const SOFT: f32 = -30.0;
const ABOUT: f32 = 1.25;
/// What is well and what wants a hand. The red is its own, so that it stands apart from an orange track too.
const GOOD: Color32 = Color32::from_rgb(84, 178, 128);
const BAD: Color32 = Color32::from_rgb(214, 74, 74);
/// Under this a sound is none, dB.
const SILENT: f32 = -72.0;

/// What a level can be for, and where that is, LUFS.
const FOR: [(&str, f32); 3] = [("STREAM", -14.0), ("CLUB", -8.0), ("MAX", -5.5)];

pub(in crate::panels) fn panel() -> Panel {
    let row = |id, draw: Draw, h: Size| display(id).draw(draw).h(h).margins(0.0, 0.0, 0.1, 0.0);
    let small = |id, label, p: usize| {
        knob(id, label)
            .label_ink(Ink::TextMuted)
            .font(FontSize::Pt8)
            .ink(Ink::Channel)
            .value_text()
            .margins(0.05, 0.05, 0.0, 0.05)
            .w(Size::U(2.75))
            .p(p)
    };
    let knobs = [
        [("SPEED", a::SPEED), ("TILT", a::TILT)],
        [("SHIFT", a::SHIFT), ("UP TO", a::UP_TO)],
        [("ZOOM", a::ZOOM), ("HEIGHT", a::HEIGHT)],
        [("TARGET", a::TARGET), ("TIME", a::TIME)],
        [("SPEED", a::SPEED), ("MONO TO", a::MONO_TO)],
    ];
    let pages = (0u32..).zip(knobs).map(|(p, [one, two])| {
        hstack([
            small(100 + 10 * p, one.0, one.1),
            small(101 + 10 * p, two.0, two.1),
            display(50 + p).draw(says),
        ])
        .show(Show::Flag(PAGE, p as usize))
    });
    Panel::new(vstack([vstack([
        row(1, window, Size::Flex(1.0)),
        row(2, tabs_row, Size::U(1.35)),
        layer(pages).h(Size::U(3.1)).margins(0.0, 0.0, 0.1, 0.0),
        display(3).draw(foot).h(Size::U(1.45)),
    ])
    .margins(0.08, 0.12, -0.32, 0.12)]))
}

/// What the ≡ menu has of the Analyzer: sliders, and keys where there are items.
pub(crate) const SHEET: [(usize, &str, &[&str]); 6] = [
    (a::GAIN, "INPUT", &[]),
    (a::TUNING, "TUNING", &[]),
    (a::CHANNEL, "HEARS", &a::CHANNEL_ITEMS),
    (a::METER, "METER", &a::METER_ITEMS),
    (a::LINEAR, "SCALE", &a::SCALE_ITEMS),
    (a::DC_BLOCK, "DC BLOCK", &["OFF", "ON"]),
];

fn page(module: &ModuleInstance) -> usize {
    a::item(module.params[a::PAGE], a::PAGES.len())
}

fn item(module: &ModuleInstance, p: usize, items: &[&str]) -> usize {
    a::item(module.params[p], items.len())
}

/// Writes `v` to param `p`, which is reported where that changed it.
fn write(module: &mut ModuleInstance, p: usize, v: f32, changed: &mut Vec<usize>) {
    if module.params[p] != v {
        module.params[p] = v;
        changed.push(p);
    }
}

fn db(energy: f32) -> f32 {
    10.0 * energy.max(1e-12).log10()
}

/// What a window keeps of what it heard.
#[derive(Default)]
struct Memory {
    page: usize,
    last: Option<Arc<[f32]>>,
    time: f64,
    /// It stands still on this.
    frozen: Option<Arc<[f32]>>,
    /// The two spectra as they are shown, their means (as energies), and how both were lately, for where they clash.
    levels: [Vec<f32>; 2],
    means: [Vec<f32>; 2],
    lately: [Vec<f32>; 2],
    hold: usize,
    overlap: Vec<f32>,
    clash: Option<Clash>,
    /// The spectrum as it was when BEFORE was tapped.
    before: Option<Vec<f32>>,
    meet: Option<Meet>,
}

/// What PHASE says: how much louder both are together than each for itself, the same with the one turned over, how much of
/// the span they sound at once, and the best SHIFT (ms) with what it gives.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Meet {
    now: f32,
    flipped: f32,
    share: f32,
    best: Option<(f32, f32)>,
}

type Shared = Arc<Mutex<Memory>>;

fn memory(ctx: &Context, id: Id) -> Shared {
    ctx.data_mut(|d| d.get_temp_mut_or_default::<Shared>(id).clone())
}

/// What the window shows, and what it needs to know for it.
pub(crate) struct Screen<'a> {
    pub params: &'a [f32],
    /// The other track's name.
    pub other: Option<String>,
    pub slab: Option<Arc<[f32]>>,
    /// A window of its own keeps its own memory.
    pub id: Id,
    pub ink: Color32,
    pub tempo: f32,
}

impl Screen<'_> {
    fn page(&self) -> usize {
        a::item(self.params[a::PAGE], a::PAGES.len())
    }

    /// Takes in what is heard, if it is new, and gives what is to be shown.
    fn hear(&self, now: f64, memory: &mut Memory) -> Option<Arc<[f32]>> {
        let page = self.page();
        if memory.page != page {
            *memory = Memory {
                page,
                before: memory.before.take(),
                ..Default::default()
            };
        }
        if let Some(frozen) = &memory.frozen {
            return Some(frozen.clone());
        }
        let slab = self.slab.clone()?;
        let seen = heard::seen(&slab).filter(|s| s.page() == page)?;
        if memory.last.as_ref().is_some_and(|last| *last == slab) {
            return Some(slab);
        }
        let dt = ((now - memory.time) as f32).clamp(0.0, 0.25);
        memory.time = now;
        match page {
            a::SPECTRUM | a::STEREO => self.hear_levels(&seen, dt, memory),
            a::PHASE => memory.meet = meet(&seen, self.params, self.tempo),
            _ => {}
        }
        memory.last = Some(slab.clone());
        Some(slab)
    }

    fn hear_levels(&self, seen: &Seen, dt: f32, memory: &mut Memory) {
        let Some(levels) = seen.levels() else {
            return;
        };
        let hold = match self.page() {
            a::SPECTRUM => a::item(self.params[a::HOLD], a::HOLD_ITEMS.len()),
            _ => 0,
        };
        if memory.hold != hold || memory.levels[0].len() != levels.len() {
            memory.hold = hold;
            memory.levels = std::array::from_fn(|c| levels.iter().map(|l| l[c]).collect());
            memory.means =
                std::array::from_fn(|c| (levels.iter().map(|l| 10f32.powf(0.1 * l[c]))).collect());
        }
        // A mean over some seconds; silence does not wear it away.
        let sounds = levels.iter().any(|l| l[0].max(l[1]) > SILENT);
        let way = 1.0 - (-dt / 3.0).exp();
        for c in 0..2 {
            for (k, l) in levels.iter().enumerate() {
                let shown = &mut memory.levels[c][k];
                *shown = match hold {
                    0 => l[c],
                    1 => {
                        let mean = &mut memory.means[c][k];
                        if sounds {
                            *mean += (10f32.powf(0.1 * l[c]) - *mean) * way;
                        }
                        db(*mean)
                    }
                    _ => shown.max(l[c]),
                };
            }
            // Up at once, down slowly: two that take turns are in each other's way too.
            let lately = &mut memory.lately[c];
            lately.resize(levels.len(), ear::QUIET);
            for (k, l) in lately.iter_mut().zip(&levels) {
                *k = l[c].max(*k - 12.0 * dt);
            }
        }
        if self.page() == a::SPECTRUM && self.other.is_some() {
            memory.overlap = overlap(&memory.lately[0], &memory.lately[1]);
            memory.clash = clash(&memory.overlap);
        } else {
            memory.overlap.clear();
            memory.clash = None;
        }
    }

    /// The window and the groove under it.
    pub(crate) fn show(&self, ui: &Ui, cx: &UiCtx, r: Rect) -> Rect {
        let (hole, groove) = shown::display(ui, cx, r);
        let f = shown::field(cx, hole);
        let shared = memory(ui.ctx(), self.id);
        let mut memory = shared.lock().unwrap();
        let slab = self.hear(ui.input(|i| i.time), &mut memory);
        let seen = slab.as_deref().and_then(heard::seen);
        let pen = Pen {
            p: ui.painter().with_clip_rect(hole),
            cx,
            f,
            groove,
            ink: self.ink,
            good: GOOD,
            bad: BAD,
            px: 1.0 / cx.m.ppp(),
            groove_p: ui.painter(),
        };
        match self.page() {
            a::SPECTRUM => self.spectrum(&pen, &memory),
            a::PHASE => self.phase(&pen, seen),
            a::SCOPE => self.scope(&pen, seen),
            a::LEVEL => self.level(&pen, seen),
            _ if a::item(self.params[a::CLOUD], 2) == 1 => cloud(&pen, seen),
            _ => self.stereo(&pen, &memory),
        }
        f
    }

    /// The bars' places, and the pitches each covers.
    fn bars(&self, f: Rect) -> impl Iterator<Item = (f32, f32, f32, f32)> + use<> {
        let linear = self.params[a::LINEAR] >= 0.5 && self.page() == a::SPECTRUM;
        let w = f.width() / BARS as f32;
        let hz = move |t: f32| match linear {
            true => 20.0 + 19_980.0 * t,
            false => 20.0 * 1000f32.powf(t),
        };
        (0..BARS).map(move |k| {
            let t = |k: usize| k as f32 / BARS as f32;
            (f.left() + k as f32 * w, w, hz(t(k)), hz(t(k + 1)))
        })
    }

    fn pitches(&self, pen: &Pen) {
        let linear = self.params[a::LINEAR] >= 0.5 && self.page() == a::SPECTRUM;
        let marks: &[(f32, &str)] = match linear {
            false => &shown::MARKS,
            true => &[
                (2500.0, "2.5K"),
                (5000.0, "5K"),
                (7500.0, "7.5K"),
                (10_000.0, "10K"),
                (12_500.0, "12.5K"),
                (15_000.0, "15K"),
                (17_500.0, "17.5K"),
            ],
        };
        for &(hz, text) in marks {
            let t = match linear {
                true => (hz - 20.0) / 19_980.0,
                false => shown::place(hz),
            };
            let x = pen.f.left() + t * pen.f.width();
            pen.bar(x, pen.px, pen.f.top(), pen.f.bottom(), pen.pale(0.08));
            pen.mark(x, text);
        }
    }

    fn spectrum(&self, pen: &Pen, memory: &Memory) {
        let f = pen.f;
        let tilt = a::tilt_db(self.params[a::TILT]);
        let y = |v: f32| f.bottom() - ((v - BOTTOM) / (TOP - BOTTOM)).clamp(0.0, 1.0) * f.height();
        self.pitches(pen);
        for v in [-36.0, -24.0, -12.0, 0.0, 12.0] {
            pen.bar(f.left(), f.width(), y(v), y(v) + pen.px, pen.pale(0.05));
        }
        let [own, other] = &memory.levels;
        if own.is_empty() {
            pen.words(f.center().x, f.center().y, "PLAY TO SEE", pen.pale(0.7));
            return;
        }
        let at = |x: &[f32], lo: f32, hi: f32| {
            // Nothing stays nothing, however far the tilt lifts the highs (owner, 2.1.: bars that stood in silence).
            match loudest(x, lo, hi) {
                v if v <= ear::QUIET + 1.0 => BOTTOM,
                v => v + tilt * ((lo * hi).sqrt() / 55.0).log2() + 6.0,
            }
        };
        let dark = gear::mix(pen.ink, Color32::BLACK, 0.25);
        let mut line = Vec::new();
        for (x, w, lo, hi) in self.bars(f) {
            let mine = at(own, lo, hi);
            if self.other.is_some() {
                let its = at(other, lo, hi);
                pen.bar(x, 0.72 * w, y(its), f.bottom(), pen.pale(0.26));
                pen.bar(x, 0.72 * w, y(mine), f.bottom(), dark);
                if !memory.overlap.is_empty() && loudest(&memory.overlap, lo, hi) > 0.25 {
                    pen.bar(x, 0.72 * w, y(mine.min(its)), f.bottom(), pen.bad);
                }
            } else {
                pen.bar(x, 0.72 * w, y(mine), f.bottom(), dark);
            }
            if let Some(before) = &memory.before {
                line.push(pos2(x + 0.36 * w, y(at(before, lo, hi))));
            }
        }
        if line.len() > 1 {
            pen.p
                .add(gear::wire(line, 0.8 * pen.cx.m.t(), pen.pale(0.85)));
            let x = f.right() - pen.cx.m.u(3.0);
            pen.words(x, pen.head(), "LINE: BEFORE", pen.pale(0.85));
        }
        if let Some(name) = &self.other {
            pen.words(f.left(), pen.head(), name, pen.pale(0.7));
        }
    }

    /// The lines of the beats across what is shown, with their names.
    fn beats(&self, pen: &Pen) {
        let f = pen.f;
        let span = a::beats(self.params, self.page());
        let zoom = match self.page() {
            a::SCOPE => a::zoom(self.params[a::ZOOM]),
            _ => 1.0,
        };
        let from = self.params[a::PLACE] * (1.0 - 1.0 / zoom);
        let lead = match self.page() {
            a::PHASE => LEAD as f32 / heard::STRIPS as f32,
            _ => 0.0,
        };
        for k in 0..4 {
            let t = k as f32 / 4.0;
            let x = f.left() + (lead + t) * f.width();
            let strong = if k == 0 { 0.16 } else { 0.08 };
            pen.bar(x, pen.px, f.top(), f.bottom(), pen.pale(strong));
            let beat = span * if zoom > 1.0 { from + t / zoom } else { t };
            // Beats where whole ones are seen, else the time since the beat.
            let text = match span > 1.0 && zoom < 1.01 {
                true => format!("BEAT {}", k + 1),
                false => format!("{:.0} ms", beat * 60_000.0 / self.tempo),
            };
            pen.mark(x + pen.cx.m.u(0.7), &text);
        }
    }

    fn phase(&self, pen: &Pen, seen: Option<Seen>) {
        let (m, f) = (pen.cx.m, pen.f);
        self.beats(pen);
        let Some(name) = &self.other else {
            pen.words(
                f.center().x,
                f.center().y,
                "CHOOSE A TRACK: AGAINST",
                pen.pale(0.8),
            );
            return;
        };
        let strip = Rect::from_min_max(pos2(f.left(), f.bottom() - m.u(0.42)), f.max);
        let waves = Rect::from_min_max(f.min, pos2(f.right(), strip.top() - m.u(0.12)));
        let (c, half) = (waves.center().y, 0.5 * waves.height());
        let bright = picture::bright(pen.ink);
        if let Some(seen) = seen {
            let per = heard::COLUMNS / heard::STRIPS;
            let from = heard::COLUMNS - LEAD * per;
            let [own, other] = seen.waves().map(|w| [&w[from..], &w[..from]].concat());
            let top = (own.iter().chain(&other)).fold(0.01f32, |m, v| m.max(v.abs()));
            let y = |v: f32| c - half * 0.96 * (v / top);
            let w = f.width() / heard::COLUMNS as f32;
            let x = |k: usize| f.left() + (k as f32 + 0.5) * w;
            let line = |v: &[f32]| -> Vec<Pos2> {
                v.iter()
                    .enumerate()
                    .map(|(k, v)| pos2(x(k), y(*v)))
                    .collect()
            };
            let (own_line, other_line) = (line(&own), line(&other));
            pen.body(&other_line, c, half, pen.pale(0.4));
            pen.body(&own_line, c, half, pen.ink);
            let mut both = both(&seen, self.params, self.tempo);
            both.rotate_right(LEAD);
            let wide = f.width() / heard::STRIPS as f32;
            for (k, both) in both.iter().enumerate() {
                let x = f.left() + k as f32 * wide;
                let (a, z) = (strip.top(), strip.bottom());
                let Some(q) = both else {
                    pen.bar(x, wide, a, z, pen.pale(0.06));
                    continue;
                };
                let tone = if *q < 0.0 { pen.bad } else { pen.good };
                let strength = (0.25 + 1.2 * q.abs()).min(1.0);
                pen.bar(x, wide, a, z, tone.gamma_multiply(strength));
                // What they take from each other, between the two.
                if *q < -0.1 {
                    for i in k * per..(k + 1) * per {
                        if own[i] * other[i] < 0.0 {
                            let s = own[i].abs().min(other[i].abs());
                            pen.bar(f.left() + i as f32 * w, w, y(s), y(-s), {
                                pen.bad.gamma_multiply(0.45)
                            });
                        }
                    }
                }
            }
            pen.p
                .add(gear::wire(other_line, 1.0 * m.t(), pen.pale(0.75)));
            pen.p.add(gear::wire(own_line, 1.2 * m.t(), bright));
            pen.now((seen.way() + LEAD as f32 / heard::STRIPS as f32).fract());
        }
        pen.words(f.left(), pen.head(), name, pen.pale(0.8));
        let wide = gear::width(&pen.p, pen.cx, name, 7.0) + m.u(0.7);
        pen.words_from(f.left() + wide, pen.head(), "THIS TRACK", bright);
    }

    fn scope(&self, pen: &Pen, seen: Option<Seen>) {
        let (m, f) = (pen.cx.m, pen.f);
        self.beats(pen);
        let (c, half) = (f.center().y, 0.48 * f.height());
        let by = 10f32.powf(a::height_db(self.params[a::HEIGHT]) / 20.0);
        for v in [1.0f32, 0.5, 0.25, 0.125] {
            let y = half * v * by;
            // Lines too near to each other say nothing.
            if y > half * 1.01 || y < half * 0.2 {
                continue;
            }
            for s in [-1.0, 1.0] {
                pen.bar(
                    f.left(),
                    f.width(),
                    c + s * y,
                    c + s * y + pen.px,
                    pen.pale(0.08),
                );
            }
            let room =
                Rect::from_min_size(pos2(f.right() - m.u(1.2), c - y), vec2(m.u(1.1), m.u(0.4)));
            let text = match v {
                1.0 => "0 dB".to_owned(),
                v => format!("{:.0}", 20.0 * v.log10()),
            };
            gear::label(
                &pen.p,
                pen.cx,
                room,
                Align2::RIGHT_CENTER,
                &text,
                6,
                pen.pale(0.4),
            );
        }
        pen.bar(f.left(), f.width(), c, c + pen.px, pen.pale(0.14));
        let Some(seen) = seen else {
            return;
        };
        let w = f.width() / heard::COLUMNS as f32;
        let trace = |which: usize| -> Vec<Pos2> {
            let [low, high] = seen.reach(which);
            let mut line = Vec::with_capacity(2 * heard::COLUMNS);
            let mut last = 0.0;
            for k in 0..heard::COLUMNS {
                let x = f.left() + (k as f32 + 0.5) * w;
                let y = |v: f32| c - half * (by * v).clamp(-1.0, 1.0);
                // From where the line is, first to the nearer end.
                let (one, two) = match (last - low[k]).abs() <= (last - high[k]).abs() {
                    true => (low[k], high[k]),
                    false => (high[k], low[k]),
                };
                line.push(pos2(x, y(one)));
                if half * by * (high[k] - low[k]) > 0.5 * pen.px {
                    line.push(pos2(x, y(two)));
                }
                last = two;
            }
            line
        };
        if self.other.is_some() {
            let line = trace(1);
            pen.body(&line, c, half, pen.pale(0.5));
            pen.p.add(gear::wire(line, 0.7 * m.t(), pen.pale(0.4)));
        }
        let line = trace(0);
        pen.body(&line, c, half, pen.ink);
        pen.line(line, 0.8);
        let zoom = a::zoom(self.params[a::ZOOM]);
        let from = self.params[a::PLACE] * (1.0 - 1.0 / zoom);
        pen.now((seen.way() - from) * zoom);
        if let Some(name) = &self.other {
            pen.words(f.left(), pen.head(), name, pen.pale(0.7));
        }
    }

    fn level(&self, pen: &Pen, seen: Option<Seen>) {
        let (m, f) = (pen.cx.m, pen.f);
        let y = |v: f32| f.bottom() - ((v - SOFT) / (LOUD - SOFT)).clamp(0.0, 1.0) * f.height();
        let time = a::time_s(self.params[a::TIME]);
        for k in 0..3 {
            let x = f.left() + m.u(0.7) + k as f32 * f.width() / 3.0;
            pen.mark(x, &format!("-{:.0} s", time * (3 - k) as f32 / 3.0));
        }
        pen.mark(f.right() - m.u(0.6), "NOW");
        let target = a::target_lufs(self.params[a::TARGET]);
        let (top, low) = (y(target + ABOUT), y(target - ABOUT));
        pen.bar(f.left(), f.width(), top, low, pen.good.gamma_multiply(0.22));
        for y in [top, low] {
            pen.bar(
                f.left(),
                f.width(),
                y,
                y + pen.px,
                pen.good.gamma_multiply(0.7),
            );
        }
        let mut over = false;
        if let Some(seen) = seen {
            let meter = a::item(self.params[a::METER], a::METERS);
            let n = ((time / heard::ENTRY) as usize).clamp(2, heard::ENTRIES);
            let w = f.width() / n as f32;
            let mut line = Vec::new();
            for k in 0..n {
                let v = seen.entry(n - 1 - k)[meter];
                let x = f.left() + k as f32 * w;
                if v <= SOFT {
                    pen.line(std::mem::take(&mut line), 1.0);
                    continue;
                }
                pen.bar(x, w, y(v), f.bottom(), pen.ink.gamma_multiply(0.34));
                if v > target + ABOUT {
                    over = true;
                    pen.bar(x, w, y(v), y(target + ABOUT), pen.bad);
                }
                line.push(pos2(x + 0.5 * w, y(v)));
            }
            pen.line(line, 1.0);
        }
        for v in [-24.0, -18.0, -12.0, -6.0, 0.0] {
            pen.bar(f.left(), f.width(), y(v), y(v) + pen.px, pen.pale(0.06));
            let room =
                Rect::from_min_size(pos2(f.right() - m.u(1.0), y(v)), vec2(m.u(0.9), m.u(0.4)));
            gear::label(
                &pen.p,
                pen.cx,
                room,
                Align2::RIGHT_CENTER,
                &format!("{v:.0}"),
                6,
                pen.pale(0.4),
            );
        }
        let name = match which(target) {
            Some(k) => format!("{} LEVEL", FOR[k].0),
            None => "YOUR LEVEL".to_owned(),
        };
        let c = gear::mix(pen.good, Color32::WHITE, 0.4);
        pen.words(f.left(), 0.5 * (top + low), &name, c);
        if over {
            let c = gear::mix(pen.bad, Color32::WHITE, 0.3);
            pen.words(f.left(), pen.head(), "TOO LOUD", c);
        }
    }

    /// How wide the sound is at each pitch, mirrored about the line that is mono: past the two lines it is lost there.
    fn stereo(&self, pen: &Pen, memory: &Memory) {
        let (m, f) = (pen.cx.m, pen.f);
        let (c, half) = (f.center().y, 0.48 * f.height());
        self.pitches(pen);
        let [mid, side] = &memory.levels;
        if let Some(hz) = a::mono_hz(self.params[a::MONO_TO]) {
            let x = f.left() + shown::place(hz) * f.width();
            pen.bar(
                f.left(),
                x - f.left(),
                f.top(),
                f.bottom(),
                pen.ink.gamma_multiply(0.1),
            );
            pen.bar(
                x,
                pen.px * 2.0,
                f.top(),
                f.bottom(),
                pen.ink.gamma_multiply(0.6),
            );
        }
        if !mid.is_empty() {
            // As loud as it is shown counts, as the ear weighs pitches.
            let weigh = |lo: f32, hi: f32| 4.5 * ((lo * hi).sqrt() / 55.0).log2();
            let all: Vec<_> = (self.bars(f))
                .map(|(x, w, lo, hi)| {
                    let (a, b) = (loudest(mid, lo, hi), loudest(side, lo, hi));
                    (x, w, a, b, a.max(b) + weigh(lo, hi))
                })
                .collect();
            let top = all.iter().fold(-40.0f32, |m, a| m.max(a.4));
            for (x, w, a, b, loud) in all {
                let there = ((loud - top) / 42.0 + 1.0).clamp(0.0, 1.0);
                if there <= 0.0 {
                    continue;
                }
                let wide = (1.0 / (1.0 + 10f32.powf((a - b) / 20.0))).clamp(0.02, 1.0);
                // Past the line it turns to red, little by little.
                let t = ((wide - 0.46) / 0.12).clamp(0.0, 1.0);
                let tone = gear::mix(pen.ink, pen.bad, t).gamma_multiply(0.15 + 0.85 * there);
                pen.bar(x, 0.74 * w, c - half * wide, c + half * wide, tone);
            }
        }
        pen.bar(f.left(), f.width(), c, c + pen.px, pen.pale(0.3));
        for s in [-0.5, 0.5] {
            let y = c + s * half;
            pen.bar(f.left(), f.width(), y, y + pen.px, pen.pale(0.25));
        }
        let c1 = gear::mix(pen.bad, Color32::WHITE, 0.25);
        pen.words(f.left(), c - 0.5 * half - m.u(0.36), "LOST IN MONO", c1);
        pen.words(f.left(), c, "MONO", pen.pale(0.75));
    }
}

/// The last moment's sound as points: up and down is mono, to the sides is wide.
fn cloud(pen: &Pen, seen: Option<Seen>) {
    let (m, f) = (pen.cx.m, pen.f);
    let (c, half) = (f.center(), 0.48 * f.height());
    for s in [-1.0, 1.0] {
        let far = vec2(s * half, half);
        for v in [far, -far] {
            pen.p.line_segment([c, c + v], (pen.px, pen.pale(0.1)));
        }
    }
    pen.bar(c.x, pen.px, f.top(), f.bottom(), pen.pale(0.2));
    for (x, text) in [(c.x - half, "LEFT"), (c.x, "CENTRE"), (c.x + half, "RIGHT")] {
        pen.mark(x, text);
    }
    let Some(seen) = seen else {
        return;
    };
    let points: Vec<[f32; 2]> = seen.points().collect();
    let top = (points.as_flattened().iter()).fold(0.02f32, |m, v| m.max(v.abs()));
    let n = points.len() as f32;
    for (k, [l, r]) in points.into_iter().enumerate() {
        let (x, y) = (0.5 * (r - l) / top, 0.5 * (l + r) / top);
        let at = c + vec2(x * 2.0 * half, -y * half);
        // To the sides and against each other: lost in mono.
        let tone = match x.abs() > y.abs() {
            true => pen.bad,
            false => pen.ink,
        };
        let tone = tone.gamma_multiply(0.25 + 0.75 * k as f32 / n);
        let dot = Rect::from_center_size(at, vec2(1.0, 1.0) * 1.3 * m.t());
        pen.p.rect_filled(dot, 0.0, tone);
    }
    let c1 = gear::mix(pen.bad, Color32::WHITE, 0.25);
    pen.words(f.left(), c.y, "LOST IN MONO", c1);
}

/// What draws in the window.
struct Pen<'a> {
    p: Painter,
    groove_p: &'a Painter,
    cx: &'a UiCtx<'a>,
    f: Rect,
    groove: Rect,
    ink: Color32,
    good: Color32,
    bad: Color32,
    px: f32,
}

impl Pen<'_> {
    fn pale(&self, t: f32) -> Color32 {
        gear::ink(self.cx, t)
    }

    fn bar(&self, x: f32, w: f32, a: f32, b: f32, c: Color32) {
        let r = Rect::from_min_max(pos2(x, a.min(b)), pos2(x + w, a.max(b)));
        self.p.rect_filled(r, 0.0, c);
    }

    fn line(&self, line: Vec<Pos2>, w: f32) {
        if line.len() > 1 {
            self.p.add(gear::wire(line, w * self.cx.m.t(), self.ink));
        }
    }

    fn mark(&self, x: f32, text: &str) {
        let at = pos2(x, self.groove.center().y);
        let room = Rect::from_center_size(at, vec2(self.cx.m.u(1.6), self.groove.height()));
        let center = Align2::CENTER_CENTER;
        gear::label(
            self.groove_p,
            self.cx,
            room,
            center,
            text,
            7,
            self.pale(0.6),
        );
    }

    /// Where words at the window's top stand.
    fn head(&self) -> f32 {
        self.f.top() + self.cx.m.u(0.36)
    }

    /// Words on a dark ground of their own about `x`, or from there on if it is the left edge.
    fn words(&self, x: f32, y: f32, text: &str, c: Color32) {
        let w = gear::width(&self.p, self.cx, text, 7.0) + self.cx.m.u(0.4);
        let left = (x - 0.5 * w).clamp(self.f.left(), (self.f.right() - w).max(self.f.left()));
        self.words_from(left, y, text, c);
    }

    fn words_from(&self, left: f32, y: f32, text: &str, c: Color32) {
        let m = self.cx.m;
        let w = gear::width(&self.p, self.cx, text, 7.0) + m.u(0.4);
        let r = Rect::from_min_size(pos2(left, y - m.u(0.26)), vec2(w, m.u(0.52)));
        self.p
            .rect_filled(r, m.u(0.1), Color32::from_black_alpha(190));
        gear::label(&self.p, self.cx, r, Align2::CENTER_CENTER, text, 7, c);
    }

    /// The body of a wave: denser the further out it is.
    fn body(&self, line: &[Pos2], c: f32, half: f32, tone: Color32) {
        let mut mesh = Mesh::default();
        for q in line {
            let far = ((q.y - c).abs() / half).min(1.0);
            mesh.colored_vertex(*q, tone.gamma_multiply(0.22 + 0.55 * far));
            mesh.colored_vertex(pos2(q.x, c), tone.gamma_multiply(0.05));
        }
        for k in 1..line.len() as u32 {
            mesh.add_triangle(2 * k - 2, 2 * k - 1, 2 * k);
            mesh.add_triangle(2 * k - 1, 2 * k, 2 * k + 1);
        }
        self.p.add(mesh);
    }

    /// Where the sound is now.
    fn now(&self, t: f32) {
        if (0.0..=1.0).contains(&t) {
            let x = self.f.left() + t * self.f.width();
            self.bar(
                x,
                0.6 * self.cx.m.t(),
                self.f.top(),
                self.f.bottom(),
                self.pale(0.35),
            );
        }
    }
}

/// The loudest of `levels`, one a band of the ear, between two pitches.
fn loudest(levels: &[f32], lo: f32, hi: f32) -> f32 {
    let band = |hz: f32| shown::place(hz) * levels.len() as f32 - 0.5;
    let (lo, hi) = (band(lo), band(hi));
    let read = |i: f32| {
        let i = i.clamp(0.0, (levels.len() - 1) as f32);
        let (k, t) = (i as usize, i.fract());
        let next = (k + 1).min(levels.len() - 1);
        levels[k] + t * (levels[next] - levels[k])
    };
    let inner = (lo.ceil() as i32..=hi.floor() as i32).map(|k| read(k as f32));
    inner.fold(read(0.5 * (lo + hi)), f32::max)
}

/// In each strip of PHASE how far the two help each other (1) or take from each other (-1), over the 20 ms about it, a turn
/// of the lowest notes; `None` where not both sound.
fn both(seen: &Seen, params: &[f32], tempo: f32) -> Vec<Option<f32>> {
    let strips: Vec<[f32; 3]> = (0..heard::STRIPS).map(|k| seen.strip(k)).collect();
    let ms = 60_000.0 / tempo * a::beats(params, a::PHASE) / heard::STRIPS as f32;
    let about = (10.0 / ms).round() as usize;
    let around: Vec<[f32; 3]> = (0..strips.len())
        .map(|k| {
            let near = &strips[k.saturating_sub(about)..(k + about + 1).min(strips.len())];
            near.iter().fold([0.0; 3], |sum, s| {
                std::array::from_fn(|i| sum[i] + s[i] / near.len() as f32)
            })
        })
        .collect();
    let top = (around.iter()).fold([1e-7f32; 2], |m, s| [m[0].max(s[0]), m[1].max(s[1])]);
    (around.iter())
        .map(|s| {
            let sound = s[0] > 0.01 * top[0] && s[1] > 0.01 * top[1];
            sound.then(|| 2.0 * s[2] / (s[0] + s[1]))
        })
        .collect()
}

fn meet(seen: &Seen, params: &[f32], tempo: f32) -> Option<Meet> {
    let both = both(seen, params, tempo);
    let (mut each, mut cross, mut count) = (0.0, 0.0, 0);
    for (k, _) in both.iter().enumerate().filter(|(_, b)| b.is_some()) {
        let s = seen.strip(k);
        each += s[0] + s[1];
        cross += 2.0 * s[2];
        count += 1;
    }
    if count < 2 {
        return None;
    }
    // The track, moved by whole and half columns against the other one.
    let [own, other] = seen.waves();
    let n = heard::COLUMNS;
    let column = 60_000.0 / tempo * a::beats(params, a::PHASE) / n as f32;
    let per = heard::COLUMNS / heard::STRIPS;
    let gain = |by: f32| {
        let (whole, part) = (by.floor(), by - by.floor());
        let (mut sum, mut each) = (0.0, 1e-12);
        for k in (0..n).filter(|k| both[k / per].is_some()) {
            let at = |d: f32| own[(k as i64 - d as i64).rem_euclid(n as i64) as usize];
            let x = at(whole) + (at(whole + 1.0) - at(whole)) * part;
            sum += 2.0 * x * other[k];
            each += x * x + other[k] * other[k];
        }
        db(1.0 + sum / each)
    };
    // The knob takes it later; what it takes already it can give back.
    let shift = a::shift_ms(params[a::SHIFT]);
    let step = (0.25 * column).max(0.1);
    let best = (0..=(a::MOST_MS / step) as i32)
        .map(|k| k as f32 * step)
        .map(|ms| (ms, gain((ms - shift) / column)))
        .max_by(|a, b| a.1.total_cmp(&b.1));
    Some(Meet {
        now: db(1.0 + cross / each.max(1e-12)),
        flipped: db(1.0 - cross / each.max(1e-12)),
        share: count as f32 / heard::STRIPS as f32,
        best,
    })
}

/// Which of [`FOR`] a target is.
fn which(target: f32) -> Option<usize> {
    FOR.iter().position(|f| (f.1 - target).abs() < 0.06)
}

/// The place of a card's memory.
fn key(ui: &Ui, module: &ModuleInstance) -> Id {
    ui.id().with(("analyzer", module.instance_id))
}

/// The song's tempo, or a usual one where there is none yet.
pub(crate) fn tempo(ui: &Ui) -> f32 {
    match text_env(ui).tempo_bpm as f32 {
        bpm if bpm > 0.0 => bpm,
        _ => 120.0,
    }
}

fn other(ui: &Ui, module: &ModuleInstance) -> Option<String> {
    let id = module.sidechain?;
    let tracks = super::eq_one::tracks(ui.ctx());
    (tracks.iter().find(|t| t.0 == id)).map(|t| t.1.to_uppercase())
}

fn on(module: &ModuleInstance) -> bool {
    module.params.len() >= a::PARAMS && module.params[0] >= 0.5
}

fn window(
    ui: &mut Ui,
    cx: &UiCtx,
    id: Id,
    r: Rect,
    module: &mut ModuleInstance,
    state: &mut PanelState,
    ink: Color32,
) -> Vec<usize> {
    let mut changed = Vec::new();
    if module.params.len() < a::PARAMS {
        return changed;
    }
    let page = page(module);
    state.flags.insert(PAGE, page);
    state.settings.insert(PAGE_NOW, module.params[a::PAGE]);
    let id_memory = key(ui, module);
    let frozen = memory(ui.ctx(), id_memory).lock().unwrap().frozen.is_some();
    if on(module) && !frozen {
        ear::look();
    }
    let slab = live_analysis_fast(ui, module.instance_id).filter(|_| on(module));
    let screen = Screen {
        params: &module.params,
        other: other(ui, module),
        slab,
        id: id_memory,
        ink,
        tempo: tempo(ui),
    };
    let f = screen.show(ui, cx, r);

    // A finger moves a part that is drawn nearer.
    let zoom = a::zoom(module.params[a::ZOOM]);
    if page == a::SCOPE && zoom > 1.01 {
        let drag = ui.interact(f, id.with("move"), Sense::drag());
        let by = -drag.drag_delta().x / f.width() / (zoom - 1.0);
        let to = (module.params[a::PLACE] + by).clamp(0.0, 1.0);
        write(module, a::PLACE, to, &mut changed);
    }
    let at = pos2(f.right() - cx.m.u(0.42), f.top() + cx.m.u(0.38));
    let hit = Rect::from_center_size(at, vec2(1.0, 1.0) * cx.m.u(1.3));
    let pin = ui.interact(hit, id.with("pin"), Sense::click());
    #[cfg(test)]
    ui.data_mut(|d| d.insert_temp(crate::ui::pinned::pin_id(), at));
    let face = Rect::from_center_size(at, vec2(1.0, 1.0) * cx.m.u(0.84));
    gear::raised(
        ui.painter(),
        cx,
        face,
        pin.is_pointer_button_down_on().then_some(ink),
    );
    pin_sign(ui.painter(), cx, at, gear::ink(cx, 0.9));
    if pin.clicked() {
        crate::ui::pinned::ask(ui.ctx(), module.instance_id);
    }
    changed
}

/// A drawing pin: its head, its neck and its needle, a little aslant.
fn pin_sign(p: &Painter, cx: &UiCtx, c: Pos2, ink: Color32) {
    let u = cx.m.u(0.1);
    let turn = |x: f32, y: f32| c + vec2(0.82 * x - 0.57 * y, 0.57 * x + 0.82 * y) * u;
    let (wide, thin) = (1.1 * cx.m.t(), 0.9 * cx.m.t());
    p.line_segment([turn(-1.6, -2.2), turn(1.6, -2.2)], (wide, ink));
    for s in [-1.0, 1.0] {
        p.line_segment([turn(0.9 * s, -2.2), turn(0.9 * s, -0.4)], (thin, ink));
        p.line_segment([turn(0.9 * s, -0.4), turn(1.9 * s, 0.7)], (thin, ink));
    }
    p.line_segment([turn(-1.9, 0.7), turn(1.9, 0.7)], (wide, ink));
    p.line_segment([turn(0.0, 0.7), turn(0.0, 3.0)], (thin, ink));
}

fn tabs_row(
    ui: &mut Ui,
    cx: &UiCtx,
    id: Id,
    r: Rect,
    module: &mut ModuleInstance,
    _: &mut PanelState,
    ink: Color32,
) -> Vec<usize> {
    let now = page(module);
    let keys: Vec<Key> = (a::PAGES.iter().enumerate())
        .map(|(k, t)| Key::new(t, (k == now).then_some(ink)))
        .collect();
    if let Some(k) = gear::rail(ui, cx, id, r, &keys).tapped {
        // To look at another page is no edit: the song keeps it, and the audio hears of it by [`PAGE_NOW`].
        module.params[a::PAGE] = a::item_value(k, a::PAGES.len());
    }
    Vec::new()
}

/// An answer: what it is called, what it is, a word to it, and whether it is good (green) or wants a hand (red).
struct Answer {
    name: String,
    value: String,
    note: String,
    good: Option<bool>,
}

fn answer(name: &str, value: String, note: &str, good: Option<bool>) -> Answer {
    Answer {
        name: name.to_owned(),
        value,
        note: note.to_owned(),
        good,
    }
}

fn none(name: &str, note: &str) -> Answer {
    answer(name, "-".into(), note, None)
}

fn note(hz: f32, tuning: f32) -> String {
    const NAMES: [&str; 12] = [
        "C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B",
    ];
    let at = 69.0 + 12.0 * (hz / tuning).log2();
    let n = at.round();
    let cents = (100.0 * (at - n)).round();
    let name = NAMES[(n as i32).rem_euclid(12) as usize];
    let octave = (n as i32).div_euclid(12) - 1;
    match cents.abs() < 4.0 {
        true => format!("NOTE {name}{octave}"),
        false => format!("NOTE {name}{octave} {cents:+.0} CT"),
    }
}

fn hertz(hz: f32) -> String {
    match hz < 1000.0 {
        true => format!("{hz:.0} Hz"),
        false => format!("{:.1} kHz", hz / 1000.0),
    }
}

fn answers(
    module: &ModuleInstance,
    memory: &Memory,
    other: Option<&str>,
    tempo: f32,
) -> [Answer; 3] {
    let slab = memory.frozen.as_deref().or(memory.last.as_deref());
    let seen = slab.and_then(heard::seen);
    match page(module) {
        a::SPECTRUM => spectrum_answers(module, memory, seen, other),
        a::PHASE => {
            let Some(other) = other else {
                let choose = || "CHOOSE AGAINST";
                return [
                    none("TOGETHER", choose()),
                    none("BOTH SOUND", choose()),
                    none("BEST SHIFT", choose()),
                ];
            };
            let Some(meet) = memory.meet else {
                let apart = "NEVER BOTH AT ONCE";
                return [
                    none("TOGETHER", apart),
                    answer("BOTH SOUND", "0 ms".into(), other, None),
                    none("BEST SHIFT", apart),
                ];
            };
            let beats = a::beats(&module.params, a::PHASE);
            let of = if beats > 1.0 {
                "OF EACH BAR"
            } else {
                "OF EACH BEAT"
            };
            let ms = meet.share * beats * 60_000.0 / tempo;
            let best = meet.best.map(|(ms, gives)| {
                let better = gives > meet.now + 0.5;
                let note = match better {
                    true => format!("GIVES {gives:+.1} dB"),
                    false => "FINE AS IT IS".to_owned(),
                };
                answer(
                    "BEST SHIFT",
                    format!("{ms:.1} ms"),
                    &note,
                    better.then_some(true),
                )
            });
            [
                answer(
                    "TOGETHER",
                    format!("{:+.1} dB", meet.now),
                    &format!("FLIPPED {:+.1} dB", meet.flipped),
                    Some(meet.now > -0.5),
                ),
                answer("BOTH SOUND", format!("{ms:.0} ms"), of, None),
                best.unwrap_or_else(|| none("BEST SHIFT", "")),
            ]
        }
        a::SCOPE => {
            let turn = seen.map(|s| s.turn()).filter(|t| t[0] > 1e-4);
            let Some([top, rms, dc]) = turn else {
                let wait = "PLAY TO SEE";
                return [
                    none("PEAK", wait),
                    none("PUNCH", wait),
                    none("OFF CENTRE", wait),
                ];
            };
            let level = |v: f32| 20.0 * v.max(1e-6).log10();
            let off = 100.0 * dc.abs() / top;
            let over = level(top) > 0.0;
            [
                answer(
                    "PEAK",
                    format!("{:.1} dB", level(top)),
                    if over { "TOO LOUD" } else { "HIGHEST" },
                    over.then_some(false),
                ),
                answer(
                    "PUNCH",
                    format!("{:.1} dB", level(top / rms.max(1e-6))),
                    "PEAK OVER AVERAGE",
                    None,
                ),
                answer(
                    "OFF CENTRE",
                    format!("{off:.1} %"),
                    "FINE BELOW 2 %",
                    Some(off < 2.0),
                ),
            ]
        }
        a::LEVEL => level_answers(module, seen),
        _ => {
            let [low, loss, lean] = seen.map_or([None; 3], |s| s.sides());
            let wait = "PLAY TO SEE";
            [
                low.map_or_else(
                    || none("LOW END", "NOTHING THERE"),
                    |v| {
                        let v = 100.0 * v.max(0.0);
                        let text = format!("{v:.0} % MONO");
                        answer("LOW END", text, "BELOW 150 Hz", Some(v >= 80.0))
                    },
                ),
                loss.map_or_else(
                    || none("LOST IN MONO", wait),
                    |v| {
                        let text = format!("{:.1} dB", v.clamp(-60.0, 0.0));
                        answer(
                            "LOST IN MONO",
                            text,
                            "WHOLE SOUND",
                            (v < -3.0).then_some(false),
                        )
                    },
                ),
                lean.map_or_else(
                    || none("LEFT - RIGHT", wait),
                    |v| {
                        let note = match v {
                            v if v > 0.5 => "TO THE LEFT",
                            v if v < -0.5 => "TO THE RIGHT",
                            _ => "IN THE MIDDLE",
                        };
                        answer("LEFT - RIGHT", format!("{:.1} dB", v.abs()), note, None)
                    },
                ),
            ]
        }
    }
}

fn spectrum_answers(
    module: &ModuleInstance,
    memory: &Memory,
    seen: Option<Seen>,
    other: Option<&str>,
) -> [Answer; 3] {
    let own = &memory.lately[0];
    let top = (0..own.len()).max_by(|&a, &b| own[a].total_cmp(&own[b]));
    let clash_name = other.map_or("CLASH".to_owned(), |n| format!("CLASH WITH {n}"));
    let Some(top) = top.filter(|k| own[*k] > SILENT) else {
        let wait = "PLAY TO SEE";
        return [
            none("LOUDEST", wait),
            none(&clash_name, wait),
            none("LOW TO MID", wait),
        ];
    };
    let mut hz = ear::band_hz(top as f32);
    // The pitch that is heard is finer than the bands.
    if let Some(pitch) = seen
        .and_then(|s| s.pitch())
        .filter(|p| (p / hz - 1.0).abs() < 0.03)
    {
        hz = pitch;
    }
    let tuning = a::tuning_hz(module.params[a::TUNING]);
    let clash = match (other, memory.clash) {
        (None, _) => none("CLASH", "CHOOSE AGAINST"),
        (_, Some(c)) => {
            let note = format!("{} - {}", hertz(c.low), hertz(c.high));
            answer(&clash_name, hertz(c.middle().0), &note, Some(false))
        }
        (_, None) => answer(&clash_name, "NONE".into(), "EACH HAS ROOM", Some(true)),
    };
    // A band has as much as it is wide.
    let part = |lo: f32, hi: f32| {
        let bands = (0..own.len()).map(|k| (ear::band_hz(k as f32), own[k]));
        let inside = bands.filter(|(hz, _)| (lo..hi).contains(hz));
        db(inside.map(|(hz, l)| hz * 10f32.powf(0.1 * l)).sum())
    };
    let low = part(20.0, 150.0) - part(150.0, 2000.0);
    let leads = match low {
        v if v > 3.0 => "BASS LEADS",
        v if v < -3.0 => "MIDS LEAD",
        _ => "EVEN",
    };
    [
        answer("LOUDEST", hertz(hz), &note(hz, tuning), None),
        clash,
        answer("LOW TO MID", format!("{low:+.1} dB"), leads, None),
    ]
}

fn level_answers(module: &ModuleInstance, seen: Option<Seen>) -> [Answer; 3] {
    let Some(seen) = seen.filter(|s| s.whole() > -70.0) else {
        let wait = "PLAY TO SEE";
        return [
            none("LOUDNESS", wait),
            none("CLIPPING", wait),
            none("DYNAMICS", wait),
        ];
    };
    let whole = seen.whole();
    let far = whole - a::target_lufs(module.params[a::TARGET]);
    let (note, good) = match far {
        v if v > ABOUT => (format!("{v:.1} ABOVE TARGET"), Some(false)),
        v if v < -ABOUT => (format!("{:.1} BELOW TARGET", -v), None),
        _ => ("ON TARGET".to_owned(), Some(true)),
    };
    let (clips, over) = seen.clips();
    let clipping = match clips {
        0 => answer("CLIPPING", "NEVER".into(), "NOTHING IS LOST", Some(true)),
        n => {
            let times = match n {
                1 => "ONCE".to_owned(),
                n => format!("{n} TIMES"),
            };
            let note = format!("BY UP TO {over:.1} dB");
            answer("CLIPPING", times, &note, Some(false))
        }
    };
    let top = (0..heard::ENTRIES).fold(heard::FLOOR, |m, k| m.max(seen.entry(k)[4]));
    [
        answer("LOUDNESS", format!("{whole:.1} LUFS"), &note, good),
        clipping,
        answer(
            "DYNAMICS",
            format!("{:.1} dB", top - whole),
            "PEAK TO LOUDNESS",
            None,
        ),
    ]
}

fn says(
    ui: &mut Ui,
    cx: &UiCtx,
    _: Id,
    r: Rect,
    module: &mut ModuleInstance,
    _: &mut PanelState,
    _: Color32,
) -> Vec<usize> {
    if module.params.len() < a::PARAMS {
        return Vec::new();
    }
    let m = cx.m;
    let shared = memory(ui.ctx(), key(ui, module));
    let other = other(ui, module);
    let three = answers(module, &shared.lock().unwrap(), other.as_deref(), tempo(ui));
    let p = ui.painter();
    let w = r.width() / 3.0;
    for (k, one) in three.iter().enumerate() {
        let cell = Rect::from_min_size(pos2(r.left() + k as f32 * w, r.top()), vec2(w, r.height()))
            .shrink2(vec2(m.u(0.08), m.u(0.3)));
        gear::glass(p, cx, cell, m.u(0.2));
        let line = |y: f32, h: f32| {
            let at = pos2(cell.left() + m.u(0.1), cell.top() + y * cell.height());
            Rect::from_min_size(at, vec2(cell.width() - m.u(0.2), h * cell.height()))
        };
        let c = match one.good {
            Some(true) => gear::mix(GOOD, Color32::WHITE, 0.2),
            Some(false) => gear::mix(BAD, Color32::WHITE, 0.2),
            None => gear::ink(cx, 1.0),
        };
        let center = Align2::CENTER_CENTER;
        gear::label(
            p,
            cx,
            line(0.08, 0.24),
            center,
            &one.name,
            7,
            gear::ink(cx, 0.55),
        );
        gear::label(p, cx, line(0.34, 0.34), center, &one.value, 12, c);
        gear::label(
            p,
            cx,
            line(0.7, 0.22),
            center,
            &one.note,
            6,
            gear::ink(cx, 0.45),
        );
    }
    Vec::new()
}

fn foot(
    ui: &mut Ui,
    cx: &UiCtx,
    id: Id,
    r: Rect,
    module: &mut ModuleInstance,
    state: &mut PanelState,
    ink: Color32,
) -> Vec<usize> {
    let mut changed = Vec::new();
    if module.params.len() < a::PARAMS {
        return changed;
    }
    let gap = cx.m.u(0.1);
    let mut left = r.left();
    let [field, middle, act] = [0.27, 0.42, 0.31].map(|s| {
        let part = Rect::from_x_y_ranges(left..=left + s * (r.width() - 2.0 * gap), r.y_range());
        left = part.right() + gap;
        part
    });
    let page = page(module);
    let shared = memory(ui.ctx(), key(ui, module));
    let lit = |on: bool| on.then_some(ink);

    // On the left what it is held against.
    match page {
        a::LEVEL => {
            let now = which(a::target_lufs(module.params[a::TARGET]));
            let names: Vec<&str> = (FOR.iter().map(|f| f.0))
                .chain(now.is_none().then_some("OWN"))
                .collect();
            let at = (id.with("for"), field);
            let picked = pick::pick(ui, cx, at, "FOR", &names, now.unwrap_or(FOR.len()), ink);
            if let Some(f) = picked.and_then(|k| FOR.get(k)) {
                write(module, a::TARGET, a::target_value(f.1), &mut changed);
            }
        }
        a::STEREO => {}
        _ => {
            let tracks = super::eq_one::tracks(ui.ctx());
            let names: Vec<String> = std::iter::once("OFF".to_owned())
                .chain(tracks.iter().map(|t| t.1.to_uppercase()))
                .collect();
            let names: Vec<&str> = names.iter().map(String::as_str).collect();
            let now = (module.sidechain)
                .and_then(|id| tracks.iter().position(|t| t.0 == id))
                .map_or(0, |k| k + 1);
            let at = (id.with("against"), field);
            if let Some(k) = pick::pick(ui, cx, at, "AGAINST", &names, now, ink) {
                module.sidechain = k.checked_sub(1).map(|k| tracks[k].0);
            }
        }
    }

    // In the middle what it spans.
    let (p, items, shown, room): (usize, &[&str], usize, Rect) = match page {
        a::SPECTRUM => (a::HOLD, &a::HOLD_ITEMS, 3, middle),
        a::PHASE => (a::BEATS, &a::BEAT_ITEMS, 2, middle),
        a::SCOPE => (a::SPAN, &a::SPAN_ITEMS, 4, middle),
        a::LEVEL => (a::METER, &a::METER_ITEMS, 2, middle),
        _ => (
            a::CLOUD,
            &a::CLOUD_ITEMS,
            2,
            Rect::from_min_max(field.min, middle.max),
        ),
    };
    let now = item(module, p, items);
    let keys: Vec<Key> = (items[..shown].iter().enumerate())
        .map(|(k, t)| Key::new(t, lit(k == now)))
        .collect();
    if let Some(k) = gear::rail(ui, cx, id.with("span"), room, &keys).tapped {
        write(module, p, a::item_value(k, items.len()), &mut changed);
    }

    // On the right what can be done.
    let mut memory = shared.lock().unwrap();
    let frozen = memory.frozen.is_some();
    let mono = state.settings.get(&a::HEAR_MONO).is_some_and(|v| *v > 0.0);
    let flipped = module.params[a::FLIP] >= 0.5;
    let better = (memory.meet.as_ref())
        .filter(|_| module.sidechain.is_some())
        .and_then(|m| m.best.filter(|b| b.1 > m.now + 0.1));
    let keys: Vec<Key> = match page {
        a::SPECTRUM => vec![
            Key::new("BEFORE", lit(memory.before.is_some())),
            Key::new("FREEZE", lit(frozen)),
        ],
        a::PHASE => vec![Key::new("FLIP", lit(flipped)), Key::new("BEST", None)],
        a::SCOPE => vec![Key::new("FREEZE", lit(frozen))],
        a::LEVEL => vec![Key::new("RESET", None)],
        _ => vec![Key::new("HEAR MONO", lit(mono))],
    };
    let tapped = gear::rail(ui, cx, id.with("act"), act, &keys).tapped;
    match (page, tapped) {
        (a::SPECTRUM, Some(0)) => {
            let now = Some(memory.levels[0].clone()).filter(|l| !l.is_empty());
            memory.before = match memory.before.take() {
                Some(_) => None,
                None => now,
            };
        }
        (a::SPECTRUM, Some(_)) | (a::SCOPE, Some(_)) => {
            memory.frozen = match frozen {
                true => None,
                false => memory.last.clone(),
            };
        }
        (a::PHASE, Some(0)) => {
            let to = if flipped { 0.0 } else { 1.0 };
            write(module, a::FLIP, to, &mut changed);
        }
        (a::PHASE, Some(_)) => {
            if let Some((ms, _)) = better {
                write(module, a::SHIFT, ms / a::MOST_MS, &mut changed);
            }
        }
        (a::LEVEL, Some(_)) => {
            // Each other value is another time.
            let last = state.settings.get(&a::RESET).copied().unwrap_or(0.0);
            state.settings.insert(a::RESET, 1.0 - last);
        }
        (_, Some(_)) => {
            state
                .settings
                .insert(a::HEAR_MONO, if mono { 0.0 } else { 1.0 });
        }
        _ => {}
    }
    changed
}
