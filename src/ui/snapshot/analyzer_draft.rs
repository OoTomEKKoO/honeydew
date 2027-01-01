//! Drafts of a new Analyzer for the owner to look at (1.1.): five pages, all built alike. The kick and the bass are made and
//! measured here, so that what the pictures say is true of them. Nothing of it is in the app.

use std::f32::consts::TAU;
use std::sync::LazyLock;

use eframe::egui::{self, Align2, Color32, Id, Pos2, Rect, Ui, pos2, vec2};

use super::{PREVIEW_FLAGS, render_card};
use crate::metrics::FontSize;
use crate::panels::build::*;
use crate::panels::{BLOCK, Ink, PanelState};
use crate::song::ModuleInstance;
use crate::ui::UiCtx;
use crate::ui::widgets::gear::{self, Key};
use crate::ui::widgets::{pick, picture};

const RATE: f32 = 48_000.0;
/// A beat at 140.
const BEAT: usize = 20_571;
const PAGES: [&str; 5] = ["SPECTRUM", "PHASE", "SCOPE", "LEVEL", "STEREO"];
const PAGE: &str = "draft page";
pub(super) const BAD: Color32 = Color32::from_rgb(214, 74, 74);
pub(super) const GOOD: Color32 = Color32::from_rgb(84, 178, 128);

struct Sound {
    kick: Vec<f32>,
    bass: [Vec<f32>; 2],
}

/// A psytrance beat: the kick on it, three bass notes after it.
static SOUND: LazyLock<Sound> = LazyLock::new(|| {
    let n = 4 * BEAT;
    let step = BEAT / 4;
    let (mut kick, mut left, mut right) = (vec![0.0; n], vec![0.0; n], vec![0.0; n]);
    let mut low = [0.0f32; 2];
    for i in 0..n {
        let t = (i % BEAT) as f32 / RATE;
        let turns = 47.0 * t + 150.0 / 38.0 * (1.0 - (-38.0 * t).exp());
        kick[i] = 0.9 * (TAU * turns).sin() * (-t / 0.11).exp() * (1.0 - (-t * 3000.0).exp());
        let (k, at) = ((i % BEAT) / step, (i % BEAT) % step);
        let t = at as f32 / RATE;
        let cut = 260.0 + 2600.0 * (-t / 0.03).exp();
        let a = 1.0 - (-TAU * cut / RATE).exp();
        let gate = if k == 0 {
            0.0
        } else {
            (-t / 0.09).exp() * (1.0 - (-t * 1500.0).exp())
        };
        let saw = 1.0 - 2.0 * (t * 51.9).fract();
        low[0] += a * (saw - low[0]);
        low[1] += a * (low[0] - low[1]);
        let air =
            0.05 * (TAU * 3100.0 * t + 2.0 * (TAU * 620.0 * t).sin()).sin() * (-t / 0.02).exp();
        // Two saws out of tune, one on each side, and turned against each other a little.
        let wide = |hz: f32| 0.16 * (0.5 - (t * hz).fract());
        let (one, two) = (wide(622.0), wide(629.0));
        let on = if k == 0 { 0.0 } else { 1.0 };
        left[i] = on * (one - 0.55 * two) + gate * (0.75 * low[1]) + if k == 0 { 0.0 } else { air };
        right[i] = on * (two - 0.55 * one) * 0.8 + gate * (0.75 * low[1])
            - if k == 0 { 0.0 } else { 0.6 * air };
    }
    Sound {
        kick,
        bass: [left, right],
    }
});

/// Below `hz`, without moving anything in time.
fn lows(x: &[f32], hz: f32) -> Vec<f32> {
    let a = 1.0 - (-TAU * hz / RATE).exp();
    let mut y = x.to_vec();
    for _ in 0..2 {
        let mut s = 0.0;
        y.iter_mut().for_each(|v| {
            s += a * (*v - s);
            *v = s;
        });
        y.iter_mut().rev().for_each(|v| {
            s += a * (*v - s);
            *v = s;
        });
    }
    y
}

fn mid() -> Vec<f32> {
    let [l, r] = &SOUND.bass;
    l.iter().zip(r).map(|(a, b)| 0.5 * (a + b)).collect()
}

fn db(energy: f32) -> f32 {
    10.0 * (energy + 1e-12).log10()
}

/// The level of `x` at each of `n` pitches from 20 Hz to 20 kHz, each heard over as many cycles as it needs.
fn levels(x: &[f32], n: usize) -> Vec<f32> {
    (0..n)
        .map(|k| {
            let hz = 20.0 * 1000f32.powf((k as f32 + 0.5) / n as f32);
            let long = ((RATE / hz * 6.0) as usize).clamp(1024, x.len());
            let mut best = 0.0f32;
            for from in (0..=x.len() - long).step_by((long / 2).max(4096)) {
                let (mut re, mut im, mut w) = (0.0, 0.0, 0.0);
                for (i, v) in x[from..from + long].iter().enumerate() {
                    let h = 0.5 - 0.5 * (TAU * i as f32 / long as f32).cos();
                    let (s, c) =
                        (TAU * ((hz as f64 * i as f64 / RATE as f64).fract() as f32)).sin_cos();
                    re += h * v * c;
                    im += h * v * s;
                    w += h;
                }
                best = best.max(2.0 * re.hypot(im) / w);
            }
            20.0 * (best + 1e-6).log10()
        })
        .collect()
}

/// What PHASE says of the kick and the bass: how much louder or quieter they are together than each for itself, how long
/// they sound at once, and the shift of the bass with which most is left.
struct Meet {
    now: f32,
    flipped: f32,
    long_ms: f32,
    best: (f32, f32),
    both: Vec<bool>,
}

static MEET: LazyLock<Meet> = LazyLock::new(|| {
    let (k, b) = (lows(&SOUND.kick, 150.0), lows(&mid(), 150.0));
    let loud = |x: &[f32], i: usize| {
        let (a, z) = (i.saturating_sub(600), (i + 600).min(x.len()));
        x[a..z].iter().fold(0.0f32, |m, v| m.max(v.abs()))
    };
    let (top_k, top_b) = (loud(&k, 1200).max(0.3), 0.25);
    let both: Vec<bool> = (0..BEAT)
        .map(|i| loud(&k, BEAT + i) > 0.1 * top_k && loud(&b, BEAT + i) > 0.1 * top_b)
        .collect();
    let gain = |by: i32, sign: f32| {
        let (mut sum, mut each) = (0.0, 0.0);
        for i in (0..BEAT).filter(|&i| both[i]) {
            let (x, y) = (
                k[BEAT + i],
                sign * b[(BEAT as i32 + i as i32 - by) as usize],
            );
            sum += (x + y) * (x + y);
            each += x * x + y * y;
        }
        db(sum) - db(each)
    };
    let best = (0..=480)
        .map(|by| (by as f32 / 48.0, gain(by, 1.0)))
        .max_by(|a, b| a.1.total_cmp(&b.1))
        .unwrap();
    Meet {
        now: gain(0, 1.0),
        flipped: gain(0, -1.0),
        long_ms: both.iter().filter(|b| **b).count() as f32 / 48.0,
        best,
        both,
    }
});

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
            .w(Size::U(2.75))
    };
    let knobs: [[Part; 2]; 5] = [
        [
            small(100, "SPEED", 0.45, |_| "MEDIUM".into()),
            small(101, "TILT", 0.6, |_| "4.5 dB".into()),
        ],
        [
            small(110, "SHIFT", 0.5, |_| "0.0 ms".into()),
            small(111, "UP TO", 0.45, |_| "150 Hz".into()),
        ],
        [
            small(120, "ZOOM", 0.0, |_| "1x".into()),
            small(121, "HEIGHT", 0.5, |_| "0 dB".into()),
        ],
        [
            small(130, "TARGET", 0.7, |_| "-8 LUFS".into()),
            small(131, "TIME", 0.5, |_| "30 s".into()),
        ],
        [
            small(140, "SPEED", 0.45, |_| "MEDIUM".into()),
            small(141, "MONO TO", 0.0, |_| "OFF".into()),
        ],
    ];
    let pages = knobs.into_iter().enumerate().map(|(p, [a, b])| {
        hstack([a, b, display(50 + p as u32).draw(says)]).show(Show::Flag(PAGE, p))
    });
    Panel::new(vstack([vstack([
        row(2, window, Size::Flex(1.0)),
        row(1, tabs_row, Size::U(1.35)),
        layer(pages).h(Size::U(3.1)).margins(0.0, 0.0, 0.1, 0.0),
        display(3).draw(foot).h(Size::U(1.45)),
    ])
    .margins(0.08, 0.12, -0.32, 0.12)]))
}

fn page(st: &PanelState) -> usize {
    st.flags.get(PAGE).copied().unwrap_or(0)
}

fn tabs_row(
    ui: &mut Ui,
    cx: &UiCtx,
    id: Id,
    r: Rect,
    _: &mut ModuleInstance,
    st: &mut PanelState,
    ink: Color32,
) -> Vec<usize> {
    let keys: Vec<Key> = (PAGES.iter().enumerate())
        .map(|(k, t)| Key::new(t, (k == page(st)).then_some(ink)))
        .collect();
    gear::rail(ui, cx, id, r, &keys);
    Vec::new()
}

/// Three answers, each with its name over it: green is well, red wants a hand.
fn says(
    ui: &mut Ui,
    cx: &UiCtx,
    _: Id,
    r: Rect,
    _: &mut ModuleInstance,
    st: &mut PanelState,
    _: Color32,
) -> Vec<usize> {
    let m = cx.m;
    let meet = &*MEET;
    let sign = |v: f32, unit: &str| format!("{}{:.1} {unit}", if v >= 0.0 { "+" } else { "" }, v);
    let three: [(&str, String, String, Option<Color32>); 3] = match page(st) {
        0 => {
            let (own, other) = (levels(&mid(), 300), levels(&SOUND.kick, 300));
            let hz = |k: usize| 20.0 * 1000f32.powf((k as f32 + 0.5) / 300.0);
            let top = (0..300).max_by(|&a, &b| own[a].total_cmp(&own[b])).unwrap();
            let clash = (0..300)
                .max_by(|&a, &b| own[a].min(other[a]).total_cmp(&own[b].min(other[b])))
                .unwrap();
            let part = |x: &[f32], a: f32, b: f32| {
                db((0..300)
                    .filter(|&k| (a..b).contains(&hz(k)))
                    .map(|k| 10f32.powf(x[k] / 10.0))
                    .sum())
            };
            let note = |f: f32| {
                let n = (69.0 + 12.0 * (f / 440.0).log2()).round() as i32;
                format!(
                    "{}{}",
                    [
                        "C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B"
                    ][n.rem_euclid(12) as usize],
                    n.div_euclid(12) - 1
                )
            };
            [
                ("LOUDEST", format!("{:.0} Hz", hz(top)), note(hz(top)), None),
                (
                    "CLASH WITH KICK",
                    format!("{:.0} Hz", hz(clash)),
                    "BOTH LOUD".into(),
                    Some(BAD),
                ),
                (
                    "LOW TO MID",
                    sign(part(&own, 20.0, 150.0) - part(&own, 150.0, 2000.0), "dB"),
                    "BASS LEADS".into(),
                    None,
                ),
            ]
        }
        1 => [
            (
                "TOGETHER",
                sign(meet.now, "dB"),
                format!("FLIPPED {}", sign(meet.flipped, "dB")),
                Some(if meet.now < -0.5 { BAD } else { GOOD }),
            ),
            (
                "BOTH SOUND",
                format!("{:.0} ms", meet.long_ms),
                "OF EACH BEAT".into(),
                None,
            ),
            (
                "BEST SHIFT",
                sign(meet.best.0, "ms"),
                format!("GIVES {}", sign(meet.best.1, "dB")),
                Some(GOOD),
            ),
        ],
        2 => {
            let x = mid();
            let peak = x.iter().fold(0.0f32, |m, v| m.max(v.abs()));
            let rms = (x.iter().map(|v| v * v).sum::<f32>() / x.len() as f32).sqrt();
            let dc = x.iter().sum::<f32>() / x.len() as f32;
            [
                (
                    "PEAK",
                    format!("{:.1} dB", 20.0 * peak.log10()),
                    "HIGHEST".into(),
                    None,
                ),
                (
                    "PUNCH",
                    format!("{:.1} dB", 20.0 * (peak / rms).log10()),
                    "PEAK OVER AVERAGE".into(),
                    None,
                ),
                (
                    "OFF CENTRE",
                    format!("{:.1} %", 100.0 * dc.abs() / peak),
                    "FINE BELOW 2 %".into(),
                    Some(if dc.abs() / peak < 0.02 { GOOD } else { BAD }),
                ),
            ]
        }
        3 => [
            (
                "LOUDNESS",
                "-9.2 LUFS".into(),
                "1.2 BELOW TARGET".into(),
                None,
            ),
            (
                "CLIPPING",
                "3 TIMES".into(),
                "BY UP TO 0.4 dB".into(),
                Some(BAD),
            ),
            ("DYNAMICS", "9.6 dB".into(), "PEAK TO LOUDNESS".into(), None),
        ],
        _ => {
            let [l, r] = &SOUND.bass;
            let e = |f: &dyn Fn(f32, f32) -> f32| {
                l.iter().zip(r).map(|(a, b)| f(*a, *b).powi(2)).sum::<f32>()
            };
            let loss = db(e(&|a, b| 0.5 * (a + b)) * 2.0) - db(e(&|a, _| a) + e(&|_, b| b));
            let (a, b) = (lows(l, 150.0), lows(r, 150.0));
            let (mut both, mut x, mut y) = (0.0, 0.0, 0.0);
            a.iter().zip(&b).for_each(|(a, b)| {
                both += a * b;
                x += a * a;
                y += b * b;
            });
            [
                (
                    "LOW END",
                    format!("{:.0} % MONO", 100.0 * both / (x * y).sqrt()),
                    "BELOW 150 Hz".into(),
                    Some(GOOD),
                ),
                (
                    "LOST IN MONO",
                    format!("{loss:.1} dB"),
                    "WHOLE SOUND".into(),
                    None,
                ),
                (
                    "LEFT - RIGHT",
                    sign(db(e(&|a, _| a)) - db(e(&|_, b| b)), "dB"),
                    "TO THE LEFT".into(),
                    None,
                ),
            ]
        }
    };
    let p = ui.painter();
    let w = r.width() / 3.0;
    for (k, (name, value, note, c)) in three.iter().enumerate() {
        let cell = Rect::from_min_size(pos2(r.left() + k as f32 * w, r.top()), vec2(w, r.height()))
            .shrink2(vec2(m.u(0.08), m.u(0.3)));
        gear::glass(p, cx, cell, m.u(0.2));
        let line = |y: f32, h: f32| {
            Rect::from_min_size(
                pos2(cell.left() + m.u(0.12), cell.top() + y * cell.height()),
                vec2(cell.width() - m.u(0.24), h * cell.height()),
            )
        };
        gear::label(
            p,
            cx,
            line(0.08, 0.24),
            Align2::CENTER_CENTER,
            name,
            7,
            gear::ink(cx, 0.55),
        );
        gear::label(
            p,
            cx,
            line(0.34, 0.34),
            Align2::CENTER_CENTER,
            value,
            12,
            c.map_or(gear::ink(cx, 1.0), |c| gear::mix(c, Color32::WHITE, 0.2)),
        );
        gear::label(
            p,
            cx,
            line(0.7, 0.22),
            Align2::CENTER_CENTER,
            note,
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
    _: &mut ModuleInstance,
    st: &mut PanelState,
    ink: Color32,
) -> Vec<usize> {
    let gap = cx.m.u(0.1);
    let mut left = r.left();
    let [field, middle, act] = [0.27, 0.42, 0.31].map(|s| {
        let part = Rect::from_x_y_ranges(left..=left + s * (r.width() - 2.0 * gap), r.y_range());
        left = part.right() + gap;
        part
    });
    let against = ("AGAINST", "KICK");
    let ((cap, value), mid, on, last): ((&str, &str), &[&str], usize, &[&str]) = match page(st) {
        0 => (
            against,
            &["LIVE", "AVERAGE", "PEAKS"],
            1,
            &["BEFORE", "FREEZE"],
        ),
        1 => (against, &["1 BEAT", "1 BAR"], 0, &["FLIP", "BEST"]),
        2 => (against, &["1/4", "1/2", "1 BEAT", "1 BAR"], 1, &["FREEZE"]),
        3 => (("FOR", "CLUB"), &["SHORT", "LONG"], 0, &["RESET"]),
        _ => (
            ("SHOW", "BY PITCH"),
            &["BY PITCH", "CLOUD"],
            0,
            &["HEAR MONO"],
        ),
    };
    if page(st) == 4 {
        let wide = Rect::from_min_max(field.min, middle.max);
        let keys: Vec<Key> = (mid.iter().enumerate())
            .map(|(k, t)| Key::new(t, (k == on).then_some(ink)))
            .collect();
        gear::rail(ui, cx, id.with("mid"), wide, &keys);
    } else {
        pick::pick(ui, cx, (id.with("against"), field), cap, &[value], 0, ink);
        let keys: Vec<Key> = (mid.iter().enumerate())
            .map(|(k, t)| Key::new(t, (k == on).then_some(ink)))
            .collect();
        gear::rail(ui, cx, id.with("mid"), middle, &keys);
    }
    let keys: Vec<Key> = last
        .iter()
        .map(|t| Key::new(t, (*t == "BEFORE").then_some(ink)))
        .collect();
    gear::rail(ui, cx, id.with("act"), act, &keys);
    Vec::new()
}

fn window(
    ui: &mut Ui,
    cx: &UiCtx,
    _: Id,
    r: Rect,
    _: &mut ModuleInstance,
    st: &mut PanelState,
    ink: Color32,
) -> Vec<usize> {
    let m = cx.m;
    let (hole, groove) = display_of(ui, cx, r);
    let f = Rect::from_min_max(
        hole.min + vec2(m.u(0.16), m.u(0.2)),
        hole.max - vec2(m.u(0.16), m.u(0.06)),
    );
    let p = ui.painter();
    let px = 1.0 / m.ppp();
    let bar = |x: f32, w: f32, a: f32, z: f32, c: Color32| {
        p.rect_filled(
            Rect::from_min_max(pos2(x, a.min(z)), pos2(x + w, a.max(z))),
            0.0,
            c,
        );
    };
    let mark = |x: f32, t: &str| {
        let at =
            Rect::from_center_size(pos2(x, groove.center().y), vec2(m.u(1.6), groove.height()));
        gear::label(p, cx, at, Align2::CENTER_CENTER, t, 7, gear::ink(cx, 0.6));
    };
    let words = |x: f32, y: f32, t: &str, c: Color32| {
        let w = gear::width(p, cx, t, 7.0) + m.u(0.4);
        let at = Rect::from_center_size(
            pos2(x.clamp(f.left() + 0.5 * w, f.right() - 0.5 * w), y),
            vec2(w, m.u(0.52)),
        );
        p.rect_filled(at, m.u(0.1), Color32::from_black_alpha(190));
        gear::label(p, cx, at, Align2::CENTER_CENTER, t, 7, c);
    };
    let beats = |n: usize| {
        for k in 0..n {
            let x = f.left() + f.width() * k as f32 / n as f32;
            bar(
                x,
                px,
                f.top(),
                f.bottom(),
                gear::ink(cx, if k % 4 == 0 { 0.16 } else { 0.08 }),
            );
            mark(x + m.u(0.45), &format!("1.1.{}", k + 1));
        }
    };
    match page(st) {
        0 => {
            let n = 170;
            let (own, other) = (levels(&mid(), n), levels(&SOUND.kick, n));
            let high = |v: f32| f.bottom() - ((v + 72.0) / 70.0).clamp(0.0, 1.0) * f.height();
            let w = f.width() / n as f32;
            let tilt = |k: usize, v: f32| v + 4.5 * ((k as f32 / n as f32 - 0.3) * 9.97) * 0.5;
            for (hz, t) in [
                (50.0f32, "50"),
                (100.0, "100"),
                (200.0, "200"),
                (500.0, "500"),
                (1000.0, "1K"),
                (2000.0, "2K"),
                (5000.0, "5K"),
                (10_000.0, "10K"),
            ] {
                let x = f.left() + (hz / 20.0).log(1000.0) * f.width();
                bar(x, px, f.top(), f.bottom(), gear::ink(cx, 0.08));
                mark(x, t);
            }
            let mut line = Vec::new();
            for k in 0..n {
                let x = f.left() + k as f32 * w;
                let (a, b) = (tilt(k, own[k]), tilt(k, other[k]));
                bar(x, 0.72 * w, high(b), f.bottom(), gear::ink(cx, 0.26));
                bar(
                    x,
                    0.72 * w,
                    high(a),
                    f.bottom(),
                    gear::mix(ink, Color32::BLACK, 0.25),
                );
                if a.min(b) > -24.0 {
                    bar(x, 0.72 * w, high(a.min(b)), f.bottom(), BAD);
                }
                // How it was: a little less low, a little more above.
                let was = a + 4.0 * (-((k as f32 - 52.0) / 16.0).powi(2)).exp()
                    - 3.0 * (-((k as f32 - 24.0) / 9.0).powi(2)).exp();
                line.push(pos2(x + 0.5 * w, high(was)));
            }
            p.add(gear::wire(line, 0.7 * m.t(), gear::ink(cx, 0.85)));
            words(
                f.left() + m.u(3.2),
                f.top() + m.u(0.4),
                "KICK",
                gear::ink(cx, 0.6),
            );
            words(
                f.right() - m.u(1.6),
                f.top() + m.u(0.4),
                "LINE: BEFORE",
                gear::ink(cx, 0.85),
            );
        }
        1 => {
            beats(4);
            let meet = &*MEET;
            let (k, b) = (lows(&SOUND.kick, 150.0), lows(&mid(), 150.0));
            let strip = Rect::from_min_max(pos2(f.left(), f.bottom() - m.u(0.42)), f.max);
            let waves = Rect::from_min_max(f.min, pos2(f.right(), strip.top() - m.u(0.12)));
            let (c, half) = (waves.center().y, 0.5 * waves.height());
            let n = f.width() as usize;
            let (mut lk, mut lb) = (Vec::new(), Vec::new());
            for x in 0..n {
                let i = x * BEAT / n;
                let (vk, vb) = (2.0 * k[BEAT + i], 1.9 * b[BEAT + i]);
                let at = f.left() + x as f32;
                lk.push(pos2(at, c - half * vk.clamp(-1.0, 1.0)));
                lb.push(pos2(at, c - half * vb.clamp(-1.0, 1.0)));
                bar(at, 1.0, c, c - half * vk, gear::ink(cx, 0.13));
                bar(at, 1.0, c, c - half * vb, ink.gamma_multiply(0.35));
                if meet.both[i] {
                    // What the two of them make of each other around here.
                    let (mut sum, mut each) = (0.0, 1e-9);
                    for j in (BEAT + i - 480)..(BEAT + i + 480) {
                        sum += 2.0 * k[j] * b[j];
                        each += k[j] * k[j] + b[j] * b[j];
                    }
                    let q = sum / each;
                    bar(
                        at,
                        1.0,
                        strip.top(),
                        strip.bottom(),
                        if q < 0.0 {
                            BAD.gamma_multiply((0.25 - 1.2 * q).min(1.0))
                        } else {
                            GOOD.gamma_multiply((0.25 + 1.2 * q).min(1.0))
                        },
                    );
                    if vk * vb < 0.0 {
                        let s = vk.abs().min(vb.abs());
                        bar(
                            at,
                            1.0,
                            c - half * s,
                            c + half * s,
                            BAD.gamma_multiply(0.45),
                        );
                    }
                } else {
                    bar(at, 1.0, strip.top(), strip.bottom(), gear::ink(cx, 0.06));
                }
            }
            p.add(gear::wire(lk, 1.0 * m.t(), gear::ink(cx, 0.75)));
            p.add(gear::wire(lb, 1.2 * m.t(), picture::bright(ink)));
            words(
                f.left() + m.u(1.6),
                f.top() + m.u(0.4),
                "KICK",
                gear::ink(cx, 0.8),
            );
            words(
                f.left() + 0.62 * f.width(),
                f.top() + m.u(0.4),
                "BASS",
                picture::bright(ink),
            );
        }
        2 => {
            beats(2);
            let x = mid();
            let (c, half) = (f.center().y, 0.48 * f.height());
            for (v, t) in [(1.0, "0"), (0.5, "-6"), (-0.5, "")] {
                bar(
                    f.left(),
                    f.width(),
                    c - half * v,
                    c - half * v + px,
                    gear::ink(cx, 0.08),
                );
                gear::label(
                    p,
                    cx,
                    Rect::from_min_size(
                        pos2(f.right() - m.u(0.9), c - half * v),
                        vec2(m.u(0.8), m.u(0.4)),
                    ),
                    Align2::RIGHT_CENTER,
                    t,
                    6,
                    gear::ink(cx, 0.4),
                );
            }
            // Two turns a beat are shown whole: a line through every sample there is a place for, with soft edges, and the
            // body of the wave under it. Where many samples share a place the line has their highest and lowest.
            let per = 3.0;
            let n = (f.width() * per) as usize;
            let trace = |x: &[f32], by: f32| {
                let mut line: Vec<Pos2> = Vec::new();
                for s in 0..n {
                    let (a, z) = (BEAT + s * (BEAT / 2) / n, BEAT + (s + 1) * (BEAT / 2) / n);
                    let at = f.left() + s as f32 / per;
                    let part = &x[a..z.max(a + 1)];
                    let (l, h) = part
                        .iter()
                        .fold((f32::MAX, f32::MIN), |m, v| (m.0.min(*v), m.1.max(*v)));
                    let y = |v: f32| c - half * (by * v).clamp(-1.0, 1.0);
                    let up = part[0] <= part[part.len() - 1];
                    let (one, two) = if up { (l, h) } else { (h, l) };
                    line.push(pos2(at, y(one)));
                    if h - l > 0.02 {
                        line.push(pos2(at, y(two)));
                    }
                }
                line
            };
            let body = |line: &[Pos2], c0: Color32| {
                let mut mesh = egui::Mesh::default();
                for q in line {
                    let far = ((q.y - c).abs() / half).min(1.0);
                    mesh.colored_vertex(*q, c0.gamma_multiply(0.22 + 0.55 * far));
                    mesh.colored_vertex(pos2(q.x, c), c0.gamma_multiply(0.05));
                }
                for k in 1..line.len() as u32 {
                    mesh.add_triangle(2 * k - 2, 2 * k - 1, 2 * k);
                    mesh.add_triangle(2 * k - 1, 2 * k, 2 * k + 1);
                }
                p.add(mesh);
            };
            let k = trace(&SOUND.kick, 1.0);
            body(&k, gear::ink(cx, 0.5));
            p.add(gear::wire(k, 0.7 * m.t(), gear::ink(cx, 0.4)));
            let own = trace(&x, 1.3);
            body(&own, ink);
            p.add(gear::wire(own, 0.8 * m.t(), ink));
            words(
                f.left() + m.u(1.6),
                f.top() + m.u(0.4),
                "KICK",
                gear::ink(cx, 0.6),
            );
        }
        3 => {
            let lufs = |v: f32| f.bottom() - ((v + 30.0) / 34.0).clamp(0.0, 1.0) * f.height();
            for (k, t) in ["-30 s", "-20 s", "-10 s"].iter().enumerate() {
                mark(f.left() + m.u(0.7) + k as f32 * f.width() / 3.0, t);
            }
            mark(f.right() - m.u(0.6), "NOW");
            // Where the loudness should be: a band to stay in, nothing to read.
            let (top, low) = (lufs(-7.0), lufs(-10.0));
            bar(f.left(), f.width(), top, low, GOOD.gamma_multiply(0.22));
            for y in [top, low] {
                bar(f.left(), f.width(), y, y + px, GOOD.gamma_multiply(0.7));
            }
            let n = f.width() as usize;
            let mut line = Vec::new();
            for k in 0..n {
                let t = k as f32 / n as f32;
                // A break: it gets quieter and comes back louder than before.
                let soft = |a: f32| 1.0 / (1.0 + (-(t - a) * 60.0).exp());
                let quiet = -8.0 * (soft(0.34) - soft(0.52)) + 3.6 * soft(0.72);
                let v = -9.4 + quiet + 0.5 * (t * 19.0).sin() + 0.25 * (t * 47.0).sin();
                let x = f.left() + k as f32;
                bar(x, 1.0, lufs(v), f.bottom(), ink.gamma_multiply(0.34));
                if v > -7.0 {
                    bar(x, 1.0, lufs(v), lufs(-7.0), BAD);
                }
                line.push(pos2(x, lufs(v)));
            }
            p.add(gear::wire(line, 1.0 * m.t(), ink));
            words(
                f.left() + m.u(1.6),
                0.5 * (top + low),
                "CLUB LEVEL",
                gear::mix(GOOD, Color32::WHITE, 0.4),
            );
            words(
                f.right() - m.u(1.6),
                f.top() + m.u(0.4),
                "TOO LOUD",
                gear::mix(BAD, Color32::WHITE, 0.3),
            );
        }
        _ => {
            // Seen from the front: left is left, the lows are below. How far the shape reaches says how wide it is there,
            // how bright it is how loud. One soft body of light, no bars: it is a thing to look at, not to count.
            let n = 200;
            let [l, r] = &SOUND.bass;
            let side: Vec<f32> = l.iter().zip(r).map(|(a, b)| 0.5 * (a - b)).collect();
            let (mid, side) = (levels(&mid(), n), levels(&side, n));
            let (c, half) = (f.center().x, 0.5 * f.width());
            // Round over a third of an octave and more, or the partials make it ragged.
            let soft = |x: &dyn Fn(usize) -> f32, k: usize, by: f32| {
                let (mut sum, mut all) = (0.0, 0.0);
                for j in 0..n {
                    let g = (-0.5 * ((j as f32 - k as f32) / by).powi(2)).exp();
                    sum += g * x(j);
                    all += g;
                }
                sum / all
            };
            let power = |x: &[f32], k: usize| soft(&|j| 10f32.powf(x[j] / 10.0), k, 5.0);
            let raw: Vec<(f32, f32)> = (0..n)
                .map(|k| {
                    let (a, b) = (power(&mid, k), power(&side, k));
                    let there = ((db(a + b) + 62.0) / 38.0).clamp(0.0, 1.0);
                    (b.sqrt() / (a.sqrt() + b.sqrt()), there)
                })
                .collect();
            let shape: Vec<(f32, f32)> = (0..n)
                .map(|k| {
                    let wide = soft(&|j| raw[j].0, k, 6.0).max(0.018);
                    (wide, soft(&|j| raw[j].1, k, 4.0))
                })
                .collect();
            let y = |k: usize| f.bottom() - (k as f32 + 0.5) / n as f32 * f.height();
            // The room it stands in: a few thin lines of pitch, and where mono begins to lose, dotted.
            for hz in [100.0f32, 1000.0, 10_000.0] {
                let at = f.bottom() - (hz / 20.0).log(1000.0) * f.height();
                bar(f.left(), f.width(), at, at + px, gear::ink(cx, 0.07));
            }
            bar(c, px, f.top(), f.bottom(), gear::ink(cx, 0.16));
            for s in [-0.5f32, 0.5] {
                let mut at = f.top();
                while at < f.bottom() {
                    bar(
                        c + s * half,
                        px,
                        at,
                        (at + m.u(0.07)).min(f.bottom()),
                        gear::ink(cx, 0.28),
                    );
                    at += m.u(0.17);
                }
            }
            // Past the dots it turns to red, little by little.
            let tone = |x: f32| {
                let t = ((x - 0.42) / 0.3).clamp(0.0, 1.0);
                gear::mix(ink, BAD, t * t * (3.0 - 2.0 * t))
            };
            let across = 24;
            let mut mesh = egui::Mesh::default();
            for (k, (wide, there)) in shape.iter().enumerate() {
                for q in 0..=2 * across {
                    let u = q as f32 / across as f32 - 1.0;
                    // Bright down the middle, and once more at the edge, as glass has it.
                    let core = (-(u * u) * 5.0).exp();
                    let edge = u.abs().powi(6);
                    let light = (0.3 + 0.5 * core + 0.2 * edge) * (0.3 + 0.7 * there);
                    mesh.colored_vertex(
                        pos2(c + u * wide * half, y(k)),
                        tone(wide * u.abs()).gamma_multiply(light),
                    );
                }
            }
            let row = 2 * across as u32 + 1;
            for k in 0..n as u32 - 1 {
                for q in 0..row - 1 {
                    let a = k * row + q;
                    mesh.add_triangle(a, a + 1, a + row);
                    mesh.add_triangle(a + 1, a + row, a + row + 1);
                }
            }
            p.add(mesh);
            for s in [-1.0, 1.0] {
                for k in 1..n {
                    let ((a, t), (b, _)) = (shape[k - 1], shape[k]);
                    p.line_segment(
                        [
                            pos2(c + s * a * half, y(k - 1)),
                            pos2(c + s * b * half, y(k)),
                        ],
                        egui::Stroke::new(0.55 * m.t(), tone(a).gamma_multiply(0.25 + 0.75 * t)),
                    );
                }
            }
            let small = |x: f32, at: f32, t: &str, c: Color32| {
                let rect = Rect::from_center_size(pos2(x, at), vec2(m.u(1.4), m.u(0.4)));
                gear::label(p, cx, rect, Align2::CENTER_CENTER, t, 6, c);
            };
            for (hz, t) in [(100.0f32, "100"), (1000.0, "1K"), (10_000.0, "10K")] {
                let at = f.bottom() - (hz / 20.0).log(1000.0) * f.height();
                small(f.left() + m.u(0.4), at - m.u(0.2), t, gear::ink(cx, 0.5));
            }
            small(
                f.right() - m.u(0.95),
                f.bottom() - m.u(0.3),
                "TOO WIDE",
                gear::mix(BAD, Color32::WHITE, 0.15),
            );
            mark(f.left() + m.u(0.7), "LEFT");
            mark(c, "CENTRE");
            mark(f.right() - m.u(0.7), "RIGHT");
        }
    }
    Vec::new()
}

/// The window and the groove of the display on `rect`.
pub(super) fn display_of(ui: &Ui, cx: &UiCtx, rect: Rect) -> (Rect, Rect) {
    let m = cx.m;
    let painter = ui.painter();
    gear::trough(painter, cx, rect);
    let plate = rect.shrink(m.u(0.1));
    let of = |t: f32| gear::mix(gear::shade(cx, -0.62), Color32::WHITE, t);
    gear::slab(painter, plate, m.u(0.22), of(0.075), of(0.05));
    gear::well(painter, cx, plate, m.u(0.22), m.u(0.09));
    let inner = rect.shrink(m.u(0.1)).shrink(m.u(0.13));
    let low = inner.with_min_y(inner.bottom() - m.u(0.56));
    let (window, groove) = (inner.with_max_y(low.top() - m.u(0.11)), low);
    for r in [window, groove] {
        picture::recess(painter, cx, r, m.u(0.15));
    }
    (window, groove)
}

#[test]
fn drafts_of_the_new_analyzer() {
    let meet = &*MEET;
    println!(
        "now {} flipped {} both {} ms best {:?}",
        meet.now, meet.flipped, meet.long_ms, meet.best
    );
    let panel = panel();
    for (k, name) in PAGES.iter().enumerate() {
        let mut module = ModuleInstance::new(26, 1);
        PREVIEW_FLAGS.with(|p| *p.borrow_mut() = vec![(PAGE, k)]);
        let name = format!("draft_analyzer_{}", name.to_lowercase());
        render_card(&name, &mut module, "Analyzer", BLOCK, None, Some(&panel));
        PREVIEW_FLAGS.with(|p| p.borrow_mut().clear());
    }
}
