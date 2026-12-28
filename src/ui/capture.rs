//! CAPTURE (owner, 28.12.): the plate a held REC opens over the transport. It shows what was heard last
//! ([`honeydew_audio::capture`]), parted by its pauses, and of the chosen stretch the last bars: the whole song and every
//! track that sounded in it. A tap on one chooses it, and it is pulled out to wherever a sound can go; `INTO SONG` lays it
//! down where it was played. The tray under them keeps up to four sounds for later. The app does what is asked
//! (`app/capture.rs`).

use std::path::PathBuf;

use eframe::egui::{Align2, Color32, Context, Id, Painter, Rect, Sense, Stroke, Ui, vec2};
pub use honeydew_audio::capture::{CaptureBank, MIX};
use honeydew_audio::capture::{Part, Stretch};

use crate::song::{PPQ, Song};
use crate::theme::{Tint, channel_color};
use crate::ui::widgets::gear;
use crate::ui::{UiCtx, focus, sheet};

/// How many bars are taken: the last ones, or everything since the pause.
const BARS: [Option<u32>; 5] = [Some(1), Some(2), Some(4), Some(8), None];
/// The stretches shown: the last ones.
const SHOWN: usize = 3;
pub(crate) const TRAY: usize = 4;
/// Sources side by side, and how many rows of them there are at most.
const ACROSS: usize = 4;
const ROWS: usize = 3;
/// Bars in a picture of a sound.
const PEAKS: usize = 48;
/// A track sounded if it was louder than this.
const HEARD: f32 = 0.002;

/// What is chosen.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Pick {
    /// A channel's sound, by its id, or the mix ([`MIX`]).
    Source(i32),
    /// Place `k` of the tray.
    Tray(usize),
}

/// What is asked of the app.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Asked {
    Close,
    Hear,
    IntoSong,
    /// It is pulled out.
    Pull(Pick),
    /// The chosen sound goes to place `k` of the tray.
    Keep(usize),
}

/// A sound in the tray.
#[derive(Clone, Debug)]
pub(crate) struct Kept {
    pub name: String,
    pub path: PathBuf,
    pub tick: Option<u64>,
    color: Color32,
    peaks: Vec<f32>,
}

/// One of the sounds there are to take.
#[derive(Clone, Debug)]
struct Source {
    id: i32,
    name: String,
    color: Color32,
    peaks: Vec<f32>,
}

/// What the plate shows, worked out once for a choice.
#[derive(Clone, Debug)]
struct Seen {
    stretches: Vec<(Stretch, Vec<f32>)>,
    part: Option<Part>,
    sources: Vec<Source>,
}

#[derive(Default)]
pub(crate) struct Capture {
    pub open: bool,
    /// The stretch chosen, counted from the last one.
    stretch: usize,
    bars: usize,
    pub pick: Option<Pick>,
    seen: Option<Seen>,
    pub tray: [Option<Kept>; TRAY],
    /// The sound is heard until then, in seconds.
    pub heard_until: f64,
}

impl Capture {
    /// It opens with the last four bars of the song.
    pub fn opened(&mut self) {
        (self.open, self.stretch, self.bars) = (true, 0, 2);
        (self.pick, self.seen) = (Some(Pick::Source(MIX)), None);
    }

    /// The frames chosen.
    pub fn part(&self) -> Option<Part> {
        self.seen.as_ref()?.part
    }

    fn source(&self, id: i32) -> Option<&Source> {
        self.seen.as_ref()?.sources.iter().find(|s| s.id == id)
    }

    pub fn name(&self, pick: Pick) -> Option<String> {
        match pick {
            Pick::Source(id) => self.source(id).map(|s| s.name.clone()),
            Pick::Tray(k) => self.tray[k].as_ref().map(|t| t.name.clone()),
        }
    }

    /// Lays source `id`, whose sound is in the file `path`, down in the tray.
    pub fn keep(&mut self, k: usize, id: i32, path: PathBuf) {
        let tick = self.part().and_then(|p| p.tick);
        if let Some(s) = self.source(id).cloned() {
            self.tray[k] = Some(Kept {
                name: s.name,
                path,
                tick,
                color: s.color,
                peaks: s.peaks,
            });
        }
    }

    fn look(&mut self, cx: &UiCtx, song: &Song, bank: &CaptureBank) {
        if self.seen.is_some() {
            return;
        }
        let mut all = bank.stretches();
        let first = all.len().saturating_sub(SHOWN);
        all.drain(..first);
        self.stretch = self.stretch.min(all.len().saturating_sub(1));
        let bar = u64::from(song.time_sig.bar_beats() * PPQ);
        let step = song.tempo_bpm * f64::from(PPQ) / (60.0 * f64::from(bank.rate().max(1)));
        let now = all.len().checked_sub(1 + self.stretch).map(|k| all[k]);
        let part = now.map(|s| bank.part(s, BARS[self.bars], (bar, step)));
        let mut sources = Vec::new();
        if let Some(part) = part {
            let steel = gear::tint(cx, Tint::Steel);
            let tracks = song.channels.iter().skip(1).map(|c| {
                let color = channel_color(c.hue, cx.theme).to_color32();
                (c.id, c.name.clone(), crate::ui::drums::calm(color))
            });
            sources = std::iter::once((MIX, "Song".to_owned(), steel))
                .chain(tracks)
                .map(|(id, name, color)| Source {
                    id,
                    name,
                    color,
                    peaks: bank.peaks(id, part, PEAKS),
                })
                .filter(|s| s.id == MIX || s.peaks.iter().any(|&p| p > HEARD))
                .take(ACROSS * ROWS)
                .collect();
        }
        if let Some(Pick::Source(id)) = self.pick
            && !sources.iter().any(|s| s.id == id)
        {
            self.pick = Some(Pick::Source(MIX));
        }
        let whole = |s: Stretch| Part {
            from: s.from,
            to: s.to,
            tick: None,
        };
        self.seen = Some(Seen {
            stretches: (all.into_iter())
                .map(|s| (s, bank.peaks(MIX, whole(s), 3 * PEAKS)))
                .collect(),
            part,
            sources,
        });
    }

    /// The plate, standing on `bottom`, while it is open.
    pub fn show(
        &mut self,
        ctx: &Context,
        cx: &UiCtx,
        bottom: f32,
        (song, bank): (&Song, &CaptureBank),
    ) -> Option<Asked> {
        self.look(cx, song, bank);
        let seen = self.seen.clone()?;
        let rows = seen.sources.len().div_ceil(ACROSS).max(1) as f32;
        let head = sheet::Head {
            title: "CAPTURE",
            word: "the last 30 seconds",
            color: None,
        };
        let h =
            cx.m.u(3.4 + 0.16 + rows * 2.75 + 0.16 + 1.5 + 0.3 + 2.0 + 0.1);
        let mut asked = None;
        let id = Id::new("capture");
        let close = sheet::plate(ctx, id, cx, (head, bottom), h, |ui, room| {
            asked = self.body(ui, cx, room, (bank.rate(), &seen), rows);
            false
        });
        asked.or(close.then_some(Asked::Close))
    }

    fn body(
        &mut self,
        ui: &mut Ui,
        cx: &UiCtx,
        room: Rect,
        (rate, seen): (u32, &Seen),
        rows: f32,
    ) -> Option<Asked> {
        let (m, id) = (cx.m, Id::new("capture"));
        let painter = ui.painter().clone();
        let painter = &painter;
        let mut top = room.top();
        let mut strip = |h: f32, gap: f32| {
            let r = Rect::from_x_y_ranges(room.x_range(), top..=top + m.u(h));
            top = r.bottom() + m.u(gap);
            r
        };
        let mut asked = None;
        let mid = Align2::CENTER_CENTER;
        // The stretches, the last at the right; what is taken of the chosen one is lit.
        let window = strip(3.4, 0.16);
        gear::glass(painter, cx, window, m.u(0.24));
        let field = window.shrink2(vec2(m.u(0.16), m.u(0.14)));
        if seen.stretches.is_empty() {
            let ink = gear::ink(cx, 0.5);
            gear::label(painter, cx, field, mid, "nothing was played yet", 9, ink);
        }
        let gap = m.u(0.14);
        let n = seen.stretches.len();
        // A short one keeps the room its words need.
        let least = m.u(3.0);
        let long = |s: &Stretch| (s.to - s.from) as f32;
        let sum: f32 = seen.stretches.iter().map(|s| long(&s.0)).sum();
        let free = field.width() - n as f32 * least - n.saturating_sub(1) as f32 * gap;
        let mut x = field.left();
        for (k, (s, peaks)) in seen.stretches.iter().enumerate() {
            let w = least + free * long(s) / sum.max(1.0);
            let r = Rect::from_x_y_ranges(x..=x + w, field.y_range());
            x = r.right() + gap;
            let back = n - 1 - k;
            let on = back == self.stretch;
            let fill = Color32::from_white_alpha(if on { 18 } else { 7 });
            painter.rect_filled(r, m.u(0.12), fill);
            let word = r
                .with_max_y(r.top() + m.u(0.7))
                .shrink2(vec2(m.u(0.24), 0.0));
            let ink = gear::ink(cx, if on { 1.0 } else { 0.5 });
            let secs = (long(s) / rate.max(1) as f32).round() as u32;
            let what = format!("{secs} s");
            gear::label(painter, cx, word, Align2::LEFT_CENTER, &what, 7, ink);
            let when = match back {
                0 => "LAST".to_owned(),
                n => format!("-{n}"),
            };
            gear::label(painter, cx, word, Align2::RIGHT_CENTER, &when, 7, ink);
            let body = r
                .with_min_y(word.bottom())
                .shrink2(vec2(m.u(0.12), m.u(0.12)));
            let steel = gear::tint(cx, Tint::Steel);
            let taken = seen.part.filter(|_| on);
            wave(painter, cx, body, peaks, |share| {
                let at = s.from as f32 + share * long(s);
                let lit = taken.is_some_and(|p| (p.from as f32..p.to as f32).contains(&at));
                steel.gamma_multiply(if lit { 1.0 } else { 0.35 })
            });
            if on {
                gear::rim(painter, cx, r, m.u(0.14), m.u(0.07));
            }
            let touch = focus::interact(ui, r, id.with(("stretch", back)), Sense::click());
            if touch.clicked() {
                crate::haptics::fine(ui.ctx());
                (self.stretch, self.seen) = (back, None);
            }
        }
        // What sounded in it.
        let all = strip(rows * 2.75, 0.16);
        gear::glass(painter, cx, all, m.u(0.24));
        let inner = all.shrink(m.u(0.08));
        let (w, h) = (inner.width() / ACROSS as f32, inner.height() / rows);
        for (k, s) in seen.sources.iter().enumerate() {
            let min = inner.min + vec2(w * (k % ACROSS) as f32, h * (k / ACROSS) as f32);
            let slot = Rect::from_min_size(min, vec2(w, h)).shrink(m.u(0.05));
            let pick = Pick::Source(s.id);
            let of = (&*s.name, s.color, &s.peaks[..]);
            match cap(
                ui,
                cx,
                id.with(("source", s.id)),
                slot,
                of,
                self.pick == Some(pick),
            ) {
                Some(Touch::Tap) => self.pick = Some(pick),
                Some(Touch::Pull) => asked = Some(Asked::Pull(pick)),
                None => {}
            }
        }
        // Listen; how much; into the song.
        let row = strip(1.5, 0.3);
        let light = gear::light(cx);
        let hear = row.with_max_x(row.left() + m.u(2.3));
        gear::glass(painter, cx, hear, m.u(0.22));
        let touch = focus::interact(ui, hear, id.with("hear"), Sense::click());
        crate::haptics::pressed(ui.ctx(), &touch, crate::haptics::Kind::Play);
        let sounds = self.heard_until > ui.input(|i| i.time);
        gear::key_face(ui, cx, &touch, hear, (sounds, light));
        let (c, r) = (hear.center(), m.u(0.27));
        let play = cx.theme.play().to_color32();
        let points = match sounds {
            true => vec![
                c + vec2(-r, -r),
                c + vec2(r, -r),
                c + vec2(r, r),
                c + vec2(-r, r),
            ],
            false => vec![
                c + vec2(-0.7 * r, -r),
                c + vec2(1.05 * r, 0.0),
                c + vec2(-0.7 * r, r),
            ],
        };
        let edge = Stroke::new(m.t(), play);
        painter.add(eframe::egui::Shape::convex_polygon(points, play, edge));
        if touch.clicked() {
            asked = Some(Asked::Hear);
        }
        let keep = row.with_min_x(row.right() - m.u(4.3));
        let bars = row
            .with_min_x(hear.right() + m.u(0.18))
            .with_max_x(keep.left() - m.u(0.18));
        let names = ["1", "2", "4", "8", "ALL"];
        let keys: Vec<gear::Key> = (names.iter().enumerate())
            .map(|(k, w)| gear::Key::new(w, (k == self.bars).then_some(light)))
            .collect();
        if let Some(k) = gear::rail(ui, cx, id.with("bars"), bars, &keys).tapped {
            crate::haptics::fine(ui.ctx());
            (self.bars, self.seen) = (k, None);
        }
        gear::glass(painter, cx, keep, m.u(0.22));
        let touch = focus::interact(ui, keep, id.with("into song"), Sense::click());
        crate::haptics::pressed(ui.ctx(), &touch, crate::haptics::Kind::Confirm);
        gear::key_face(ui, cx, &touch, keep, (false, light));
        let ink = gear::key_ink(cx, None, 0.95);
        gear::label(painter, cx, keep, mid, "INTO SONG", 9, ink);
        if touch.clicked() && self.pick.is_some() {
            asked = Some(Asked::IntoSong);
        }
        // The tray.
        gear::groove(painter, cx, room.x_range(), row.bottom() + m.u(0.15));
        let tray = strip(2.0, 0.0);
        gear::glass(painter, cx, tray, m.u(0.24));
        let inner = tray.shrink(m.u(0.08));
        let w = inner.width() / TRAY as f32;
        for k in 0..TRAY {
            let min = inner.min + vec2(w * k as f32, 0.0);
            let slot = Rect::from_min_size(min, vec2(w, inner.height())).shrink(m.u(0.05));
            let at = id.with(("tray", k));
            let Some(kept) = &self.tray[k] else {
                let touch = focus::interact(ui, slot, at, Sense::click());
                let ink = gear::ink(cx, 0.42);
                gear::label(painter, cx, slot, mid, "+ KEEP", 7, ink);
                if touch.clicked() && matches!(self.pick, Some(Pick::Source(_))) {
                    crate::haptics::strong(ui.ctx());
                    asked = Some(Asked::Keep(k));
                }
                continue;
            };
            let pick = Pick::Tray(k);
            let of = (&*kept.name, kept.color, &kept.peaks[..]);
            let touched = cap(ui, cx, at, slot, of, self.pick == Some(pick));
            // Its way out: a small cross in its corner.
            let cross = Rect::from_center_size(
                slot.right_bottom() - vec2(m.u(0.42), m.u(0.33)),
                vec2(m.u(0.8), m.u(0.66)),
            );
            let gone = focus::interact(ui, cross, at.with("away"), Sense::click());
            let arm = m.u(0.13);
            let stroke = Stroke::new(m.t(), sheet::DANGER);
            let c = cross.center();
            painter.line_segment([c - vec2(arm, arm), c + vec2(arm, arm)], stroke);
            painter.line_segment([c - vec2(arm, -arm), c + vec2(arm, -arm)], stroke);
            if gone.clicked() {
                crate::haptics::strong(ui.ctx());
                self.tray[k] = None;
                if self.pick == Some(pick) {
                    self.pick = Some(Pick::Source(MIX));
                }
                continue;
            }
            match touched {
                Some(Touch::Tap) => self.pick = Some(pick),
                Some(Touch::Pull) => asked = Some(Asked::Pull(pick)),
                None => {}
            }
        }
        asked
    }
}

enum Touch {
    Tap,
    Pull,
}

/// A sound as a cap in `slot`: its picture in a window over its name; `on`: the chosen one, with a rim.
fn cap(
    ui: &mut Ui,
    cx: &UiCtx,
    id: Id,
    slot: Rect,
    (name, color, peaks): (&str, Color32, &[f32]),
    on: bool,
) -> Option<Touch> {
    let m = cx.m;
    let touch = focus::interact(ui, slot, id, Sense::click_and_drag());
    crate::haptics::pressed(ui.ctx(), &touch, crate::haptics::Kind::Detent);
    let painter = ui.painter();
    gear::seated(painter, cx, slot, touch.is_pointer_button_down_on());
    let pic = slot.shrink(m.u(0.12)).with_max_y(slot.bottom() - m.u(0.66));
    gear::glass(painter, cx, pic, m.u(0.1));
    let tone = if on {
        color
    } else {
        color.gamma_multiply(0.55)
    };
    wave(painter, cx, pic.shrink(m.u(0.1)), peaks, |_| tone);
    let low = slot
        .with_min_y(slot.bottom() - m.u(0.64))
        .shrink2(vec2(m.u(0.16), 0.0));
    let ink = gear::engraved(cx, if on { 1.0 } else { 0.7 });
    gear::label(painter, cx, low, Align2::LEFT_CENTER, name, 7, ink);
    if on {
        gear::rim(painter, cx, pic, m.u(0.1), m.u(0.06));
    }
    if touch.drag_started() {
        return Some(Touch::Pull);
    }
    touch.clicked().then_some(Touch::Tap)
}

/// The sound whose loudness is `peaks`, in `r`; `ink`: the colour at a share of its way.
fn wave(painter: &Painter, cx: &UiCtx, r: Rect, peaks: &[f32], ink: impl Fn(f32) -> Color32) {
    let step = cx.m.u(gear::WAVE_STEP);
    let n = (r.width() / step) as usize;
    for k in 0..n {
        let share = (k as f32 + 0.5) / n as f32;
        let v = peaks.get((share * peaks.len() as f32) as usize);
        let v = v.copied().unwrap_or(0.0).min(1.0).powf(0.7);
        let x = r.left() + (k as f32 + 0.5) * step;
        let y = (r.center().y, 0.5 * r.height());
        gear::wave_bar(painter, (x, step), y, (-0.95 * v, v), ink(share));
    }
}
