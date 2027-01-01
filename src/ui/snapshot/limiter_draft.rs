//! A draft of the new limiter for the owner to look at (1.1.): one page, no second one. Nothing of it is in the app; what it
//! sounds like is `crates/audio/examples/maximizer`.

use eframe::egui::{Align2, Color32, Id, Rect, Ui, pos2, vec2};

use super::analyzer_draft::{BAD, GOOD, display_of};
use super::render_card;
use crate::metrics::FontSize;
use crate::panels::build::*;
use crate::panels::{BLOCK, Ink, PanelState};
use crate::song::ModuleInstance;
use crate::ui::UiCtx;
use crate::ui::widgets::gear::{self, Key};
use crate::ui::widgets::pick;

/// The level going in at `t` of the window, 0..1 of the ceiling and over: strikes with a groove between them.
fn level(t: f32) -> f32 {
    let beat = (t * 8.0).fract();
    let strike = 1.75 * (-beat * 5.5).exp();
    let groove = 0.62 + 0.3 * (t * 32.0 * std::f32::consts::PI).sin().abs();
    (strike + groove * (1.0 - (-beat * 9.0).exp())) * (0.93 + 0.07 * (t * 91.0).sin())
}

fn window(
    ui: &mut Ui,
    cx: &UiCtx,
    _: Id,
    r: Rect,
    _: &mut ModuleInstance,
    _: &mut PanelState,
    ink: Color32,
) -> Vec<usize> {
    let m = cx.m;
    let (glass, groove) = display_of(ui, cx, r);
    let p = ui.painter();
    let f = glass.shrink2(vec2(m.u(0.12), m.u(0.1)));
    let px = m.t() * 0.5;
    // Two things, each from its own side: how loud it is from below, and what the limiter takes off from above.
    let lufs = |v: f32| f.bottom() - ((v + 24.0) / 26.0).clamp(0.0, 1.0) * f.height();
    let bar = |x: f32, w: f32, a: f32, b: f32, c: Color32| {
        p.rect_filled(Rect::from_min_max(pos2(x, a), pos2(x + w, b)), 0.0, c);
    };
    let (top, low) = (lufs(-7.0), lufs(-9.5));
    bar(f.left(), f.width(), top, low, GOOD.gamma_multiply(0.22));
    for y in [top, low] {
        bar(f.left(), f.width(), y, y + px, GOOD.gamma_multiply(0.7));
    }
    let n = f.width() as usize;
    let (mut line, mut slow) = (Vec::new(), 0.0f32);
    for k in 0..n {
        let t = k as f32 / n as f32;
        let x = f.left() + k as f32;
        // It finds its level by itself in the first part, and stays there.
        let found = -8.2 - 7.0 * (-t * 9.0).exp();
        let v = found + 0.35 * (t * 23.0).sin() + 0.2 * (t * 51.0).sin();
        bar(x, 1.0, lufs(v), f.bottom(), ink.gamma_multiply(0.34));
        line.push(pos2(x, lufs(v)));
        let over = (level(t) - 1.0).max(0.0) * 7.0 * (1.0 - (-t * 9.0).exp());
        slow = over.max(slow * 0.985);
        bar(
            x,
            1.0,
            f.top(),
            f.top() + slow / 26.0 * f.height(),
            BAD.gamma_multiply(0.8),
        );
    }
    p.add(gear::wire(line, 1.0 * m.t(), ink));
    let words = |x: f32, at: f32, t: &str, c: Color32| {
        let w = gear::width(p, cx, t, 7.0) + m.u(0.4);
        let rect = Rect::from_center_size(pos2(x, at), vec2(w, m.u(0.5)));
        p.rect_filled(rect, m.u(0.1), Color32::from_black_alpha(190));
        gear::label(p, cx, rect, Align2::CENTER_CENTER, t, 7, c);
    };
    words(
        f.right() - m.u(1.6),
        0.5 * (top + low),
        "CLUB LEVEL",
        gear::mix(GOOD, Color32::WHITE, 0.4),
    );
    words(
        f.left() + m.u(1.7),
        f.top() + m.u(0.36),
        "TAKEN OFF",
        gear::mix(BAD, Color32::WHITE, 0.35),
    );
    for (k, t) in ["-9 s", "-6 s", "-3 s", "NOW"].iter().enumerate() {
        let x = f.left() + m.u(0.7) + k as f32 * (f.width() - m.u(1.4)) / 3.0;
        let at = Rect::from_center_size(pos2(x, groove.center().y), vec2(m.u(1.6), m.u(0.4)));
        gear::label(p, cx, at, Align2::CENTER_CENTER, t, 7, gear::ink(cx, 0.6));
    }
    Vec::new()
}

fn style(
    ui: &mut Ui,
    cx: &UiCtx,
    id: Id,
    r: Rect,
    _: &mut ModuleInstance,
    _: &mut PanelState,
    ink: Color32,
) -> Vec<usize> {
    let keys: Vec<Key> = (["SAFE", "STREAM", "CLUB", "MAX"].iter().enumerate())
        .map(|(k, t)| Key::new(t, (k == 2).then_some(ink)))
        .collect();
    gear::rail(ui, cx, id, r, &keys);
    Vec::new()
}

/// What it does now: how loud, how much it takes, and the peak.
fn says(
    ui: &mut Ui,
    cx: &UiCtx,
    _: Id,
    r: Rect,
    _: &mut ModuleInstance,
    _: &mut PanelState,
    _: Color32,
) -> Vec<usize> {
    let m = cx.m;
    let p = ui.painter();
    let w = r.width() / 3.0;
    for (k, (name, value)) in [
        ("LOUDNESS", "-9.1 LUFS"),
        ("TAKEN OFF", "-4.2 dB"),
        ("CLIPPING", "NEVER"),
    ]
    .into_iter()
    .enumerate()
    {
        let cell = Rect::from_min_size(pos2(r.left() + k as f32 * w, r.top()), vec2(w, r.height()))
            .shrink2(vec2(m.u(0.06), m.u(0.05)));
        gear::glass(p, cx, cell, m.u(0.2));
        let (up, low) = cell.shrink(m.u(0.08)).split_top_bottom_at_fraction(0.42);
        gear::label(
            p,
            cx,
            up,
            Align2::CENTER_CENTER,
            name,
            6,
            gear::ink(cx, 0.55),
        );
        gear::label(
            p,
            cx,
            low,
            Align2::CENTER_CENTER,
            value,
            10,
            gear::ink(cx, 1.0),
        );
    }
    Vec::new()
}

fn foot(
    ui: &mut Ui,
    cx: &UiCtx,
    id: Id,
    r: Rect,
    _: &mut ModuleInstance,
    _: &mut PanelState,
    ink: Color32,
) -> Vec<usize> {
    let gap = cx.m.u(0.1);
    let (field, keys) = r.split_left_right_at_fraction(0.36);
    let field = field.with_max_x(field.right() - gap);
    pick::pick(
        ui,
        cx,
        (id.with("for"), field),
        "PRESET",
        &["CLUB MASTER"],
        0,
        ink,
    );
    let keys_ = [Key::new("AUTO", Some(ink)), Key::new("BEFORE", None)];
    gear::rail(ui, cx, id.with("keys"), keys, &keys_);
    Vec::new()
}

fn panel() -> Panel {
    let row = |id, draw: Draw, h: Size| display(id).draw(draw).h(h).margins(0.0, 0.0, 0.1, 0.0);
    let small = |id, label, v: f32, f: fn(f32) -> String| {
        knob(id, label)
            .label_ink(Ink::TextMuted)
            .font(FontSize::Pt8)
            .ink(Ink::Channel)
            .default(v)
            .value_fn(f)
            .margins(0.05, 0.05, 0.0, 0.05)
            .w(Size::Flex(1.0))
    };
    let knobs = hstack([
        small(10, "LOUD", 0.42, |_| "+8.0 dB".into()),
        small(11, "BODY", 0.25, |_| "25 %".into()),
        small(12, "BITE", 0.35, |_| "35 %".into()),
        small(14, "CEILING", 0.97, |_| "-0.3 dB".into()),
    ]);
    Panel::new(vstack([vstack([
        row(2, window, Size::Flex(1.0)),
        row(1, style, Size::U(1.35)),
        knobs.h(Size::U(3.0)).margins(0.0, 0.0, 0.1, 0.0),
        row(3, says, Size::U(1.5)),
        display(4).draw(foot).h(Size::U(1.45)),
    ])
    .margins(0.08, 0.12, -0.32, 0.12)]))
}

#[test]
fn draft_of_the_new_limiter() {
    let mut module = ModuleInstance::new(28, 1);
    render_card(
        "draft_limiter",
        &mut module,
        "Limiter",
        BLOCK,
        None,
        Some(&panel()),
    );
}
