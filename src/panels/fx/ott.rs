//! OTT (`honeydew_audio::ott`), Honeydew's own multiband compressor. The card (the owner's choice from preview pictures,
//! 31.12.) shows the three bands side by side in one window: what comes in stands there in grey, what is pressed away is
//! orange, what is lifted green, and the zones and lines say where each begins. LOW, MID and HIGH stand right under their
//! bands, under them what makes the sound in three groups. Output level and dry/wet mix are the module's common Post Gain
//! and Mix.

use eframe::egui::{Align2, Color32, Id, Rect, Sense, Stroke, Ui, pos2, vec2};
use honeydew_audio::analysis;
use honeydew_audio::filter::view;
use honeydew_audio::ott as o;

use super::display as shown;
use super::live_analysis_fast;
use crate::metrics::FontSize;
use crate::panels::build::*;
use crate::panels::{Ink, PanelState};
use crate::song::ModuleInstance;
use crate::theme::Tint;
use crate::ui::widgets::{gear, picture as pic};
use crate::ui::{Touch, UiCtx, touches};

/// The card's height in U.
pub const HEIGHT: f32 = crate::panels::BLOCK;

/// The knobs are as large as the other modules' (owner, twice).
const KNOBS: f32 = 3.5;

const UP: Tint = Tint::Green;
const DOWN: Tint = Tint::Orange;
/// The bars of one band.
const BARS: usize = 26;
/// The bands' edges in the window, Hz.
const EDGES: [f32; 4] = [25.0, o::LOW_HZ, o::HIGH_HZ, 18_000.0];

pub(in crate::panels) fn panel() -> Panel {
    let row = |first: u32, all: &[(&'static str, usize, Ink)]| {
        hstack(all.iter().enumerate().map(|(k, &(label, p, ink))| {
            knob(first + k as u32, label)
                .font(FontSize::Pt8)
                .ink(ink)
                .value_text()
                .margins(0.05, 0.05, 0.0, 0.05)
                .p(p)
        }))
    };
    let (own, up, down) = (Ink::Channel, Ink::Hue(UP), Ink::Hue(DOWN));
    let bands = [
        ("LOW", o::LOW, own),
        ("MID", o::MID, own),
        ("HIGH", o::HIGH, own),
    ];
    let sound = [
        ("GAIN", o::IN_GAIN, own),
        ("DEPTH", o::DEPTH, own),
        ("UP", o::UP, up),
        ("DOWN", o::DOWN, down),
        ("TIME", o::TIME, own),
        ("FAT", o::FAT, own),
    ];
    Panel::new(vstack([vstack([
        display(1)
            .draw(picture)
            .h(Size::Flex(1.0))
            .margins(0.0, 0.0, 0.05, 0.0),
        row(2, &bands).h(Size::U(KNOBS)),
        display(11).draw(groups).h(Size::U(0.5)),
        row(5, &sound).h(Size::U(KNOBS)),
    ])
    .margins(0.08, 0.12, -0.32, 0.12)]))
}

/// The names of the three groups over their knobs, each on a fine line as wide as the group.
fn groups(
    ui: &mut Ui,
    cx: &UiCtx,
    _: Id,
    rect: Rect,
    _: &mut ModuleInstance,
    _: &mut PanelState,
    _: Color32,
) -> Vec<usize> {
    let m = cx.m;
    let painter = ui.painter();
    let one = rect.width() / 6.0;
    let mut left = rect.left();
    for (knobs, word) in [(1.0, "INPUT"), (4.0, "COMPRESSION"), (1.0, "COLOR")] {
        let r = Rect::from_x_y_ranges(
            left + m.u(0.12)..=left + knobs * one - m.u(0.12),
            rect.y_range(),
        );
        left += knobs * one;
        let half = gear::width(painter, cx, word, 7.0) * 0.5 + m.u(0.15);
        let line = Stroke::new(m.t() * 0.5, gear::engraved(cx, 0.3));
        let (x, y) = (r.center().x, r.center().y);
        for (end, inner) in [(r.left(), x - half), (r.right(), x + half)] {
            if (end - x).abs() > half {
                painter.line_segment([pos2(end, y), pos2(inner, y)], line);
                painter.line_segment([pos2(end, y), pos2(end, y + m.u(0.18))], line);
            }
        }
        let c = gear::engraved(cx, 0.75);
        gear::label(painter, cx, r, Align2::CENTER_CENTER, word, 7, c);
    }
    Vec::new()
}

/// The place of `db` in the window `hole`, and back.
fn y_of(m: &crate::metrics::Metrics, hole: Rect, db: f32) -> f32 {
    let top = hole.top() + m.u(0.12);
    top + (hole.bottom() - top) * (-db.clamp(-60.0, 0.0) / 60.0)
}

fn db_of(m: &crate::metrics::Metrics, hole: Rect, y: f32) -> f32 {
    let top = hole.top() + m.u(0.12);
    -60.0 * ((y - top) / (hole.bottom() - top).max(1.0)).clamp(0.0, 1.0)
}

/// The two lines of each band (down, up), dB, as the module's params put them: the Up and Down knobs' lines moved by
/// the band's own offsets.
fn lines_of(params: &[f32]) -> [(f32, f32); 3] {
    let v = |i: usize| params.get(i).copied().unwrap_or(o::DEFAULTS[i]);
    [0, 1, 2].map(|b| {
        o::band_lines(
            b,
            v(o::DOWN),
            v(o::UP),
            [v(o::DOWN_OFF + b), v(o::UP_OFF + b)],
        )
    })
}

/// The picture from the module's analysis ([`analysis::ott`]); at rest (no stream) the bands stand empty. A drag on a
/// band takes the nearer of its two lines and moves it (the band's offset changes, the knob stays); a double tap
/// puts both of the band's lines back where the knobs have them.
fn picture(
    ui: &mut Ui,
    cx: &UiCtx,
    id: Id,
    rect: Rect,
    module: &mut ModuleInstance,
    state: &mut PanelState,
    ink: Color32,
) -> Vec<usize> {
    view::look();
    let slab = live_analysis_fast(ui, module.instance_id).filter(|_| module.params[0] >= 0.5);
    let levels = slab.as_deref().and_then(analysis::ott);
    let heard = slab.as_deref().and_then(|s| view::heard(&s[6..]));
    // The window is worked out before the knobs, which are drawn after it.
    let hole = shown::rooms(cx, rect).0;
    let mut changed = Vec::new();
    if module.params.len() >= o::PARAMS {
        let m = cx.m;
        let third = hole.width() / 3.0;
        let band_at = |x: f32| (((x - hole.left()) / third).floor().max(0.0) as usize).min(2);
        // Any finger works, also while another one holds a keyboard key (egui's pointer follows the first only).
        ui.interact(rect, id, Sense::click_and_drag());
        let grab_id = id.with("grabbed line");
        let params = module.params.clone();
        let knob = |i: usize| params[i];
        for touch in touches(ui, id) {
            match touch {
                Touch::Press(p) => {
                    let b = band_at(p.x);
                    let (down, up) = lines_of(&params)[b];
                    let is_down =
                        (y_of(m, hole, down) - p.y).abs() <= (y_of(m, hole, up) - p.y).abs();
                    ui.data_mut(|d| d.insert_temp(grab_id, (b, is_down)));
                    crate::haptics::fine(ui.ctx());
                }
                Touch::Drag(p, _) => {
                    let Some((b, is_down)) = ui.data(|d| d.get_temp::<(usize, bool)>(grab_id))
                    else {
                        continue;
                    };
                    let db = db_of(m, hole, p.y);
                    let (knob_line, at) = if is_down {
                        (o::down_threshold(b, knob(o::DOWN)), o::DOWN_OFF + b)
                    } else {
                        (o::up_threshold(b, knob(o::UP)), o::UP_OFF + b)
                    };
                    let value = o::offset_for(db, knob_line);
                    if module.params[at] != value {
                        // A tick for every whole dB the line crosses.
                        let step = |v: f32| ((v - 0.5) * 2.0 * o::OFFSET_DB).round() as i32;
                        if step(module.params[at]) != step(value) {
                            crate::haptics::fine(ui.ctx());
                        }
                        module.params[at] = value;
                        changed.push(at);
                    }
                }
                Touch::Release { at, double, .. } => {
                    ui.data_mut(|d| d.remove::<(usize, bool)>(grab_id));
                    if double {
                        let b = band_at(at.x);
                        for i in [o::DOWN_OFF + b, o::UP_OFF + b] {
                            if module.params[i] != 0.5 {
                                module.params[i] = 0.5;
                                changed.push(i);
                                crate::haptics::fine(ui.ctx());
                            }
                        }
                    }
                }
            }
        }
    }
    let sound = levels.zip(heard);
    draw_bands(
        ui,
        cx,
        rect,
        sound.as_ref(),
        lines_of(&module.params),
        light(ui, id, state.held_shown),
        ink,
    );
    changed
}

/// Which knob is held and how far the window has come round to showing it (0 none, 1 fully).
fn light(ui: &Ui, id: Id, held: Option<usize>) -> (Option<usize>, f32) {
    let key = id.with("held knob");
    if held.is_some() {
        ui.data_mut(|d| d.insert_temp(key, held));
    }
    let last = ui.data(|d| d.get_temp::<Option<usize>>(key)).flatten();
    let way = ui.ctx().animate_bool(id.with("light"), held.is_some());
    (last, way)
}

/// The parts of the window a knob can light up.
#[derive(Clone, Copy, PartialEq)]
enum Lit {
    /// What comes in.
    Sound,
    /// What is lifted and where that begins; what is pressed and where that begins.
    Up,
    Down,
}

/// Whether `knob` does something to `part` of band `b`.
fn works_on(knob: usize, part: Lit, b: usize) -> bool {
    match knob {
        o::IN_GAIN => part == Lit::Sound,
        o::UP => part == Lit::Up,
        o::DOWN => part == Lit::Down,
        o::DEPTH | o::TIME => part != Lit::Sound,
        o::LOW | o::MID | o::HIGH => b == knob - o::LOW,
        _ => true,
    }
}

/// The three bands side by side. The bars are the sound over the band's pitches, moved so that the tallest stands where
/// the band's level is: so it is right to read them against the two lines. `sound`: per band the level in and out in dB, and
/// the pitches. While a knob is held (`light`), what it does nothing to steps back.
fn draw_bands(
    ui: &Ui,
    cx: &UiCtx,
    rect: Rect,
    sound: Option<&([[f32; 2]; 3], view::Heard)>,
    lines: [(f32, f32); 3],
    (knob, way): (Option<usize>, f32),
    ink: Color32,
) {
    let m = cx.m;
    let t = m.t();
    let (hole, groove) = shown::display(ui, cx, rect);
    let painter = ui.painter();
    let (up, down) = (gear::hue(UP), gear::hue(DOWN));
    let glass = gear::shade(cx, -0.6);
    let plain = gear::mix(glass, Color32::from_rgb(170, 178, 188), 0.8);
    let third = hole.width() / 3.0;
    let y = |db: f32| y_of(m, hole, db);
    let on = |part: Lit, b: usize| match knob {
        Some(k) if !works_on(k, part, b) => 1.0 - 0.72 * way,
        _ => 1.0,
    };
    let cols: [Rect; 3] = std::array::from_fn(|b| {
        let left = hole.left() + third * b as f32;
        Rect::from_x_y_ranges(left + m.u(0.1)..=left + third - m.u(0.1), hole.y_range())
    });
    for (b, col) in cols.iter().enumerate() {
        let (top, bottom) = lines[b];
        for (part, a, z, c) in [
            (Lit::Down, hole.top(), y(top), down),
            (Lit::Up, y(bottom), hole.bottom(), up),
        ] {
            let more = match knob {
                Some(k) if works_on(k, part, b) => 0.17 + 0.12 * way,
                _ => 0.17,
            };
            painter.rect_filled(
                Rect::from_x_y_ranges(col.x_range(), a..=z),
                m.u(0.08),
                c.gamma_multiply(more * on(part, b)),
            );
        }
    }
    // Silence: nothing stands there, and no number says anything.
    let sound = sound.filter(|(levels, _)| levels.iter().any(|l| l[0] > -72.0));
    if let Some((levels, heard)) = sound {
        let mut bars = pic::Bars::default();
        for (b, col) in cols.iter().enumerate() {
            let [level, out] = levels[b];
            let (lo, hi) = (EDGES[b], EDGES[b + 1]);
            let hz = |i: usize| lo * (hi / lo).powf(i as f32 / BARS as f32);
            let mut own: [f32; BARS] =
                std::array::from_fn(|i| shown::loudness(heard, hz(i), hz(i + 1))[0]);
            let most = own.iter().copied().fold(-120.0, f32::max);
            for v in &mut own {
                *v += level - most;
            }
            let step = col.width() / BARS as f32;
            let change = out - level;
            for (i, came) in own.into_iter().enumerate() {
                let goes = came + change;
                let left = col.left() + step * i as f32;
                let mut bar = |a: f32, z: f32, part: Lit, c: Color32, foot: f32| {
                    let c = gear::mix(glass, c, on(part, b));
                    let r = Rect::from_x_y_ranges(left..=left + 0.72 * step, y(z)..=y(a));
                    if r.height() > 0.25 * t {
                        bars.add(r, c, gear::mix(glass, c, foot));
                    }
                };
                bar(-60.0, came.min(goes), Lit::Sound, plain, 0.4);
                if goes > came {
                    bar(came, goes, Lit::Up, up, 0.8);
                } else {
                    bar(goes, came, Lit::Down, down, 0.8);
                }
            }
        }
        bars.paint(painter);
    }
    for (b, col) in cols.iter().enumerate() {
        let (l, r) = (col.left(), col.right());
        for (part, db, x, c) in [
            (Lit::Down, lines[b].0, l + m.u(0.45), down),
            (Lit::Up, lines[b].1, r - m.u(0.45), up),
        ] {
            let c = gear::mix(glass, c, on(part, b));
            let line = Rect::from_x_y_ranges(l..=r, y(db) - 0.35 * t..=y(db) + 0.35 * t);
            painter.rect_filled(line, 0.0, c);
            let grip = Rect::from_center_size(pos2(x, y(db)), vec2(m.u(0.7), m.u(0.36)));
            gear::cap(painter, cx, grip);
            let mark = Rect::from_center_size(grip.center(), vec2(m.u(0.34), m.u(0.07)));
            painter.rect_filled(mark, 1.0, c);
        }
        let word = |a: f32, z: f32| Rect::from_x_y_ranges(l + m.u(0.1)..=r - m.u(0.1), a..=z);
        let head = word(hole.top() + m.u(0.05), hole.top() + m.u(0.65));
        let foot = word(hole.bottom() - m.u(0.65), hole.bottom() - m.u(0.05));
        for (at, side, text, part, c) in [
            (head, Align2::LEFT_CENTER, "DOWN", Lit::Down, down),
            (foot, Align2::RIGHT_CENTER, "UP", Lit::Up, up),
        ] {
            let c = gear::mix(glass, c, on(part, b));
            gear::label(painter, cx, at, side, text, 7, c);
        }
        // What the band gets, in the colour of what is done to it.
        let g = Rect::from_x_y_ranges(col.x_range(), groove.y_range());
        let (text, c) = match sound.map(|s| s.0[b]).filter(|l| l[0] > -72.0) {
            Some([a, z]) if z >= a => (format!("+{:.0} dB", z - a), up),
            Some([a, z]) => (format!("\u{2212}{:.0} dB", a - z), down),
            None => ("0 dB".to_owned(), gear::mix(glass, ink, 0.6)),
        };
        gear::label(painter, cx, g, Align2::CENTER_CENTER, &text, 9, c);
        if b > 0 {
            let x = hole.left() + third * b as f32;
            painter.line_segment(
                [pos2(x, hole.top()), pos2(x, groove.bottom())],
                Stroke::new(1.2 * t, gear::shade(cx, -0.95)),
            );
        }
    }
}
