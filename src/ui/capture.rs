//! CAPTURE (owner, 28.12.): the plate a held REC opens over the transport. A tape shows what was heard last
//! ([`honeydew_audio::capture`]), and under it the song and every track that sounded in the part taken. It opens on the last half
//! minute; two fingers on it go back to two (owner, 29.12.), and one on its seconds moves it along. The part lies
//! between two grips that snap to the bars; a tap in it plays it, a tap beside it takes it there. A source is pulled out to
//! wherever a sound can go; `INTO SONG` lays it down where it was played. The tray under them keeps up to four sounds for
//! later. The app does what is asked (`app/capture.rs`).

use std::path::PathBuf;
use std::sync::Arc;

use eframe::egui::{Align2, Color32, Context, Id, Painter, Rect, Sense, Ui, pos2, vec2};
use honeydew_audio::capture::Part;
pub use honeydew_audio::capture::{CaptureBank, MIX};

use crate::icons::IconId;
use crate::song::{PPQ, Song};
use crate::theme::{Tint, channel_color};
use crate::ui::block::{self, Key};
use crate::ui::widgets::gear;
use crate::ui::{UiCtx, focus, sheet};

/// How many bars are taken at first: the last ones.
const BARS: u32 = 4;
/// How many seconds the tape shows at first, and the least it can be drawn to.
const SHOWN: f64 = 30.0;
const CLOSE: f64 = 2.0;
/// Bars of the tape's picture.
const TAPE: usize = 200;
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
    /// What is heard stops: another sound was chosen.
    Hush,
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
    /// From where to where the tape goes, in frames, and what of it is in the window.
    ends: (u64, u64),
    view: (u64, u64),
    /// Where a part can begin and end, and where something new began.
    cuts: Vec<u64>,
    /// The bars, as they are drawn.
    bars: Vec<u64>,
    begins: Vec<u64>,
    /// The picture of the chosen source, and its colour.
    wave: Vec<(f32, f32)>,
    color: Color32,
    part: Option<Part>,
    sources: Vec<Source>,
}

/// What of the part a finger holds: its first grip, its last, or all of it with the cut the finger began at.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Grip {
    From,
    To,
    All(usize),
    /// The seconds over the tape: it moves along.
    Tape,
}

#[derive(Default)]
pub(crate) struct Capture {
    pub open: bool,
    /// The part taken, in frames; `None`: the last bars.
    taken: Option<(u64, u64)>,
    /// What of the tape is in the window, in frames; `None`: the last [`SHOWN`].
    pub view: Option<(f64, f64)>,
    grip: Option<Grip>,
    /// The grips go anywhere, not only to the bars and to where something began (owner, 29.12.).
    free: bool,
    pub pick: Option<Pick>,
    seen: Option<Arc<Seen>>,
    pub tray: [Option<Kept>; TRAY],
    /// The sound is heard from then until then, in seconds.
    pub heard: (f64, f64),
}

impl Capture {
    /// It opens with the last four bars of the song.
    pub fn opened(&mut self) {
        (self.open, self.taken, self.grip) = (true, None, None);
        self.view = None;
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
        let all = bank.stretches();
        let bar = u64::from(song.time_sig.bar_beats() * PPQ);
        let step = song.tempo_bpm * f64::from(PPQ) / (60.0 * f64::from(bank.rate().max(1)));
        let part = match self.taken {
            None => all.last().map(|&s| bank.part(s, Some(BARS), (bar, step))),
            // It has the tick of the stretch it begins in.
            Some((from, to)) => (all.iter())
                .rev()
                .find(|s| s.from <= from)
                .map(|&s| bank.cut(s, from, to)),
        };
        self.taken = part.map(|p| (p.from, p.to));
        let ends = match (all.first(), all.last()) {
            (Some(a), Some(b)) => (a.from, b.to),
            _ => (0, 0),
        };
        let mut cuts: Vec<u64> = (all.iter())
            .flat_map(|&s| bank.cuts(s, (bar, step)))
            .chain(part.iter().flat_map(|p| [p.from, p.to]))
            .collect();
        cuts.sort_unstable();
        // One that only a bend in the tempo sets off from another.
        cuts.dedup_by(|b, a| *b - *a < 256);
        let bars = cuts.clone();
        if self.free {
            let fine = u64::from(bank.rate() / 100).max(1);
            cuts = (ends.0..ends.1).step_by(fine as usize).collect();
            cuts.push(ends.1);
            // The ends of the part are where they are; the steps next to them give way.
            for at in part.iter().flat_map(|p| [p.from, p.to]) {
                let k = (0..cuts.len()).min_by_key(|&k| cuts[k].abs_diff(at));
                cuts[k.unwrap_or(0)] = at;
            }
        }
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
        let of = match self.pick {
            Some(Pick::Source(id)) => id,
            _ => MIX,
        };
        let (first, last) = (ends.0 as f64, ends.1 as f64);
        let (a, b) = self.view.unwrap_or_else(|| {
            let from = last - SHOWN * f64::from(bank.rate());
            // The whole part is there to be seen.
            (from.min(part.map_or(from, |p| p.from as f64)), last)
        });
        let least = (CLOSE * f64::from(bank.rate())).min(last - first);
        let long = (b - a).clamp(least, (last - first).max(least));
        let a = a.clamp(first, (last - long).max(first));
        self.view = Some((a, a + long));
        let view = (a as u64, (a + long) as u64);
        let tape = Part {
            from: view.0,
            to: view.1,
            tick: None,
        };
        let color = (sources.iter().find(|s| s.id == of))
            .map_or_else(|| gear::tint(cx, Tint::Steel), |s| s.color);
        self.seen = Some(Arc::new(Seen {
            ends,
            view,
            cuts,
            bars,
            begins: all.iter().skip(1).map(|s| s.from).collect(),
            wave: bank.wave(of, tape, TAPE),
            color,
            part,
            sources,
        }));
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
            word: "what you heard last",
            color: None,
        };
        let h =
            cx.m.u(4.9 + 0.16 + rows * 2.75 + 0.16 + 1.6 + 0.3 + 2.4 + 0.1);
        let mut asked = None;
        let id = Id::new("capture");
        let close = sheet::plate(ctx, id, cx, (head, bottom), h, |ui, room| {
            let bars = seen.part.map(|p| {
                let bar = f64::from(song.time_sig.bar_beats()) * 60.0 / song.tempo_bpm;
                (p.to - p.from) as f64 / f64::from(bank.rate().max(1)) / bar
            });
            asked = self.body(ui, cx, room, (bank.rate(), &seen), (rows, bars));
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
        (rows, bars): (f32, Option<f64>),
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
        let was = (self.pick, self.taken);
        let view = self.view;
        // How far the sound that is heard has come.
        let (now, (since, until)) = (ui.input(|i| i.time), self.heard);
        let sounds = until > now;
        let at = sounds.then(|| ((now - since) / (until - since).max(1e-3)) as f32);
        if sounds {
            crate::ui::anim::moves(ui.ctx());
        }
        let window = strip(4.9, 0.16);
        gear::glass(painter, cx, window, m.u(0.24));
        if let Some(part) = seen.part {
            let sweep = at.filter(|_| matches!(self.pick, Some(Pick::Source(_))));
            let field = window.shrink2(vec2(m.u(0.3), m.u(0.14)));
            if self.tape(ui, cx, field, (rate, seen, part), (bars, sweep)) {
                asked = Some(Asked::Hear);
            }
        } else {
            let ink = gear::ink(cx, 0.5);
            gear::label(painter, cx, window, mid, "nothing was played yet", 9, ink);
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
                (self.pick == Some(pick), at),
            ) {
                Some(Touch::Tap) => self.pick = Some(pick),
                Some(Touch::Pull) => asked = Some(Asked::Pull(pick)),
                None => {}
            }
        }
        // How it is cut; into the song; keep it; listen, under the thumb.
        let row = strip(1.6, 0.3);
        let light = gear::light(cx);
        let free = self.tray.iter().position(Option::is_none);
        let keys = [
            Key {
                weight: 0.9,
                ..Key::lit("SNAP", !self.free)
            },
            Key {
                weight: 2.0,
                disabled: self.pick.is_none(),
                ..Key::new("INTO SONG")
            },
            Key {
                weight: 1.3,
                disabled: free.is_none() || !matches!(self.pick, Some(Pick::Source(_))),
                ..Key::new("+ TRAY")
            },
            Key {
                icon: Some(match sounds {
                    true => IconId::Stop,
                    false => IconId::Play,
                }),
                ..Key::lit("PLAY", sounds)
            },
        ];
        match block::keys(ui, cx, (id.with("keys"), row), &keys, light) {
            Some((3, _)) => asked = Some(Asked::Hear),
            Some((1, _)) => asked = Some(Asked::IntoSong),
            Some((2, _)) => asked = free.map(Asked::Keep),
            Some((0, _)) => {
                self.free = !self.free;
                self.seen = None;
            }
            _ => {}
        }
        // The tray.
        gear::groove(painter, cx, room.x_range(), row.bottom() + m.u(0.15));
        let tray = strip(2.4, 0.0);
        gear::glass(painter, cx, tray, m.u(0.24));
        let inner = tray.shrink(m.u(0.08));
        let w = inner.width() / TRAY as f32;
        for k in 0..TRAY {
            let min = inner.min + vec2(w * k as f32, 0.0);
            let slot = Rect::from_min_size(min, vec2(w, inner.height())).shrink(m.u(0.05));
            let at_id = id.with(("tray", k));
            let Some(kept) = &self.tray[k] else {
                let touch = focus::interact(ui, slot, at_id, Sense::click());
                let ink = gear::ink(cx, 0.35);
                gear::label(painter, cx, slot, mid, "EMPTY", 7, ink);
                if touch.clicked() && matches!(self.pick, Some(Pick::Source(_))) {
                    crate::haptics::strong(ui.ctx());
                    asked = Some(Asked::Keep(k));
                }
                continue;
            };
            let pick = Pick::Tray(k);
            let of = (&*kept.name, kept.color, &kept.peaks[..]);
            let touched = cap(ui, cx, at_id, slot, of, (self.pick == Some(pick), at));
            // Its way out: a key of its own let into the cap.
            let cross = Rect::from_min_max(
                slot.right_bottom() - vec2(m.u(0.98), m.u(0.72)),
                slot.right_bottom() - vec2(m.u(0.1), m.u(0.1)),
            );
            let gone = focus::interact(
                ui,
                cross.expand(m.u(0.1)),
                at_id.with("away"),
                Sense::click(),
            );
            crate::haptics::pressed(ui.ctx(), &gone, crate::haptics::Kind::Button);
            gear::trough(painter, cx, cross);
            let key = cross.shrink(m.u(0.05));
            gear::seated(painter, cx, key, gone.is_pointer_button_down_on());
            gear::label(painter, cx, key, mid, "\u{d7}", 9, sheet::DANGER);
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
        if view != self.view {
            self.seen = None;
        }
        if was != (self.pick, self.taken) {
            self.seen = None;
            // What is heard is no longer what is chosen.
            if sounds && asked.is_none() {
                asked = Some(Asked::Hush);
            }
        }
        asked
    }

    /// The tape in `field`: its seconds, the bars and the wave, the part taken between its grips, and the light that goes
    /// over it (`sweep`) while it is heard. Whether the part was tapped, to be heard.
    fn tape(
        &mut self,
        ui: &mut Ui,
        cx: &UiCtx,
        field: Rect,
        (rate, seen, part): (u32, &Seen, Part),
        (bars, sweep): (Option<f64>, Option<f32>),
    ) -> bool {
        let (m, id) = (cx.m, Id::new("capture").with("tape"));
        let painter = ui.painter().clone();
        let painter = &painter;
        let ruler = field.with_max_y(field.top() + m.u(0.62));
        let tape = field.with_min_y(ruler.bottom() + m.u(0.1));
        let whole = painter;
        // What lies beside the window is not drawn; the grips reach over its ends.
        let within = field.expand2(vec2(m.u(0.14), 0.0));
        let painter = &painter.with_clip_rect(within.intersect(painter.clip_rect()));
        let (first, long) = (seen.view.0, (seen.view.1 - seen.view.0).max(1) as f32);
        let x_of = |f: u64| tape.left() + (f as f64 - first as f64) as f32 / long * tape.width();
        let line = |f: u64, w: f32, alpha: f32| {
            let x = x_of(f);
            if !tape.x_range().contains(x) {
                return;
            }
            let r = Rect::from_x_y_ranges(x - 0.5 * w..=x + 0.5 * w, tape.y_range());
            painter.rect_filled(r, 0.0, gear::grid(cx, Color32::WHITE, alpha));
        };
        for &cut in &seen.bars {
            line(cut, 0.5 * m.t(), 0.1);
        }
        for &cut in &seen.begins {
            line(cut, 1.4 * m.t(), 0.3);
        }
        let (a, b) = (x_of(part.from), x_of(part.to));
        let picked = Rect::from_x_y_ranges(a..=b, tape.y_range());
        painter.rect_filled(picked, m.u(0.1), seen.color.gamma_multiply(0.14));
        let step = tape.width() / seen.wave.len().max(1) as f32;
        let top = (seen.wave.iter()).fold(0.05_f32, |t, w| t.max(w.1).max(-w.0));
        for (k, w) in seen.wave.iter().enumerate() {
            let x = tape.left() + (k as f32 + 0.5) * step;
            let within = (a..b).contains(&x);
            let base = seen.color.gamma_multiply(if within { 1.0 } else { 0.32 });
            let share = (x - a) / (b - a).max(1.0);
            let ink = lit(base, share, sweep.filter(|_| within));
            let y = (tape.center().y, 0.46 * tape.height());
            gear::wave_bar(painter, (x, step), y, (w.0 / top, w.1 / top), ink);
        }
        gear::rim(painter, cx, picked, m.u(0.12), m.u(0.07));
        let ends = [a, b];
        for (x, grip) in ends.into_iter().zip([Grip::From, Grip::To]) {
            let size = vec2(m.u(0.28), m.u(1.15));
            let r = Rect::from_center_size(pos2(x, tape.center().y), size);
            let held = self.grip == Some(grip);
            gear::cap(painter, cx, if held { r.expand(m.u(0.04)) } else { r });
        }
        // The seconds, where the word of the part leaves them room.
        let mid = 0.5 * (a + b);
        let word = match bars {
            Some(n) if (n - n.round()).abs() < 0.03 && n >= 0.9 => {
                format!("{n:.0} BAR{}", if n < 1.5 { "" } else { "S" })
            }
            _ => format!(
                "{:.1} s",
                (part.to - part.from) as f64 / f64::from(rate.max(1))
            ),
        };
        let half = m.u(0.95);
        let mid = mid.clamp(ruler.left() + half, ruler.right() - half);
        let at = Rect::from_x_y_ranges(mid - half..=mid + half, ruler.y_range());
        gear::label(
            painter,
            cx,
            at,
            Align2::CENTER_CENTER,
            &word,
            8,
            gear::ink(cx, 0.95),
        );
        let ink = gear::ink(cx, 0.5);
        let secs = long / rate.max(1) as f32;
        let every = [2.0, 5.0, 10.0_f32].into_iter().find(|e| secs / e < 5.0);
        let every = every.unwrap_or(10.0);
        // How long before the end of all the window ends.
        let past = (seen.ends.1 - seen.view.1) as f32 / rate.max(1) as f32;
        for k in (past / every).ceil() as u32..=((past + secs) / every) as u32 {
            let back = k as f32 * every;
            let x = tape.right() - (back - past) / secs * tape.width();
            let (align, r) = match k {
                0 => (Align2::RIGHT_CENTER, ruler.with_min_x(x - m.u(1.2))),
                _ => (
                    Align2::CENTER_CENTER,
                    Rect::from_x_y_ranges(x - m.u(0.7)..=x + m.u(0.7), ruler.y_range()),
                ),
            };
            let (l, end) = (ruler.left() - 1.0, ruler.right() + m.u(0.3));
            if r.left() < l || r.right() > end || r.intersects(at) {
                continue;
            }
            let word = if k == 0 {
                "NOW".to_owned()
            } else {
                format!("-{back:.0} s")
            };
            gear::label(painter, cx, r, align, &word, 7, ink);
        }
        if seen.view != seen.ends {
            // Where in all of it the window is.
            let all = (seen.ends.1 - seen.ends.0).max(1) as f32;
            let x = |f: u64| tape.left() + (f - seen.ends.0) as f32 / all * tape.width();
            let y = field.bottom() - m.u(0.07)..=field.bottom();
            let track = Rect::from_x_y_ranges(tape.x_range(), y.clone());
            whole.rect_filled(track, 0.0, gear::ink(cx, 0.12));
            let here = Rect::from_x_y_ranges(x(seen.view.0)..=x(seen.view.1), y);
            whole.rect_filled(here, 0.0, gear::ink(cx, 0.6));
        }
        // The finger: the grip nearest to it, or the whole part.
        let touch = focus::interact(ui, field.expand(m.u(0.12)), id, Sense::click_and_drag());
        let (pos, origin) = ui.input(|i| (i.pointer.interact_pos(), i.pointer.press_origin()));
        // Two fingers: the place under them stays there, near or far.
        let two = ui.input(|i| i.multi_touch().filter(|t| t.num_touches >= 2));
        if let (Some(two), Some(at), Some((a, b))) = (two, pos, self.view)
            && field.expand(m.u(0.3)).contains(at)
        {
            self.grip = None;
            let share = f64::from((two.center_pos.x - tape.left()) / tape.width());
            let by = f64::from(two.translation_delta.x / tape.width());
            let zoom = f64::from(crate::ui::navigator::zoom_delta(ui)).max(0.05);
            let new = ((b - a) / zoom).clamp(
                CLOSE * f64::from(rate),
                ((seen.ends.1 - seen.ends.0) as f64).max(CLOSE * f64::from(rate)),
            );
            let under = a + (share - by) * (b - a);
            let from = under - share * new;
            if zoom != 1.0 || by != 0.0 {
                self.view = Some((from, from + new));
            }
            return false;
        }
        let frame = |x: f32| {
            let share = ((x - tape.left()) / tape.width()).clamp(0.0, 1.0);
            first + (share * long) as u64
        };
        let nearest = |f: u64| (0..seen.cuts.len()).min_by_key(|&k| seen.cuts[k].abs_diff(f));
        let place = |f: u64| seen.cuts.iter().position(|&c| c.abs_diff(f) < 256);
        let (Some(from), Some(to)) = (place(part.from), place(part.to)) else {
            return false;
        };
        if touch.drag_started()
            && let Some(at) = origin
        {
            let near = |x: f32| (at.x - x).abs();
            let reach = m.u(0.9).min((b - a) / 3.0).max(m.u(0.4));
            self.grip = match (near(a), near(b)) {
                _ if at.y < ruler.bottom() && seen.view != seen.ends => Some(Grip::Tape),
                (p, q) if p.min(q) > reach => match (a..b).contains(&at.x) {
                    true => nearest(frame(at.x)).map(Grip::All),
                    false if at.x < a => Some(Grip::From),
                    false => Some(Grip::To),
                },
                (p, q) if p < q => Some(Grip::From),
                _ => Some(Grip::To),
            };
        }
        let last = seen.cuts.len() - 1;
        let mut new = (from, to);
        if let (Some(grip), Some(at), true) = (self.grip, pos, touch.dragged()) {
            let k = nearest(frame(at.x)).unwrap_or(0);
            match grip {
                Grip::Tape => {
                    let by = ui.input(|i| i.pointer.delta().x) / tape.width();
                    if let Some((a, b)) = self.view.filter(|_| by != 0.0) {
                        let by = f64::from(by) * (b - a);
                        self.view = Some((a - by, b - by));
                    }
                }
                Grip::From => new.0 = k.min(to - 1),
                Grip::To => new.1 = k.max(from + 1),
                Grip::All(began) => {
                    let by = (k as i64 - began as i64).clamp(-(from as i64), (last - to) as i64);
                    new = ((from as i64 + by) as usize, (to as i64 + by) as usize);
                    self.grip = Some(Grip::All((began as i64 + by) as usize));
                }
            }
        }
        if !touch.dragged() {
            self.grip = None;
        }
        let mut hear = false;
        if touch.clicked()
            && let Some(at) = pos
        {
            match (a..=b).contains(&at.x) {
                true => hear = true,
                // As long as it was, where the finger came down.
                false => {
                    let n = to - from;
                    let k = (seen.cuts.iter()).rposition(|&c| c <= frame(at.x));
                    let k = k.unwrap_or(0).min(last - n);
                    new = (k, k + n);
                }
            }
        }
        if new != (from, to) {
            // Without the bars there is nothing it falls into.
            if !self.free {
                crate::haptics::play(ui.ctx(), crate::haptics::Kind::Detent);
            }
            self.taken = Some((seen.cuts[new.0], seen.cuts[new.1]));
        }
        hear
    }
}

/// `base` at `share` of its way with the light of a sound that has come to `at`: white where it is, fading behind it.
fn lit(base: Color32, share: f32, at: Option<f32>) -> Color32 {
    match at.map(|at| at - share) {
        Some(back) if (0.0..0.16).contains(&back) => gear::mix(Color32::WHITE, base, back / 0.16),
        _ => base,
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
    (on, at): (bool, Option<f32>),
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
    wave(painter, cx, pic.shrink(m.u(0.1)), peaks, |x| {
        lit(tone, x, at.filter(|_| on))
    });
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
