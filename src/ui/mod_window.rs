//! The windows of the MOD bar's sources ([`super::mod_bar`]): each shows the signal as it goes out, with what its knobs do to
//! it, and where in it the song or the key is. An MSEG is drawn in its own.

use std::sync::Arc;

use eframe::egui::{
    Color32, Context, Id, Painter, Pos2, Rect, Sense, Shape, Stroke, Ui, pos2, vec2,
};

use super::mod_bar::{Did, LEFT, MID, text};
use crate::song::mods::{
    self, BEND, FM_AMOUNT, FM_RATIO, MAX_NODES, ModKind, ModSource, PLAYS, SMOOTH, SNAP, SNAPS,
    SWINGS,
};
use crate::theme::Tint;
use crate::ui::UiCtx;
use crate::ui::stairs::{self, Stairs, Step};
use crate::ui::widgets::{envelope, gear};

/// How many seconds FOLLOW shows.
const HEARD_S: f64 = 4.0;

/// What a source puts out now: its signal, and where in its cycles.
#[derive(Clone, Copy, Debug)]
pub(super) struct Now {
    pub signal: f32,
    pub place: Option<f32>,
}

/// What FOLLOW heard and made of it, by the time.
type Heard = Vec<(f64, [f32; 2])>;

/// What a finger holds in an MSEG's window.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Grab {
    Node(usize),
    /// A step, not one of its points ([`crate::ui::stairs`]).
    Step(Step),
    Bend(usize),
    Hold(usize),
    /// Pressed beside them all, at this place: it draws once it moves, else it sets a point.
    Free([f32; 2]),
    /// It draws: the last place.
    Draws([f32; 2]),
}

/// A place in a window by the share of it that a point is at.
fn at(r: Rect, x: f32, v: f32) -> Pos2 {
    pos2(
        r.left() + x * r.width(),
        r.bottom() - v.clamp(0.0, 1.0) * r.height(),
    )
}

/// The line through `all`, from the left edge to the right one.
fn line(painter: &Painter, cx: &UiCtx, r: Rect, all: &[f32], ink: Color32, width: f32) {
    let last = (all.len().max(2) - 1) as f32;
    let points = all.iter().enumerate();
    let points = points.map(|(k, &v)| at(r, k as f32 / last, v)).collect();
    painter.add(gear::wire(points, width * cx.m.t(), ink));
}

/// Fine bars from the line `all` to its rest `floor`.
fn bars(painter: &Painter, cx: &UiCtx, r: Rect, all: &[f32], floor: f32, ink: Color32) {
    let step = cx.m.u(gear::WAVE_STEP);
    let n = ((r.width() / step) as usize).max(1);
    for q in 0..n {
        let x = (q as f32 + 0.5) / n as f32;
        let v = all[((x * all.len() as f32) as usize).min(all.len() - 1)];
        let (a, b) = (at(r, x, v), at(r, x, floor));
        let ys = a.y.min(b.y)..=a.y.max(b.y);
        let bar = Rect::from_x_y_ranges(a.x - 0.3 * step..=a.x + 0.3 * step, ys);
        painter.rect_filled(bar, 0.0, ink);
    }
}

/// The line of an MSEG as it is drawn, through every one of its points: steps beside them left them out, and an edge leant
/// over (owner, 30.12.).
fn drawn_line(painter: &Painter, cx: &UiCtx, r: Rect, s: &ModSource, ink: Color32, width: f32) {
    let n = fine(cx, r);
    let mut all: Vec<Pos2> = (0..=n)
        .map(|k| k as f32 / n as f32)
        .filter(|x| s.nodes.iter().all(|p| (p[0] - x).abs() > 1.5e-3))
        .map(|x| at(r, x, mods::nodes(&s.nodes, x)))
        .chain(s.nodes.iter().map(|p| at(r, p[0], p[1])))
        .collect();
    // Points on one place keep their order.
    all.sort_by(|a, b| a.x.total_cmp(&b.x));
    painter.add(gear::wire(all, width * cx.m.t(), ink));
}

/// The signal is the points of an MSEG as they are.
fn by_points(s: &ModSource) -> bool {
    s.kind == ModKind::Curve && !s.nodes.is_empty()
}

fn fine(cx: &UiCtx, r: Rect) -> usize {
    (r.width() / (0.5 * cx.m.t()).max(0.5)).clamp(48.0, 400.0) as usize
}

/// The cycle a picture begins with, and the place `now` is at in it. Only what never repeats goes on page by page.
fn page(s: &ModSource, now: Option<Now>) -> (f64, Option<f32>) {
    let cycles = s.shown_cycles();
    let Some(place) = now.and_then(|n| n.place).map(f64::from) else {
        return (0.0, None);
    };
    let first = (place / cycles).floor() * cycles;
    let x = ((place - first) / cycles) as f32;
    (
        if s.kind == ModKind::Random {
            first
        } else {
            0.0
        },
        Some(x),
    )
}

/// The signal of `s` over `r`, at `bpm`, as bars and a line; where it is `now` is a light on the line.
pub(super) fn small(
    painter: &Painter,
    cx: &UiCtx,
    r: Rect,
    (s, bpm): (&ModSource, f64),
    ink: Color32,
    (now, id): (Option<Now>, Id),
) {
    let ink = if s.on { ink } else { ink.gamma_multiply(0.35) };
    if s.kind == ModKind::Follow
        && let Some(heard) = history(painter.ctx(), id)
    {
        let made: Vec<f32> = past(painter.ctx(), &heard, 60).map(|v| v[1]).collect();
        bars(painter, cx, r, &made, 0.0, ink.gamma_multiply(0.3));
        return line(painter, cx, r, &made, ink, 1.0);
    }
    let (from, x) = page(s, now);
    let secs = s.cycle_secs(bpm) as f32;
    let mut all = s.trace((from, s.shown_cycles()), secs, fine(cx, r).min(160));
    all.iter_mut().for_each(|v| *v = reached(s, *v));
    bars(painter, cx, r, &all, floor(s), ink.gamma_multiply(0.3));
    match by_points(s) && s.params[SMOOTH] < 0.02 {
        true => drawn_line(painter, cx, r, s, ink, 1.0),
        false => line(painter, cx, r, &all, ink, 1.0),
    }
    if let Some(p) = now.and_then(|n| place(s, &all, n, x)) {
        let light = gear::mix(ink, Color32::WHITE, 0.6);
        painter.circle_filled(at(r, p.x, p.y), cx.m.u(0.1), light);
    }
}

fn floor(s: &ModSource) -> f32 {
    match (s.picks[SWINGS], s.kind) {
        (0, _) => 0.5,
        (2, ModKind::Envelope) => 1.0,
        _ => 0.0,
    }
}

/// How far an ENVELOPE at `v` moves its knobs, as its window has it: with DEPTH, up from the floor, down from the top or
/// both ways round the middle.
fn reached(s: &ModSource, v: f32) -> f32 {
    let deep = s.params[mods::DEPTH];
    match s.picks[SWINGS] {
        0 => 0.5 + 0.5 * deep * (2.0 * v - 1.0),
        1 => deep * v,
        _ => 1.0 - deep * v,
    }
}

/// Where on the line `all` the source is: always on it.
fn place(s: &ModSource, all: &[f32], now: Now, x: Option<f32>) -> Option<Pos2> {
    let last = all.len() - 1;
    let on = |k: usize| pos2(k as f32 / last as f32, all[k]);
    match s.kind {
        ModKind::Fm | ModKind::Follow => None,
        ModKind::Envelope => {
            // The engine says where in the picture it is; what it puts out is how far it moves its knobs.
            (now.place).map(|x| pos2(s.stage_at(x), reached(s, now.signal)))
        }
        ModKind::Touch => Some(pos2(1.0, now.signal)),
        _ => x.map(|x| on(((x * last as f32).round() as usize).min(last))),
    }
}

fn history(ctx: &Context, id: Id) -> Option<Arc<Heard>> {
    ctx.data(|d| d.get_temp::<Arc<Heard>>(id))
        .filter(|h| h.len() > 1)
}

/// What FOLLOW hears now goes into its window ([`HEARD_S`]).
pub(super) fn hears(ctx: &Context, id: Id, now: Option<Now>) {
    let time = ctx.input(|i| i.time);
    let Some(now) = now else { return };
    let new = [now.place.unwrap_or(0.0), now.signal];
    ctx.data_mut(|d| {
        let all = d.get_temp_mut_or_default::<Arc<Heard>>(id);
        let all = Arc::make_mut(all);
        if all.last().is_none_or(|l| l.0 < time) {
            all.push((time, new));
        }
        let old = all.partition_point(|h| h.0 < time - HEARD_S - 0.5);
        // Not one by one: the rest moves up each time.
        if old > 64 {
            all.drain(..old);
        }
    });
}

/// `n` steps over the last [`HEARD_S`] seconds, now at the end.
fn past<'a>(ctx: &Context, all: &'a Heard, n: usize) -> impl Iterator<Item = [f32; 2]> + 'a {
    let time = ctx.input(|i| i.time);
    (0..=n).map(move |k| {
        let t = time - HEARD_S * (1.0 - k as f64 / n as f64);
        let to = all.partition_point(|h| h.0 <= t);
        // The loudest of what falls into the step: a hit is never missed.
        let from = all.partition_point(|h| h.0 <= t - HEARD_S / n as f64);
        (all[from.min(to.saturating_sub(1))..to].iter())
            .map(|h| h.1)
            .reduce(|a, b| [a[0].max(b[0]), a[1].max(b[1])])
            .unwrap_or_default()
    })
}

/// The light grid of a window: `n` parts, every fourth stronger.
fn grid(painter: &Painter, cx: &UiCtx, r: Rect, n: usize) {
    for q in 1..n {
        let x = r.left() + r.width() * q as f32 / n as f32;
        let line = Rect::from_x_y_ranges(x..=x + 0.5 * cx.m.t(), r.y_range());
        let strong = if q % 4 == 0 { 0.16 } else { 0.06 };
        painter.rect_filled(line, 0.0, gear::grid(cx, Color32::WHITE, strong));
    }
}

/// The playhead: a line down the window and a grip on the curve.
fn head(painter: &Painter, cx: &UiCtx, r: Rect, p: Pos2, ink: Color32) {
    let (c, t) = (at(r, p.x, p.y), 0.5 * cx.m.t());
    let line = Rect::from_x_y_ranges(c.x - t..=c.x + t, r.y_range());
    painter.rect_filled(line, 0.0, Color32::from_white_alpha(110));
    gear::grip(painter, cx, c, cx.m.u(0.24), Some(ink));
}

/// The signal of `s`, large, in `window`; `now`: what it puts out.
pub(super) fn large(
    ui: &Ui,
    cx: &UiCtx,
    window: Rect,
    (s, bpm, bar): (&ModSource, f64, f32),
    ink: Color32,
    (now, heard): (Option<Now>, Id),
) {
    let m = cx.m;
    let painter = ui
        .painter()
        .with_clip_rect(window.intersect(ui.clip_rect()));
    let field = signal(cx, s, window);
    let ghost = gear::ink(cx, 0.28);
    match s.kind {
        ModKind::Follow => {
            grid(&painter, cx, field, 8);
            match history(ui.ctx(), heard) {
                Some(all) => {
                    let all: Vec<_> = past(ui.ctx(), &all, 160).collect();
                    let (heard, made): (Vec<f32>, Vec<f32>) =
                        all.iter().map(|v| (v[0], v[1])).unzip();
                    // What it hears stands in the light of the glass, what it makes of it runs over it.
                    bars(&painter, cx, field, &heard, 0.0, gear::ink(cx, 0.24));
                    line(&painter, cx, field, &made, ink, 1.8);
                    head(&painter, cx, field, pos2(1.0, made[made.len() - 1]), ink);
                    // What it heard runs out of the window; a window of silence stands still.
                    let same = |all: &[f32]| all.iter().all(|v| (v - all[0]).abs() < 1.0 / 512.0);
                    if !same(&heard) || !same(&made) {
                        crate::ui::anim::moves(ui.ctx());
                    }
                }
                None => {
                    let words = "IT SHOWS WHAT IT HEARS WHILE YOU PLAY";
                    text(&painter, cx, field, MID, words, 8, gear::ink(cx, 0.5));
                }
            }
            let y = at(field, 0.0, mods::opens_at(s.params[BEND])).y;
            if s.params[BEND] >= 0.01 {
                let way = [pos2(field.left(), y), pos2(field.right(), y)];
                let stroke = Stroke::new(0.7 * m.t(), gear::ink(cx, 0.6));
                painter.extend(Shape::dashed_line(&way, stroke, m.u(0.14), m.u(0.12)));
                // Over the line, or under it where there is no room.
                let up = y - field.top() > m.u(0.6);
                let by = if up { -m.u(0.52) } else { m.u(0.06) };
                let word =
                    Rect::from_min_size(pos2(field.left(), y + by), vec2(m.u(3.0), m.u(0.46)));
                text(
                    &painter,
                    cx,
                    word,
                    LEFT,
                    "THRESHOLD",
                    6,
                    gear::ink(cx, 0.85),
                );
            }
        }
        ModKind::Motion if s.steps.is_empty() => {
            grid(&painter, cx, field, 8);
            let words = "HOLD MOTION AND TURN A KNOB";
            text(&painter, cx, field, MID, words, 9, gear::ink(cx, 0.6));
        }
        _ => {
            let parts = match s.kind {
                ModKind::Steps => s.steps.len().max(1),
                ModKind::Curve => snap(s).max(8),
                ModKind::Motion => (s.beats as usize).clamp(4, 64),
                _ => 8,
            };
            grid(&painter, cx, field, parts);
            if s.kind == ModKind::Curve {
                ruler(&painter, cx, field, &marks(s, bpm, bar));
            }
            let (from, x) = page(s, now);
            let secs = s.cycle_secs(bpm) as f32;
            let (span, n) = ((from, s.shown_cycles()), fine(cx, field));
            let mut all = s.trace(span, secs, n);
            if s.kind != ModKind::Curve {
                all.iter_mut().for_each(|v| *v = reached(s, *v));
            }
            if s.kind == ModKind::Lfo && s.params[mods::DEPTH] < 0.99 {
                // How far it could go.
                let whole = s.trace(span, secs, n);
                line(&painter, cx, field, &whole, ghost, 0.7);
            }
            if s.params[SMOOTH] > 0.02 && s.kind != ModKind::Touch {
                // What SMOOTH rounds.
                let mut raw = s.clone();
                raw.params[SMOOTH] = 0.0;
                match by_points(s) {
                    true => drawn_line(&painter, cx, field, s, ghost, 0.8),
                    false => line(&painter, cx, field, &raw.trace(span, secs, n), ghost, 0.8),
                }
            }
            bars(
                &painter,
                cx,
                field,
                &all,
                floor(s),
                ink.gamma_multiply(0.26),
            );
            match by_points(s) && s.params[SMOOTH] < 0.02 {
                true => drawn_line(&painter, cx, field, s, ink, 1.8),
                false => line(&painter, cx, field, &all, ink, 1.8),
            }
            if let Some(p) = now.and_then(|n| place(s, &all, n, x)) {
                head(&painter, cx, field, p, ink);
                crate::ui::anim::follows(ui.ctx(), heard.with("x"), p.x);
                crate::ui::anim::follows(ui.ctx(), heard.with("y"), p.y);
            }
        }
    }
}

/// The part of a window a signal is drawn in.
pub(super) fn field(cx: &UiCtx, window: Rect) -> Rect {
    window.shrink2(vec2(cx.m.u(0.34), cx.m.u(0.42)))
}

/// How high the band over an MSEG is where its loop's ends are held, and the ruler over its line.
const HOLD_H: f32 = 0.74;
const RULER_H: f32 = 0.62;

/// What an MSEG's ruler says, and where: bars and beats, or times where it runs on by itself or is shorter than a beat.
fn marks(s: &ModSource, bpm: f64, bar: f32) -> Vec<(f32, String, bool)> {
    let beats = s.cycle() as f32;
    if s.freerun() || beats < 1.0 {
        let secs = s.cycle_secs(bpm) as f32;
        let ten = 10.0_f32.powf((secs / 8.0).max(1e-4).log10().floor());
        let step = [1.0, 2.0, 5.0, 10.0]
            .map(|k| k * ten)
            .into_iter()
            .find(|step| secs / step <= 8.0)
            .unwrap_or(secs);
        return (0..)
            .map(|k| k as f32 * step)
            .take_while(|t| *t < 0.97 * secs)
            .map(|t| (t / secs, envelope::word(t), t == 0.0))
            .collect();
    }
    let step = [1.0, 2.0, bar, 2.0 * bar, 4.0 * bar, 8.0 * bar, 16.0 * bar]
        .into_iter()
        .find(|step| beats / step <= 8.0)
        .unwrap_or(beats);
    (0..)
        .map(|k| k as f32 * step)
        .take_while(|b| *b < beats - 0.01)
        .map(|b| {
            let (whole, beat) = ((b / bar) as i32 + 1, (b % bar) as i32 + 1);
            let word = match beat {
                1 => whole.to_string(),
                _ => format!("{whole}.{beat}"),
            };
            (b / beats, word, beat == 1)
        })
        .collect()
}

/// The ruler over `field`, as every envelope has one ([`envelope`]).
fn ruler(painter: &Painter, cx: &UiCtx, field: Rect, marks: &[(f32, String, bool)]) {
    let m = cx.m;
    let row = field.top() - m.u(0.54)..=field.top() - m.u(0.04);
    for (k, (x, word, strong)) in marks.iter().enumerate() {
        let x = field.left() + x * field.width();
        let line = Rect::from_x_y_ranges(x..=x + 0.5 * m.t(), field.y_range());
        let light = if *strong { 0.24 } else { 0.12 };
        painter.rect_filled(line, 0.0, gear::grid(cx, Color32::WHITE, light));
        let next = marks.get(k + 1).map_or(1.0, |n| n.0);
        let to = (field.left() + next * field.width()).max(x + m.u(1.0));
        let r = Rect::from_x_y_ranges(x..=to, row.clone());
        let ink = gear::ink(cx, if *strong { 0.8 } else { 0.55 });
        text(painter, cx, r, LEFT, word, 7, ink);
    }
}

fn loops(s: &ModSource) -> bool {
    s.kind == ModKind::Curve && s.picks[PLAYS] == 1
}

/// [`field`] of `s`: under the band of its loop, if it has one.
fn signal(cx: &UiCtx, s: &ModSource, window: Rect) -> Rect {
    let field = field(cx, window);
    let band = if loops(s) { HOLD_H } else { 0.12 };
    match s.kind {
        ModKind::Curve => field
            .with_min_y(window.top() + cx.m.u(band + RULER_H))
            .with_max_y(window.bottom() - cx.m.u(0.3)),
        _ => field,
    }
}

/// The knobs of the ENVELOPE and of FM's amount as [`envelope`] has them; FM's has no release.
const KNOBS: [usize; 8] = [
    mods::RATE,
    mods::HOLD,
    mods::SKEW,
    mods::SUSTAIN,
    mods::RELEASE,
    mods::BEND,
    mods::BEND_FALL,
    mods::BEND_OUT,
];
const FM_KNOBS: [usize; 8] = [
    mods::FM_ATTACK,
    mods::FM_HOLD,
    mods::FM_DECAY,
    mods::FM_SUSTAIN,
    usize::MAX,
    mods::FM_RISES,
    mods::FM_FALLS,
    usize::MAX,
];

/// The window of the ENVELOPE and of FM's OVER TIME: the envelope as the whole app has it ([`envelope`]).
pub(super) fn over_time(
    ui: &mut Ui,
    cx: &UiCtx,
    (id, window): (Id, Rect),
    s: &mut ModSource,
    ink: Color32,
    now: Option<f32>,
) -> Did {
    use honeydew_audio::wavetable_osc as w;
    let fm = s.kind == ModKind::Fm;
    let knobs = if fm { FM_KNOBS } else { KNOBS };
    let mut v = knobs.map(|k| s.params.get(k).copied().unwrap_or(0.5));
    let fm_secs = |k: usize, v: f32| match k {
        envelope::HOLD => w::hold_seconds(v),
        _ => w::envelope_seconds(v),
    };
    let fm_way = |k: usize, bend: f32, t: f32| match k {
        0 => w::rise(t, bend),
        _ => 1.0 - w::fall((-4.6 * t).exp(), bend),
    };
    let look = envelope::Look {
        secs: if fm { &fm_secs } else { &mods::stage_secs },
        way: if fm { &fm_way } else { &mods::bent_stage },
        reach: if fm {
            (0.0, 1.0)
        } else {
            (reached(s, 0.0), reached(s, 1.0))
        },
        ink,
        release: !fm,
        now,
    };
    let moved = envelope::edit(ui, cx, (id.with("envelope"), window), &mut v, &look);
    for &k in &moved {
        if let Some(p) = s.params.get_mut(knobs[k]) {
            *p = v[k];
        }
    }
    match moved.is_empty() {
        true => Did::Nothing,
        false => Did::Live,
    }
}

/// FM's window: the tone that bends, and nothing else (owner, 29.12.): whole waves of it, more the higher its RATIO, as high as
/// AMOUNT. A wavetable is the drive into it that the Wavetable Osc shows (owner, 31.12.).
pub(super) fn fm(ui: &Ui, cx: &UiCtx, window: Rect, s: &ModSource, ink: Color32) {
    let m = cx.m;
    let painter = ui
        .painter()
        .with_clip_rect(window.intersect(ui.clip_rect()));
    let all = field(cx, window);
    if s.tabled() {
        let table = s.frames();
        let quiet = [0.0; honeydew_audio::wavetable_osc::PARAMS];
        // As the engine plays it: FEEDBACK leans it, BITE gives it edges.
        let (back, bite) = (s.params[mods::FM_FEEDBACK], s.params[mods::FM_BITE]);
        let gain = std::f32::consts::FRAC_1_SQRT_2 / honeydew_audio::wavetable::FRAME_RMS;
        let wave = |at: f32| {
            let plain = crate::panels::table_wave(&table, at, &quiet);
            if back <= 0.0 && bite <= 0.0 {
                return plain;
            }
            let last = plain.len() - 1;
            (0..=last)
                .map(|k| {
                    let x = k as f32 / last as f32;
                    let mut near = x;
                    for _ in 0..4 {
                        near = honeydew_audio::fm_tone::fed(0, x, back, near).0;
                    }
                    let spot = near.rem_euclid(1.0) * last as f32;
                    let (i, part) = (spot as usize, spot.fract());
                    let v = plain[i] + (plain[(i + 1).min(last)] - plain[i]) * part;
                    honeydew_audio::fm_tone::edged(gain * v, bite) / gain
                })
                .collect()
        };
        let pos = s.params[mods::FM_POSITION];
        crate::panels::table_drive(&painter, cx, all, &wave, pos, ink);
        return;
    }
    let ratio = honeydew_audio::fm_tone::RATIOS;
    let ratio = mods::chosen(&ratio, s.params[FM_RATIO]).1;
    let waves = (2.0 * ratio).clamp(1.0, 8.0).round();
    let high = 0.12 + 0.88 * s.params[FM_AMOUNT].sqrt();
    let mid = Rect::from_x_y_ranges(all.x_range(), all.center().y..=all.center().y + 0.5 * m.t());
    painter.rect_filled(mid, 0.0, gear::grid(cx, Color32::WHITE, 0.22));
    for k in 1..waves as usize {
        let x = all.left() + all.width() * k as f32 / waves;
        let line = Rect::from_x_y_ranges(x..=x + 0.5 * m.t(), all.y_range());
        painter.rect_filled(line, 0.0, gear::grid(cx, Color32::WHITE, 0.08));
    }
    let n = 2 * fine(cx, all);
    let of = |k: usize| {
        // Never on an edge itself: just before the end of a wave it is still that wave.
        let x = waves * (k as f32 / n as f32).clamp(1e-5, 1.0 - 1e-5);
        0.5 + 0.49 * high * s.tone(x)
    };
    let tone: Vec<f32> = (0..=n).map(of).collect();
    bars(&painter, cx, all, &tone, 0.5, ink.gamma_multiply(0.26));
    // An edge stands upright, however quick it is; the first and the last one too.
    let mut points = Vec::with_capacity(n + 16);
    let place = |k: usize, v: f32| at(all, k as f32 / n as f32, v);
    let edge = |v: f32| (v - 0.5).abs() > 0.1 * high;
    if edge(tone[0]) {
        points.push(place(0, 0.5));
    }
    for (k, &v) in tone.iter().enumerate() {
        if k > 0 && (v - tone[k - 1]).abs() > 0.35 * high {
            let x = 0.5 * (place(k - 1, v).x + place(k, v).x);
            points.push(pos2(x, place(k, tone[k - 1]).y));
            points.push(pos2(x, place(k, v).y));
        } else {
            points.push(place(k, v));
        }
    }
    if edge(tone[n]) {
        points.push(place(n, 0.5));
    }
    painter.add(gear::wire(points, 1.8 * m.t(), ink));
}

fn snap(s: &ModSource) -> usize {
    SNAPS[usize::from(s.picks[SNAP]).min(SNAPS.len() - 1)].1
}

/// The middle of the way from point `k` of an MSEG to the next, by which it is bent.
fn bend_at(s: &ModSource, k: usize) -> [f32; 2] {
    let x = 0.5 * (s.nodes[k][0] + s.nodes[k + 1][0]);
    [x, mods::nodes(&s.nodes, x)]
}

/// The way from point `k` to the next has a ring: it goes up or down, and there is room for one.
fn ringed(cx: &UiCtx, field: Rect, s: &ModSource, k: usize) -> bool {
    let (a, b) = (s.nodes[k], s.nodes[k + 1]);
    (b[0] - a[0]) * field.width() > cx.m.u(1.2) && (b[1] - a[1]).abs() > 0.02
}

/// The points of an MSEG over its picture, and the hand on them: a point is pulled, the way between two is bent by the ring
/// on its middle, a step goes as one ([`crate::ui::stairs`]), a tap sets a point, two take one away, and a pull across the glass draws. With `draws` (DRAW under SHAPE)
/// the hand only draws, over the points too.
pub(super) fn mseg(
    ui: &Ui,
    cx: &UiCtx,
    (id, window): (Id, Rect),
    s: &mut ModSource,
    ink: Color32,
    (grab, draws): (&mut Option<Grab>, bool),
) -> Did {
    let m = cx.m;
    let field = signal(cx, s, window);
    let r = ui.interact(window, id.with("draw"), Sense::click_and_drag());
    let to = |p: Pos2| {
        [
            ((p.x - field.left()) / field.width()).clamp(0.0, 1.0),
            ((field.bottom() - p.y) / field.height()).clamp(0.0, 1.0),
        ]
    };
    let was = s.clone();
    let hand = (r.interact_pointer_pos()).filter(|_| r.is_pointer_button_down_on());
    let cells = snap(s);
    let rounded = |x: f32| match cells {
        0 => x,
        n => (x * n as f32).round() / n as f32,
    };
    let holds = loops(s);
    // When and where the finger came down, and how far it went from there.
    let tap_id = id.with("tap");
    match hand {
        Some(p) => {
            let q = to(p);
            s.pointed();
            let near = |x: f32, v: f32| at(field, x, v).distance(p);
            let now = ui.input(|i| i.time);
            let began = grab.is_none();
            let gone = ui.data_mut(|d| {
                let tap = d.get_temp_mut_or(tap_id, (now, p, 0.0f32));
                if began {
                    *tap = (now, p, 0.0);
                }
                tap.2 = tap.2.max(tap.1.distance(p));
                tap.2
            });
            let held = grab.get_or_insert_with(|| {
                let reach = m.u(0.75);
                let nodes = s.nodes.iter().enumerate();
                let node = nodes
                    .map(|(k, n)| (near(n[0], n[1]), Grab::Node(k)))
                    .min_by(|a, b| a.0.total_cmp(&b.0))
                    .filter(|n| n.0 < reach);
                let bend = (0..s.nodes.len() - 1)
                    // Two close by one another have no room for it.
                    .filter(|&k| ringed(cx, field, s, k))
                    .map(|k| (k, bend_at(s, k)))
                    .map(|(k, b)| (near(b[0], b[1]), Grab::Bend(k)))
                    .min_by(|a, b| a.0.total_cmp(&b.0))
                    .filter(|n| n.0 < reach);
                // The band is the loop's alone, whatever points lie under it (owner, 29.12.).
                let strip = holds && p.y < window.top() + m.u(HOLD_H);
                let hold = usize::from((s.hold[1] - q[0]).abs() < (s.hold[0] - q[0]).abs());
                let steps = stairs(s);
                let step = steps
                    .under(p, reach, |k| at(field, s.nodes[k][0], s.nodes[k][1]))
                    // A point of its own, or a ring, that the finger is on comes first.
                    .filter(|_| match node {
                        Some((_, Grab::Node(k))) => steps.holds(k),
                        _ => bend.is_none(),
                    });
                match (strip, step, node, bend) {
                    (true, ..) => Grab::Hold(hold),
                    _ if draws => {
                        drawn(s, q, q);
                        Grab::Draws(q)
                    }
                    (_, Some(step), ..) => Grab::Step(step),
                    (_, _, Some(n), Some(b)) => {
                        if n.0 <= b.0 {
                            n.1
                        } else {
                            b.1
                        }
                    }
                    (_, _, Some(n), _) => n.1,
                    (.., Some(b)) => b.1,
                    _ => Grab::Free(q),
                }
            });
            let moved = ui.input(|i| i.pointer.delta() != eframe::egui::Vec2::ZERO);
            match *held {
                Grab::Node(k) if moved => {
                    let last = s.nodes.len() - 1;
                    if k > 0 && k < last {
                        let (a, b) = (s.nodes[k - 1][0] + 1e-3, s.nodes[k + 1][0] - 1e-3);
                        s.nodes[k][0] = rounded(q[0]).clamp(a, b.max(a));
                    }
                    s.nodes[k][1] = q[1];
                }
                // A tap is no pull: a finger is never quite still.
                Grab::Step(_) if gone < m.u(0.2) => {}
                Grab::Step(Step::Level(k)) if moved => {
                    (s.nodes[k][1], s.nodes[k + 1][1]) = (q[1], q[1]);
                }
                Grab::Step(Step::Edge(k)) if moved => {
                    let gap = s.nodes[k + 1][0] - s.nodes[k][0];
                    let (a, b) = (s.nodes[k - 1][0] + gap + 1e-2, s.nodes[k + 2][0] - 1e-2);
                    let x = rounded(q[0]).clamp(a, b.max(a));
                    (s.nodes[k][0], s.nodes[k + 1][0]) = (x - gap, x);
                }
                Grab::Bend(k) if moved => {
                    let by = -ui.input(|i| i.pointer.delta().y) / field.height();
                    // Up is up, whichever way it goes.
                    let up = if s.nodes[k + 1][1] >= s.nodes[k][1] {
                        1.0
                    } else {
                        -1.0
                    };
                    s.nodes[k][2] = (s.nodes[k][2] + up * by).clamp(0.0, 1.0);
                }
                Grab::Hold(k) if moved => {
                    let x = rounded(q[0]);
                    s.hold[k] = match k {
                        0 => x.min(s.hold[1] - 0.02).max(0.0),
                        _ => x.max(s.hold[0] + 0.02).min(1.0),
                    };
                }
                Grab::Free(from) if near(from[0], from[1]) > m.u(0.4) => {
                    *held = Grab::Draws(from);
                }
                Grab::Draws(from) if moved && (draws || (q[0] - from[0]).abs() >= 1.0 / 32.0) => {
                    drawn(s, from, q);
                    *held = Grab::Draws(q);
                }
                _ => {}
            }
            if *s != was {
                crate::haptics::fine(ui.ctx());
            }
        }
        None => {
            let done = grab.take();
            let on = |p: Pos2| {
                (s.nodes.iter()).position(|n| at(field, n[0], n[1]).distance(p) < m.u(0.75))
            };
            // A point that was just set is not the first tap of two.
            let fresh = id.with("fresh");
            let now = ui.input(|i| i.time);
            // The point tapped last, and when. A finger is never quite still, so that two taps are counted here and not by
            // egui, which took many for pulls (owner, 1.1.: single points are hard to delete).
            let last_tap = id.with("last tap");
            let twice = match done {
                Some(Grab::Node(k) | Grab::Step(Step::Level(k) | Step::Edge(k))) => {
                    ui.data_mut(|d| {
                        let quick = (d.get_temp::<(f64, Pos2, f32)>(tap_id))
                            .is_some_and(|(t, _, far)| now - t < 0.35 && far < m.u(0.5));
                        let before = d.get_temp::<(usize, f64)>(last_tap);
                        d.remove::<(usize, f64)>(last_tap);
                        if quick {
                            d.insert_temp(last_tap, (k, now));
                        }
                        (quick && before.is_some_and(|(b, t)| b == k && now - t < 0.6)).then_some(k)
                    })
                }
                _ => None,
            };
            if let Some(Grab::Free(q)) = done {
                if s.nodes.len() < MAX_NODES {
                    let x = rounded(q[0]).clamp(1e-3, 1.0 - 1e-3);
                    let k = s.nodes.partition_point(|n| n[0] < x);
                    if s.nodes[k.min(s.nodes.len() - 1)][0] - x > 1e-3 {
                        s.nodes.insert(k, [x, q[1], 0.5]);
                        ui.data_mut(|d| d.insert_temp(fresh, now));
                        crate::haptics::play(ui.ctx(), crate::haptics::Kind::On);
                    }
                }
            } else if let Some(k) = twice
                && ui
                    .data(|d| d.get_temp::<f64>(fresh))
                    .is_none_or(|t| now - t > 0.6)
                && let Some(left) = match done {
                    // A step goes whole, as long as one is left.
                    Some(Grab::Step(Step::Level(_))) => {
                        let gone: Vec<bool> =
                            (0..s.nodes.len()).map(|i| i == k || i == k + 1).collect();
                        let mut left = s.nodes.clone();
                        let close = stairs(s).closing(&gone);
                        for &(i, to) in &close {
                            left[i][0] = s.nodes[to][0];
                        }
                        left.drain(k..k + 2);
                        (!close.is_empty()).then_some(left)
                    }
                    Some(Grab::Node(_)) if k > 0 && k < s.nodes.len() - 1 => {
                        let mut left = s.nodes.clone();
                        left.remove(k);
                        Some(left)
                    }
                    _ => None,
                }
            {
                s.nodes = left;
                crate::haptics::play(ui.ctx(), crate::haptics::Kind::Off);
            } else if r.double_clicked()
                && !draws
                && let Some(p) = r.interact_pointer_pos()
                && on(p).is_none()
                && let Some(k) = (0..s.nodes.len().saturating_sub(1)).find(|&k| {
                    let b = bend_at(s, k);
                    ringed(cx, field, s, k) && at(field, b[0], b[1]).distance(p) < m.u(0.75)
                })
            {
                // A ring tapped twice stands straight again, as an envelope's.
                s.nodes[k][2] = 0.5;
                crate::haptics::play(ui.ctx(), crate::haptics::Kind::Off);
            }
        }
    }
    let painter = ui.painter();
    if holds {
        // The part that goes round while a key is held.
        let y = window.top() + m.u(0.14)..=window.top() + m.u(HOLD_H - 0.06);
        let x = |v: f32| field.left() + v * field.width();
        let loops = crate::ui::main_screen::deck::loop_ink();
        let band = Rect::from_x_y_ranges(field.x_range().expand(m.u(0.2)), y.clone());
        gear::trough(painter, cx, band);
        let strip =
            Rect::from_x_y_ranges(x(s.hold[0])..=x(s.hold[1]), y).shrink2(vec2(0.0, m.u(0.14)));
        painter.rect_filled(strip, m.u(0.08), loops.gamma_multiply(0.9));
        text(
            painter,
            cx,
            strip,
            MID,
            "LOOP",
            7,
            Color32::from_black_alpha(230),
        );
        for v in s.hold {
            let c = pos2(x(v), strip.center().y);
            // The needle every row has, in the loop's yellow.
            crate::ui::timeline::slim_grip(painter, cx, band, c.x, Some(loops));
            let line = Rect::from_x_y_ranges(c.x..=c.x + 0.6 * m.t(), field.y_range());
            painter.rect_filled(line, 0.0, loops.gamma_multiply(0.55));
        }
    }
    for k in (0..s.nodes.len().saturating_sub(1)).filter(|_| !draws) {
        if ringed(cx, field, s, k) {
            let b = bend_at(s, k);
            let c = at(field, b[0], b[1]);
            let held = *grab == Some(Grab::Bend(k));
            let big = m.u(if held { 0.2 } else { 0.14 });
            painter.circle_filled(c, big, gear::shade(cx, -0.5));
            painter.circle_stroke(c, big, Stroke::new(m.t(), ink));
        }
    }
    let steps = stairs(s);
    for k in steps.levels().filter(|_| !draws) {
        let held = *grab == Some(Grab::Step(Step::Level(k)));
        let end = |k: usize| at(field, s.nodes[k][0], s.nodes[k][1]);
        stairs::bar(painter, cx, (end(k), end(k + 1)), held, ink);
    }
    for (k, n) in (s.nodes.iter().enumerate()).filter(|(k, _)| !draws && !steps.holds(*k)) {
        let size = if *grab == Some(Grab::Node(k)) {
            0.3
        } else {
            0.22
        };
        gear::grip(painter, cx, at(field, n[0], n[1]), m.u(size), Some(ink));
    }
    match (
        *s != was,
        s.nodes.len() == was.nodes.len() && s.hold == was.hold,
    ) {
        (false, _) => Did::Nothing,
        (_, true) => Did::Live,
        // The engine learns of new points as the hand lets go.
        _ => Did::Shaped,
    }
}

/// The steps of an MSEG: an edge in it takes as good as no time.
fn stairs(s: &ModSource) -> Stairs {
    let at: Vec<[f32; 2]> = s.nodes.iter().map(|n| [n[0], n[1]]).collect();
    Stairs::new(&at, 6e-3)
}

/// A hand draws an MSEG from `from` to `to`: what was there gives way.
fn drawn(s: &mut ModSource, from: [f32; 2], to: [f32; 2]) {
    let (a, b) = if from[0] < to[0] {
        (from, to)
    } else {
        (to, from)
    };
    let last = s.nodes.len() - 1;
    let mut k = 0;
    s.nodes.retain(|n| {
        k += 1;
        k == 1 || k == last + 1 || n[0] < a[0] || n[0] > b[0]
    });
    for q in [a, b] {
        let x = (q[0] * 32.0).round() / 32.0;
        let k = s.nodes.partition_point(|n| n[0] < x - 1e-3);
        let full = s.nodes.len() >= MAX_NODES;
        match s.nodes.get_mut(k).filter(|n| (n[0] - x).abs() <= 1e-3) {
            Some(n) => (n[1], n[2]) = (q[1], 0.5),
            None if !full && k > 0 => s.nodes.insert(k, [x, q[1], 0.5]),
            None => {}
        }
    }
}

/// As few points as give the line of `s`, its ways bent where that saves one: what is drawn has one every thirty-second of
/// the way, which no finger can take hold of (owner, 1.1.).
pub(super) fn fewer(s: &mut ModSource) {
    const OFF: f32 = 0.035;
    let all = std::mem::take(&mut s.nodes);
    let (Some(&first), true) = (all.first(), all.len() > 2) else {
        s.nodes = all;
        return;
    };
    // How far the way from `a` to `b` bent by `bend` is from what lies between, and where the most.
    let off = |a: usize, b: usize, bend: f32| {
        let way = [[all[a][0], all[a][1], bend], all[b]];
        let mut most = (a, 0.0);
        for k in a..b {
            // At the point, and halfway to the next one: its own way may be bent.
            let (x, half) = (all[k][0], 0.5 * (all[k][0] + all[k + 1][0]));
            let here = match k > a {
                true => (mods::nodes(&way, x) - all[k][1]).abs(),
                false => 0.0,
            };
            let there = (mods::nodes(&way, half) - mods::nodes(&all, half)).abs();
            if here.max(there) > most.1 {
                most = (k.max(a + 1), here.max(there));
            }
        }
        most
    };
    let mut out = vec![first];
    let mut ways = vec![(0, all.len() - 1)];
    while let Some((a, b)) = ways.pop() {
        // A way that is bent already stays as it is, and so does a straight one.
        let bends = (0..=16).map(|k| 0.1 + 0.05 * k as f32);
        let best = match b - a {
            1 => (all[a][2], (a, 0.0)),
            _ => bends
                .map(|bend| (bend, off(a, b, bend)))
                .min_by(|x, y| x.1.1.total_cmp(&y.1.1))
                .unwrap_or((0.5, (a, 0.0))),
        };
        let straight = off(a, b, 0.5);
        if b - a > 1 && straight.1 > OFF && best.1.1 > OFF {
            let k = straight.0;
            ways.extend([(k, b), (a, k)]);
            continue;
        }
        if let Some(n) = out.last_mut() {
            n[2] = if b - a > 1 && straight.1 <= OFF {
                0.5
            } else {
                best.0
            };
        }
        out.push(all[b]);
    }
    s.nodes = out;
}

/// A move a motion takes, as it is made: over the whole row of the bar.
pub(super) fn recording(
    painter: &Painter,
    cx: &UiCtx,
    r: Rect,
    (points, base): (&[(f64, f32)], f32),
    bar: f64,
) {
    let m = cx.m;
    gear::glass(painter, cx, r, m.u(0.12));
    let field = r.shrink2(vec2(m.u(0.3), m.u(0.24)));
    let red = super::sheet::DANGER;
    let long = match (points.first(), points.last()) {
        (Some(a), Some(b)) => b.0 - a.0,
        _ => 0.0,
    };
    let word = field.with_max_y(field.top() + m.u(0.5));
    let words = format!("RECORDING  {:.1} BARS", long / bar);
    text(painter, cx, word, LEFT, &words, 7, red);
    // Two bars at once, then as much as there is.
    let wide = (2.0 * bar).max(long);
    let Some(&(from, _)) = points.first() else {
        return;
    };
    grid(
        painter,
        cx,
        field,
        ((wide / bar).ceil() as usize * 4).min(64),
    );
    let y = |v: f32| 0.5 + 0.5 * (v - base);
    let step = (points.len() / 400).max(1);
    let way: Vec<Pos2> = (points.iter().step_by(step).chain(points.last()))
        .map(|p| at(field, ((p.0 - from) / wide) as f32, y(p.1)))
        .collect();
    let end = way[way.len() - 1];
    painter.add(gear::wire(way, 1.6 * m.t(), gear::tint(cx, Tint::Ochre)));
    gear::grip(painter, cx, end, m.u(0.22), Some(red));
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A pull on a step keeps it one.
    #[test]
    fn a_step_is_known_in_the_ready_shapes() {
        let of = |k: usize| {
            let mut s = ModSource::new(ModKind::Curve, &[]);
            s.nodes = mods::shapes::ready(k);
            stairs(&s).levels().count()
        };
        assert_eq!((of(4), of(6), of(1), of(7)), (2, 4, 0, 0));
    }

    /// What is drawn comes down to a few points that are far enough apart to be taken hold of, and sounds the same.
    #[test]
    fn a_drawing_has_few_points() {
        let drawing = |f: &dyn Fn(f32) -> f32| {
            let mut s = ModSource::new(ModKind::Curve, &[]);
            for k in 0..32 {
                let p = |k: i32| [k as f32 / 32.0, f(k as f32 / 32.0)];
                drawn(&mut s, p(k), p(k + 1));
            }
            let was = s.clone();
            fewer(&mut s);
            let off = (0..=200).map(|k| k as f32 / 200.0);
            let off = off.map(|x| (s.at(x) - was.at(x)).abs()).fold(0.0, f32::max);
            assert!(off < 0.06, "{off}");
            assert!(s.nodes.is_sorted_by(|a, b| a[0] < b[0]), "{:?}", s.nodes);
            s.nodes.len()
        };
        assert_eq!(drawing(&|x| x), 2);
        let fall = drawing(&|x| (-4.0 * x).exp());
        assert!(fall <= 4, "{fall}");
        let hill = |x: f32| 0.5 + 0.4 * (std::f32::consts::TAU * x).sin();
        assert!(drawing(&hill) <= 9, "{}", drawing(&hill));
    }

    #[test]
    fn a_hand_draws_an_mseg_and_keeps_its_ends() {
        let mut s = ModSource::new(ModKind::Curve, &[]);
        for k in 0..32 {
            let x = |k: i32| k as f32 / 32.0;
            drawn(&mut s, [x(k), x(k)], [x(k + 1), x(k + 1)]);
        }
        assert!(s.nodes.len() <= 33);
        assert!(s.nodes.is_sorted_by(|a, b| a[0] < b[0]), "{:?}", s.nodes);
        assert_eq!((s.nodes[0][0], s.nodes[s.nodes.len() - 1][0]), (0.0, 1.0));
        assert!((s.at(0.5) - 0.5).abs() < 0.02 && s.at(0.99) > 0.95);
    }

    #[test]
    fn the_picture_is_as_smooth_as_the_signal() {
        let mut s = ModSource::new(ModKind::Lfo, &[]);
        s.picks[mods::SHAPE] = 4;
        assert_eq!(s.trace((0.0, 2.0), 2.0, 200)[1..50], [1.0; 49]);
        s.params[SMOOTH] = 0.5;
        // 0.15 s against a half of a second: soon after the edge it has not come far, at the end it is nearly there.
        let all = s.trace((0.0, 2.0), 2.0, 200);
        assert!(all[2] < 0.4 && all[48] > 0.95 && all[53] > 0.5, "{all:?}");
    }
}
