//! The Sting panel (type 1017), one block high: five pages under one row of keys, which also holds the four patterns.
//!
//! - SEQ: the steps ([`steps`]), which row of them a finger edits, a die that throws that row alone, and the line's settings.
//! - DICE: what a new line goes by, which rows may change, and the chain of patterns.
//! - FLIP: another way through the same line, and the groove.
//! - SOUND: the filter to take hold of, its envelope, the wave and the drive.
//! - FX: three places in a row.

use eframe::egui::{Align2, Color32, Id, Painter, Rect, Sense, Stroke, Ui, pos2, vec2};
use honeydew_audio::sting as s;
use honeydew_audio::{sting_effects as fx, sting_line as line, sting_voice as voice};

use crate::metrics::FontSize;
use crate::panels::build::*;
use crate::panels::{Ink, PanelState};
use crate::song::ModuleInstance;
use crate::ui::widgets::gear::{self, Key};
use crate::ui::widgets::pick;
use crate::ui::{Touch, UiCtx, touches};

mod steps;

/// The row of the steps a finger edits, one of [`line::ROWS`] (screen only).
const ROW: &str = "sting row";

const KEYS_H: f32 = 1.45;
const KNOBS_H: f32 = 2.95;
const GAP: f32 = 0.1;

/// A knob with its name over it.
fn dial(id: u32, label: &'static str, param: usize) -> Part {
    knob(id, label)
        .label_ink(Ink::TextMuted)
        .font(FontSize::Pt8)
        .ink(Ink::Channel)
        .margins(0.0, 0.05, 0.0, 0.05)
        .p(param)
}

/// A field that opens a list, as high as a knob's face beside it.
fn field(id: u32, draw: Draw, w: f32) -> Part {
    display(id)
        .draw(draw)
        .w(Size::U(w))
        .margins(0.72, 0.1, 0.38, 0.1)
}

fn knobs(parts: impl IntoIterator<Item = Part>) -> Part {
    hstack(parts).h(Size::U(KNOBS_H))
}

fn keys(id: u32, draw: Draw) -> Part {
    display(id)
        .draw(draw)
        .h(Size::U(KEYS_H))
        .margins(0.0, 0.0, GAP, 0.0)
}

/// What an effect's knob says, by its kind and which of the two it is.
fn says(kind: usize, which: usize) -> Option<fn(f32) -> String> {
    fn semitones(v: f32) -> String {
        format!("{:+.0} st", fx::comb_semitones(v))
    }
    fn times(v: f32) -> String {
        format!("x {:.0}", fx::ring_times(v))
    }
    fn bars(v: f32) -> String {
        match fx::phaser_beats(v) {
            b if b >= 4.0 => format!("{:.0} BAR", b / 4.0),
            b => format!("1/{:.0}", 4.0 / b),
        }
    }
    fn shift(v: f32) -> String {
        format!("{:.1} Hz", fx::shift_hz(v))
    }
    fn from(v: f32) -> String {
        format!("{:.0} Hz", fx::wide_hz(v))
    }
    fn sixteenths(v: f32) -> String {
        format!("{:.0}/16", fx::echo_steps(v))
    }
    match (kind, which) {
        (fx::COMB, 0) => Some(semitones),
        (fx::RING, 0) => Some(times),
        (fx::PHASER, 0) => Some(bars),
        (fx::SHIFT, 0) => Some(shift),
        (fx::WIDENER, 0) => Some(from),
        (fx::ECHO, 0) => Some(sixteenths),
        _ => None,
    }
}

/// Place `k`: what stands in it, and that effect's four knobs.
fn place(k: usize, list: Draw) -> Part {
    let at = s::FX0 + k * s::PLACE_PARAMS;
    let of = (1..fx::KINDS.len()).map(move |kind| {
        let [one, two] = fx::KNOBS[kind];
        let id = 500 + (100 * k + 10 * kind) as u32;
        let named = [one, two, "ACCENT", "MIX"];
        hstack((0..4).map(move |n| {
            let part = dial(id + n as u32, named[n], at + 1 + n);
            match says(kind, n) {
                Some(f) => part.value_fn(f),
                None => part,
            }
        }))
        .show(Show::Item(at, kind))
    });
    hstack([
        field(60 + k as u32, list, 4.1),
        layer(of).w(Size::Flex(1.0)),
    ])
    .h(Size::U(KNOBS_H))
}

pub(in crate::panels) fn panel() -> Panel {
    let seq = vstack([
        display(10)
            .draw(steps::edit)
            .h(Size::Flex(1.0))
            .margins(0.0, 0.0, GAP, 0.0),
        keys(11, rows_and_die),
        display(12).draw(settings).h(Size::U(1.3)),
    ]);
    let dice = vstack([
        display(20)
            .draw(steps::small)
            .h(Size::Flex(1.0))
            .margins(0.0, 0.0, GAP, 0.0),
        knobs([
            field(21, engine, 2.9),
            dial(101, "WILD", s::WILD),
            dial(102, "DENSITY", s::DENSITY),
            dial(103, "RANGE", s::RANGE),
            dial(104, "ACCENT", s::ACCENTS),
            dial(105, "SLIDE", s::SLIDES),
            dial(106, "VARY", s::VARY),
        ]),
        keys(22, change),
        keys(23, dice_keys),
        display(24).draw(chain).h(Size::U(KEYS_H)),
    ]);
    let flip = vstack([
        display(30)
            .draw(steps::flipped)
            .h(Size::Flex(1.0))
            .margins(0.0, 0.0, GAP, 0.0),
        knobs([
            field(31, groove, 4.0),
            dial(201, "MORPH", s::MORPH),
            dial(202, "DEPTH", s::DEPTH),
            field(32, play, 4.0),
            dial(203, "STEPS", s::LENGTH),
            dial(204, "REPEAT", s::REPEAT),
        ]),
        knobs([
            dial(205, "RHYTHM", s::TURN_RHYTHM),
            dial(206, "NOTE", s::TURN_NOTE),
            dial(207, "ACCENT", s::TURN_ACCENT),
            dial(208, "MIRROR", s::MIRROR),
            dial(209, "SPREAD", s::SPREAD),
            dial(210, "THIN", s::THIN),
        ]),
        display(33).draw(flip_keys).h(Size::U(KEYS_H)),
    ]);
    let sound = vstack([
        display(40)
            .draw(filter)
            .h(Size::Flex(1.0))
            .margins(0.0, 0.0, GAP, 0.0),
        knobs([
            dial(301, "CUTOFF", s::CUTOFF).value_fn(|v| format!("{:.0} Hz", voice::cutoff_hz(v))),
            dial(302, "RESO", s::RESO),
            dial(303, "ENV", s::ENV),
            dial(304, "ATTACK", s::ATTACK),
            dial(305, "DECAY", s::DECAY),
            dial(313, "GATE", s::GATE),
            dial(306, "ACCENT", s::ACCENT),
            dial(307, "BITE", s::BITE),
        ]),
        knobs([
            field(41, wave, 2.9),
            dial(308, "SHAPE", s::SHAPE),
            dial(309, "SUB", s::SUB),
            dial(310, "THICK", s::THICK),
            dial(311, "GLIDE", s::GLIDE),
            field(42, drive, 2.9),
            dial(312, "DRIVE", s::DRIVE),
        ]),
    ]);
    let effects = vstack([
        spacer(50).h(Size::Flex(1.0)),
        place(0, effect::<0>),
        spacer(51).h(Size::Flex(1.0)),
        place(1, effect::<1>),
        spacer(52).h(Size::Flex(1.0)),
        place(2, effect::<2>),
        spacer(53).h(Size::Flex(1.0)),
    ]);
    let pages = [seq, dice, flip, sound, effects];
    Panel::new(
        vstack([
            display(1)
                .draw(top)
                .h(Size::U(KEYS_H))
                .margins(0.0, 0.0, 0.15, 0.0),
            layer((0..).zip(pages).map(|(k, page)| page.show(Show::Tab(k)))).h(Size::Flex(1.0)),
        ])
        .margins(0.08, 0.12, -0.32, 0.12),
    )
}

/// A seed that differs on every press.
fn seed(ui: &Ui) -> u64 {
    (ui.input(|i| i.time) * 1000.0) as u64 ^ ui.ctx().cumulative_frame_nr().rotate_left(32)
}

/// Writes `pattern` into slot `slot`; the params it changed.
fn write(params: &mut [f32], slot: usize, pattern: &line::Pattern) -> Vec<usize> {
    let mut changed = Vec::new();
    for (i, step) in pattern.iter().enumerate() {
        let at = s::PATTERN0 + slot * line::STEPS + i;
        let value = line::encode(*step);
        if (params[at] - value).abs() > 1e-6 {
            params[at] = value;
            changed.push(at);
        }
    }
    changed
}

/// The step the audio is at, while pattern `slot` is the one that sounds.
fn playing(ui: &Ui, module: &ModuleInstance, slot: usize, view: usize) -> Option<usize> {
    let slab = super::live_analysis_fast(ui, module.instance_id)?;
    let here = slab.get(s::VIEW_SLOT).is_some_and(|&v| v as usize == slot);
    let at = slab.get(view).copied().filter(|&v| here && v >= 0.0)?;
    Some((at as usize).min(line::STEPS - 1))
}

/// A black window's inside.
fn hole(cx: &UiCtx, rect: Rect) -> Rect {
    gear::sunk_hole(cx, rect)
}

fn window(painter: &Painter, cx: &UiCtx, rect: Rect) -> Rect {
    let (hole, round) = (hole(cx, rect), cx.m.u(0.22));
    painter.rect_filled(hole, round, gear::shade(cx, -0.44));
    gear::sunk_rim(painter, cx, rect, round);
    hole
}

fn row_now(st: &PanelState) -> usize {
    st.flags.get(ROW).copied().unwrap_or(line::NOTE)
}

/// The pages, and the patterns A to D.
fn top(
    ui: &mut Ui,
    cx: &UiCtx,
    id: Id,
    rect: Rect,
    module: &mut ModuleInstance,
    st: &mut PanelState,
    ink: Color32,
) -> Vec<usize> {
    let on = |k: usize, now: usize| (k == now).then_some(ink);
    let (left, right) = rect.split_left_right_at_fraction(0.68);
    let names = [
        ("SEQ", 0.9),
        ("DICE", 1.0),
        ("FLIP", 0.95),
        ("SOUND", 1.25),
        ("FX", 0.75),
    ];
    let pages: Vec<Key> = (names.iter().enumerate())
        .map(|(k, &(name, weight))| Key {
            weight,
            ..Key::new(name, on(k, st.tab))
        })
        .collect();
    let left = left.with_max_x(left.right() - cx.m.u(0.06));
    if let Some(k) = gear::rail(ui, cx, id.with("pages"), left, &pages).tapped {
        st.tab = k;
        crate::haptics::fine(ui.ctx());
    }
    let slot = module.params.get(s::SLOT).map_or(0, |&v| s::slot_of(v));
    let slots: Vec<Key> = (["A", "B", "C", "D"].iter().enumerate())
        .map(|(k, name)| Key::new(name, on(k, slot)))
        .collect();
    let (right, slots_id) = (
        right.with_min_x(right.left() + cx.m.u(0.06)),
        id.with("slots"),
    );
    let tapped = gear::rail(ui, cx, slots_id, right, &slots).tapped;
    crate::ui::widgets::add_field(ui, id, slots_id, right, s::SLOT);
    let Some(k) = tapped.filter(|&k| k != slot && module.params.len() > s::SLOT) else {
        return Vec::new();
    };
    crate::haptics::fine(ui.ctx());
    module.params[s::SLOT] = s::value(k, s::SLOTS);
    vec![s::SLOT]
}

/// What was written before the last throws, the newest last: BACK takes them one by one.
type Before = Vec<(usize, line::Pattern)>;

fn before_id(module: &ModuleInstance) -> Id {
    Id::new(("sting before the dice", module.instance_id))
}

/// Puts a pattern `made` of the one shown in its place.
fn throw(
    ui: &Ui,
    module: &mut ModuleInstance,
    make: impl Fn(&line::Pattern, u64, line::Dice) -> line::Pattern,
) -> Vec<usize> {
    let slot = s::slot_of(module.params[s::SLOT]);
    let old = s::read_pattern(&module.params, slot);
    let (seed, dice) = (seed(ui), s::dice_of(&module.params));
    // A throw that changes nothing is none.
    let new = (0..8)
        .map(|k| make(&old, seed.wrapping_add(k * 7919), dice))
        .find(|new| *new != old);
    let Some(new) = new else { return Vec::new() };
    ui.data_mut(|d| {
        let all = d.get_temp_mut_or_default::<Before>(before_id(module));
        all.push((slot, old));
        if all.len() > 32 {
            all.remove(0);
        }
    });
    crate::haptics::strong(ui.ctx());
    write(&mut module.params, slot, &new)
}

/// Which row a finger edits, and the die that throws it alone.
fn rows_and_die(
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
    let row = row_now(st);
    let split = rect.right() - cx.m.u(2.05);
    let weights = [1.2, 0.9, 1.1, 0.9, 0.85];
    let keys: Vec<Key> = (line::ROWS.iter().zip(weights).enumerate())
        .map(|(k, (name, weight))| Key {
            weight,
            ..Key::new(name, (k == row).then_some(ink))
        })
        .collect();
    if let Some(k) = gear::rail(ui, cx, id.with("rows"), rect.with_max_x(split), &keys).tapped {
        st.flags.insert(ROW, k);
        crate::haptics::fine(ui.ctx());
    }
    let at = rect.with_min_x(split + cx.m.u(0.12));
    let tapped = gear::rail(ui, cx, id.with("die"), at, &[Key::new("", None)]).tapped;
    let face = gear::key_ink(cx, None, 0.8);
    super::wavetable_osc::die(ui.painter(), cx, at.center(), face, ink);
    match tapped {
        Some(_) => throw(ui, module, |old, seed, dice| {
            line::throw(old, std::array::from_fn(|k| k == row), seed, dice)
        }),
        None => Vec::new(),
    }
}

/// The line's settings: a tap opens the list of each.
fn settings(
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
    const OCTAVES: [&str; 5] = ["-2", "-1", "0", "+1", "+2"];
    const COUNTS: [&str; 16] = [
        "1", "2", "3", "4", "5", "6", "7", "8", "9", "10", "11", "12", "13", "14", "15", "16",
    ];
    let of: [(&str, usize, &[&str], f32); 6] = [
        ("SCALE", s::SCALE, &s::SCALES, 4.3),
        ("KEY", s::ROOT, &s::ROOTS, 1.9),
        ("OCT", s::OCTAVE, &OCTAVES, 1.9),
        ("RATE", s::RATE, &s::RATE_NAMES, 2.7),
        ("STEPS", s::LENGTH, &COUNTS, 2.3),
        ("GROOVE", s::GROOVE, &line::GROOVES, 3.9),
    ];
    let mut changed = Vec::new();
    let (m, gap) = (cx.m, cx.m.u(GAP));
    let unit = (rect.width() - 5.0 * gap) / of.iter().map(|o| o.3).sum::<f32>();
    let mut x = rect.left();
    for (cap, param, items, share) in of {
        let r = Rect::from_x_y_ranges(x..=x + unit * share, rect.y_range());
        x = r.right() + gap;
        let now = s::item(module.params[param], items.len());
        let own = id.with(cap);
        let (picked, down) = pick::choose(ui, cx, (own, r), cap, items, now, ink);
        crate::ui::widgets::add_field(ui, id, own, r, param);
        if let Some(k) = picked {
            module.params[param] = s::value(k, items.len());
            changed.push(param);
        }
        let painter = ui.painter();
        gear::glass(painter, cx, r, 3.0 * m.t());
        if down {
            painter.rect_filled(r, 3.0 * m.t(), Color32::from_white_alpha(12));
        }
        let inner = r.shrink2(vec2(m.u(0.2), 0.0));
        let name = gear::width(painter, cx, cap, 8.0);
        let left = Align2::LEFT_CENTER;
        gear::label(painter, cx, inner, left, cap, 8, gear::ink(cx, 0.55));
        let room = inner.with_min_x(inner.left() + name + m.u(0.12));
        let text = items[picked.unwrap_or(now)];
        let right = Align2::RIGHT_CENTER;
        gear::label(painter, cx, room, right, text, 11, gear::ink(cx, 1.0));
    }
    changed
}

/// A list's field for a menu param.
fn listed(
    ui: &mut Ui,
    cx: &UiCtx,
    (id, rect): (Id, Rect),
    module: &mut ModuleInstance,
    (cap, param, items): (&str, usize, &[&str]),
    ink: Color32,
) -> Vec<usize> {
    if module.params.len() < s::PARAMS {
        return Vec::new();
    }
    let now = s::item(module.params[param], items.len());
    let picked = pick::pick(ui, cx, (id, rect), cap, items, now, ink);
    crate::ui::widgets::add_field(ui, id, id, rect, param);
    let Some(k) = picked else { return Vec::new() };
    module.params[param] = s::value(k, items.len());
    vec![param]
}

macro_rules! lists {
    ($($name:ident: $cap:literal, $param:expr, $items:expr;)*) => {$(
        fn $name(
            ui: &mut Ui,
            cx: &UiCtx,
            id: Id,
            rect: Rect,
            module: &mut ModuleInstance,
            _: &mut PanelState,
            ink: Color32,
        ) -> Vec<usize> {
            listed(ui, cx, (id, rect), module, ($cap, $param, $items), ink)
        }
    )*};
}
lists! {
    engine: "ENGINE", s::ENGINE, &line::ENGINES;
    groove: "GROOVE", s::GROOVE, &line::GROOVES;
    play: "PLAY", s::PLAY, &line::PLAYS;
    wave: "WAVE", s::WAVE, &voice::WAVES;
    drive: "DRIVE", s::DRIVE_KIND, &voice::DRIVES;
}

/// What stands in place `K`. A new one starts as it is meant to be heard.
fn effect<const K: usize>(
    ui: &mut Ui,
    cx: &UiCtx,
    id: Id,
    rect: Rect,
    module: &mut ModuleInstance,
    _: &mut PanelState,
    ink: Color32,
) -> Vec<usize> {
    let at = s::FX0 + K * s::PLACE_PARAMS;
    let cap = ["FX 1", "FX 2", "FX 3"][K];
    let mut changed = listed(ui, cx, (id, rect), module, (cap, at, &fx::KINDS), ink);
    if !changed.is_empty() {
        let kind = s::place_of(&module.params, K).kind;
        for (n, v) in fx::RESTS[kind].into_iter().enumerate() {
            module.params[at + 1 + n] = v;
            changed.push(at + 1 + n);
        }
    }
    changed
}

/// CHANGE: what the dice may throw is lit.
fn change(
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
    let split = rect.left() + cx.m.u(2.45);
    let word = gear::engraved(cx, 0.8);
    let name = rect.with_max_x(split);
    let centre = Align2::CENTER_CENTER;
    gear::label(ui.painter(), cx, name, centre, "CHANGE", 9, word);
    let on = s::changes_of(&module.params);
    let keys: Vec<Key> = (line::ROWS.iter().zip(on))
        .map(|(name, on)| Key::new(name, on.then_some(ink)))
        .collect();
    let Some(k) = gear::rail(ui, cx, id, rect.with_min_x(split), &keys).tapped else {
        return Vec::new();
    };
    crate::haptics::toggle(ui.ctx(), !on[k]);
    module.params[s::CHANGE0 + k] = f32::from(u8::from(!on[k]));
    vec![s::CHANGE0 + k]
}

fn dice_keys(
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
    // A fill that sounds lights its key, whoever started it.
    let filling = super::live_analysis_fast(ui, module.instance_id)
        .is_some_and(|slab| slab.get(s::VIEW_FILL).is_some_and(|&f| f > 0.5));
    let keys = [
        Key::new("DICE", None),
        Key::new("VARIATION", None),
        Key::new("FILL", filling.then_some(ink)),
        Key::new("BACK", None),
    ];
    let touch = gear::rail(ui, cx, id, rect, &keys);
    let rows = s::changes_of(&module.params);
    let mut changed = match touch.tapped {
        Some(0) => throw(ui, module, |old, seed, dice| {
            line::throw(old, rows, seed, dice)
        }),
        Some(1) => throw(ui, module, |old, seed, dice| {
            line::vary(old, rows, seed, dice)
        }),
        Some(3) => back(ui, module),
        _ => Vec::new(),
    };
    // FILL plays while it is held. One that automation switched on is left alone.
    let by_hand = id.with("fill held by hand");
    let was = ui.data(|d| d.get_temp::<bool>(by_hand)).unwrap_or(false);
    let down = touch.held == Some(2);
    if down != was {
        if down {
            crate::haptics::play(ui.ctx(), crate::haptics::Kind::Roll);
        }
        module.params[s::FILL] = f32::from(u8::from(down));
        changed.push(s::FILL);
        ui.data_mut(|d| d.insert_temp(by_hand, down));
    }
    changed
}

/// The pattern as it was before the last throw, shown again in its place.
fn back(ui: &Ui, module: &mut ModuleInstance) -> Vec<usize> {
    let last = ui.data_mut(|d| d.get_temp_mut_or_default::<Before>(before_id(module)).pop());
    let Some((slot, pattern)) = last else {
        crate::haptics::play(ui.ctx(), crate::haptics::Kind::Reject);
        return Vec::new();
    };
    crate::haptics::fine(ui.ctx());
    let mut changed = write(&mut module.params, slot, &pattern);
    if s::slot_of(module.params[s::SLOT]) != slot {
        module.params[s::SLOT] = s::value(slot, s::SLOTS);
        changed.push(s::SLOT);
    }
    changed
}

/// The chain: its key switches it on, a tap on a place says what plays there, + goes on.
fn chain(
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
    const PLAYS: [&str; 6] = ["A", "B", "C", "D", "FILL", "REMOVE"];
    let m = cx.m;
    let mut changed = Vec::new();
    let on = module.params[s::CHAIN_ON] >= 0.5;
    let split = rect.left() + m.u(2.45);
    let key = [Key::new("CHAIN", on.then_some(ink))];
    let at = rect.with_max_x(split - m.u(0.12));
    if gear::rail(ui, cx, id, at, &key).tapped.is_some() {
        crate::haptics::toggle(ui.ctx(), !on);
        module.params[s::CHAIN_ON] = f32::from(u8::from(!on));
        changed.push(s::CHAIN_ON);
    }
    crate::ui::widgets::add_field(ui, id, id, at, s::CHAIN_ON);
    let rest = rect.with_min_x(split);
    gear::trough(ui.painter(), cx, rest);
    let inner = rest.shrink(m.u(0.12));
    let mut all: Vec<u8> = (0..s::chain_len(&module.params))
        .map(|k| s::chain_entry(&module.params, k))
        .collect();
    let was = all.clone();
    let sounding = super::live_analysis_fast(ui, module.instance_id)
        .and_then(|slab| slab.get(s::VIEW_CHAIN).copied())
        .filter(|&v| v >= 0.0)
        .map(|v| v as usize);
    let w = inner.width() / s::CHAIN as f32;
    for k in 0..=was.len().min(s::CHAIN - 1) {
        let left = inner.left() + w * k as f32;
        let cell = Rect::from_x_y_ranges(left..=left + w, inner.y_range());
        let cell = cell.shrink2(vec2(m.u(0.05), 0.0));
        let own = id.with(k);
        let Some(&entry) = was.get(k) else {
            // + plays once more what was last, or what is shown.
            if ui.interact(cell, own, Sense::click()).clicked() {
                let shown = s::slot_of(module.params[s::SLOT]) as u8 + 1;
                all.push(was.last().copied().filter(|&e| e < 5).unwrap_or(shown));
                crate::haptics::fine(ui.ctx());
                if was.is_empty() && !on {
                    module.params[s::CHAIN_ON] = 1.0;
                    changed.push(s::CHAIN_ON);
                }
            }
            let plus = gear::ink(cx, 0.6);
            gear::label(ui.painter(), cx, cell, Align2::CENTER_CENTER, "+", 12, plus);
            continue;
        };
        let now = usize::from(entry) - 1;
        let (picked, _) = pick::choose(ui, cx, (own, cell), "CHAIN", &PLAYS, now, ink);
        match picked {
            Some(5) => {
                all.remove(k);
            }
            Some(n) => all[k] = n as u8 + 1,
            None => {}
        }
        let bright = match (on, sounding == Some(k)) {
            (true, true) => 0.95,
            (true, _) => 0.5,
            _ => 0.28,
        };
        let fill = gear::mix(gear::shade(cx, -0.44), ink, bright);
        gear::hit(ui.painter(), cx, cell, m.u(0.14), fill);
        let word = gear::ink(cx, if on { 1.0 } else { 0.6 });
        let centre = Align2::CENTER_CENTER;
        gear::label(ui.painter(), cx, cell, centre, PLAYS[now], 10, word);
    }
    if all != was {
        for k in 0..s::CHAIN {
            let v = s::value(usize::from(all.get(k).copied().unwrap_or(0)), 6);
            if module.params[s::CHAIN0 + k] != v {
                module.params[s::CHAIN0 + k] = v;
                changed.push(s::CHAIN0 + k);
            }
        }
    }
    changed
}

/// FLIP turns only its own knobs; ORIGINAL puts them at rest; KEEP writes what is heard.
fn flip_keys(
    ui: &mut Ui,
    cx: &UiCtx,
    id: Id,
    rect: Rect,
    module: &mut ModuleInstance,
    _: &mut PanelState,
    _: Color32,
) -> Vec<usize> {
    if module.params.len() < s::PARAMS {
        return Vec::new();
    }
    let keys = ["FLIP", "ORIGINAL", "KEEP"].map(|name| Key::new(name, None));
    let tapped = gear::rail(ui, cx, id, rect, &keys).tapped;
    match tapped {
        Some(1) => crate::haptics::fine(ui.ctx()),
        Some(_) => crate::haptics::strong(ui.ctx()),
        None => {}
    }
    match tapped {
        Some(0) => turn(&mut module.params, s::toss(seed(ui))),
        Some(1) => turn(&mut module.params, [0.0; 8]),
        Some(2) => keep(&mut module.params),
        _ => Vec::new(),
    }
}

/// Turns FLIP's own knobs.
fn turn(params: &mut [f32], to: [f32; 8]) -> Vec<usize> {
    let mut changed = Vec::new();
    for (at, v) in s::FLIPS.into_iter().zip(to) {
        if params[at] != v {
            params[at] = v;
            changed.push(at);
        }
    }
    changed
}

/// Writes the line as it is heard into the next pattern nobody has touched, and shows that; into its own place when there is
/// none. FLIP's knobs go to rest, so that it sounds the same.
fn keep(params: &mut [f32]) -> Vec<usize> {
    let from = s::slot_of(params[s::SLOT]);
    let heard = line::line(&s::read_pattern(params, from), &s::flip_of(params));
    let free = |k: usize| {
        let p = s::read_pattern(params, k);
        p == s::read_pattern(&s::DEFAULTS, k) || p.iter().all(|s| !s.on)
    };
    let to = (1..s::SLOTS)
        .map(|k| (from + k) % s::SLOTS)
        .find(|&k| free(k))
        .unwrap_or(from);
    let mut changed = write(params, to, &heard);
    changed.extend(turn(params, [0.0; 8]));
    if to != from {
        params[s::SLOT] = s::value(to, s::SLOTS);
        changed.push(s::SLOT);
    }
    changed
}

/// The filter: the finger takes hold of it anywhere, sideways the cutoff, up and down the resonance. Behind it how far the
/// envelope opens it, and how far with an accent.
fn filter(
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
    const POINTS: usize = 161;
    /// How many octaves from 20 Hz the window is wide, and what it holds in dB.
    const OCTAVES: f32 = 10.0;
    const TOP: f32 = 30.0;
    const LOW: f32 = -36.0;
    /// How much of the curve's picture goes on under the window, so that it runs out of it and not along its floor.
    const UNDER: f32 = 0.1;
    let m = cx.m;
    let mut changed = Vec::new();
    ui.interact(rect, id, Sense::click_and_drag());
    for touch in touches(ui, id) {
        match touch {
            Touch::Press(_) => {
                crate::haptics::play(ui.ctx(), crate::haptics::Kind::DragStart);
            }
            Touch::Drag(_, by) => {
                let p = &mut module.params;
                let octaves = by.x / rect.width() * OCTAVES;
                let hz = voice::cutoff_hz(p[s::CUTOFF]).max(30.5) * octaves.exp2();
                p[s::CUTOFF] = voice::cutoff_of(hz);
                p[s::RESO] = (p[s::RESO] - by.y / rect.height()).clamp(0.0, 1.0);
                changed.extend([s::CUTOFF, s::RESO]);
            }
            Touch::Release { double: true, .. } => {
                for at in [s::CUTOFF, s::RESO] {
                    module.params[at] = s::DEFAULTS[at];
                    changed.push(at);
                }
            }
            Touch::Release { .. } => {}
        }
    }
    let live = super::wavetable_osc::live_params(ui, module, st);
    let sound = s::sound_of(&live);
    let hole = window(ui.painter(), cx, rect);
    let painter = ui.painter().with_clip_rect(hole);
    // How far along the window a pitch stands.
    let along = |hz: f32| ((hz / 20.0).log2() / OCTAVES).clamp(0.0, 1.0);
    let nearest = |hz: f32| ((POINTS - 1) as f32 * along(hz)).round() as usize;
    let response = |hz: f32| -> Vec<f32> {
        let hz = hz.min(18_000.0);
        let set = voice::filter_picture(sound.filter, sound.reso, hz);
        let high = |hz: f32| ((set.db(hz) - LOW) / (TOP - LOW)).clamp(-UNDER, 0.97);
        let mut points: Vec<f32> = (0..POINTS)
            .map(|i| high(20.0 * (OCTAVES * i as f32 / (POINTS - 1) as f32).exp2()))
            .collect();
        // The peak is narrower than the way from point to point: without its own height it would jump as it passes them.
        points[nearest(hz)] = high(hz);
        points
    };
    let glass = gear::shade(cx, -0.44);
    let draw = |values: &[f32], bright: f32| {
        let at = |(i, v): (usize, &f32)| {
            let x = hole.left() + hole.width() * i as f32 / (POINTS - 1) as f32;
            pos2(x, hole.bottom() - v * hole.height())
        };
        let points = values.iter().enumerate().map(at).collect();
        let line = Stroke::new(1.2 * m.t(), gear::mix(glass, ink, bright));
        painter.add(eframe::egui::Shape::line(points, line));
    };
    let rest = voice::cutoff_hz(sound.cutoff);
    let open = rest * voice::env_octaves(sound.env).exp2();
    let hot = open * voice::accent_octaves(sound.accent, sound.reso).exp2();
    draw(&response(hot), 0.3);
    draw(&response(open), 0.48);
    let now = response(rest);
    let deep = hole.with_max_y(hole.bottom() + UNDER * hole.height());
    let sunk: Vec<f32> = now.iter().map(|v| (v + UNDER) / (1.0 + UNDER)).collect();
    gear::curve(&painter, cx, deep, &sunk, 0.0, ink, false);
    // Where it stands while a note sounds.
    let slab = super::live_analysis_fast(ui, module.instance_id);
    if let Some(slab) = slab.filter(|v| v.get(s::VIEW_STEP).is_some_and(|&n| n >= 0.0))
        && let Some(&hz) = slab.get(s::VIEW_HZ).filter(|hz| **hz > 20.0)
    {
        draw(&response(hz), 0.85);
    }
    // The grip stands on the curve where the cutoff is.
    let t = along(rest);
    let v = now[nearest(rest)];
    let at = pos2(
        hole.left() + t * hole.width(),
        hole.bottom() - v * hole.height(),
    );
    painter.circle_filled(at, m.u(0.32), Color32::WHITE);
    painter.circle_filled(at, m.u(0.19), ink);

    let name = voice::FILTERS[sound.filter];
    let row = hole.with_max_y(hole.top() + m.u(1.0));
    let tag = row.with_max_x(row.left() + m.u(3.6));
    let (items, own) = (&voice::FILTERS, id.with("type"));
    let (picked, _) = pick::choose(ui, cx, (own, tag), "FILTER", items, sound.filter, ink);
    crate::ui::widgets::add_field(ui, id, own, tag, s::FILTER);
    if let Some(k) = picked {
        module.params[s::FILTER] = s::value(k, items.len());
        changed.push(s::FILTER);
    }
    gear::list_sign(
        &painter,
        cx,
        pos2(tag.left() + m.u(0.5), tag.center().y),
        ink,
    );
    let word = tag.with_min_x(tag.left() + m.u(0.95));
    gear::label(
        &painter,
        cx,
        word,
        Align2::LEFT_CENTER,
        name,
        10,
        gear::ink(cx, 1.0),
    );
    changed
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every control of the card has its own `#n`: two controls with one number work as one.
    #[test]
    fn every_control_has_its_own_number() {
        let panel = panel();
        let mut ids: Vec<u32> = panel.root.leaves().iter().map(|l| l.id).collect();
        ids.sort_unstable();
        let twice: Vec<u32> = ids
            .windows(2)
            .filter(|w| w[0] == w[1])
            .map(|w| w[0])
            .collect();
        assert!(twice.is_empty(), "used twice: {twice:?}");
    }

    /// What KEEP writes is what was heard, in the next pattern nobody has touched; and with none left, in its own.
    #[test]
    fn keep_finds_a_free_pattern_and_writes_what_is_heard() {
        let mut p = s::DEFAULTS.to_vec();
        p[s::PATTERN0 + 5] = 0.0;
        p[s::MIRROR] = 1.0;
        let heard = line::line(&s::read_pattern(&p, 0), &s::flip_of(&p));
        let changed = keep(&mut p);
        assert!(!changed.is_empty());
        assert_eq!((s::slot_of(p[s::SLOT]), p[s::MIRROR]), (1, 0.0));
        assert_eq!(s::read_pattern(&p, 1), heard);
        for k in 0..3 {
            p[s::TURN_NOTE] = s::value(k + 1, line::STEPS);
            keep(&mut p);
        }
        assert_eq!(s::slot_of(p[s::SLOT]), 3);
    }
}
