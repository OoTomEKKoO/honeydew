//! DISTORTION ONE's panel (type 1020), one block high and one page: the window, the two kinds, nine knobs, and how the two
//! stand to each other.
//!
//! The window is a field of bars: the sound in the track's colour, bright on top of it what bending added, quiet what lies
//! outside the edges and stays clean. The edges are two grips in the scale's groove: a finger takes the nearer one, or both
//! at once from the middle between them.

use eframe::egui::{Color32, Id, Rect, Sense, Ui, pos2, vec2};
use honeydew_audio::distortion as d;
use honeydew_audio::filter::view;

use super::display as shown;
use crate::metrics::FontSize;
use crate::panels::build::*;
use crate::panels::{Ink, PanelState};
use crate::song::ModuleInstance;
use crate::ui::widgets::gear::{self, Key};
use crate::ui::widgets::pick;
use crate::ui::widgets::picture::{self, Picture};
use crate::ui::{Touch, UiCtx, touches};

const GAP: f32 = 0.1;
/// The names in the fields and their list: OFF, then the kinds.
const NAMES: [&str; 13] = [
    "OFF",
    "TUBE",
    "TAPE",
    "DIODE",
    "TRANSISTOR",
    "CLIP",
    "FUZZ",
    "FOLD",
    "OCTAVE",
    "BITS",
    "RATE",
    "TEAR",
    "SINE",
];
const KEYS: [&str; 4] = ["A + B", "A INTO B", "LOW A  HIGH B", "MID A  SIDE B"];
/// The window's bars, and its scale in dB.
const BARS: usize = 128;
const TOP: f32 = 20.0;
const BOTTOM: f32 = -42.0;
/// The points of a small picture's wave.
const POINTS: usize = 97;

pub(in crate::panels) fn panel() -> Panel {
    let knobs = [
        ("DRIVE A", d::DRIVE),
        ("DRIVE B", d::DRIVE_B),
        ("SHAPE", d::SHAPE),
        ("SKEW", d::SKEW),
        ("PUNCH", d::PUNCH),
        ("FEEDBACK", d::FEEDBACK),
        ("A - B", d::BLEND),
        ("MIX", d::MIX),
        ("LEVEL", d::LEVEL),
    ];
    let knobs = hstack((100u32..).zip(knobs).map(|(id, (label, p))| {
        knob(id, label)
            .label_ink(Ink::TextMuted)
            .font(FontSize::Pt8)
            .ink(Ink::Channel)
            .value_text()
            .margins(0.05, 0.05, 0.0, 0.05)
            .p(p)
    }));
    let show = |id, draw: Draw, h: Size| display(id).draw(draw).h(h);
    Panel::new(vstack([vstack([
        show(2, window, Size::Flex(1.0)).margins(0.0, 0.0, GAP, 0.0),
        show(1, upper, Size::U(1.5)).margins(0.0, 0.0, GAP, 0.0),
        knobs.h(Size::U(3.45)).margins(0.0, 0.0, GAP, 0.0),
        show(3, lower, Size::U(1.45)),
    ])
    .margins(0.08, 0.12, -0.32, 0.12)]))
}

/// The params as the audio has them.
fn all(p: &[f32]) -> [f32; d::PARAMS] {
    std::array::from_fn(|i| p.get(i).copied().unwrap_or(d::DEFAULTS[i]))
}

/// The kind at place `item` of the list.
fn kind_at(item: usize) -> usize {
    item.checked_sub(1).unwrap_or(d::OFF)
}

/// How the list shows a kind: clearly set.
fn typical(item: usize) -> Picture {
    Picture::Turn(d::turn(kind_at(item), 0.4, 0.5, 0.25, POINTS).into())
}

/// What `kind` makes of a wave as the knobs stand, worked out again only when they move.
fn as_set(ui: &Ui, id: Id, kind: usize, drive: usize, p: &[f32; d::PARAMS]) -> Picture {
    type Kept = ((usize, [f32; 3]), Picture);
    let knobs = (kind, [p[d::SHAPE], p[d::SKEW], p[drive]]);
    if let Some((_, kept)) = ui.data(|d| d.get_temp::<Kept>(id)).filter(|k| k.0 == knobs) {
        return kept;
    }
    let [shape, skew, drive] = knobs.1;
    let new = Picture::Turn(d::turn(kind, shape, skew, drive, POINTS).into());
    ui.data_mut(|d| d.insert_temp(id, (knobs, new.clone())));
    new
}

fn upper(
    ui: &mut Ui,
    cx: &UiCtx,
    id: Id,
    rect: Rect,
    module: &mut ModuleInstance,
    _: &mut PanelState,
    ink: Color32,
) -> Vec<usize> {
    let mut changed = Vec::new();
    let gap = cx.m.u(GAP);
    let wide = 0.5 * (rect.width() - gap);
    let p = all(&module.params);
    let two = [
        ("A", d::TYPE_A, d::ON_A, d::DRIVE),
        ("B", d::TYPE_B, d::ON_B, d::DRIVE_B),
    ];
    for (k, (cap, param, on, drive)) in two.into_iter().enumerate() {
        let left = rect.left() + k as f32 * (wide + gap);
        let at = Rect::from_x_y_ranges(left..=left + wide, rect.y_range());
        let item = match p[on] >= 0.5 {
            true => d::type_of(p[param]) + 1,
            false => 0,
        };
        let now = as_set(ui, id.with(("turn", k)), kind_at(item), drive, &p);
        let pictures = pick::Pictures {
            now: &now,
            of: &typical,
            says: &|_| "",
        };
        let field = (id.with(param), at);
        let picked = pick::pick_pictured(ui, cx, field, cap, &NAMES, item, ink, Some(pictures));
        let Some(item) = picked else { continue };
        // Off, it keeps its kind for when it comes back.
        let mut set = |i: usize, v: f32| {
            if module.params[i] != v {
                module.params[i] = v;
                changed.push(i);
            }
        };
        set(on, f32::from(item > 0));
        if item > 0 {
            set(param, (item - 1) as f32 / (d::TYPES.len() - 1) as f32);
            // Beside each other at A - B all the way to one side, the new one would not be heard.
            let alone = [d::ON_A, d::ON_B].iter().all(|&i| p[i] >= 0.5 || i == on)
                && d::route_of(p[d::ROUTE]) != d::LOW_HIGH;
            let far = if k == 0 {
                p[d::BLEND] > 0.98
            } else {
                p[d::BLEND] < 0.02
            };
            if p[on] < 0.5 && alone && far {
                set(d::BLEND, 0.5);
            }
        }
    }
    changed
}

fn lower(
    ui: &mut Ui,
    cx: &UiCtx,
    id: Id,
    rect: Rect,
    module: &mut ModuleInstance,
    _: &mut PanelState,
    ink: Color32,
) -> Vec<usize> {
    let now = d::route_of(all(&module.params)[d::ROUTE]);
    let keys: Vec<Key> = (KEYS.iter().enumerate())
        .map(|(k, word)| Key::new(word, (k == now).then_some(ink)))
        .collect();
    let Some(k) = gear::rail(ui, cx, id, rect, &keys).tapped else {
        return Vec::new();
    };
    crate::haptics::fine(ui.ctx());
    module.params[d::ROUTE] = k as f32 / (KEYS.len() - 1) as f32;
    vec![d::ROUTE]
}

/// What a finger on the window moves.
#[derive(Clone, Copy, PartialEq)]
enum Held {
    Low,
    High,
    Both,
}

fn window(
    ui: &mut Ui,
    cx: &UiCtx,
    id: Id,
    rect: Rect,
    module: &mut ModuleInstance,
    _: &mut PanelState,
    ink: Color32,
) -> Vec<usize> {
    let m = cx.m;
    let (hole, groove) = shown::display(ui, cx, rect);
    let field = shown::field(cx, hole);
    let mut changed = Vec::new();

    ui.interact(rect, id, Sense::click_and_drag());
    let held_id = id.with("held");
    let mut held: Option<Held> = ui.data(|d| d.get_temp(held_id)).flatten();
    for touch in touches(ui, id) {
        let p = all(&module.params);
        let (low, high) = (p[d::LOW], p[d::HIGH]);
        match touch {
            Touch::Press(at) => {
                let near = |v: f32| (at.x - field.left() - v * field.width()).abs();
                let (a, b) = (near(low), near(high));
                let inside = at.x > field.left() + low * field.width()
                    && at.x < field.left() + high * field.width();
                // Wide open there is nothing to push along.
                let whole = low <= 0.0 && high >= 1.0;
                held = Some(if inside && a.min(b) > m.u(1.3) && !whole {
                    Held::Both
                } else if a < b {
                    Held::Low
                } else {
                    Held::High
                });
                crate::haptics::play(ui.ctx(), crate::haptics::Kind::DragStart);
            }
            Touch::Drag(_, by) => {
                let by = by.x / field.width();
                let (low, high) = match held {
                    Some(Held::Low) => ((low + by).clamp(0.0, high - d::APART), high),
                    Some(Held::High) => (low, (high + by).clamp(low + d::APART, 1.0)),
                    Some(Held::Both) => {
                        let by = by.clamp(-low, 1.0 - high);
                        (low + by, high + by)
                    }
                    None => (low, high),
                };
                for (i, v) in [(d::LOW, low), (d::HIGH, high)] {
                    if module.params[i] != v {
                        module.params[i] = v;
                        changed.push(i);
                    }
                }
            }
            Touch::Release { double, .. } => {
                held = None;
                if double {
                    for i in [d::LOW, d::HIGH] {
                        module.params[i] = d::DEFAULTS[i];
                        changed.push(i);
                    }
                }
            }
        }
    }
    if ui.input(crate::ui::focus_lost) {
        held = None;
    }
    ui.data_mut(|d| d.insert_temp(held_id, held));

    let p = all(&module.params);
    let edges = (p[d::LOW], p[d::HIGH]);
    view::look();
    let heard = crate::panels::live_analysis_fast(ui, module.instance_id)
        .and_then(|slab| view::heard(&slab))
        .filter(|_| p[0] >= 0.5);
    bars(ui, cx, field, edges, heard.as_ref(), ink);

    let across = |v: f32| field.left() + v * field.width();
    let near = |x: f32, v: f32| (x - across(v)).abs() < m.u(0.42);
    for (hz, word) in shown::MARKS {
        let v = shown::place(hz);
        // Not under a grip.
        if !near(across(v), edges.0) && !near(across(v), edges.1) {
            let bent = v > edges.0 && v < edges.1;
            let c = Color32::from_white_alpha(if bent { 235 } else { 120 });
            shown::mark(ui, cx, across(v), groove, word, c);
        }
    }
    let words = [edges.0, edges.1].map(|v| match d::edge_hz(v) {
        hz if hz < 1000.0 => format!("{hz:.0} HZ"),
        hz => format!("{:.1} KHZ", hz / 1000.0),
    });
    for (v, down) in [(edges.0, Held::Low), (edges.1, Held::High)] {
        let on = held.is_some_and(|h| h == down || h == Held::Both);
        grip(ui, cx, across(v), (hole, groove), on, ink);
    }
    // Both words in between, unless there is no room for them: then each stands outside.
    let wide = |t: &str| gear::width(ui.painter(), cx, t, 7.0) + m.u(0.55);
    let narrow = across(edges.1) - across(edges.0) < wide(&words[0]) + wide(&words[1]);
    shown::word(ui, cx, across(edges.0), hole, &words[0], narrow, ink);
    shown::word(ui, cx, across(edges.1), hole, &words[1], !narrow, ink);
    changed
}

/// The sound over the pitches.
fn bars(
    ui: &Ui,
    cx: &UiCtx,
    field: Rect,
    (low, high): (f32, f32),
    heard: Option<&view::Heard>,
    ink: Color32,
) {
    let step = field.width() / BARS as f32;
    let glass = gear::shade(cx, -0.6);
    let quiet = picture::slate(cx);
    let tip = picture::bright(ink);
    let height = |db: f32| ((db - BOTTOM) / (TOP - BOTTOM)).clamp(0.0, 1.0);
    let hz = |i: usize| 20.0 * 1000.0_f32.powf(i as f32 / BARS as f32);
    let sound = shown::sounding(heard);
    let mut bars = picture::Bars::default();
    for i in 0..BARS {
        let at = (i as f32 + 0.5) / BARS as f32;
        let bent = at > low && at < high;
        let left = field.left() + step * i as f32;
        let mut bar = |a: f32, b: f32, c: Color32, foot: f32| {
            let y = |v: f32| field.bottom() - v * field.height();
            let r = Rect::from_x_y_ranges(left..=left + 0.7 * step, y(b)..=y(a));
            bars.add(r, c, gear::mix(glass, c, foot));
        };
        let own = if bent {
            gear::mix(glass, ink, 0.9)
        } else {
            quiet
        };
        // Silent, a low row says which part is bent.
        let Some(sound) = sound else {
            bar(0.0, 0.03, gear::mix(glass, own, 0.6), 1.0);
            continue;
        };
        let [came, goes] = shown::loudness(sound, hz(i), hz(i + 1)).map(height);
        let both = came.min(goes);
        bar(0.0, both, own, 0.45);
        // A hair either way is only the measure's.
        if goes > came + 0.012 {
            let c = if bent {
                tip
            } else {
                gear::mix(glass, tip, 0.45)
            };
            bar(both, goes, c, 0.72);
        } else if bent {
            bar(both, came, gear::mix(glass, quiet, 0.6), 0.6);
        } else {
            bar(both, came, own, 1.0);
        }
    }
    bars.paint(ui.painter());
}

/// A grip that runs in the groove, and its fine wire up through the window.
fn grip(ui: &Ui, cx: &UiCtx, x: f32, (hole, groove): (Rect, Rect), held: bool, ink: Color32) {
    let m = cx.m;
    let painter = ui.painter();
    let half = 0.4 * m.t();
    let wire = Rect::from_x_y_ranges(x - half..=x + half, hole.top() + m.u(0.04)..=groove.top());
    gear::cap(painter, cx, wire);
    let size = vec2(m.u(0.34), groove.height() - m.u(0.1));
    let cap = Rect::from_center_size(pos2(x, groove.center().y), size);
    gear::cap(painter, cx, cap);
    let line = Rect::from_center_size(cap.center(), vec2(m.u(0.06), m.u(0.28)));
    let c = if held { picture::bright(ink) } else { ink };
    painter.rect_filled(line, 1.0, c);
}
