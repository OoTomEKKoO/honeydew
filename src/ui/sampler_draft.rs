//! Drafts of the one big sampler for the picture rig alone (owner, 28.12.): five ways to play a sound, slices, zones and
//! the voice behind them, on one card in the rack. Drawn with the app's own metal and knobs; nothing works yet.

use std::cell::Cell;
use std::f32::consts::TAU;

use eframe::egui::{self, Align2, Color32, Id, Painter, Pos2, Rect, Stroke, Ui, pos2, vec2};

use crate::theme::{Accent, Tint};
use crate::ui::widgets::gear::{self, Key};
use crate::ui::widgets::{Control, Modulation, h_slider, knob};
use crate::ui::{UiCtx, mod_draft};

thread_local! {
    /// 0: nothing. 1 … 5: the ways to play (repitch, cycles, texture, spectral, grains). 6: slices. 7: zones.
    /// 11 … 18: with the row of sources ([`mod_draft`]): closed, a source open, held, a motion, a knob's sources, the kinds;
    /// then the window while the cutoff and the grains' size are turned.
    pub(crate) static DRAFT: Cell<u8> = const { Cell::new(0) };
    /// The picture's part over the card.
    static OVER: Cell<u8> = const { Cell::new(0) };
}

const MODES: [&str; 5] = ["REPITCH", "CYCLES", "TEXTURE", "SPECTRAL", "GRAINS"];

/// What the ways to play have of their own: five knobs, and the characters they come in.
type Own = (
    [(&'static str, f32, &'static str); 5],
    &'static [&'static str],
);

fn own(mode: usize) -> Own {
    match mode {
        0 => (
            [
                ("SPEED", 0.5, "100 %"),
                ("DRIVE", 0.34, "34"),
                ("WOBBLE", 0.18, "18"),
                ("AGE", 0.26, "26"),
                ("TUNE FIX", 0.7, "70"),
            ],
            &["CLEAN", "TAPE", "12 BIT"],
        ),
        1 => (
            [
                ("POSITION", 0.42, "42 %"),
                ("SPEED", 0.24, "24 %"),
                ("WIDTH", 0.5, "50"),
                ("PHASE MOD", 0.3, "30"),
                ("ODD / EVEN", 0.62, "+12"),
            ],
            &["PURE", "SYNC", "FOLD"],
        ),
        2 => (
            [
                ("SPEED", 0.32, "32 %"),
                ("SIZE", 0.46, "90 ms"),
                ("SCATTER", 0.28, "28"),
                ("FORMANT", 0.5, "0"),
                ("WIDTH", 0.66, "66"),
            ],
            &["SMOOTH", "ROUGH", "BEATS"],
        ),
        3 => (
            [
                ("SPEED", 0.12, "12 %"),
                ("FORMANT", 0.62, "+3"),
                ("BEND", 0.4, "-10"),
                ("BLUR", 0.35, "35"),
                ("TO SCALE", 0.8, "80"),
            ],
            &["ECO", "FINE", "BEST"],
        ),
        _ => (
            [
                ("DENSITY", 0.62, "48"),
                ("SIZE", 0.36, "70 ms"),
                ("SPREAD", 0.44, "44"),
                ("PITCH RND", 0.3, "7"),
                ("REVERSE", 0.25, "25 %"),
            ],
            &["CLOUD", "BEATS", "NOTES"],
        ),
    }
}

/// How loud the made-up sample is at `x` (0 … 1): eight hits, each falling.
fn loud(x: f32) -> f32 {
    let at = x * 8.0;
    let hit = at.floor();
    let top = [1.0, 0.45, 0.8, 0.5, 0.95, 0.38, 0.72, 0.6][hit.clamp(0.0, 7.0) as usize];
    let fall = (-at.fract() * 2.6).exp();
    let grain = (x * 7919.3).sin() * 0.5 + 0.5;
    top * (0.12 + 0.88 * fall) * (0.62 + 0.38 * grain)
}

/// The sample over `r`, `ink` by the place in it.
fn wave(painter: &Painter, cx: &UiCtx, r: Rect, ink: impl Fn(f32) -> Color32) {
    let step = cx.m.u(gear::WAVE_STEP);
    let n = (r.width() / step) as usize;
    for k in 0..n {
        let x = (k as f32 + 0.5) / n as f32;
        let v = loud(x);
        let at = r.left() + x * r.width();
        let mid = (r.center().y, 0.5 * r.height());
        gear::wave_bar(painter, (at, step), mid, (-0.86 * v, v), ink(x));
    }
}

fn text(painter: &Painter, cx: &UiCtx, r: Rect, align: Align2, word: &str, pt: u8, ink: Color32) {
    gear::label(painter, cx, r, align, word, pt, ink);
}

/// A line of the window with a small flag at its top.
fn flag(painter: &Painter, cx: &UiCtx, x: f32, r: Rect, word: &str, ink: Color32) {
    let m = cx.m;
    let line = Rect::from_x_y_ranges(x - 0.5 * m.t()..=x + 0.5 * m.t(), r.y_range());
    painter.rect_filled(line, 0.0, ink);
    let w = gear::width(painter, cx, word, 6.0) + m.u(0.24);
    let tag = Rect::from_min_size(pos2(x, r.top()), vec2(w, m.u(0.5)));
    painter.rect_filled(tag, m.u(0.06), ink);
    text(
        painter,
        cx,
        tag,
        Align2::CENTER_CENTER,
        word,
        6,
        Color32::from_black_alpha(220),
    );
}

/// The draft asked for: the rack with the sampler in it, over everything between the head and the transport.
pub(crate) fn show(ctx: &egui::Context, cx: &UiCtx) {
    let which = DRAFT.get();
    if which == 0 {
        return;
    }
    let free = crate::ui::main_screen::deck::free(ctx).unwrap_or(ctx.content_rect());
    let area = egui::Area::new(Id::new("sampler draft")).order(egui::Order::Foreground);
    area.fixed_pos(free.min).show(ctx, |ui| {
        ui.set_clip_rect(ctx.content_rect());
        let (base, over) = match which {
            11 | 18 => (5, which),
            12..=17 => (1, which),
            _ => (which, 0),
        };
        OVER.set(over);
        card(ui, cx, free, base);
        match over {
            0 => {}
            12 => mod_draft::source(ui, cx, free, 0),
            14 => mod_draft::source(ui, cx, free, 3),
            15 => mod_draft::moved_by(ui, cx, free),
            16 => mod_draft::kinds(ui, cx, free),
            _ => {}
        }
        if over > 0 {
            let open = [(12, 0), (14, 3)].iter().find(|o| o.0 == over).map(|o| o.1);
            mod_draft::row(ui, cx, free, open, (over == 13).then_some(0));
        }
    });
}

fn card(ui: &mut Ui, cx: &UiCtx, free: Rect, which: u8) {
    let m = cx.m;
    let over = OVER.get();
    let free = match over {
        0 => free,
        _ => free.with_max_y(free.bottom() - m.u(mod_draft::ROW)),
    };

    let light = gear::tint(cx, Tint::Coral);
    let mode = match which {
        1..=5 => which as usize - 1,
        6 => 0,
        _ => 0,
    };
    let painter = ui.painter().clone();
    let painter = &painter;
    gear::metal(painter, cx, free, (0.1, 0.02));
    gear::joint(painter, cx, free.x_range(), free.top());
    let row = Rect::from_min_size(free.min, vec2(free.width(), m.u(1.95))).shrink(m.u(0.16));
    let keys = [
        Key::new("Sampler", Some(light)),
        Key::new("Phaser", None),
        Key::new("Sting", None),
        Key::new("+", None),
    ];
    gear::rail(ui, cx, Id::new("smp rack"), row, &keys);
    let bed = free.with_min_y(row.bottom() + m.u(0.1)).shrink(m.u(0.16));
    gear::glass(painter, cx, bed, m.u(0.3));
    let plate = bed.shrink(m.u(0.06));
    gear::plate(painter, cx, plate, m.u(0.28));
    let room = plate.shrink2(vec2(m.u(0.16), m.u(0.1)));
    let mut top = room.top();
    let mut strip = |h: f32, gap: f32| {
        let r = Rect::from_x_y_ranges(room.x_range(), top..=top + m.u(h));
        top = r.bottom() + m.u(gap);
        r
    };
    let on = |yes: bool| yes.then_some(light);
    let mid = Align2::CENTER_CENTER;

    // The card's head: its lamp, its name, the preset, the volume.
    let head = strip(1.5, 0.1);
    let lamp = pos2(head.left() + m.u(0.4), head.center().y);
    gear::lamp(painter, cx, lamp, true, light);
    let name = head.with_min_x(head.left() + m.u(1.0));
    let ink = gear::engraved(cx, 0.95);
    text(painter, cx, name, Align2::LEFT_CENTER, "Sampler", 12, ink);
    let preset = Rect::from_center_size(
        head.center() + vec2(m.u(1.2), 0.0),
        vec2(m.u(6.0), m.u(1.2)),
    );
    text(
        painter,
        cx,
        preset,
        mid,
        "<   Dusty Break   >",
        9,
        gear::engraved(cx, 0.8),
    );
    let c = Control {
        gear: true,
        ..Control::new(
            Id::new("smp vol"),
            head.with_min_x(head.right() - m.u(4.6)),
            "VOL",
            light,
            0.7,
        )
    };
    h_slider(ui, cx, &c, &mut 0.7, |_| "0".to_owned());

    // How it plays.
    let keys: Vec<Key> = MODES
        .iter()
        .enumerate()
        .map(|(k, w)| Key::new(w, on(k == mode)))
        .collect();
    gear::rail(ui, cx, Id::new("smp mode"), strip(1.5, 0.12), &keys);

    let window = strip(if matches!(over, 12 | 14) { 7.2 } else { 10.6 }, 0.14);
    gear::glass(painter, cx, window, m.u(0.24));
    sample(painter, cx, window, which, mode, light);

    // What the window does, one tap each.
    let keys = [
        ("LOOP", which != 6),
        ("SLICE", which == 6),
        ("REVERSE", false),
        ("FREEZE", which == 4),
        ("TO BEAT", which == 1),
        ("KEY", which != 6),
    ]
    .map(|(w, yes)| Key::new(w, on(yes)));
    gear::rail(ui, cx, Id::new("smp keys"), strip(1.4, 0.12), &keys);

    let cells: &[(&str, &str)] = match which {
        6 => &[
            ("CUT AT", "HITS"),
            ("SENSE", "72 %"),
            ("SLICES", "8"),
            ("PLAY", "ONE SHOT"),
            ("CHOKE", "GRP 1"),
            ("ORDER", "KEYS"),
        ],
        7 => &[
            ("KEYS", "C3-B3"),
            ("VELOCITY", "80-127"),
            ("ROOT", "F3"),
            ("ROUND", "2 OF 3"),
            ("GROUP", "HARD"),
            ("FADE", "4 KEYS"),
        ],
        _ => &[
            ("ROOT", "D#3"),
            ("TEMPO", "92"),
            ("LOOP", "PING"),
            ("RELEASE", "PLAY ON"),
            ("VOICES", "8"),
            ("GLIDE", "40 ms"),
        ],
    };
    let row = strip(1.7, 0.16);
    gear::glass(painter, cx, row, m.u(0.24));
    for (k, (r, (cap, value))) in gear::key_rects(row, &vec![1.0; cells.len()])
        .into_iter()
        .zip(cells)
        .enumerate()
    {
        if k > 0 {
            let line = [
                pos2(r.left(), r.top() + 0.24 * r.height()),
                pos2(r.left(), r.bottom() - 0.24 * r.height()),
            ];
            painter.line_segment(line, Stroke::new(m.t() * 0.4, gear::ink(cx, 0.16)));
        }
        let (up, low) = r
            .shrink2(vec2(0.0, 0.1 * r.height()))
            .split_top_bottom_at_fraction(0.44);
        text(painter, cx, up, mid, cap, 7, gear::ink(cx, 0.5));
        text(painter, cx, low, mid, value, 9, gear::ink(cx, 1.0));
    }

    // The way's own knobs, and beside them the character it comes in.
    let (knobs, kinds) = own(mode);
    let row = strip(4.1, 0.14);
    let left = row.with_max_x(row.right() - m.u(4.0));
    for (k, (r, (word, v, shown))) in gear::key_rects(left, &[1.0; 5])
        .into_iter()
        .zip(knobs)
        .enumerate()
    {
        dial(ui, cx, ("own", k), r, (word, v, shown), light, None);
    }
    let place = row
        .with_min_x(left.right() + m.u(0.1))
        .shrink2(vec2(0.0, m.u(0.05)));
    gear::glass(painter, cx, place, m.u(0.24));
    let h = place.height() / kinds.len() as f32;
    for (k, word) in kinds.iter().enumerate() {
        let r = Rect::from_min_size(place.min + vec2(0.0, h * k as f32), vec2(place.width(), h));
        let yes = k == 1;
        if yes {
            gear::raised(painter, cx, r.shrink(m.u(0.08)), Some(light));
        }
        let ink = gear::key_ink(cx, on(yes), 0.6);
        text(painter, cx, r, mid, word, 8, ink);
    }
    gear::groove(painter, cx, room.x_range(), top);
    let _ = &mut top;
    lower(
        ui,
        cx,
        Rect::from_min_max(pos2(room.left(), top + m.u(0.18)), room.max),
        which,
        light,
    );
}

/// One of the app's own knobs, its value under it.
fn dial(
    ui: &mut Ui,
    cx: &UiCtx,
    id: (&str, usize),
    r: Rect,
    (word, v, shown): (&str, f32, &str),
    ink: Color32,
    moved: Option<f32>,
) {
    let c = Control {
        gear: true,
        value_text: true,
        modulation: moved.map(|amount| Modulation {
            amount,
            color: Accent::Lfo.color(&cx.theme.colors),
            now: None,
            bipolar: true,
        }),
        label_color: Some(gear::engraved(cx, 0.9)),
        ..Control::new(Id::new(("smp", id)), r, word, ink, 0.0)
    };
    knob(ui, cx, &c, &mut { v }, |_| shown.to_owned());
}

/// The window: the sample, and what the way to play makes of it.
fn sample(painter: &Painter, cx: &UiCtx, window: Rect, which: u8, mode: usize, light: Color32) {
    let m = cx.m;
    let inner = window.shrink(m.u(0.2));
    let (head, rest) = inner.split_top_bottom_at_y(inner.top() + m.u(0.75));
    let dim = gear::ink(cx, 0.55);
    text(painter, cx, head, Align2::LEFT_CENTER, "CAPTURE", 8, dim);
    let name = "Break 04.wav   4 BARS   92 BPM";
    text(
        painter,
        cx,
        head,
        Align2::CENTER_CENTER,
        name,
        8,
        gear::ink(cx, 0.95),
    );
    text(painter, cx, head, Align2::RIGHT_CENTER, "LOAD", 8, dim);
    let field = rest
        .with_min_y(rest.top() + m.u(0.1))
        .with_max_y(rest.bottom() - m.u(1.0));
    let x = |f: f32| field.left() + f * field.width();
    let white = gear::ink(cx, 0.95);
    let yellow = gear::tint(cx, Tint::Ochre);
    let body = field.with_min_y(field.top() + m.u(0.6));
    for k in 1..16 {
        let r = Rect::from_x_y_ranges(
            x(k as f32 / 16.0)..=x(k as f32 / 16.0) + 0.5 * m.t(),
            body.y_range(),
        );
        painter.rect_filled(
            r,
            0.0,
            gear::grid(cx, Color32::WHITE, if k % 4 == 0 { 0.13 } else { 0.05 }),
        );
    }
    let (from, to) = (0.5, 0.875);
    match mode {
        1 => cycles(painter, cx, body, light),
        3 => partials(painter, cx, body, light),
        _ if which == 6 => slices(painter, cx, field, body, light),
        _ => {
            let part = if mode == 0 { 1.0 } else { 0.45 };
            wave(painter, cx, body, |f| match f {
                f if f < 0.02 => light.gamma_multiply(0.25),
                f if f < 0.31 => gear::mix(light, Color32::WHITE, 0.25).gamma_multiply(part),
                _ => light.gamma_multiply(part),
            });
            if mode >= 2 {
                grains(painter, cx, body, mode, light);
            }
            if mode == 0 {
                pitch(painter, cx, body);
            }
        }
    }
    if which != 6 && mode != 1 {
        if matches!(OVER.get(), 17 | 18) {
            return turned(painter, cx, window, OVER.get(), light);
        }
        flag(painter, cx, x(0.0), field, "START", white);
        flag(painter, cx, x(from), field, "LOOP", yellow);
        flag(painter, cx, x(to), field, "END", yellow);
        for (f, a) in [(0.31, 1.0), (0.66, 0.6)] {
            let r = Rect::from_x_y_ranges(x(f) - 0.6 * m.t()..=x(f) + 0.6 * m.t(), body.y_range());
            painter.rect_filled(r, 0.0, white.gamma_multiply(a));
        }
    }
    // The whole sample, and the part of it in the window.
    let map = rest.with_min_y(rest.bottom() - m.u(0.8));
    painter.rect_filled(map, m.u(0.1), Color32::from_white_alpha(8));
    wave(painter, cx, map.shrink2(vec2(0.0, m.u(0.1))), |_| {
        gear::ink(cx, 0.4)
    });
    let seen = map
        .with_min_x(map.left() + 0.12 * map.width())
        .with_max_x(map.right() - 0.3 * map.width());
    painter.rect_filled(seen, m.u(0.1), Color32::from_white_alpha(14));
    gear::rim(painter, cx, seen, m.u(0.12), m.u(0.05));
}

/// What the knob in the hand does, large in the window while it is turned: the cutoff over the sound's own spectrum, the
/// size of a grain as its shape.
fn turned(painter: &Painter, cx: &UiCtx, window: Rect, over: u8, light: Color32) {
    let m = cx.m;
    let r = window.shrink(m.u(0.14));
    painter.rect_filled(r, m.u(0.2), gear::floor(cx));
    let green = Accent::Filter.color(&cx.theme.colors);
    let field = r
        .shrink2(vec2(m.u(0.3), 0.0))
        .with_min_y(r.top() + m.u(1.9))
        .with_max_y(r.bottom() - m.u(0.9));
    let head = r
        .with_max_y(r.top() + m.u(1.5))
        .shrink2(vec2(m.u(0.3), 0.0));
    let (name, value, ink) = match over {
        17 => ("CUTOFF", "1.9 kHz", green),
        _ => ("SIZE", "70 ms", light),
    };
    text(
        painter,
        cx,
        head,
        Align2::LEFT_CENTER,
        name,
        9,
        gear::ink(cx, 0.7),
    );
    text(
        painter,
        cx,
        head,
        Align2::RIGHT_CENTER,
        value,
        14,
        gear::ink(cx, 1.0),
    );
    let y = |v: f32| field.bottom() - v.clamp(0.0, 1.0) * field.height();
    let step = m.u(gear::WAVE_STEP);
    let n = (field.width() / step) as usize;
    if over == 17 {
        let gain = |x: f32, at: f32| {
            let w = 1000f32.powf(x - at);
            let q: f32 = 2.6;
            let g = 1.0 / ((1.0 - w * w).powi(2) + (w / q).powi(2)).sqrt() / (1.0 + w * w);
            (20.0 * g.max(1e-4).log10() + 40.0) / 56.0
        };
        for k in 0..n {
            let x = (k as f32 + 0.5) / n as f32;
            let loud = (0.8 - 0.42 * x)
                * (0.62 + 0.38 * (x * 911.7).sin().abs())
                * (0.8 + 0.2 * (x * 23.0).sin());
            let open = loud.min(gain(x, 0.66));
            let c = field.left() + x * field.width();
            let bar = |v: f32| {
                Rect::from_x_y_ranges(c - 0.3 * step..=c + 0.3 * step, y(v)..=field.bottom())
            };
            painter.rect_filled(bar(loud), 0.0, light.gamma_multiply(0.22));
            painter.rect_filled(bar(open), 0.0, light.gamma_multiply(0.9));
        }
        let line = |at: f32| {
            (0..=160)
                .map(|q| q as f32 / 160.0)
                .map(|x| pos2(field.left() + x * field.width(), y(gain(x, at))))
                .collect()
        };
        // How far the LFO takes it, there and back.
        let violet = Accent::Lfo.color(&cx.theme.colors);
        for at in [0.52, 0.8] {
            painter.add(gear::wire(
                line(at),
                0.9 * m.t(),
                violet.gamma_multiply(0.7),
            ));
        }
        painter.add(gear::wire(line(0.66), 2.0 * m.t(), ink));
        for (x, word) in [(0.0, "20"), (0.233, "100"), (0.566, "1 k"), (0.9, "10 k")] {
            let at = Rect::from_min_size(
                pos2(field.left() + x * field.width(), field.bottom() + m.u(0.1)),
                vec2(m.u(2.0), m.u(0.7)),
            );
            text(
                painter,
                cx,
                at,
                Align2::LEFT_CENTER,
                word,
                7,
                gear::ink(cx, 0.5),
            );
        }
        return;
    }
    // Grains as long as they are now, each fading in and out, over the wave they are cut from.
    for (k, from) in [0.02, 0.2, 0.38, 0.56, 0.74].into_iter().enumerate() {
        let w = 0.24;
        let bell = |f: f32| (0.5 - 0.5 * (TAU * f).cos()).powf(0.7);
        for q in 0..n {
            let x = (q as f32 + 0.5) / n as f32;
            let f = (x - from) / w;
            if (0.0..1.0).contains(&f) {
                let v = 0.46 * bell(f) * (0.45 + 0.55 * (x * 611.0).sin().abs());
                let c = field.left() + x * field.width();
                let bar =
                    Rect::from_x_y_ranges(c - 0.3 * step..=c + 0.3 * step, y(0.5 + v)..=y(0.5 - v));
                painter.rect_filled(
                    bar,
                    0.0,
                    light.gamma_multiply(if k == 2 { 0.95 } else { 0.35 }),
                );
            }
        }
        for side in [1.0, -1.0] {
            let line = (0..=60).map(|q| q as f32 / 60.0).map(|f| {
                pos2(
                    field.left() + (from + w * f) * field.width(),
                    y(0.5 + side * 0.47 * bell(f)),
                )
            });
            let ink = if k == 2 {
                gear::ink(cx, 0.9)
            } else {
                light.gamma_multiply(0.5)
            };
            painter.add(gear::wire(
                line.collect(),
                if k == 2 { 1.6 } else { 0.8 } * m.t(),
                ink,
            ));
        }
    }
    let low = Rect::from_x_y_ranges(field.x_range(), field.bottom()..=r.bottom());
    text(
        painter,
        cx,
        low,
        Align2::CENTER_CENTER,
        "48 A SECOND, 3 AT ONCE",
        7,
        gear::ink(cx, 0.5),
    );
}

/// The pitch it hears in the sample, over the wave.
fn pitch(painter: &Painter, cx: &UiCtx, r: Rect) {
    let ink = Accent::Envelope.color(&cx.theme.colors);
    let notes = [0.62, 0.62, 0.74, 0.55, 0.62, 0.8, 0.74, 0.5];
    for (k, v) in notes.into_iter().enumerate() {
        let points = (2..=27).map(|q| {
            let f = q as f32 / 30.0;
            let y = v + 0.012 * (f * 40.0).sin() * f + 0.05 * (-f * 14.0).exp();
            pos2(
                r.left() + (k as f32 + f) / 8.0 * r.width(),
                r.bottom() - y * r.height(),
            )
        });
        painter.add(gear::wire(points.collect(), 1.4 * cx.m.t(), ink));
    }
}

/// The grains sounding now: each stands where it reads, as wide as it is long, as high as its pitch.
fn grains(painter: &Painter, cx: &UiCtx, r: Rect, mode: usize, light: Color32) {
    let m = cx.m;
    let (n, reach) = if mode == 2 { (9, 0.07) } else { (46, 0.2) };
    let band = Rect::from_x_y_ranges(
        r.left() + (0.31 - reach) * r.width()..=r.left() + (0.31 + reach) * r.width(),
        r.y_range(),
    );
    painter.rect_filled(band, 0.0, Color32::from_white_alpha(9));
    for k in 0..n {
        let dice = |s: f32| ((k as f32 + 1.0) * s).sin() * 43758.547 % 1.0;
        let (a, b, c) = (dice(12.9898), dice(78.233), dice(39.425).abs());
        let near = a * a.abs().sqrt();
        let w = m.u(if mode == 2 { 1.1 } else { 0.3 + 0.7 * c });
        let row = (b * 6.0).round() / 14.0;
        let at = pos2(
            r.left() + (0.31 + reach * near) * r.width(),
            r.center().y + row * r.height(),
        );
        let g = Rect::from_center_size(at, vec2(w, m.u(0.22)));
        let ink = gear::mix(light, Color32::WHITE, 0.05 + 0.25 * c);
        gear::hit(
            painter,
            cx,
            g,
            m.u(0.06),
            ink.gamma_multiply(0.55 + 0.45 * c),
        );
    }
}

/// The partials of the sound through its time: low ones below, as bright as they are loud.
fn partials(painter: &Painter, cx: &UiCtx, r: Rect, light: Color32) {
    let m = cx.m;
    let n = 22;
    for k in 0..n {
        let v = 1.0 - (k as f32 + 0.5) / n as f32;
        let y = r.top() + (1.0 - v) * r.height();
        let cells = 96;
        for q in 0..cells {
            let f = (q as f32 + 0.5) / cells as f32;
            let at = f * 8.0;
            let fall = (-at.fract() * (0.4 + 3.2 * v)).exp();
            let odd = if k % 2 == 0 { 1.0 } else { 0.6 };
            let a = (loud((at.floor() + 0.02) / 8.0).min(1.0) * fall * odd * (1.35 - 0.4 * v))
                .clamp(0.05, 1.0);
            let w = r.width() / cells as f32;
            let c = pos2(r.left() + f * r.width(), y);
            let bar = Rect::from_center_size(c, vec2(w + 0.2, m.u(0.05 + 0.3 * a)));
            let ink =
                gear::mix(light, Color32::WHITE, 0.55 * a * a).gamma_multiply(0.16 + 0.84 * a);
            painter.rect_filled(bar, 0.0, ink);
        }
    }
}

/// The single cycles cut out of the sample, one behind the other, and in front the one that sounds.
fn cycles(painter: &Painter, cx: &UiCtx, r: Rect, light: Color32) {
    let m = cx.m;
    let form = |x: f32, p: f32| {
        let a = (TAU * x).sin() + (0.2 + 0.6 * p) * (TAU * 2.0 * x + 2.0 * p).sin();
        let b =
            0.5 * p * (TAU * 3.0 * x + 4.0 * p).sin() + 0.25 * (1.0 - p) * (TAU * 5.0 * x).sin();
        0.52 * (a + b)
    };
    let n = 20;
    for k in (0..n).rev() {
        let p = k as f32 / (n - 1) as f32;
        let on = k == 8;
        let back = vec2(m.u(4.4) * p, -m.u(2.4) * p);
        let area = Rect::from_min_size(
            pos2(r.left() + m.u(0.4), r.top() + m.u(2.6)) + back,
            vec2(r.width() - m.u(5.2), r.height() - m.u(2.9)),
        );
        let line: Vec<Pos2> = (0..=110)
            .map(|q| {
                let x = q as f32 / 110.0;
                pos2(
                    area.left() + x * area.width(),
                    area.center().y - 0.5 * area.height() * form(x, p),
                )
            })
            .collect();
        let ink = match on {
            true => gear::mix(light, Color32::WHITE, 0.55),
            false => light.gamma_multiply(0.75 - 0.5 * p),
        };
        painter.add(gear::wire(line, if on { 2.0 } else { 0.8 } * m.t(), ink));
    }
}

/// The cuts: every slice its number and its key, the chosen one lit, with the grips of its fades.
fn slices(painter: &Painter, cx: &UiCtx, field: Rect, r: Rect, light: Color32) {
    let m = cx.m;
    let keys = ["C3", "C#3", "D3", "D#3", "E3", "F3", "F#3", "G3"];
    let chosen = 2;
    let w = r.width() / 8.0;
    for (k, key) in keys.into_iter().enumerate() {
        let on = k == chosen;
        let slot = Rect::from_min_size(
            pos2(r.left() + w * k as f32, field.top()),
            vec2(w, field.height()),
        )
        .shrink2(vec2(m.u(0.03), 0.0));
        painter.rect_filled(
            slot,
            m.u(0.1),
            Color32::from_white_alpha(if on { 26 } else { 8 }),
        );
        let tag = slot
            .with_max_y(slot.top() + m.u(0.6))
            .shrink2(vec2(m.u(0.14), 0.0));
        let ink = gear::ink(cx, if on { 1.0 } else { 0.55 });
        text(
            painter,
            cx,
            tag,
            Align2::LEFT_CENTER,
            &format!("{}", k + 1),
            7,
            ink,
        );
        text(painter, cx, tag, Align2::RIGHT_CENTER, key, 7, ink);
    }
    wave(painter, cx, r, |f| match (f * 8.0) as usize == chosen {
        true => gear::mix(light, Color32::WHITE, 0.3),
        false => light.gamma_multiply(0.6),
    });
    let slot = Rect::from_min_size(
        pos2(r.left() + w * chosen as f32, field.top()),
        vec2(w, field.height()),
    );
    gear::rim(painter, cx, slot, m.u(0.12), m.u(0.07));
    let white = gear::ink(cx, 0.9);
    let (a, b) = (slot.left() + 0.12 * w, slot.right() - 0.3 * w);
    let shape = vec![
        pos2(slot.left() + m.u(0.1), r.bottom()),
        pos2(a, r.top() + m.u(0.2)),
        pos2(b, r.top() + m.u(0.2)),
        pos2(slot.right() - m.u(0.1), r.bottom()),
    ];
    painter.add(gear::wire(shape, 1.1 * m.t(), white));
    for x in [a, b] {
        gear::grip(painter, cx, pos2(x, r.top() + m.u(0.2)), m.u(0.2), None);
    }
}

/// The lower half: SOUND, SLICES and ZONES.
fn lower(ui: &mut Ui, cx: &UiCtx, room: Rect, which: u8, light: Color32) {
    let m = cx.m;
    let colors = &cx.theme.colors;
    let mut top = room.top();
    let mut strip = |h: f32, gap: f32| {
        let r = Rect::from_x_y_ranges(room.x_range(), top..=top + m.u(h));
        top = r.bottom() + m.u(gap);
        r
    };
    let page = match which {
        6 => 1,
        7 => 2,
        _ => 0,
    };
    let row = strip(1.45, 0.14);
    let keys: Vec<Key> = ["SOUND", "SLICES", "ZONES"]
        .iter()
        .enumerate()
        .map(|(k, w)| Key::new(w, (k == page).then_some(light)))
        .collect();
    gear::rail(
        ui,
        cx,
        Id::new("smp pages"),
        row.with_max_x(row.left() + m.u(10.6)),
        &keys,
    );
    let violet = Accent::Lfo.color(colors);
    let mut map = vec![Key::new("RESAMPLE", None), Key::new("MAP", None)];
    map.truncate(if OVER.get() > 0 { 1 } else { 2 });
    gear::rail(
        ui,
        cx,
        Id::new("smp map"),
        row.with_min_x(row.right() - m.u(if OVER.get() > 0 { 4.2 } else { 6.6 })),
        &map,
    );
    let painter = ui.painter().clone();
    let row = strip(if page == 2 { 5.0 } else { 2.9 }, 0.16);
    let (chosen, ink, knobs, moved): (usize, Color32, [(&str, f32, &str); 5], usize) = match which {
        6 => (
            0,
            light,
            [
                ("PITCH", 0.5, "0"),
                ("GAIN", 0.7, "0 dB"),
                ("PAN", 0.36, "L 14"),
                ("CUTOFF", 0.8, "9.2 k"),
                ("CHANCE", 0.9, "90 %"),
            ],
            9,
        ),
        7 => (
            0,
            light,
            [
                ("TUNE", 0.5, "0"),
                ("GAIN", 0.66, "-2 dB"),
                ("PAN", 0.5, "MID"),
                ("CUTOFF", 1.0, "20 k"),
                ("START", 0.1, "10 ms"),
            ],
            9,
        ),
        2 => (
            3,
            Accent::Envelope.color(colors),
            [
                ("ATTACK", 0.12, "4 ms"),
                ("HOLD", 0.08, "8 ms"),
                ("DECAY", 0.46, "320 ms"),
                ("SUSTAIN", 0.55, "55"),
                ("RELEASE", 0.4, "240 ms"),
            ],
            9,
        ),
        4 => (
            4,
            violet,
            [
                ("RATE", 0.4, "1/4"),
                ("DEPTH", 0.6, "60"),
                ("SHAPE", 0.2, "SINE"),
                ("FADE IN", 0.3, "300 ms"),
                ("PHASE", 0.0, "0"),
            ],
            9,
        ),
        _ => (
            2,
            Accent::Filter.color(colors),
            [
                ("CUTOFF", 0.58, "1.9 k"),
                ("RESO", 0.42, "42"),
                ("ENV", 0.66, "+32"),
                ("KEY", 0.5, "50"),
                ("DRIVE", 0.3, "30"),
            ],
            0,
        ),
    };
    match page {
        0 => pictures(&painter, cx, row, chosen, light),
        1 => pads(&painter, cx, row, light),
        _ => zones(&painter, cx, row),
    }
    let row = strip(4.6, 0.16);
    for (k, (r, what)) in gear::key_rects(row, &[1.0; 5])
        .into_iter()
        .zip(knobs)
        .enumerate()
    {
        let over = OVER.get();
        // While a source is held, every knob shows how far it moves it.
        let depth = match over {
            13 => [0.3, 0.0, 0.0, 0.0, 0.0][k],
            _ if k == moved => 0.3,
            _ => 0.0,
        };
        dial(
            ui,
            cx,
            ("low", k),
            r,
            what,
            ink,
            (depth != 0.0).then_some(depth),
        );
        if over == 13 && k == 0 {
            mod_draft::turning(&painter, cx, r, "LFO  +44");
        }
    }
    let row = strip(1.8, 0.0);
    let (kind, sliders) = match which {
        6 => (
            ("FILTER", "BELL"),
            [
                ("FADE IN", 0.1, "2 ms"),
                ("FADE OUT", 0.3, "30 ms"),
                ("TO REVERB", 0.4, "40"),
            ],
        ),
        7 => (
            ("PLAYS", "IN TURN"),
            [
                ("KEY FADE", 0.3, "4"),
                ("VEL FADE", 0.2, "12"),
                ("SPREAD", 0.4, "40"),
            ],
        ),
        2 => (
            ("CURVE", "SNAP"),
            [
                ("VELOCITY", 0.6, "60"),
                ("PUNCH", 0.2, "20"),
                ("SPREAD", 0.4, "40"),
            ],
        ),
        4 => (
            ("GOES TO", "FORMANT"),
            [
                ("SWING", 0.5, "50"),
                ("SMOOTH", 0.3, "30"),
                ("RANDOM", 0.1, "10"),
            ],
        ),
        _ => (
            ("FILTER", "LP 24"),
            [
                ("VELOCITY", 0.6, "60"),
                ("FM", 0.1, "10"),
                ("MIX", 1.0, "100"),
            ],
        ),
    };
    let rects = gear::key_rects(row, &[1.0; 4]);
    let cell = rects[0].shrink2(vec2(0.0, m.u(0.05)));
    gear::glass(&painter, cx, cell, m.u(0.24));
    let (up, low) = cell
        .shrink2(vec2(0.0, 0.1 * cell.height()))
        .split_top_bottom_at_fraction(0.44);
    text(
        &painter,
        cx,
        up,
        Align2::CENTER_CENTER,
        kind.0,
        7,
        gear::ink(cx, 0.5),
    );
    text(
        &painter,
        cx,
        low,
        Align2::CENTER_CENTER,
        kind.1,
        9,
        gear::ink(cx, 1.0),
    );
    for (k, (word, v, shown)) in sliders.into_iter().enumerate() {
        let c = Control {
            gear: true,
            label_color: Some(gear::engraved(cx, 0.9)),
            ..Control::new(Id::new(("smp slide", k)), rects[k + 1], word, ink, 0.0)
        };
        h_slider(ui, cx, &c, &mut { v }, |_| shown.to_owned());
    }
}

/// The voice behind the sample, a picture for each part of it.
fn pictures(painter: &Painter, cx: &UiCtx, row: Rect, chosen: usize, light: Color32) {
    let m = cx.m;
    let color = |a: Accent| a.color(&cx.theme.colors);
    let env = |x: f32, s: f32| match x {
        x if x < 0.1 => x / 0.1,
        x if x < 0.7 => s + (1.0 - s) * (-(x - 0.1) * 6.0).exp(),
        x => (s + (1.0 - s) * (-3.6f32).exp()) * (-(x - 0.7) * 11.0).exp(),
    };
    let filter = |x: f32| {
        let w = 1000f32.powf(x - 0.66);
        let q: f32 = 2.4;
        let g = 1.0 / ((1.0 - w * w).powi(2) + (w / q).powi(2)).sqrt() / (1.0 + w * w);
        (20.0 * g.max(1e-4).log10() + 36.0) / 50.0
    };
    type Form<'a> = Box<dyn Fn(f32) -> f32 + 'a>;
    let all: [(&str, Color32, f32, Form); 5] = [
        (
            "PITCH",
            light,
            0.5,
            Box::new(|x| 0.5 + 0.4 * (-x * 7.0).exp()),
        ),
        (
            "SHAPER",
            color(Accent::Fx),
            0.5,
            Box::new(|x| 0.5 + 0.42 * (3.0 * (TAU * 1.5 * x).sin()).tanh()),
        ),
        ("FILTER", color(Accent::Filter), 0.0, Box::new(filter)),
        (
            "ENVELOPE",
            color(Accent::Envelope),
            0.0,
            Box::new(|x| 0.94 * env(x, 0.45)),
        ),
        (
            "LFO",
            color(Accent::Lfo),
            0.5,
            Box::new(|x| 0.5 + 0.4 * (TAU * 2.0 * x).sin()),
        ),
    ];
    for (k, (r, (word, ink, floor, form))) in
        gear::key_rects(row, &vec![1.0; if OVER.get() > 0 { 4 } else { 5 }])
            .into_iter()
            .zip(all)
            .enumerate()
    {
        let r = r.shrink2(vec2(m.u(0.06), 0.0));
        let on = k == chosen;
        gear::glass(painter, cx, r, m.u(0.24));
        let inner = r.shrink(m.u(0.16));
        let (head, body) = inner.split_top_bottom_at_y(inner.top() + m.u(0.65));
        text(
            painter,
            cx,
            head,
            Align2::LEFT_CENTER,
            word,
            7,
            gear::ink(cx, if on { 1.0 } else { 0.55 }),
        );
        let ink = ink.gamma_multiply(if on { 1.0 } else { 0.6 });
        let y = |v: f32| body.bottom() - v.clamp(0.0, 1.0) * body.height();
        let n = (body.width() / m.u(gear::WAVE_STEP)) as usize;
        for q in 0..n {
            let x = (q as f32 + 0.5) / n as f32;
            let (a, b) = (y(form(x)), y(floor));
            let c = body.left() + x * body.width();
            let half = 0.3 * m.u(gear::WAVE_STEP);
            painter.rect_filled(
                Rect::from_x_y_ranges(c - half..=c + half, a.min(b)..=a.max(b)),
                0.0,
                ink.gamma_multiply(0.3),
            );
        }
        let line = (0..=80)
            .map(|q| q as f32 / 80.0)
            .map(|x| pos2(body.left() + x * body.width(), y(form(x))));
        painter.add(gear::wire(line.collect(), 1.2 * m.t(), ink));
        if on {
            gear::rim(painter, cx, r.shrink(m.u(0.07)), m.u(0.16), m.u(0.07));
        }
    }
}

/// A pad for every slice, to play them and to choose one.
fn pads(painter: &Painter, cx: &UiCtx, row: Rect, light: Color32) {
    let m = cx.m;
    gear::glass(painter, cx, row, m.u(0.24));
    let place = row.shrink(m.u(0.08));
    let what = ["", "REV", "", "x3", "", "-12", "", "50 %"];
    for (k, r) in gear::key_rects(place, &[1.0; 8]).into_iter().enumerate() {
        let slot = r.shrink(m.u(0.05));
        let on = k == 2;
        if on {
            gear::raised(painter, cx, slot, Some(light));
        } else {
            gear::seated(painter, cx, slot, false);
        }
        let ink = gear::key_ink(cx, on.then_some(light), 0.9);
        let (up, low) = slot.split_top_bottom_at_fraction(0.62);
        text(
            painter,
            cx,
            up,
            Align2::CENTER_CENTER,
            &format!("{}", k + 1),
            11,
            ink,
        );
        text(
            painter,
            cx,
            low,
            Align2::CENTER_CENTER,
            what[k],
            7,
            gear::ink(cx, 0.6),
        );
    }
}

/// The samples over the keys (left to right) and how hard one plays (upwards), with the keyboard under them.
fn zones(painter: &Painter, cx: &UiCtx, row: Rect) {
    let m = cx.m;
    gear::glass(painter, cx, row, m.u(0.24));
    let place = row.shrink(m.u(0.14));
    let (field, keys) = place.split_top_bottom_at_y(place.bottom() - m.u(1.1));
    let field = field.with_max_y(field.bottom() - m.u(0.08));
    let w = field.width() / 35.0;
    let tints = [
        Tint::Steel,
        Tint::Green,
        Tint::Coral,
        Tint::Ochre,
        Tint::Coral,
        Tint::Steel,
    ];
    let all: [(f32, f32, f32, f32, &str); 6] = [
        (0.0, 14.0, 0.0, 1.0, "Sub C1"),
        (14.0, 21.0, 0.0, 0.34, "Soft"),
        (14.0, 21.0, 0.34, 0.63, "Mid"),
        (21.0, 28.0, 0.0, 0.63, "Pluck"),
        (14.0, 21.0, 0.63, 1.0, "Hard x3"),
        (21.0, 35.0, 0.63, 1.0, "Top"),
    ];
    for k in 1..5 {
        let x = field.left() + 7.0 * w * k as f32;
        painter.rect_filled(
            Rect::from_x_y_ranges(x..=x + 0.5 * m.t(), field.y_range()),
            0.0,
            gear::grid(cx, Color32::WHITE, 0.1),
        );
    }
    for (k, ((a, b, lo, hi, name), tint)) in all.into_iter().zip(tints).enumerate() {
        let r = Rect::from_x_y_ranges(
            field.left() + a * w..=field.left() + b * w,
            field.bottom() - hi * field.height()..=field.bottom() - lo * field.height(),
        )
        .shrink(m.u(0.03));
        let on = k == 4;
        let ink = gear::tint(cx, tint);
        painter.rect_filled(
            r,
            m.u(0.1),
            ink.gamma_multiply(if on { 0.55 } else { 0.26 }),
        );
        let ink = gear::ink(cx, if on { 1.0 } else { 0.75 });
        text(
            painter,
            cx,
            r.shrink2(vec2(m.u(0.16), 0.0)),
            Align2::LEFT_CENTER,
            name,
            7,
            ink,
        );
        if on {
            gear::rim(painter, cx, r, m.u(0.12), m.u(0.07));
        }
    }
    for k in 0..35 {
        let r = Rect::from_min_size(keys.min + vec2(w * k as f32, 0.0), vec2(w, keys.height()))
            .shrink2(vec2(0.3 * m.t(), 0.0));
        let root = k == 17;
        let face = if root {
            gear::tint(cx, Tint::Coral)
        } else {
            gear::shade(cx, 0.75)
        };
        painter.rect_filled(r, m.u(0.04), face);
    }
    for k in 0..35 {
        if ![2, 6].contains(&(k % 7)) {
            let c = pos2(
                keys.left() + w * (k + 1) as f32,
                keys.top() + 0.29 * keys.height(),
            );
            painter.rect_filled(
                Rect::from_center_size(c, vec2(0.6 * w, 0.58 * keys.height())),
                m.u(0.03),
                gear::shade(cx, -0.8),
            );
        }
    }
}
