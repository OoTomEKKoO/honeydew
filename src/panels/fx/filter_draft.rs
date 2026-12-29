//! DRAFT of the new filter's card, for a picture only.

use eframe::egui::{Align2, Color32, Id, Mesh, Rect, Shape, Ui, pos2, vec2};
use honeydew_audio::dual_filter as d;
use honeydew_audio::filter_models::{self as f, Run, Setup};

use crate::metrics::FontSize;
use crate::panels::build::*;
use crate::panels::{Ink, PanelState};
use crate::song::ModuleInstance;
use crate::ui::UiCtx;
use crate::ui::widgets::gear::{self, Key};
use crate::ui::widgets::pick;

pub const STATE: &str = "filter draft";
const SR: f32 = 48_000.0;
const GAP: f32 = 0.1;
const TOP: f32 = 24.0;
const BOTTOM: f32 = -48.0;

pub static NOW: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
type Spectrum = Vec<(f32, f32)>;
static KEPT: std::sync::Mutex<Vec<(String, Spectrum, Spectrum)>> =
    std::sync::Mutex::new(Vec::new());

fn state(_: &PanelState) -> usize {
    NOW.load(std::sync::atomic::Ordering::Relaxed)
}

fn row_of(base: u32, of: [(&'static str, usize); 6]) -> Part {
    hstack((0u32..).zip(of).map(|(k, (label, p))| {
        knob(base + k, label)
            .label_ink(Ink::TextMuted)
            .font(FontSize::Pt8)
            .ink(Ink::Channel)
            .value_text()
            .margins(0.05, 0.05, 0.0, 0.05)
            .p(p)
    }))
}

pub(in crate::panels) fn panel() -> Panel {
    let main = |fourth| {
        [
            ("CUTOFF", d::CUTOFF),
            ("RESO", d::RES),
            (fourth, d::VAR1),
            ("DRIVE", d::DRIVE),
            ("STEREO", d::PAN),
            ("LEVEL", d::LEVEL),
        ]
    };
    let env = [
        ("AMOUNT", d::ENV_AMOUNT),
        ("ATTACK", d::ATTACK),
        ("DECAY", d::DECAY),
        ("SUSTAIN", d::SUSTAIN),
        ("RELEASE", d::RELEASE),
        ("KEY", d::KEY),
    ];
    let rows = [main("MORPH"), env, main("VOWEL"), main("DAMP")];
    let rows = (rows.into_iter().enumerate())
        .map(|(k, r)| layer([row_of(100 + 10 * k as u32, r)]).show(Show::Flag(STATE, k)));
    let row = |id, draw: Draw, h: f32| {
        display(id)
            .draw(draw)
            .h(Size::U(h))
            .margins(0.0, 0.0, GAP, 0.0)
    };
    Panel::new(vstack([vstack([
        display(2)
            .draw(window)
            .h(Size::Flex(1.0))
            .margins(0.0, 0.0, GAP, 0.0),
        row(1, upper, 1.5),
        layer(rows).h(Size::U(3.45)).margins(0.0, 0.0, GAP, 0.0),
        display(3).draw(lower).h(Size::U(1.45)),
    ])
    .margins(0.08, 0.12, -0.32, 0.12)]))
}

const TYPES: [&str; 4] = ["LOW PASS", "LOW PASS", "VOWEL", "COMB"];
const SOUND: [&str; 4] = ["LADDER", "ACID", "CLEAN", "WARM"];

fn upper(
    ui: &mut Ui,
    cx: &UiCtx,
    id: Id,
    rect: Rect,
    _: &mut ModuleInstance,
    st: &mut PanelState,
    ink: Color32,
) -> Vec<usize> {
    let k = state(st);
    let (left, right) = rect.split_left_right_at_x(rect.left() + 0.36 * rect.width());
    let (mid, right) = right.split_left_right_at_x(right.left() + 0.5 * right.width());
    pick::pick(
        ui,
        cx,
        (id.with(1), left.with_max_x(left.right() - cx.m.u(GAP))),
        "TYPE",
        &TYPES,
        k,
        ink,
    );
    pick::pick(
        ui,
        cx,
        (id.with(2), mid.with_max_x(mid.right() - cx.m.u(GAP))),
        "CHARACTER",
        &SOUND,
        k,
        ink,
    );
    let on = |p: bool| p.then_some(ink);
    gear::rail(
        ui,
        cx,
        id,
        right,
        &[
            Key::new("FILTER", on(k != 1)),
            Key::new("ENVELOPE", on(k == 1)),
        ],
    );
    Vec::new()
}

fn lower(
    ui: &mut Ui,
    cx: &UiCtx,
    id: Id,
    rect: Rect,
    _: &mut ModuleInstance,
    st: &mut PanelState,
    ink: Color32,
) -> Vec<usize> {
    let words: &[(&str, bool)] = match state(st) {
        2 => &[
            ("A", false),
            ("E", true),
            ("I", false),
            ("O", false),
            ("U", false),
        ],
        3 => &[("PLUS", true), ("MINUS", false)],
        _ => &[("12 dB", false), ("24 dB", true), ("48 dB", false)],
    };
    let keys: Vec<Key> = words
        .iter()
        .map(|(w, on)| Key::new(w, on.then_some(ink)))
        .collect();
    gear::rail(ui, cx, id, rect, &keys);
    Vec::new()
}

fn at(r: Rect, hz: f32, db: f32) -> eframe::egui::Pos2 {
    let x = (hz / 20.0).ln() / 1000.0_f32.ln();
    pos2(
        r.left() + x * r.width(),
        r.top() + ((TOP - db) / (TOP - BOTTOM)).clamp(0.0, 1.0) * r.height(),
    )
}

fn window(
    ui: &mut Ui,
    cx: &UiCtx,
    _: Id,
    rect: Rect,
    module: &mut ModuleInstance,
    st: &mut PanelState,
    ink: Color32,
) -> Vec<usize> {
    let (m, k, p) = (cx.m, state(st), &module.params);
    st.flags.insert(STATE, k);
    gear::glass(ui.painter(), cx, rect, m.u(0.24));
    let r = rect
        .shrink2(vec2(m.u(0.12), m.u(0.16)))
        .with_max_y(rect.bottom() - m.u(0.62));
    let painter = ui.painter().with_clip_rect(rect.shrink(m.u(0.06)));
    let hz = d::cutoff_hz(p[d::CUTOFF]);
    let q = d::q_of(p[d::RES]);
    let setup = |hz: f32| match k {
        2 => f::build(f::FORMANT, 1000.0, p[d::RES], 0.25, SR, 2400.0),
        3 => f::build(f::COMB, hz, p[d::RES], 0.0, SR, 2400.0),
        _ => Setup::Series([
            d::Coefs::new(0, hz, q, 0.0, SR),
            d::Coefs::new(0, hz, 0.707, 0.0, SR),
        ]),
    };
    let now = setup(hz);
    let gain = |hz: f32| {
        let c = now.response(hz, SR);
        10.0 * (c.0 * c.0 + c.1 * c.1).max(1e-12).log10()
    };
    // What comes in (a saw of 55 Hz) and what really goes out, run through the filter.
    let (base, n) = (55.0_f32, 48_000 / 5);
    let push = 1.0 + 6.0 * p[d::DRIVE];
    let name = format!("{k} {hz} {q} {push}");
    let found = KEPT
        .lock()
        .unwrap()
        .iter()
        .find(|e| e.0 == name)
        .map(|e| (e.1.clone(), e.2.clone()));
    let (dry, wet) = found.unwrap_or_else(|| {
        let mut run = Run::new(2400);
        let (mut dry, mut wet) = (Vec::new(), Vec::new());
        for t in 0..3 * n {
            let ph = t as f32 / SR * base;
            let x: f32 = (1..220)
                .map(|h| (std::f32::consts::TAU * (ph * h as f32).fract()).sin() / h as f32)
                .sum::<f32>()
                * 0.5;
            let y = run.process(&now, x);
            let y = if push > 1.0 {
                (y * push).tanh() / push.powf(0.6)
            } else {
                y
            };
            if t >= 2 * n {
                dry.push(x);
                wet.push(y);
            }
        }
        let level = |of: &[f32], h: usize| {
            let w = std::f32::consts::TAU * h as f32 * base / SR;
            let (a, b) = of.iter().enumerate().fold((0.0, 0.0), |(a, b), (t, v)| {
                let (s, c) = ((w * t as f32) % std::f32::consts::TAU).sin_cos();
                (a + v * c, b + v * s)
            });
            // 3 dB an octave up, as spectra are shown.
            20.0 * (2.0 * (a * a + b * b).sqrt() / of.len() as f32)
                .max(1e-6)
                .log10()
                + 10.0 * (h as f32).log10()
                - 6.0
        };
        let spectrum = |of: &[f32]| -> Vec<(f32, f32)> {
            (1..300).map(|h| (h as f32 * base, level(of, h))).collect()
        };
        (spectrum(&dry), spectrum(&wet))
    });
    KEPT.lock().unwrap().push((name, dry.clone(), wet.clone()));
    let floor = r.bottom();
    let fill = |v: &[(f32, f32)], c: Color32| {
        let mut mesh = Mesh::default();
        let mut all = vec![(24.0, BOTTOM), (40.0, v[0].1 - 14.0)];
        all.extend_from_slice(v);
        for (i, (hz, db)) in all.iter().enumerate() {
            let top = at(r, *hz, *db);
            mesh.colored_vertex(top, c);
            mesh.colored_vertex(pos2(top.x, floor), c);
            if i > 0 {
                let k = 2 * i as u32;
                mesh.add_triangle(k - 2, k - 1, k);
                mesh.add_triangle(k - 1, k + 1, k);
            }
        }
        painter.add(Shape::mesh(mesh));
    };
    let gray = Color32::from_gray(150);
    fill(&dry, gray.gamma_multiply(0.26));
    // What DRIVE adds over what the filter alone would let through.
    let warm = Color32::from_rgb(206, 116, 74);
    if push > 1.0 {
        fill(&wet, warm.gamma_multiply(0.75));
    }
    let plain: Vec<_> = dry
        .iter()
        .zip(&wet)
        .map(|(a, b)| (a.0, (a.1 + gain(a.0)).min(b.1)))
        .collect();
    fill(&plain, gear::mix(ink, Color32::from_gray(18), 0.62));
    for (v, word) in [(100.0, "100"), (1000.0, "1K"), (10_000.0, "10K")] {
        let x = at(r, v, 0.0).x;
        painter.rect_filled(
            Rect::from_x_y_ranges(x..=x + 0.5 * m.t(), r.y_range()),
            0.0,
            gear::grid(cx, Color32::WHITE, 0.09),
        );
        gear::label(
            &painter,
            cx,
            Rect::from_center_size(pos2(x, rect.bottom() - m.u(0.34)), vec2(m.u(2.0), m.u(0.4))),
            Align2::CENTER_CENTER,
            word,
            6,
            gear::ink(cx, 0.45),
        );
    }
    let y = at(r, 100.0, 0.0).y;
    painter.rect_filled(
        Rect::from_x_y_ranges(r.x_range(), y..=y + 0.5 * m.t()),
        0.0,
        gear::grid(cx, Color32::WHITE, 0.14),
    );
    // Where the envelope takes it.
    let peak = hz * (d::ENV_OCTAVES * (2.0 * p[d::ENV_AMOUNT] - 1.0)).exp2();
    if k == 1 {
        let there = setup(peak);
        let line = (0..=400)
            .map(|i| {
                let v = 20.0 * 1000.0_f32.powf(i as f32 / 400.0);
                let c = there.response(v, SR);
                at(r, v, 10.0 * (c.0 * c.0 + c.1 * c.1).max(1e-12).log10())
            })
            .filter(|p| p.y < floor)
            .collect();
        painter.add(gear::wire(line, 1.2 * m.t(), ink.gamma_multiply(0.45)));
        let span = Rect::from_x_y_ranges(
            at(r, hz, 0.0).x..=at(r, peak, 0.0).x,
            floor - 1.5 * m.t()..=floor,
        );
        painter.rect_filled(span, 0.0, ink.gamma_multiply(0.8));
    }
    // Where its teeth stand closer than a finger's breadth of the line, what lies between their tops and feet.
    let w = gear::mix(ink, Color32::WHITE, 0.35);
    let dense = if k == 3 {
        (hz * 9.0).min(20_000.0)
    } else {
        20_000.0
    };
    let line = (0..=1400)
        .map(|i| 20.0 * (dense / 20.0).powf(i as f32 / 1400.0))
        .map(|v| at(r, v, gain(v)))
        .filter(|p| p.y < floor)
        .collect();
    painter.add(gear::wire(line, 2.0 * m.t(), w));
    if k == 3 {
        let (top, foot) = (at(r, dense, gain(hz)), at(r, dense, gain(hz * 1.5)));
        painter.rect_filled(
            Rect::from_min_max(top, pos2(r.right(), foot.y)),
            0.0,
            w.gamma_multiply(0.35),
        );
    }
    if k != 2 {
        let c = at(r, hz, gain(hz));
        gear::grip(&painter, cx, c, m.u(0.24), None);
    }
    let word = match k {
        2 => "E".to_owned(),
        1 => format!("{:.0} HZ  >  {:.1} KHZ", hz, peak / 1000.0),
        _ => format!("{:.0} HZ   {:+.0} DB", hz, gain(hz)),
    };
    let head = Rect::from_min_max(
        rect.min + vec2(m.u(0.35), m.u(0.15)),
        pos2(rect.right() - m.u(0.35), rect.top() + m.u(0.75)),
    );
    gear::label(
        &painter,
        cx,
        head,
        Align2::RIGHT_CENTER,
        &word,
        8,
        gear::ink(cx, 0.85),
    );
    Vec::new()
}
