//! The audio editor in the studio gear look (owner): the lower block with `CLIP`,
//! `WARP` and `SLICE` ([`crate::ui::block`], as the drum editor and the piano roll have it), and over it the sound as the
//! gear's bars, lit where it has just played.
//!
//! The block shows what the audio clip's panel under the transport bar has ([`crate::ui::sample_row`]), which it takes
//! the place of: it draws from the same [`Row`] and asks the app for the same [`RowAction`]s.

use eframe::egui::{self, Align2, Color32, Id, Painter, Pos2, Rect, Stroke, Ui, pos2, vec2};

use super::tools::slice_level;
use super::{AudioEditor, COMP, FLIP, LANES, Peaks, Wave};
use crate::metrics::Metrics;
use crate::sample_cache::Waveform;
use crate::song::PPQ;
use crate::song::comp;
use crate::song::points::{Point, shape_value};
use crate::ui::UiCtx;
use crate::ui::automation::geom::Frame;
use crate::ui::block::{self, Key, Knob};
use crate::ui::clips::TimeAxis;
use crate::ui::popup::{self, PopupItem};
use crate::ui::sample_row::{Ctl, Page, Row, RowAction, level_text, pan_text, speed_text};
use crate::ui::step_seq::deck::Split;
use crate::ui::widgets::gear;
use honeydew_audio::clip_edit::ClipEdit;

/// The height the editor opens at with its block, in U: the ruler, a good stretch of sound and the whole page.
pub(crate) const BLOCK_FIT: f32 = 20.0;
const TABS: [&str; 5] = ["CLIP", "WARP", "SLICE", "FLIP", "COMP"];
/// The first of [`LANES`] that is a page.
const PAGES: usize = 3;
/// How far apart the bars of the sound stand, in U: some 170 of them across a phone.
const STEP: f32 = 0.116;

/// What the view gives the editor's block each frame, and what the block asks of the app.
#[derive(Debug, Default)]
pub(crate) struct Desk {
    /// The clip's values and its sample's name; `None`: the editor is the classic one, without a block.
    pub row: Option<(Row<'static>, String)>,
    pub side: bool,
    pub asked: Option<RowAction>,
    /// `LOOP`: the clip is the song's play loop, or shall (not) be.
    pub looped: bool,
    pub set_loop: Option<bool>,
    /// `M`: the clip is mute, or shall (not) be.
    pub muted: bool,
    pub set_mute: Option<bool>,
    /// `COPY`: the clip goes to the playlist's clipboard.
    pub copy: bool,
    /// `MORE`'s list is open, over its key.
    pub more: Option<Pos2>,
}

impl AudioEditor {
    /// Draws the block in `split`; its tabs and its lane keys pick the editor's lane.
    pub(super) fn deck(&mut self, ui: &mut Ui, cx: &UiCtx, id: Id, split: Split, ink: Color32) {
        let Some((row, name)) = self.desk.row.clone() else {
            return;
        };
        let page = self.lane.saturating_sub(PAGES - 1);
        (self.block.page, self.block.fields) = (page, true);
        let label = match row.page {
            Page::Warp(w) => match w.pins {
                0 => format!("{} hits", w.hits),
                1 => "1 marker".to_owned(),
                n => format!("{n} markers"),
            },
            _ if self.lane == COMP => self.comp_says(),
            // Which one of its lanes, else how the locks are made.
            Page::Slice(_) if self.lane == FLIP && self.comping.count > 1 => {
                format!("lane {}", comp::NAMES[self.comping.picked])
            }
            Page::Slice(s) if self.lane == FLIP => self.flip_says(s.count),
            Page::Slice(s) => match (self.tools.picked, s.count) {
                (Some(i), n) if s.picked.is_some() => format!("Slice {} of {n}", i + 1),
                (_, 1) => "1 slice".to_owned(),
                (_, n) => format!("{n} slices"),
            },
            Page::Clip if name.is_empty() => "No sample".to_owned(),
            Page::Clip => name,
        };
        // `MODE` says how the clip is stretched, whatever is done to it: it has one place on every page (the owner's idea).
        let mode = match row.page {
            Page::Warp(w) => w.mode,
            _ => self.mode.unwrap_or(row.mode),
        };
        // With a slice in focus its key stands there, and is the way back to all of them.
        let focus = (self.aim.filter(|_| matches!(row.page, Page::Slice(_))))
            .map(|(aim, _)| format!("SLICE {}", aim.number));
        let field = match &focus {
            _ if self.desk.side => None,
            Some(name) => Some(Key::lit(name, true)),
            None => (self.lane < FLIP).then(|| Key::of("MODE", mode.name())),
        };
        let at = (id.with("block"), split);
        if (self.block).tabs_with(ui, cx, at, &TABS, (&label, field), ink) {
            match focus {
                Some(_) => self.tools.leave(),
                None => self.desk.asked = Some(RowAction::Tap(Ctl::Mode)),
            }
        }
        if self.block.page != page {
            self.lane = match self.block.page {
                0 => self.envelope,
                k => PAGES - 1 + k,
            };
        }
        let Some(rect) = split.page else {
            return;
        };
        let outer = ui.clip_rect();
        ui.set_clip_rect(outer.intersect(rect));
        match row.page {
            _ if self.lane == COMP => self.comp_page(ui, cx, (id, rect), ink),
            Page::Slice(s) if self.lane == FLIP => self.flip_page(ui, cx, (id, rect), s, ink),
            _ => self.page(ui, cx, (id, rect), row, ink),
        }
        ui.set_clip_rect(outer);
    }

    /// The page: the knobs and a row of keys, each kind at the place it has in the drum editor's block. A page whose row
    /// has not come yet (its tab was tapped in this frame) has none.
    fn page(&mut self, ui: &mut Ui, cx: &UiCtx, (id, rect): (Id, Rect), row: Row, ink: Color32) {
        let m = cx.m;
        let (turn, foot) = block::parts(block::area(rect, m), m);
        let keys = |ui: &mut Ui, name: &str, rect: Rect, ctls: &[(Ctl, Key)]| {
            let keys: Vec<Key> = ctls.iter().map(|c| c.1).collect();
            block::keys(ui, cx, (id.with(name), rect), &keys, ink).map(|(k, at)| (ctls[k].0, at))
        };
        let of = |ctl: Ctl, name: &'static str| {
            let (_, on, enabled) = row.button(ctl);
            let key = Key {
                disabled: !enabled,
                ..Key::lit(name, on)
            };
            (ctl, key)
        };
        // What the app has no control for: the key's name says it.
        let own = |name, on| (Ctl::All, Key::lit(name, on));
        let more = own("MORE", false);
        // On a phone on its side the tabs have no room for the mode: it fills the last two places of the knobs' row.
        let sixth = turn.width() / 6.0;
        let field = match row.page {
            _ if !self.desk.side => None,
            Page::Slice(_) => None,
            Page::Clip => Some(row.mode),
            Page::Warp(w) => Some(w.mode),
        };
        let turn = match field {
            Some(mode) => {
                let at = turn.with_min_x(turn.right() - 2.0 * sixth);
                let seat = Rect::from_center_size(
                    at.center(),
                    vec2(at.width() - m.u(0.3), m.u(2.05).min(at.height())),
                );
                let mode = (Ctl::Mode, Key::of("MODE", mode.name()));
                if keys(ui, "mode", seat, &[mode]).is_some() {
                    self.desk.asked = Some(RowAction::Tap(Ctl::Mode));
                }
                turn.with_max_x(at.left())
            }
            None => turn,
        };
        let (name, foot_keys): (_, Vec<(Ctl, Key)>) = match row.page {
            Page::Clip => (
                "clip foot",
                vec![
                    (Ctl::Pick, Key::new("LOAD")),
                    own("M", self.desk.muted),
                    own("LOOP", self.desk.looped),
                    of(Ctl::Normalize, "NORM"),
                    of(Ctl::Rev, "REV"),
                    own("COPY", false),
                    more,
                ],
            ),
            Page::Warp(w) => {
                let (ctl, key) = (Ctl::PinAll, Key::new("PIN ALL"));
                let disabled = w.hits == 0;
                (
                    "warp foot",
                    vec![
                        of(Ctl::Sync, "SYNC"),
                        of(Ctl::FitBars, "FIT"),
                        (ctl, Key { disabled, ..key }),
                        of(Ctl::Unpin, "UNPIN"),
                        of(Ctl::ToBeat, "TO BEAT"),
                        of(Ctl::ClearWarp, "CLEAR"),
                        more,
                    ],
                )
            }
            Page::Slice(s) => {
                let cut = match s.grid {
                    true => (Ctl::CutHits, Key::of("CUT AT", "GRID")),
                    false => (Ctl::CutGrid, Key::of("CUT AT", "HITS")),
                };
                // What works on one slice waits until one is picked.
                let one = |ctl: Ctl, name| {
                    let (ctl, key) = of(ctl, name);
                    let disabled = key.disabled || s.picked.is_none();
                    (ctl, Key { disabled, ..key })
                };
                (
                    "slice foot",
                    vec![
                        cut,
                        one(Ctl::SliceMute, "M"),
                        one(Ctl::Split, "SPLIT"),
                        one(Ctl::Join, "JOIN"),
                        one(Ctl::SliceRev, "REV"),
                        of(Ctl::ToPads, "TO PADS"),
                        more,
                    ],
                )
            }
        };
        let tapped = keys(ui, name, foot, &foot_keys).and_then(|(ctl, at)| {
            if ctl != Ctl::All {
                return Some(ctl);
            }
            let k = (0..foot_keys.len()).find(|&k| {
                block::cells(foot, &vec![1.0; foot_keys.len()], block::KEYS_H, m)[k].contains(at)
            });
            match k.map_or("", |k| foot_keys[k].1.name) {
                "M" => self.desk.set_mute = Some(!self.desk.muted),
                // The song's, not the clip's.
                "LOOP" => self.desk.set_loop = Some(!self.desk.looped),
                "COPY" => self.desk.copy = true,
                _ => self.desk.more = Some(at),
            }
            None
        });
        let tapped = tapped.or_else(|| self.more(ui, cx, id, row));
        if let Some(ctl) = tapped {
            self.desk.asked = Some(match ctl {
                Ctl::Pick => RowAction::Pick,
                Ctl::Rev | Ctl::Sync => RowAction::Set {
                    ctl,
                    v: if row.button(ctl).1 { 0.0 } else { 1.0 },
                    done: true,
                },
                _ => RowAction::Tap(ctl),
            });
        }

        let ctls: &[Ctl] = match row.page {
            Page::Clip => &[Ctl::Level, Ctl::Pan, Ctl::Speed, Ctl::Pitch],
            Page::Warp(_) => &[Ctl::Tighten, Ctl::Swing, Ctl::Sens, Ctl::Bpm],
            // A slice that repeats: which part of it does. How many slices there are is no matter while one is worked on.
            Page::Slice(s) if s.picked.is_some_and(|s| s.repeat > 1) => &[
                Ctl::SliceGain,
                Ctl::SlicePitch,
                Ctl::SliceRepeat,
                Ctl::SliceDecay,
                Ctl::SliceFade,
                Ctl::SlicePart,
            ],
            Page::Slice(s) if s.grid => &[
                Ctl::SliceGain,
                Ctl::SlicePitch,
                Ctl::SliceRepeat,
                Ctl::SliceDecay,
                Ctl::SliceFade,
                Ctl::CutStep,
            ],
            Page::Slice(_) => &[
                Ctl::SliceGain,
                Ctl::SlicePitch,
                Ctl::SliceRepeat,
                Ctl::SliceDecay,
                Ctl::SliceFade,
                Ctl::Sens,
            ],
        };
        let says: Vec<_> = (ctls.iter())
            .map(|&ctl| {
                move |v: f32| match (ctl, row.page) {
                    // The hits it finds, the slices it makes: the count is what is looked for.
                    (Ctl::Sens, Page::Warp(w)) => w.hits.to_string(),
                    (Ctl::Sens, Page::Slice(s)) => s.count.to_string(),
                    (Ctl::CutStep, _) => row.step_name(v),
                    _ => row.text(ctl, v),
                }
            })
            .collect();
        let one = matches!(row.page, Page::Slice(s) if s.picked.is_none());
        let cells: Vec<Knob> = (ctls.iter().zip(&says))
            .map(|(&ctl, text)| Knob {
                name: match ctl {
                    Ctl::Sens => "HITS",
                    _ => row.name_of(ctl),
                },
                value: row.get(ctl),
                default: row.default_of(ctl),
                text,
                steps: row.steps_of(ctl),
                marks: &[],
                off: one && !matches!(ctl, Ctl::Sens | Ctl::CutStep | Ctl::SliceFade),
            })
            .collect();
        let id = id.with(("knobs", self.lane.max(PAGES - 1)));
        let turned = block::knobs(ui, cx, (id, turn), &cells, ink, false);
        // The one last turned is let go of a frame after its last value.
        let last = id.with("last");
        if let Some((k, v)) = turned.to {
            self.desk.asked = Some(RowAction::Set {
                ctl: ctls[k],
                v,
                done: turned.done,
            });
            ui.data_mut(|d| d.insert_temp(last, k));
        } else if turned.done {
            let k = ui.data(|d| d.get_temp::<usize>(last)).unwrap_or(0);
            let ctl = ctls[k.min(ctls.len() - 1)];
            self.desk.asked = Some(RowAction::Set {
                ctl,
                v: row.get(ctl),
                done: true,
            });
        }
    }
}

/// What `MORE` offers.
#[derive(Clone, Copy, Debug, PartialEq)]
enum MorePick {
    /// The curve over the sound, one of [`LANES`]; `None`: only the sound (owner, 26.12.).
    Curve(Option<usize>),
    Do(Ctl),
}

impl AudioEditor {
    /// `MORE`'s list while it is open: the curve that is drawn over the sound, and on the slices' page what works on all
    /// of them. The control that was picked.
    fn more(&mut self, ui: &Ui, cx: &UiCtx, id: Id, row: Row) -> Option<Ctl> {
        let at = self.desk.more?;
        let shown = self.curve.then_some(self.lane);
        let curve = |row: usize, k: Option<usize>, name| PopupItem {
            current: self.lane < PAGES && shown == k,
            ..PopupItem::new(MorePick::Curve(k), 0, row, name)
        };
        let mut items = vec![
            PopupItem::header(0, 0, "Curve"),
            curve(1, None, "None"),
            curve(2, Some(0), "Level"),
            curve(3, Some(1), "Pan"),
            curve(4, Some(2), "Speed"),
        ];
        if matches!(row.page, Page::Slice(_)) {
            items.push(PopupItem::header(1, 0, "All slices"));
            let all = [(Ctl::ToClips, "To clips"), (Ctl::Reset, "Reset")];
            for (k, (ctl, name)) in all.into_iter().enumerate() {
                items.push(PopupItem {
                    disabled: !row.button(ctl).2,
                    ..PopupItem::new(MorePick::Do(ctl), 1, k + 1, name)
                });
            }
        }
        let bounds = ui.ctx().content_rect();
        let out = popup::show(ui.ctx(), id.with("more menu"), at, bounds, &items, cx);
        if out.close {
            self.desk.more = None;
            ui.ctx().request_repaint();
        }
        match out.selected? {
            MorePick::Curve(k) => {
                self.curve = k.is_some();
                (self.lane, self.envelope) = (k.unwrap_or(0), k.unwrap_or(0));
                None
            }
            MorePick::Do(ctl) => Some(ctl),
        }
    }
}

/// The scale at the left of the grid: what the curve's heights are, for `lane`.
pub(super) fn scale(painter: &Painter, cx: &UiCtx, f: &Frame, lane: usize) {
    let m = cx.m;
    painter.rect_filled(f.column, 0.0, gear::shade(cx, -0.5));
    // The window beside it is parted from it by a wall of the plate, as the rows over it are, whose shadow falls into the
    // window (owner, 28.12.).
    let (right, t) = (f.column.right(), m.t());
    let wall = f.column.with_min_x(right - 1.6 * t);
    gear::metal(painter, cx, wall, (gear::HEAD_TONE, gear::HEAD_TONE));
    let light = wall.with_max_x(wall.left() + 0.4 * t);
    painter.rect_filled(light, 0.0, gear::shade(cx, 0.26));
    let dark = wall.with_min_x(right - 0.4 * t);
    painter.rect_filled(dark, 0.0, gear::shade(cx, -0.8));
    let level = |db: f32| ((db + 60.0) / 66.0).powf(1.0 / 0.6);
    let marks: Vec<(f32, String)> = match lane {
        0 => ([6.0, 0.0, -6.0, -12.0, -24.0].iter())
            .map(|&db| (level(db), format!("{db:+.0}").replace("+0", "0")))
            .collect(),
        1 => vec![(1.0, "R".into()), (0.5, "C".into()), (0.0, "L".into())],
        2 => vec![(1.0, "+24".into()), (0.5, "0".into()), (0.0, "-24".into())],
        _ => return,
    };
    let v = f.value;
    for (at, text) in marks {
        let y = v.bottom() - at * v.height();
        let line = Stroke::new(m.t() * 0.5, gear::ink(cx, 0.25));
        painter.hline(
            f.column.right() - m.u(0.22) - 1.6 * m.t()..=f.column.right() - 1.6 * m.t(),
            y,
            line,
        );
        let room = Rect::from_center_size(
            pos2(f.column.center().x - m.u(0.14), y),
            vec2(m.u(1.1), m.u(0.5)),
        );
        gear::label(
            painter,
            cx,
            room,
            Align2::RIGHT_CENTER,
            &text,
            7,
            gear::ink(cx, 0.5),
        );
    }
}

/// How loud the sound is at content tick `at` by the level's `points`, against what it is without any: 1 at 0 dB.
pub(super) fn through(points: &[Point], at: f64, max: f32) -> f32 {
    let value = |p: &Point| f32::from(p.value) / max;
    let next = points.partition_point(|p| f64::from(p.tick) <= at);
    let v = match (next.checked_sub(1).map(|i| &points[i]), points.get(next)) {
        (Some(a), Some(b)) => {
            let k = (at - f64::from(a.tick)) / f64::from(b.tick - a.tick).max(1.0);
            shape_value(a.shape, value(a).into(), value(b).into(), k) as f32
        }
        (Some(p), None) | (None, Some(p)) => value(p),
        (None, None) => return 1.0,
    };
    match v > 0.0 {
        true => 10f32.powf((66.0 * v.powf(0.6) - 60.0) / 20.0).min(1.0),
        false => 0.0,
    }
}

/// How far the light trails behind the sound, in U.
pub(super) const LIGHT: f32 = 4.5;

/// The light that runs through the sound as it plays.
#[derive(Clone, Copy)]
pub(super) struct Played {
    pub x: f32,
    /// The ends of a slice that sounds alone: it lights nothing beside it.
    pub within: Option<[f32; 2]>,
}

impl Played {
    /// How brightly the bar at `x`, `step` wide, shines, 0 … 1.
    fn at(self, x: f32, step: f32, m: &Metrics) -> f32 {
        let inside = (self.within).is_none_or(|[a, b]| (a - 0.5 * step..=b).contains(&x));
        let behind = (self.x - x) / m.u(LIGHT);
        if inside && (0.0..1.0).contains(&behind) {
            (1.0 - behind).powi(2)
        } else {
            0.0
        }
    }
}

/// The sound as the gear's bars, as fine as the eye tells them apart: standing on the content's time, so that they go
/// along as it scrolls, each from the lowest to the highest the sound goes there, all in one tone, bright where it `played` just now. They are as high as the
/// clip is heard: the level's `points` (of `max`), the slices' fades and decays take from them.
#[allow(clippy::too_many_arguments)]
pub(super) fn bars(
    painter: &Painter,
    m: &Metrics,
    peaks: &mut Peaks,
    (f, axis): (&Frame, TimeAxis),
    (source, wave, edit): (&Waveform, Wave, Option<&ClipEdit>),
    // `from`: the beat of the clip the sound begins at, where it is one of several rounds.
    (points, max, from): (&[Point], u16, f64),
    ink: &dyn Fn(f64) -> Color32,
    played: Option<Played>,
    tempo: f64,
) {
    // Each bar stands for a part of the sound that does not change as the view zooms: they only move apart. Where they have
    // moved too far, each parts into its two halves.
    let (level, parted) = peaks.level(painter.ctx(), axis.beat_w, m.u(STEP));
    let bpp = 2f64.powi(level);
    let step = (bpp * f64::from(axis.beat_w)) as f32;
    // Whole pairs.
    let first = (((f.grid.left() - axis.origin) / (2.0 * step)).floor() * 2.0).max(0.0);
    let count = (((f.grid.right() - axis.origin) / (2.0 * step)).ceil() * 2.0) - first;
    if count <= 0.0 {
        return;
    }
    let left = f64::from(first) * bpp;
    let cols = peaks.get(source, (wave, edit), left, bpp, count as usize);
    let of = |i: usize| {
        (cols.iter().filter_map(|c| c.get(i))).fold((0.0f32, 0.0f32), |(a, b), &(low, high)| {
            (a.min(low), b.max(high))
        })
    };
    let wide = egui::lerp(2.0 * step..=step, parted);
    let (cy, half) = (f.value.center().y, 0.5 * f.value.height());
    let end = wave.end();
    let sliced = edit.filter(|e| !e.slices.is_empty());
    let places = sliced.map(|e| e.places()).unwrap_or_default();
    let clip_ms = end * 60_000.0 / tempo.max(1.0);
    for i in 0..count as usize {
        let beat = left + (i as f64 + 0.5) * bpp;
        if beat < 0.0 || beat >= end {
            continue;
        }
        let (mut low, mut high) = of(i);
        let mut x = axis.origin + (first + i as f32 + 0.5) * step;
        if parted < 1.0 {
            // Both halves come out of the middle of the bar they were.
            let other = of(i ^ 1);
            low = egui::lerp(low.min(other.0)..=low, parted);
            high = egui::lerp(high.max(other.1)..=high, parted);
            let to_middle = if i % 2 == 0 { 0.5 } else { -0.5 };
            x += to_middle * step * (1.0 - parted);
        }
        let share = beat / end;
        let dst = if wave.reversed { 1.0 - share } else { share };
        let faded = sliced.map_or(1.0, |e| slice_level(e, &places, dst, clip_ms));
        let heard = through(points, (from + beat) * f64::from(PPQ), f32::from(max)) * faded * half;
        let glow = played.map_or(0.0, |p| p.at(x, wide, m));
        let tone = gear::mix(ink(from + beat), Color32::WHITE, 0.9 * glow);
        gear::wave_bar(painter, (x, wide), (cy, heard), (low, high), tone);
    }
}

/// What the curve's point at `at` is worth, in a small plate beside it.
pub(super) fn bubble(painter: &Painter, cx: &UiCtx, f: &Frame, at: Pos2, lane: usize, v: f32) {
    let m = cx.m;
    let (name, text) = match lane {
        0 => ("LEVEL", level_text(v)),
        1 => ("PAN", pan_text(v)),
        _ => ("SPEED", speed_text(v)),
    };
    let size = vec2(m.u(4.4), m.u(1.0));
    let g = f.grid;
    let low = at.y + m.u(1.7) + size.y < g.bottom();
    let y = if low {
        at.y + m.u(1.3)
    } else {
        at.y - m.u(1.3)
    };
    let x = at.x.clamp(
        g.left() + size.x / 2.0,
        (g.right() - size.x / 2.0).max(g.left() + size.x / 2.0),
    );
    let r = Rect::from_center_size(pos2(x, y), size);
    gear::plate(painter, cx, r, m.u(0.2));
    let ink = gear::ink(cx, 1.0);
    gear::label(
        painter,
        cx,
        r,
        Align2::CENTER_CENTER,
        &format!("{name} {text}"),
        8,
        ink,
    );
}

const _: () = assert!(LANES.len() == PAGES + 4);
