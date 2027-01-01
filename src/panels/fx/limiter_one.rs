//! Limiter One (`honeydew_audio::limiter_one`): one page (the owner's choice from a picture, 1.1.). The window tells two
//! things, each from its own side: how loud it is comes up from below, with the band it is to be in, and what is taken off
//! hangs down from above. Under it what it is for, four knobs, what it does now in three numbers, `AUTO` and `BEFORE`. The
//! presets are in the card's head, as everywhere.

use eframe::egui::{Align2, Color32, Id, Rect, Ui, pos2, vec2};
use honeydew_audio::limiter_one::{self as l, view};

use super::display as shown;
use super::live_analysis_fast;
use crate::metrics::FontSize;
use crate::panels::build::*;
use crate::panels::{Ink, PanelState};
use crate::song::ModuleInstance;
use crate::theme::Tint;
use crate::ui::UiCtx;
use crate::ui::widgets::gear::{self, Key};

/// The window from its foot to its head, LUFS; as many dB taken off would fill it.
const FOOT: f32 = -26.0;
const HEAD: f32 = 0.0;
/// How far a level may be off and still be right, LUFS.
const ABOUT: f32 = 1.25;

pub(in crate::panels) fn panel() -> Panel {
    let row = |id, draw: Draw, h: Size| display(id).draw(draw).h(h).margins(0.0, 0.0, 0.1, 0.0);
    let knobs = [
        ("LOUD", l::LOUD),
        ("BODY", l::BODY),
        ("BITE", l::BITE),
        ("CEILING", l::CEILING),
    ];
    let knobs = hstack(knobs.iter().enumerate().map(|(k, &(label, p))| {
        knob(10 + k as u32, label)
            .label_ink(Ink::TextMuted)
            .font(FontSize::Pt8)
            .ink(Ink::Channel)
            .value_text()
            .margins(0.05, 0.05, 0.0, 0.05)
            .w(Size::Flex(1.0))
            .p(p)
    }));
    Panel::new(vstack([vstack([
        row(1, window, Size::Flex(1.0)),
        row(2, targets, Size::U(1.35)),
        knobs.h(Size::U(3.0)).margins(0.0, 0.0, 0.1, 0.0),
        row(3, says, Size::U(1.5)),
        display(4).draw(foot).h(Size::U(1.45)),
    ])
    .margins(0.08, 0.12, -0.32, 0.12)]))
}

fn target(module: &ModuleInstance) -> usize {
    l::target(module.params[l::TARGET])
}

fn auto(module: &ModuleInstance) -> bool {
    module.params[l::AUTO] >= 0.5
}

/// Writes `v` to param `p`, which is reported where that changed it.
fn write(module: &mut ModuleInstance, p: usize, v: f32, changed: &mut Vec<usize>) {
    if module.params[p] != v {
        module.params[p] = v;
        changed.push(p);
    }
}

/// How loud it was over the last ten seconds, and what was taken off. It also carries what AUTO found over to LOUD, where
/// one sees it and the song keeps it; a hand on LOUD takes it from AUTO.
fn window(
    ui: &mut Ui,
    cx: &UiCtx,
    _: Id,
    r: Rect,
    module: &mut ModuleInstance,
    state: &mut PanelState,
    ink: Color32,
) -> Vec<usize> {
    let mut changed = Vec::new();
    if module.params.len() < l::PARAMS {
        return changed;
    }
    let slab = live_analysis_fast(ui, module.instance_id).filter(|_| module.params[0] >= 0.5);
    let seen = slab.as_deref().and_then(view::seen);
    if auto(module) && target(module) != l::SAFE {
        if state.held_shown == Some(l::LOUD) {
            write(module, l::AUTO, 0.0, &mut changed);
        } else if let Some((drive, heard)) = seen.as_ref().and_then(|s| s.found) {
            // Nobody's edit: the audio has it already, and there is no step to take back.
            if (l::loud_db(module.params[l::LOUD]) - drive).abs() > 0.05 {
                module.params[l::LOUD] = l::loud_value(drive);
            }
            module.params[l::HEARD] = l::heard_value(heard);
        }
    }

    let m = cx.m;
    let (glass, groove) = shown::display(ui, cx, r);
    let p = ui.painter();
    let f = glass.shrink2(vec2(m.u(0.12), m.u(0.1)));
    let px = m.t() * 0.5;
    let (good, bad) = (gear::hue(Tint::Green), gear::hue(Tint::Coral));
    let y = |lufs: f32| f.bottom() - ((lufs - FOOT) / (HEAD - FOOT)).clamp(0.0, 1.0) * f.height();
    let bar = |x: f32, w: f32, a: f32, b: f32, c: Color32| {
        p.rect_filled(Rect::from_min_max(pos2(x, a), pos2(x + w, b)), 0.0, c);
    };
    let level = l::LEVELS[target(module)];
    if let Some(level) = level {
        let (top, low) = (y(level + ABOUT), y(level - ABOUT));
        bar(f.left(), f.width(), top, low, good.gamma_multiply(0.22));
        for y in [top, low] {
            bar(f.left(), f.width(), y, y + px, good.gamma_multiply(0.7));
        }
    }
    let wide = f.width() / view::COLUMNS as f32;
    let columns: Vec<(f32, f32)> = match &seen {
        Some(seen) => (0..view::COLUMNS).map(|k| seen.column(k)).collect(),
        None => Vec::new(),
    };
    let mut line = Vec::new();
    for (k, &(loud, _)) in columns.iter().enumerate() {
        let x = f.left() + k as f32 * wide;
        if loud > FOOT {
            bar(x, wide, y(loud), f.bottom(), ink.gamma_multiply(0.34));
            line.push(pos2(x + 0.5 * wide, y(loud)));
        } else if line.len() > 1 {
            p.add(gear::wire(std::mem::take(&mut line), 1.0 * m.t(), ink));
        } else {
            line.clear();
        }
    }
    if line.len() > 1 {
        p.add(gear::wire(line, 1.0 * m.t(), ink));
    }
    for (k, &(_, held)) in columns.iter().enumerate() {
        let x = f.left() + k as f32 * wide;
        let low = f.top() + (held / (HEAD - FOOT)).min(1.0) * f.height();
        if held > 0.05 {
            bar(x, wide, f.top(), low, bad.gamma_multiply(0.8));
        }
    }
    let words = |x: f32, at: f32, t: &str, c: Color32| {
        let w = gear::width(p, cx, t, 7.0) + m.u(0.4);
        let rect = Rect::from_min_size(pos2(x, at - m.u(0.25)), vec2(w, m.u(0.5)));
        let rect = match x > f.center().x {
            true => rect.translate(vec2(-w, 0.0)),
            false => rect,
        };
        p.rect_filled(rect, m.u(0.1), Color32::from_black_alpha(190));
        gear::label(p, cx, rect, Align2::CENTER_CENTER, t, 7, c);
    };
    if let Some(level) = level {
        let text = format!("{} LEVEL", l::TARGETS[target(module)]);
        let c = gear::mix(good, Color32::WHITE, 0.4);
        words(f.right() - m.u(0.1), y(level), &text, c);
    }
    let c = gear::mix(bad, Color32::WHITE, 0.35);
    words(f.left() + m.u(0.1), f.top() + m.u(0.36), "TAKEN OFF", c);
    for (k, t) in ["-9 s", "-6 s", "-3 s", "NOW"].iter().enumerate() {
        let x = f.left() + m.u(0.7) + k as f32 * (f.width() - m.u(1.4)) / 3.0;
        let at = Rect::from_center_size(pos2(x, groove.center().y), vec2(m.u(1.6), m.u(0.4)));
        gear::label(p, cx, at, Align2::CENTER_CENTER, t, 7, gear::ink(cx, 0.6));
    }
    changed
}

/// What it is for.
fn targets(
    ui: &mut Ui,
    cx: &UiCtx,
    id: Id,
    r: Rect,
    module: &mut ModuleInstance,
    _: &mut PanelState,
    ink: Color32,
) -> Vec<usize> {
    let mut changed = Vec::new();
    let now = target(module);
    let keys: Vec<Key> = (l::TARGETS.iter().enumerate())
        .map(|(k, t)| Key::new(t, (k == now).then_some(ink)))
        .collect();
    if let Some(k) = gear::rail(ui, cx, id, r, &keys).tapped {
        write(module, l::TARGET, l::target_value(k), &mut changed);
    }
    changed
}

/// What it does now: how loud, how much it takes off, and whether what goes out is too much for the speakers.
fn says(
    ui: &mut Ui,
    cx: &UiCtx,
    _: Id,
    r: Rect,
    module: &mut ModuleInstance,
    _: &mut PanelState,
    _: Color32,
) -> Vec<usize> {
    let m = cx.m;
    let slab = live_analysis_fast(ui, module.instance_id).filter(|_| module.params[0] >= 0.5);
    let seen = slab.as_deref().and_then(view::seen);
    let sound = seen.as_ref().filter(|s| s.loud > -60.0);
    let clips = seen.as_ref().map_or(0, |s| s.clips);
    let values = [
        sound.map_or("-".into(), |s| format!("{:.1} LUFS", s.loud)),
        sound.map_or("-".into(), |s| match s.held {
            h if h < 0.05 => "0 dB".into(),
            h => format!("-{h:.1} dB"),
        }),
        match clips {
            0 => "NEVER".to_owned(),
            1 => "ONCE".to_owned(),
            n => format!("{n} TIMES"),
        },
    ];
    let p = ui.painter();
    let w = r.width() / 3.0;
    let names = ["LOUDNESS", "TAKEN OFF", "CLIPPING"];
    for (k, (name, value)) in names.into_iter().zip(values).enumerate() {
        let cell = Rect::from_min_size(pos2(r.left() + k as f32 * w, r.top()), vec2(w, r.height()))
            .shrink2(vec2(m.u(0.06), m.u(0.05)));
        gear::glass(p, cx, cell, m.u(0.2));
        let (up, low) = cell.shrink(m.u(0.08)).split_top_bottom_at_fraction(0.42);
        let center = Align2::CENTER_CENTER;
        gear::label(p, cx, up, center, name, 6, gear::ink(cx, 0.55));
        let c = match k == 2 && clips > 0 {
            true => gear::mix(gear::hue(Tint::Coral), Color32::WHITE, 0.2),
            false => gear::ink(cx, 1.0),
        };
        gear::label(p, cx, low, center, &value, 10, c);
    }
    Vec::new()
}

/// AUTO, and the sound as it came.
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
    let before = state.settings.get(&l::BEFORE).is_some_and(|v| *v > 0.0);
    let lit = |on: bool| on.then_some(ink);
    let all = [
        Key::new("AUTO", lit(auto(module))),
        Key::new("BEFORE", lit(before)),
    ];
    match gear::rail(ui, cx, id, r, &all).tapped {
        Some(0) => {
            let on = if auto(module) { 0.0 } else { 1.0 };
            write(module, l::AUTO, on, &mut changed);
        }
        Some(_) => {
            let on = if before { 0.0 } else { 1.0 };
            state.settings.insert(l::BEFORE, on);
        }
        None => {}
    }
    changed
}
