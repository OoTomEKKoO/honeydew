//! ROOM ONE's window: what one hit leaves behind.

use eframe::egui::{Align2, Color32, Id, Rect, Sense, Ui, pos2, vec2};
use honeydew_audio::room_one as r;

use super::super::display as shown;
use super::{ECHO, FX, OUT, ROOM, all, effect_at, page_of};
use crate::panels::PanelState;
use crate::song::ModuleInstance;
use crate::ui::widgets::{gear, picture};
use crate::ui::{Touch, UiCtx, touches};

const BARS: usize = 160;

/// What a finger on the window moves.
#[derive(Clone, Copy, PartialEq)]
enum Held {
    Time,
    Room,
}

/// One echo: at which beat, how loud on each side, and the how manieth.
struct Echo {
    beat: f32,
    side: [f32; 2],
    count: usize,
}

/// How the window's bars stand at one place, each side.
#[derive(Clone, Copy, Default)]
pub(super) struct Level {
    pub dry: f32,
    pub echo: f32,
    pub wash: f32,
    /// What DUCK leaves of both.
    pub hold: [f32; 2],
    /// An effect is at the echo.
    pub touched: bool,
}

/// The knobs, worked out for the window.
pub(super) struct Shown {
    p: [f32; r::PARAMS],
    echoes: Vec<Echo>,
    /// TIME, the room's length and the window, in beats.
    time: f32,
    pub long: f32,
    pub span: f32,
    kind: usize,
}

impl Shown {
    pub fn new(p: [f32; r::PARAMS], bpm: f32) -> Self {
        let time = r::beats(p[r::TIME]);
        let kind = r::step(p[r::KIND], r::KINDS.len());
        let long = r::secs(kind, p[r::LENGTH]) * bpm / 60.0;
        // Two bars; four, where TIME would leave but a few echoes in them.
        let span = if time > 1.6 { 16.0 } else { 8.0 };
        let (loud, back) = (r::level(p[r::ECHO]), r::back(p[r::BACK]));
        let other = time * r::lean(p[r::LEAN]);
        let sides = r::step(p[r::SIDES], r::SIDE_ITEMS.len());
        let wide = p[r::WIDTH];
        let (own, far) = (0.5 + 0.5 * wide, 0.5 - 0.5 * wide);
        let mut echoes = Vec::new();
        for k in 1..100_usize {
            let v = loud * back.powi(k as i32 - 1);
            // A bar that is hardly there is no echo.
            if v < 0.02 {
                break;
            }
            if sides == 1 {
                let beat = time * k.div_ceil(2) as f32 + other * (k / 2) as f32;
                if beat >= span {
                    break;
                }
                let side = if k % 2 == 1 { [own, far] } else { [far, own] };
                let side = side.map(|s| s * v);
                echoes.push(Echo {
                    beat,
                    side,
                    count: k,
                });
            } else {
                let two = [(time, [v, 0.0]), (other, [0.0, v])];
                let within = two.map(|(t, side)| Echo {
                    beat: t * k as f32,
                    side,
                    count: k,
                });
                if within.iter().all(|e| e.beat >= span) {
                    break;
                }
                echoes.extend(within);
            }
        }
        Self {
            p,
            echoes,
            time,
            long,
            span,
            kind,
        }
    }

    /// How an echo looks `x` beats after it began: a hit that falls, or what the effects make of it.
    fn form(&self, echo: &Echo, x: f32) -> (f32, bool) {
        if x < 0.0 {
            return (0.0, false);
        }
        let hit = |x: f32| (-6.5 * x).exp();
        let mut v = hit(x);
        let mut touched = false;
        for first in [r::FX_1, r::FX_2] {
            let kind = effect_at(&self.p, first);
            // As the dice might fall.
            let takes = match r::step(self.p[first + r::WHEN], r::WHENS.len()) {
                r::SECOND => echo.count.is_multiple_of(2),
                r::BUILD => echo.count > 1,
                r::DICE => (echo.count * 7 + first) % 5 < 3,
                _ => true,
            };
            if kind == r::OFF || !takes {
                continue;
            }
            touched = true;
            let part = x / self.time;
            let knobs = &self.p[first + r::KNOBS..first + r::WHEN];
            match kind {
                r::REVERSE => {
                    let long = r::PARTS[r::step(knobs[0], r::PARTS.len())];
                    let at = part % long;
                    v = if part < 1.0 {
                        hit((long - at) * self.time)
                    } else {
                        0.0
                    };
                }
                r::STUTTER => {
                    let n = r::COUNTS[r::step(knobs[0], r::COUNTS.len())];
                    let less = 1.0 - 0.4 * knobs[1];
                    let whole: f32 = (0..n).map(|k| less.powi(k as i32)).sum();
                    let (mut first, mut long) = (0.0, 1.0 / whole);
                    while part >= first + long && long > 0.004 {
                        first += long;
                        long *= less;
                    }
                    let at = part - first;
                    v = if part < 1.0 && at < 0.8 * long {
                        hit(at * self.time)
                    } else {
                        0.0
                    };
                }
                r::GRAINS => {
                    let on = ((x * 23.0).floor() * 12.9).sin() > -0.2;
                    v = if on { 1.15 * v } else { 0.35 * v };
                }
                r::BLUR => v = 0.6 * hit(0.55 * x) * (1.0 - (-14.0 * x).exp()),
                _ => {}
            }
        }
        (v, touched)
    }

    /// What a hit of height 1 at beat 0 leaves in the room after `x` beats.
    fn wash(&self, x: f32) -> f32 {
        if x <= 0.0 {
            return 0.0;
        }
        let part = x / self.long;
        match self.kind {
            r::GATED => {
                if part < 1.0 {
                    0.5 * (1.0 - 0.35 * part)
                } else {
                    0.0
                }
            }
            r::BACKWARDS => {
                if part < 1.0 {
                    0.75 * (4.2 * (part - 1.0)).exp()
                } else {
                    0.0
                }
            }
            kind => {
                let rise = match kind {
                    r::CLOUD => 2.2,
                    r::SHIMMER => 3.5,
                    _ => 9.0,
                };
                // Its length is where one hardly hears it any more, so that is where it leaves the window.
                0.42 * (1.0 - (-rise * x).exp()) * (-3.0 * part).exp()
            }
        }
    }

    /// Side `side`, `beat` beats after the hit.
    pub fn at(&self, beat: f32, side: usize) -> Level {
        let p = &self.p;
        let place = r::step(p[r::PLACE], r::PLACES.len());
        let room = r::level(p[r::ROOM]);
        let mut level = Level {
            dry: if beat < 0.6 { (-9.0 * beat).exp() } else { 0.0 },
            ..Level::default()
        };
        let mut wash = self.wash(beat);
        for echo in &self.echoes {
            let x = beat - echo.beat;
            if x < 0.0 {
                continue;
            }
            let (v, touched) = self.form(echo, x);
            let v = v * echo.side[side];
            if v > level.echo {
                (level.echo, level.touched) = (v, touched);
            }
            if place != 1 {
                let both = 0.5 * (echo.side[0] + echo.side[1]);
                wash += 0.5 * (both + echo.side[side]) * self.wash(x);
            }
        }
        level.wash = room * wash;
        // For as long as the hit sounds, and then back within RETURN.
        let back = [0.125, 0.25, 0.5, 1.0, 2.0, 4.0][r::step(p[r::RETURN], r::RETURNS.len())];
        let down = r::DUCK_DB * p[r::DUCK];
        let down = down * (-2.5 * (beat - 0.35).max(0.0) / back).exp();
        let less = 10.0_f32.powf(-down / 20.0);
        level.hold = match r::step(p[r::DUCKED], r::DUCKS.len()) {
            0 => [less, 1.0],
            1 => [1.0, less],
            _ => [less; 2],
        };
        level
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
    let (hole, groove) = shown::display(ui, cx, rect);
    let field = shown::field(cx, hole);
    let bpm = match crate::panels::tempo(ui) as f32 {
        t if t > 0.0 => t,
        _ => 120.0,
    };
    ui.interact(rect, id, Sense::click_and_drag());
    let changed = touch(ui, cx, id, field, module, bpm);
    let held: Option<Held> = ui.data(|d| d.get_temp(id.with("held"))).flatten();
    let now = Shown::new(all(module), bpm);
    let page = page_of(state);
    bars(ui, cx, field, &now, page, ink);
    scale(ui, cx, field, (hole, groove), &now, (page, held), ink);
    changed
}

/// Where the grip of the room stands: at its length, or at the window's end when it rings longer.
fn room_at(now: &Shown) -> f32 {
    now.long.min(0.97 * now.span)
}

fn touch(
    ui: &mut Ui,
    cx: &UiCtx,
    id: Id,
    field: Rect,
    module: &mut ModuleInstance,
    bpm: f32,
) -> Vec<usize> {
    let held_id = id.with("held");
    let mut held: Option<Held> = ui.data(|d| d.get_temp(held_id)).flatten();
    let mut changed = Vec::new();
    for touch in touches(ui, id) {
        let p = all(module);
        let now = Shown::new(p, bpm);
        let across = |beat: f32| field.left() + field.width() * beat / now.span;
        match touch {
            Touch::Press(at) => {
                let near = |beat: f32| (at.x - across(beat)).abs();
                held = Some(if near(now.time) <= near(room_at(&now)) {
                    Held::Time
                } else {
                    Held::Room
                });
                crate::haptics::play(ui.ctx(), crate::haptics::Kind::DragStart);
            }
            Touch::Drag(at, by) => {
                let beat = ((at.x - field.left()) / field.width() * now.span).max(0.01);
                match held {
                    Some(Held::Time) => {
                        // The nearest note, as far as one hears it.
                        let count = r::TIMES.len();
                        let v = |k: usize| k as f32 / (count - 1) as f32;
                        let off = |k: &usize| (r::beats(v(*k)) / beat).ln().abs();
                        let best = (0..count).min_by(|a, b| off(a).total_cmp(&off(b)));
                        let v = best.map_or(p[r::TIME], v);
                        if module.params[r::TIME] != v {
                            module.params[r::TIME] = v;
                            changed.push(r::TIME);
                            crate::haptics::fine(ui.ctx());
                        }
                    }
                    Some(Held::Room) => {
                        // By as much as the finger goes, so that a room that rings beyond the window does not jump.
                        let to = by.x / field.width() * now.span;
                        let from = if now.long > room_at(&now) {
                            now.long * (1.0 + 2.0 * to / now.span)
                        } else {
                            now.long + to
                        };
                        let secs = (from * 60.0 / bpm).max(0.05);
                        let v = r::length(now.kind, secs);
                        if module.params[r::LENGTH] != v {
                            module.params[r::LENGTH] = v;
                            changed.push(r::LENGTH);
                        }
                    }
                    None => {}
                }
            }
            Touch::Release { double, .. } => {
                if double {
                    let i = if held == Some(Held::Room) {
                        r::LENGTH
                    } else {
                        r::TIME
                    };
                    module.params[i] = r::DEFAULTS[i];
                    changed.push(i);
                }
                held = None;
            }
        }
    }
    if ui.input(crate::ui::focus_lost) {
        held = None;
    }
    let _ = cx;
    ui.data_mut(|d| d.insert_temp(held_id, held));
    changed
}

fn bars(ui: &Ui, cx: &UiCtx, field: Rect, now: &Shown, page: usize, ink: Color32) {
    let m = cx.m;
    let across = |beat: f32| field.left() + field.width() * beat / now.span;
    // The beats, as fine posts behind.
    for b in 1..now.span as usize {
        let at = pos2(across(b as f32), field.center().y);
        let post = Rect::from_center_size(at, vec2(m.t() * 0.6, field.height()));
        let c = gear::ink(cx, if b % 4 == 0 { 0.16 } else { 0.06 });
        ui.painter().rect_filled(post, 0.0, c);
    }
    let glass = gear::shade(cx, -0.6);
    let slate = gear::mix(picture::slate(cx), Color32::from_rgb(150, 172, 196), 0.25);
    let tip = picture::bright(ink);
    let step = field.width() / BARS as f32;
    let mid = field.center().y;
    let half = 0.5 * field.height() - m.u(0.03);
    let tall = |v: f32| m.u(0.03) + v.clamp(0.0, 1.0).powf(0.62) * 0.97 * half;
    // What the page is about is lit, the rest steps back.
    let on = |c: Color32, lit: bool| if lit { c } else { gear::mix(glass, c, 0.5) };
    let echo_ink = on(gear::mix(glass, ink, 0.92), page != ROOM);
    let room_ink = on(gear::mix(glass, slate, 0.9), page == ROOM || page == OUT);
    let mut bars = picture::Bars::default();
    for i in 0..BARS {
        let beat = now.span * (i as f32 + 0.5) / BARS as f32;
        let x = field.left() + step * i as f32;
        for side in 0..2 {
            let level = now.at(beat, side);
            let mut bar = |a: f32, b: f32, c: Color32| {
                let (a, b) = (tall(a), tall(b));
                let y = match side {
                    0 => mid - b..=mid - a,
                    _ => mid + a..=mid + b,
                };
                let r = Rect::from_x_y_ranges(x..=x + 0.7 * step, y);
                bars.add(r, c, c);
            };
            let (echo, wash) = (level.echo * level.hold[0], level.wash * level.hold[1]);
            if page == OUT {
                // What the ducking takes away.
                bar(0.0, level.echo.max(level.wash), gear::mix(glass, ink, 0.2));
            }
            bar(0.0, wash.max(0.002), room_ink);
            if echo > 0.012 {
                bar(0.0, echo, echo_ink);
                if page == ECHO || page == OUT {
                    bar(0.82 * echo, echo, tip);
                } else if page == FX && level.touched {
                    // What an effect is at.
                    bar(0.45 * echo, echo, tip);
                }
            }
            if level.dry > 0.03 {
                bar(0.0, level.dry, gear::ink(cx, 0.85));
            }
        }
    }
    bars.paint(ui.painter());
    for (word, y) in [
        ("L", field.top() + m.u(0.1)),
        ("R", field.bottom() - m.u(0.16)),
    ] {
        let at = pos2(field.right() - m.u(0.1), y);
        let room = Rect::from_center_size(at, vec2(m.u(0.5), m.u(0.4)));
        let c = gear::ink(cx, 0.5);
        gear::label(ui.painter(), cx, room, Align2::CENTER_CENTER, word, 7, c);
    }
}

/// The beats, and the two grips with what they stand for.
fn scale(
    ui: &Ui,
    cx: &UiCtx,
    field: Rect,
    (hole, groove): (Rect, Rect),
    now: &Shown,
    (page, held): (usize, Option<Held>),
    ink: Color32,
) {
    let m = cx.m;
    let across = |beat: f32| field.left() + field.width() * beat / now.span;
    let (time, room) = (across(now.time), across(room_at(now)));
    for b in 0..now.span as usize {
        let first = b % 4 == 0;
        if now.span > 8.0 && !first {
            continue;
        }
        let word = match first {
            true => format!("{}", b / 4 + 1),
            false => format!("{}.{}", b / 4 + 1, b % 4 + 1),
        };
        let x = across(b as f32).max(field.left() + m.u(0.1));
        // Not under a grip.
        if (x - time).abs() > m.u(0.62) && (x - room).abs() > m.u(0.62) {
            let c = Color32::from_white_alpha(if first { 235 } else { 130 });
            shown::mark(ui, cx, x, groove, &word, c);
        }
    }
    let secs = r::secs(now.kind, now.p[r::LENGTH]);
    let long = match secs {
        s if s < 1.0 => format!("ROOM {:.0} MS", 1000.0 * s),
        s if s < 10.0 => format!("ROOM {s:.1} S"),
        s => format!("ROOM {s:.0} S"),
    };
    let word = r::TIMES[r::step(now.p[r::TIME], r::TIMES.len())];
    let quiet = gear::ink(cx, 0.75);
    let grips = [
        (Held::Time, time, word, ink, page != ROOM),
        (Held::Room, room, long.as_str(), quiet, page == ROOM),
    ];
    for (which, x, word, c, on) in grips {
        let half = 0.4 * m.t();
        if on || held == Some(which) {
            let y = hole.top() + m.u(0.04)..=groove.top();
            gear::cap(
                ui.painter(),
                cx,
                Rect::from_x_y_ranges(x - half..=x + half, y),
            );
            shown::word(ui, cx, x, hole, word, false, c);
        }
        let size = vec2(m.u(0.34), groove.height() - m.u(0.1));
        let cap = Rect::from_center_size(pos2(x, groove.center().y), size);
        gear::cap(ui.painter(), cx, cap);
        let line = Rect::from_center_size(cap.center(), vec2(m.u(0.06), m.u(0.28)));
        let c = if held == Some(which) {
            picture::bright(ink)
        } else {
            c
        };
        ui.painter().rect_filled(line, 1.0, c);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_window_shows_what_the_knobs_say() {
        let mut p = r::DEFAULTS;
        (p[r::TIME], p[r::BACK], p[r::ECHO]) = (8.0 / 13.0, 0.5, 0.75);
        (p[r::ROOM], p[r::DUCK], p[r::SIDES]) = (0.0, 0.0, 0.5);
        let now = Shown::new(p, 120.0);
        // Left on the first beat, right on the second, half as loud.
        assert!((now.at(1.01, 0).echo - 0.93).abs() < 0.06 && now.at(1.01, 1).echo < 0.01);
        assert!((now.at(2.01, 1).echo - 0.46).abs() < 0.04 && now.at(2.01, 0).echo < 0.01);
        assert_eq!(now.at(0.9, 0).echo, 0.0);
        p[r::ROOM] = 0.75;
        assert!(Shown::new(p, 120.0).at(1.0, 0).wash > 0.05);
        // A whole note needs a longer window.
        p[r::TIME] = 1.0;
        assert_eq!(Shown::new(p, 120.0).span, 16.0);
    }
}
