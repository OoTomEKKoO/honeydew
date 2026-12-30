//! ROOM ONE's panel (type 1021), one block high: the window, four pages, six knobs, and what each page chooses.
//!
//! The window shows what one hit leaves behind, worked out from the knobs: left up, right down; the hit white, its echoes in
//! the track's colour, the room quiet between them, all over the beats of the song. Two grips run in the groove: TIME, and
//! how long the room rings.

mod window;

use eframe::egui::{Align2, Color32, Id, Rect, Ui};
use honeydew_audio::room_one as r;

use crate::metrics::FontSize;
use crate::panels::build::*;
use crate::panels::{Ink, PanelState};
use crate::song::ModuleInstance;
use crate::ui::UiCtx;
use crate::ui::widgets::gear::{self, Key};
use crate::ui::widgets::pick;
use crate::ui::widgets::picture::{Picture, Strip, Tone};

const GAP: f32 = 0.1;
pub const PAGE: &str = "room page";
const PAGES: [&str; 4] = ["ECHO", "LOOP FX", "ROOM", "DUCK + OUT"];
const ECHO: usize = 0;
const FX: usize = 1;
const ROOM: usize = 2;
const OUT: usize = 3;

/// The effects as the list has them: the name, what one hears, and the knobs.
const EFFECTS: [(&str, &str, [&str; 3]); r::EFFECTS.len()] = [
    ("OFF", "echoes as they are", [""; 3]),
    ("TUBE", "warm to burning", ["DRIVE", "TONE", "MIX"]),
    ("TAPE", "drifts and wears out", ["WOBBLE", "AGE", "MIX"]),
    ("FILTER", "opens and closes", ["SWEEP", "SPEED", "RESO"]),
    ("PITCH", "climbs or falls", ["STEP", "GLIDE", "MIX"]),
    ("REVERSE", "echoes run back", ["LENGTH", "FADE", "MIX"]),
    ("GRAINS", "falls to pieces", ["SIZE", "SPRAY", "MIX"]),
    ("CHORUS", "wide and double", ["DEPTH", "SPEED", "MIX"]),
    ("PHASER", "notches that wander", ["DEPTH", "SPEED", "RESO"]),
    ("SHIFT", "bends to metal", ["HERTZ", "SPREAD", "MIX"]),
    ("CRUSH", "coarse and digital", ["BITS", "RATE", "MIX"]),
    ("STUTTER", "one hit, many times", ["COUNT", "SHORT", "MIX"]),
    ("BLUR", "melts into a cloud", ["SIZE", "SMEAR", "MIX"]),
];
const EFFECT_NAMES: [&str; r::EFFECTS.len()] = names(&EFFECTS_SAY);
const EFFECTS_SAY: [(&str, &str); r::EFFECTS.len()] = {
    let mut o = [("", ""); r::EFFECTS.len()];
    let mut k = 0;
    while k < o.len() {
        o[k] = (EFFECTS[k].0, EFFECTS[k].1);
        k += 1;
    }
    o
};
const KINDS_SAY: [(&str, &str); r::KINDS.len()] = [
    ("ROOM", "small and real"),
    ("CHAMBER", "warm and dense"),
    ("PLATE", "bright, for vocals"),
    ("HALL", "big and wide"),
    ("SPRING", "bouncy, for guitars"),
    ("CLOUD", "swells, hardly ends"),
    ("SHIMMER", "octaves on top"),
    ("GATED", "big, then cut off"),
    ("REVERSE", "swells up backwards"),
];
const KIND_NAMES: [&str; r::KINDS.len()] = names(&KINDS_SAY);
const SOUNDS: [&str; r::SOUNDS.len()] = ["CLEAN", "TAPE", "ANALOG", "LO-FI"];

const fn names<const N: usize>(of: &[(&'static str, &'static str); N]) -> [&'static str; N] {
    let mut o = [""; N];
    let mut k = 0;
    while k < N {
        o[k] = of[k].0;
        k += 1;
    }
    o
}

fn row(base: u32, of: &[(&'static str, usize)]) -> Part {
    hstack((base..).zip(of).map(|(id, &(label, p))| {
        knob(id, label)
            .label_ink(Ink::TextMuted)
            .font(FontSize::Pt8)
            .ink(Ink::Channel)
            .value_text()
            .margins(0.05, 0.05, 0.0, 0.05)
            .p(p)
    }))
}

pub(in crate::panels) fn panel() -> Panel {
    let show = |id, draw: Draw, h: Size| display(id).draw(draw).h(h);
    let on = |page: usize| Show::Flag(PAGE, page);
    let echo = [
        ("TIME", r::TIME),
        ("REPEATS", r::BACK),
        ("L - R", r::LEAN),
        ("TONE", r::TONE),
        ("WIDTH", r::WIDTH),
        ("ECHO", r::ECHO),
    ];
    let room = [
        ("LENGTH", r::LENGTH),
        ("DISTANCE", r::DISTANCE),
        ("BRIGHT", r::BRIGHT),
        ("MOTION", r::MOTION),
        ("CLEAR", r::CLEAR),
        ("ROOM", r::ROOM),
    ];
    let out = [
        ("DUCK", r::DUCK),
        ("RETURN", r::RETURN),
        ("LOW CUT", r::LOW),
        ("HIGH CUT", r::HIGH),
        ("WIDTH", r::SPREAD),
        ("MIX", r::MIX),
    ];
    // Each effect has knobs of its own; what is off has none, and says so.
    let effects = [(0, r::FX_1), (1, r::FX_2)].map(|(side, first)| {
        let base = 200 + 100 * side;
        let of = (1..r::EFFECTS.len()).map(|kind| {
            let knobs: [_; 3] = std::array::from_fn(|k| (EFFECTS[kind].2[k], first + r::KNOBS + k));
            layer([row(base + 4 * kind as u32, &knobs)]).show(Show::Item(first, kind))
        });
        let none = display(base).draw(nothing).show(Show::Item(first, r::OFF));
        layer(of.chain([none])).w(Size::Flex(1.0))
    });
    let knobs = layer([
        layer([row(100, &echo)]).show(on(ECHO)),
        layer([hstack(effects)]).show(on(FX)),
        layer([row(110, &room)]).show(on(ROOM)),
        layer([row(120, &out)]).show(on(OUT)),
    ]);
    Panel::new(vstack([vstack([
        show(2, window::show, Size::Flex(1.0)).margins(0.0, 0.0, GAP, 0.0),
        show(1, pages, Size::U(1.35)).margins(0.0, 0.0, GAP, 0.0),
        knobs.h(Size::U(3.35)).margins(0.0, 0.0, GAP, 0.0),
        show(4, when, Size::U(1.2))
            .margins(0.0, 0.0, GAP, 0.0)
            .show(on(FX)),
        show(3, foot, Size::U(1.45)),
    ])
    .margins(0.08, 0.12, -0.32, 0.12)]))
}

/// The params as the audio has them.
fn all(module: &ModuleInstance) -> [f32; r::PARAMS] {
    std::array::from_fn(|i| module.params.get(i).copied().unwrap_or(r::DEFAULTS[i]))
}

fn page_of(state: &PanelState) -> usize {
    let page = state.flags.get(PAGE).copied().unwrap_or(0);
    page.min(PAGES.len() - 1)
}

fn effect_at(p: &[f32; r::PARAMS], first: usize) -> usize {
    r::step(p[first], r::EFFECTS.len())
}

fn keys<'a>(words: &[&'a str], on: usize, ink: Color32) -> Vec<Key<'a>> {
    (words.iter().enumerate())
        .map(|(k, word)| Key::new(word, (k == on).then_some(ink)))
        .collect()
}

/// `rect` in parts as wide as `of` says.
fn cells<const N: usize>(cx: &UiCtx, rect: Rect, of: [f32; N]) -> [Rect; N] {
    let gap = cx.m.u(GAP);
    let all: f32 = of.iter().sum();
    let room = rect.width() - gap * (N - 1) as f32;
    let mut x = rect.left();
    of.map(|w| {
        let r = Rect::from_x_y_ranges(x..=x + room * w / all, rect.y_range());
        x = r.right() + gap;
        r
    })
}

/// Sets a param that picks one of `count`.
fn choose(module: &mut ModuleInstance, param: usize, item: usize, count: usize) -> Vec<usize> {
    module.params[param] = item as f32 / (count - 1) as f32;
    vec![param]
}

fn nothing(
    ui: &mut Ui,
    cx: &UiCtx,
    _: Id,
    rect: Rect,
    _: &mut ModuleInstance,
    _: &mut PanelState,
    _: Color32,
) -> Vec<usize> {
    let c = gear::ink(cx, 0.4);
    let at = Align2::CENTER_CENTER;
    gear::label(ui.painter(), cx, rect, at, "PICK AN EFFECT BELOW", 7, c);
    Vec::new()
}

fn pages(
    ui: &mut Ui,
    cx: &UiCtx,
    id: Id,
    rect: Rect,
    _: &mut ModuleInstance,
    state: &mut PanelState,
    ink: Color32,
) -> Vec<usize> {
    let keys = keys(&PAGES, page_of(state), ink);
    if let Some(k) = gear::rail(ui, cx, id, rect, &keys).tapped {
        crate::haptics::fine(ui.ctx());
        state.flags.insert(PAGE, k);
    }
    Vec::new()
}

/// Which echoes the effects take: every one, each second, more with each, or thrown by dice.
fn when(
    ui: &mut Ui,
    cx: &UiCtx,
    id: Id,
    rect: Rect,
    module: &mut ModuleInstance,
    _: &mut PanelState,
    ink: Color32,
) -> Vec<usize> {
    let p = all(module);
    let mut changed = Vec::new();
    for (first, at) in [r::FX_1, r::FX_2]
        .into_iter()
        .zip(cells(cx, rect, [1.0; 2]))
    {
        let there = effect_at(&p, first) != r::OFF;
        let on = r::step(p[first + r::WHEN], r::WHENS.len());
        let on = if there { on } else { usize::MAX };
        let keys = keys(&["ALL", "2ND", "BUILD", "DICE"], on, ink);
        let tapped = gear::rail(ui, cx, id.with(first), at, &keys).tapped;
        if let Some(k) = tapped.filter(|_| there) {
            crate::haptics::fine(ui.ctx());
            changed.extend(choose(module, first + r::WHEN, k, r::WHENS.len()));
        }
    }
    changed
}

fn foot(
    ui: &mut Ui,
    cx: &UiCtx,
    id: Id,
    rect: Rect,
    module: &mut ModuleInstance,
    state: &mut PanelState,
    ink: Color32,
) -> Vec<usize> {
    let p = all(module);
    match page_of(state) {
        ECHO => {
            let [sound, sides, hold] = cells(cx, rect, [1.05, 2.6, 0.75]);
            let now = r::step(p[r::SOUND], SOUNDS.len());
            let field = (id.with("sound"), sound);
            if let Some(k) = pick::pick(ui, cx, field, "SOUND", &SOUNDS, now, ink) {
                return choose(module, r::SOUND, k, SOUNDS.len());
            }
            let count = r::SIDE_ITEMS.len();
            let row = keys(
                &["STEREO", "PING PONG", "CROSS"],
                r::step(p[r::SIDES], count),
                ink,
            );
            if let Some(k) = gear::rail(ui, cx, id.with("sides"), sides, &row).tapped {
                crate::haptics::fine(ui.ctx());
                return choose(module, r::SIDES, k, count);
            }
            let held = p[r::HOLD] >= 0.5;
            let key = [Key::new("HOLD", held.then_some(ink))];
            if gear::rail(ui, cx, id.with("hold"), hold, &key)
                .tapped
                .is_some()
            {
                crate::haptics::fine(ui.ctx());
                return choose(module, r::HOLD, usize::from(!held), 2);
            }
        }
        FX => {
            let two = cells(cx, rect, [1.0; 2]);
            for ((cap, first), at) in [("FX 1", r::FX_1), ("FX 2", r::FX_2)].into_iter().zip(two) {
                let now = effect_at(&p, first);
                let shown = effect(now);
                let pictures = pick::Pictures {
                    now: &shown,
                    of: &effect,
                    says: &|k| EFFECTS_SAY[k].1,
                };
                let field = (id.with(first), at);
                let picked = pick::pick_pictured(
                    ui,
                    cx,
                    field,
                    cap,
                    &EFFECT_NAMES,
                    now,
                    ink,
                    Some(pictures),
                );
                let Some(kind) = picked else { continue };
                let mut changed = choose(module, first, kind, r::EFFECTS.len());
                // Its knobs stand where it is worth hearing at once.
                for (k, v) in r::start(kind).into_iter().enumerate() {
                    module.params[first + r::KNOBS + k] = v;
                    changed.push(first + r::KNOBS + k);
                }
                return changed;
            }
        }
        ROOM => {
            let [kind, place] = cells(cx, rect, [1.0, 1.55]);
            let now = r::step(p[r::KIND], r::KINDS.len());
            let shown = hall(now);
            let pictures = pick::Pictures {
                now: &shown,
                of: &hall,
                says: &|k| KINDS_SAY[k].1,
            };
            let field = (id.with("kind"), kind);
            let picked =
                pick::pick_pictured(ui, cx, field, "KIND", &KIND_NAMES, now, ink, Some(pictures));
            if let Some(k) = picked {
                return choose(module, r::KIND, k, r::KINDS.len());
            }
            let count = r::PLACES.len();
            let row = keys(
                &["AFTER ECHO", "BESIDE", "IN LOOP"],
                r::step(p[r::PLACE], count),
                ink,
            );
            if let Some(k) = gear::rail(ui, cx, id.with("place"), place, &row).tapped {
                crate::haptics::fine(ui.ctx());
                return choose(module, r::PLACE, k, count);
            }
        }
        _ => {
            let count = r::DUCKS.len();
            let row = keys(
                &["DUCK ECHO", "DUCK ROOM", "DUCK BOTH"],
                r::step(p[r::DUCKED], count),
                ink,
            );
            if let Some(k) = gear::rail(ui, cx, id.with("ducked"), rect, &row).tapped {
                crate::haptics::fine(ui.ctx());
                return choose(module, r::DUCKED, k, count);
            }
        }
    }
    Vec::new()
}

/// The strips across a small picture.
const ACROSS: usize = 44;

/// The picture of effect `kind`: quiet what was there, in the track's colour what it leaves, bright what it adds.
fn effect(kind: usize) -> Picture {
    let wave = matches!(kind, r::TUBE | r::TAPE | r::CHORUS | r::CRUSH);
    let mut strips = Vec::new();
    for x in 0..ACROSS {
        let t = (x as f32 + 0.5) / ACROSS as f32;
        let (was, now) = made(kind, t);
        let mut add = |(a, b): (f32, f32), tone: Tone| {
            let y = |v: f32| match wave {
                true => 0.5 + 0.5 * v.clamp(-1.0, 1.0),
                false => v.clamp(0.0, 1.0),
            };
            let (a, b) = (y(a), y(b));
            strips.push(Strip {
                x,
                from: a.min(b),
                to: a.max(b),
                tone,
            });
        };
        if kind == r::CHORUS {
            // Two waves beside each other: where they meet, and where one is alone.
            add(was, Tone::Body);
            add(now, Tone::Tip);
            if was.1 * now.1 > 0.0 {
                let both = was.1.abs().min(now.1.abs()).copysign(now.1);
                add((0.0, both), Tone::Body);
            }
            continue;
        }
        add(was, Tone::Gone);
        add(now, Tone::Body);
        if now.1.abs() > was.1.abs() && now.0 == 0.0 && was.1 * now.1 > 0.0 {
            add((was.1, now.1), Tone::Tip);
        }
        if kind == r::PITCH && t > 0.75 {
            add(now, Tone::Tip);
        }
    }
    Picture::Strips(strips.into(), ACROSS)
}

/// What was there at `t` across, and what is there now, each from and to, −1 … 1 or 0 … 1.
fn made(kind: usize, t: f32) -> ((f32, f32), (f32, f32)) {
    use std::f32::consts::{PI, TAU};
    let sine = |v: f32| (TAU * v).sin();
    let up = |v: f32| (0.0, v);
    let hump = |c: f32, w: f32| (-((t - c) / w).powi(2)).exp();
    let block = |n: f32| ((t * n).floor(), (t * n).fract());
    match kind {
        // Echoes, one quieter than the other.
        r::OFF => {
            let (k, x) = block(4.0);
            let v = 0.85 * 0.68_f32.powf(k) * (-4.0 * x).exp();
            (up(0.0), up(if v > 0.03 { v } else { 0.0 }))
        }
        // A wave bent flat; one that drifts; one in steps.
        r::TUBE => (
            up(0.5 * sine(2.0 * t)),
            up((2.8 * sine(2.0 * t)).tanh() * 0.95),
        ),
        r::TAPE => {
            let sway = 0.55 + 0.4 * sine(t).abs();
            (up(0.0), up(sway * sine(4.0 * t + 0.42 * sine(1.5 * t))))
        }
        r::CRUSH => {
            let held = sine((t * 14.0).floor() / 14.0 * 1.5 + 0.03);
            (up(0.0), up(0.95 * (2.4 * held).round() / 2.4))
        }
        // The pitches a filter lets through, up to its peak.
        r::FILTER => {
            let edge = 0.55;
            let v = if t < edge - 0.12 {
                0.55
            } else if t < edge {
                0.55 + 0.4 * ((t - edge + 0.12) / 0.12)
            } else {
                0.95 * (1.0 - (t - edge) / 0.16).max(0.0)
            };
            (up(0.55), up(v))
        }
        r::PHASER => {
            let holes = [0.17, 0.42, 0.67, 0.9].map(|c| hump(c, 0.055));
            let hole = holes.into_iter().fold(0.0, f32::max);
            (up(0.85), up(0.85 * (1.0 - hole)))
        }
        // The same tones, moved on.
        r::SHIFT => {
            let at = |by: f32| {
                let x = (t - by) * 5.0;
                if x > 0.0 && x.fract() < 0.22 {
                    0.85 - 0.1 * x.floor()
                } else {
                    0.0
                }
            };
            (up(at(0.02)), up(at(0.115)))
        }
        // Echoes: a stair; backwards; in pieces; one of them over and over; melted.
        r::PITCH => {
            let (k, x) = block(4.0);
            if x > 0.82 {
                (up(0.0), up(0.0))
            } else {
                ((0.0, 0.16), (0.05 + 0.24 * k, 0.24 + 0.24 * k))
            }
        }
        r::REVERSE => {
            let (_, x) = block(2.0);
            let back = if x < 0.94 {
                0.95 * (3.4 * (x - 0.94)).exp()
            } else {
                0.0
            };
            (up(0.8 * (-4.5 * x).exp()), up(back))
        }
        r::GRAINS => {
            let (k, x) = block(13.0);
            let low = 0.72 * (0.5 + 0.5 * (k * 2.7).sin());
            let grain = (low, low + 0.17 + 0.08 * (k * 1.3).cos());
            (up(0.0), if x > 0.62 { up(0.0) } else { grain })
        }
        r::STUTTER => {
            // Each shorter than the one before.
            let edges = [0.0, 0.36, 0.6, 0.77, 0.89, 0.97];
            let k = edges.iter().rposition(|e| t >= *e).unwrap_or(0);
            let long = edges.get(k + 1).unwrap_or(&1.0) - edges[k];
            let x = (t - edges[k]) / long;
            let v = if x < 0.72 {
                0.92 * (-1.3 * x).exp()
            } else {
                0.0
            };
            (up(0.0), up(v))
        }
        r::BLUR => (
            up(0.95 * hump(0.5, 0.035)),
            up(0.62 * (PI * t).sin().powi(2)),
        ),
        // Two waves beside each other.
        _ => (up(0.75 * sine(2.0 * t)), up(0.75 * sine(2.0 * t - 0.16))),
    }
}

/// The picture of room `kind`: what a hit leaves in it, both ways from the middle as the window has it.
fn hall(kind: usize) -> Picture {
    let mut strips = Vec::new();
    let mut both = |x: usize, v: f32, tone: Tone| {
        let half = 0.5 * v.clamp(0.02, 1.0);
        strips.push(Strip {
            x,
            from: 0.5 - half,
            to: 0.5 + half,
            tone,
        });
    };
    for x in 0..ACROSS {
        let (loud, top) = falls(kind, (x as f32 + 0.5) / ACROSS as f32);
        both(x, loud, Tone::Tip);
        both(x, loud * (1.0 - top), Tone::Body);
    }
    // The hit itself.
    both(0, 1.0, Tone::Hit);
    Picture::Strips(strips.into(), ACROSS)
}

/// How loud room `kind` is at `t` across, with how much of that is its bright top.
fn falls(kind: usize, t: f32) -> (f32, f32) {
    let grain = 0.86 + 0.14 * (t * 211.0).sin();
    let fall = |k: f32| (-k * t).exp();
    match kind {
        0 => {
            let near = if ((t * 24.0) as usize).is_multiple_of(2) {
                1.0
            } else {
                0.6
            };
            (if t > 0.45 { 0.0 } else { near * fall(6.0) }, 0.1)
        }
        1 => (0.8 * fall(4.0) * grain, 0.0),
        2 => (fall(3.4) * grain, 0.45 * fall(1.5)),
        3 => (0.9 * (1.0 - fall(22.0)) * fall(1.9) * grain, 0.12),
        r::SPRING => {
            let x = (t * 6.0).fract();
            (0.95 * fall(2.0) * (-3.4 * x).exp(), 0.3 * (1.0 - x))
        }
        r::CLOUD => (0.8 * (1.0 - fall(4.5)) * grain, 0.15),
        r::SHIMMER => (
            0.55 * fall(1.2) * grain + 0.4 * (1.0 - fall(3.0)) * fall(0.5),
            0.75 * (1.0 - fall(3.0)),
        ),
        r::GATED => (if t < 0.6 { 0.85 * grain } else { 0.0 }, 0.12),
        _ => {
            let v = 0.95 * (3.2 * (t - 0.86)).exp() * grain;
            (if t < 0.86 { v } else { 0.0 }, 0.15)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_names_are_the_audios_in_its_order() {
        let same = |ours: &[&str], theirs: &[&str]| {
            let theirs: Vec<String> = theirs.iter().map(|t| t.to_uppercase()).collect();
            assert_eq!(ours, theirs);
        };
        same(&EFFECT_NAMES, &r::EFFECTS);
        same(&KIND_NAMES, &r::KINDS);
        same(&SOUNDS, &r::SOUNDS);
    }

    #[test]
    fn no_two_pictures_are_alike() {
        let all: Vec<Picture> = (0..r::EFFECTS.len())
            .map(effect)
            .chain((0..r::KINDS.len()).map(hall))
            .collect();
        for (k, a) in all.iter().enumerate() {
            assert!(!all[..k].contains(a), "{k}");
        }
    }
}
