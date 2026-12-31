//! The display Filter One and Distortion One share: one black plate sunk into the card, two recesses milled into it, the
//! window and under it the groove of the scale, with a narrow ridge of the same black between them, as PARTS and LOOP have
//! over the playlist (owner, 29.12.: the scale is a part of the display, nothing that lies in it).

use eframe::egui::{Align2, Color32, Rect, Ui, pos2, vec2};
use honeydew_audio::filter::view;

use crate::ui::UiCtx;
use crate::ui::widgets::{gear, picture};

/// The pitches a scale over all ten octaves names.
pub(super) const MARKS: [(f32, &str); 8] = [
    (50.0, "50"),
    (100.0, "100"),
    (200.0, "200"),
    (500.0, "500"),
    (1000.0, "1K"),
    (2000.0, "2K"),
    (5000.0, "5K"),
    (10_000.0, "10K"),
];

/// Where the display on `rect` has its window and its groove.
pub(super) fn rooms(cx: &UiCtx, rect: Rect) -> (Rect, Rect) {
    let m = cx.m;
    let inner = rect.shrink(m.u(0.1)).shrink(m.u(0.13));
    let groove = inner.with_min_y(inner.bottom() - m.u(0.56));
    (inner.with_max_y(groove.top() - m.u(0.11)), groove)
}

/// The window and the groove of the display on `rect`.
pub(super) fn display(ui: &Ui, cx: &UiCtx, rect: Rect) -> (Rect, Rect) {
    let m = cx.m;
    let painter = ui.painter();
    gear::trough(painter, cx, rect);
    let plate = rect.shrink(m.u(0.1));
    let of = |t: f32| gear::mix(gear::shade(cx, -0.62), Color32::WHITE, t);
    gear::slab(painter, plate, m.u(0.22), of(0.075), of(0.05));
    gear::well(painter, cx, plate, m.u(0.22), m.u(0.09));
    let (window, groove) = rooms(cx, rect);
    for r in [window, groove] {
        picture::recess(painter, cx, r, m.u(0.15));
    }
    (window, groove)
}

/// Where the picture stands in `window`.
pub(super) fn field(cx: &UiCtx, window: Rect) -> Rect {
    let m = cx.m;
    Rect::from_min_max(
        window.min + vec2(m.u(0.16), m.u(0.2)),
        window.max - vec2(m.u(0.16), m.u(0.06)),
    )
}

/// The place of `hz` across the ten octaves from 20 Hz.
pub(super) fn place(hz: f32) -> f32 {
    (hz / 20.0).ln() / 1000.0_f32.ln()
}

/// A pitch of the scale with its small mark over it, at `x` in the groove.
pub(super) fn mark(ui: &Ui, cx: &UiCtx, x: f32, groove: Rect, text: &str, c: Color32) {
    let m = cx.m;
    let at = pos2(x, groove.top() + m.u(0.07));
    let tick = Rect::from_center_size(at, vec2(m.t() * 0.7, m.u(0.09)));
    ui.painter().rect_filled(tick, 0.0, c.gamma_multiply(0.7));
    let at = pos2(x, groove.center().y + m.u(0.05));
    let room = Rect::from_center_size(at, vec2(m.u(1.6), m.u(0.38)));
    gear::label(ui.painter(), cx, room, Align2::CENTER_CENTER, text, 7, c);
}

/// A value beside `x` at the window's top, on a small dark ground of its own: what stands behind it never makes it hard to
/// read. To the right where there is room, or where `left` does not ask otherwise.
pub(super) fn word(ui: &Ui, cx: &UiCtx, x: f32, window: Rect, text: &str, left: bool, c: Color32) {
    let m = cx.m;
    let painter = ui.painter();
    let wide = gear::width(painter, cx, text, 7.0) + m.u(0.3);
    let gap = m.u(0.22);
    let fits = x + gap + wide < window.right() - m.u(0.08);
    let at = if (left && x - gap - wide > window.left()) || !fits {
        x - gap - wide
    } else {
        x + gap
    };
    let ground = Rect::from_min_size(pos2(at, window.top() + m.u(0.14)), vec2(wide, m.u(0.44)));
    let (up, low) = (gear::shade(cx, -0.8), gear::shade(cx, -0.72));
    gear::slab(painter, ground, m.u(0.1), up, low);
    gear::label(painter, cx, ground, Align2::CENTER_CENTER, text, 7, c);
}

/// How loud the sound is between two pitches, as it comes in and as it goes out, dB: three an octave up, as spectra are
/// shown.
pub(super) fn loudness(sound: &view::Heard, a: f32, b: f32) -> [f32; 2] {
    let band = |hz: f32| place(hz) * view::BANDS as f32 - 0.5;
    let (lo, hi) = (band(a), band(b));
    let tilt = 10.0 * (a / 55.0).max(0.1).log10() + 6.0;
    [0, 1].map(|side| {
        let read = |i: f32| {
            let i = i.clamp(0.0, (view::BANDS - 1) as f32);
            let (k, t) = (i as usize, i.fract());
            let next = (k + 1).min(view::BANDS - 1);
            sound.levels[k][side] + t * (sound.levels[next][side] - sound.levels[k][side])
        };
        let inner = (lo.ceil() as i32..=hi.floor() as i32).map(|k| read(k as f32));
        inner.fold(read(lo).max(read(0.5 * (lo + hi))), f32::max) + tilt
    })
}

/// What a window hears, unless it is silent.
pub(super) fn sounding(heard: Option<&view::Heard>) -> Option<&view::Heard> {
    heard.filter(|h| h.levels.iter().any(|l| l[1].max(l[0]) > -72.0))
}
