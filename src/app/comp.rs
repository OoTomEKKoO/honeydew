//! Clips with two or three sounds ([`crate::song::comp`]): what a second sound dropped into the audio editor becomes
//! (owner, 2.1.: `COMP`, `MIX`, `ADD TO END` or `REPLACE`, asked on a sheet with pictures), and what the keys of the `COMP`
//! page do.

use std::path::PathBuf;
use std::sync::Arc;

use eframe::egui::{self, Align2, Color32, Id, Rect, Sense, pos2, vec2};
use honeydew_audio::drums::DEFAULTS;
use honeydew_audio::sample::{MAX_FRAMES, SampleData};
use honeydew_audio::wav_writer::float32_wav;

use super::HoneydewApp;
use super::slicing::{DICE_PLAY_S, part};
use crate::audio_engine::fit_audio_clip;
use crate::metrics::Metrics;
use crate::sample_cache::{self, SampleCache};
use crate::song::comp::{Comp, LANES, NAMES, Part, Pattern, lasting, pauses};
use crate::song::{Clip, Event, PPQ, SamplerSlot};
use crate::ui::audio_editor::comp::COLORS;
use crate::ui::preview::ClipKey;
use crate::ui::sample_row::{Ctl, clip_mut};
use crate::ui::views::SongEdit;
use crate::ui::views::sample_picker::{
    Decoded, Replace, load_clip_sample, load_lane, sound_seconds,
};
use crate::ui::widgets::gear;
use crate::ui::{UiCtx, audio_editor, focus, sheet};

/// Bars in the sheet's pictures of a sound.
const BARS: usize = 96;
/// What does not play in them.
const SILENT: Color32 = Color32::from_gray(66);
/// How high the sheet is under its head, in U.
const SHEET: f32 = 14.5;

/// What a second sound becomes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Way {
    Comp,
    Mix,
    Add,
    Replace,
}

impl Way {
    const ALL: [(Self, &'static str, &'static str); 4] = [
        (Self::Comp, "COMP", "Both stay. You swipe who plays when."),
        (Self::Mix, "MIX", "Both at once, as one sound"),
        (Self::Add, "ADD TO END", "One after the other"),
        (Self::Replace, "REPLACE", "The new one instead"),
    ];
}

/// A sound dropped on a clip that has one: its sheet is open.
pub(super) struct Dropped {
    key: ClipKey,
    path: PathBuf,
    decoded: Decoded,
    /// How loud both are along their way: the clip's, and the new one.
    levels: [Vec<f32>; 2],
}

/// How loud `sample` is in each of `cells` equal parts.
fn levels(sample: &SampleData, cells: usize) -> Vec<f32> {
    let n = sample.frames();
    (0..cells)
        .map(|k| {
            let (a, b) = (k * n / cells, (k + 1) * n / cells);
            let every = ((b - a) / 512).max(1);
            let side =
                |s: &[f32]| (s[a..b].iter().step_by(every)).fold(0.0f32, |p, v| p.max(v.abs()));
            side(&sample.left).max(sample.right.as_ref().map_or(0.0, |r| side(r)))
        })
        .collect()
}

/// [`levels`] for a picture: the loudest is 1.
fn drawn(sample: &SampleData) -> Vec<f32> {
    let all = levels(sample, BARS);
    let top = all.iter().copied().fold(1e-6, f32::max);
    all.into_iter().map(|v| v / top).collect()
}

/// Where lane A of `slot`, `beats` long, is quiet, sixteenth by sixteenth, and whether it really pauses there.
fn quiet(samples: &SampleCache, slot: &SamplerSlot, beats: f64) -> (Vec<bool>, bool) {
    let cells = ((beats * 4.0).round() as usize).clamp(4, 64);
    let Some(sound) = samples.heard(&slot.solo(0)) else {
        return (vec![false; cells], false);
    };
    let mut all = levels(&sound, cells);
    if slot.file.reverse {
        all.reverse();
    }
    let loudest = all.iter().copied().fold(0.0, f32::max);
    let silent = all.iter().filter(|l| **l < 0.125 * loudest).count();
    (pauses(&all), 8 * silent >= cells)
}

/// How many beats lane A of `slot` lasts.
fn beats(samples: &SampleCache, slot: &SamplerSlot, bpm: f64) -> Option<f64> {
    Some(sound_seconds(samples, slot)? * lasting(slot) * bpm / 60.0)
}

/// `slot` playing lane A alone, or `other` at A's length and rate, with all a clip does to a sound in it: its level, pan and
/// speed, backwards if it does.
fn baked(
    samples: &SampleCache,
    slot: &SamplerSlot,
    other: Option<SamplerSlot>,
) -> Option<Arc<SampleData>> {
    let mut made = slot.clone();
    if other.is_none() && made.file.comp.is_some() {
        // All its lanes, as they are put together already.
        return samples.heard(&made);
    }
    let lane = usize::from(other.is_some());
    let plan = vec![Part { end: 1.0, lane }];
    made.file.comp = Some(Box::new(Comp::new(other.unwrap_or_default(), plan)));
    samples.heard(&made)
}

/// `sample` at `rate`.
fn at_rate(sample: &SampleData, rate: u32) -> Vec<Vec<f32>> {
    let step = f64::from(sample.sample_rate) / f64::from(rate.max(1));
    let n = (sample.frames() as f64 / step) as usize;
    let side = |s: &Arc<[f32]>| -> Vec<f32> {
        if step == 1.0 {
            return s.to_vec();
        }
        let at = |i: usize| s.get(i).copied().unwrap_or(0.0);
        (0..n)
            .map(|k| {
                let pos = k as f64 * step;
                let (i, t) = (pos as usize, pos.fract() as f32);
                at(i) + (at(i + 1) - at(i)) * t
            })
            .collect()
    };
    std::iter::once(&sample.left)
        .chain(&sample.right)
        .map(side)
        .collect()
}

/// `a` and `b`, of one rate, at once or, `after`, one behind the other: their channels.
fn joined(a: &SampleData, b: &SampleData, after: bool) -> Vec<Vec<f32>> {
    let (a, b) = (at_rate(a, a.sample_rate), at_rate(b, a.sample_rate));
    let sides = a.len().max(b.len());
    (0..sides)
        .map(|k| {
            let mut out = a[k.min(a.len() - 1)].clone();
            let more = &b[k.min(b.len() - 1)];
            if after {
                out.extend_from_slice(more);
                out.truncate(MAX_FRAMES);
            } else {
                out.iter_mut().zip(more).for_each(|(x, y)| *x += y);
            }
            out
        })
        .collect()
}

/// The parameters an envelope of `clip` sets, as they are by themselves: in a sound put together beforehand they would count
/// twice.
fn leave_to_envelopes(clip: &mut Clip) {
    let driven: Vec<usize> = (clip.events.iter())
        .filter_map(|e| match e {
            Event::Envelope { env_param, .. } => usize::try_from(*env_param).ok(),
            _ => None,
        })
        .filter(|&k| k < 3)
        .collect();
    if let Some(slot) = clip.file.sample.as_deref_mut() {
        driven.iter().for_each(|&k| slot.params[k] = DEFAULTS[k]);
    }
}

impl HoneydewApp {
    /// Whether clip `key` has a sound that is there: another one dropped on it is a second one.
    pub(super) fn has_sound(&self, key: ClipKey) -> bool {
        let slot = key.clip(&self.song).and_then(|c| c.file.sample.as_deref());
        slot.is_some_and(|s| sound_seconds(&self.audio.samples, s).is_some())
    }

    /// Opens the sheet that asks what the file at `path`, dropped on clip `key`, becomes.
    pub(super) fn ask_drop(&mut self, key: ClipKey, path: PathBuf, decoded: Decoded) {
        let slot = key.clip(&self.song).and_then(|c| c.file.sample.as_deref());
        let here = slot.and_then(|s| self.audio.samples.heard(s));
        let (Some(here), Some(new)) = (here, &decoded.wave) else {
            return;
        };
        let levels = [drawn(&here), drawn(&new.data)];
        self.dropped = Some(Dropped {
            key,
            path,
            decoded,
            levels,
        });
    }

    /// The sheet while it is open, and what was picked on it.
    pub(super) fn drop_sheet(&mut self, ctx: &egui::Context, m: &Metrics, tick: u64) {
        let Some(dropped) = &self.dropped else {
            return;
        };
        let slot = (dropped.key.clip(&self.song)).and_then(|c| c.file.sample.as_deref());
        let Some(slot) = slot else {
            self.dropped = None;
            return;
        };
        let full = slot.lanes() >= LANES;
        let cx = &UiCtx {
            theme: &self.theme,
            m,
        };
        let title = dropped.path.file_stem().unwrap_or_default();
        let title = title.to_string_lossy();
        let word = match slot.lanes() {
            1 => format!("{} is here already", slot.name),
            n => format!("{n} sounds are here already"),
        };
        let next = COLORS[slot.lanes().min(LANES - 1)];
        let head = sheet::Head {
            title: &title,
            word: &word,
            color: Some(next),
        };
        let (id, mut picked) = (Id::new("drop sheet"), None);
        let levels = &dropped.levels;
        let closed = sheet::show(ctx, id, cx, head, m.u(SHEET), |ui, room| {
            let gap = m.u(0.2);
            let size = 0.5 * (room.size() - egui::Vec2::splat(gap));
            for (k, (way, name, says)) in Way::ALL.into_iter().enumerate() {
                let at = vec2((k % 2) as f32, (k / 2) as f32) * (size + egui::Vec2::splat(gap));
                let r = Rect::from_min_size(room.min + at, size);
                let off = way == Way::Comp && full;
                let sense = if off { Sense::hover() } else { Sense::click() };
                let touch = focus::interact(ui, r, id.with(name), sense);
                touch.widget_info(|| {
                    egui::WidgetInfo::labeled(egui::WidgetType::Button, !off, name)
                });
                crate::haptics::pressed(ui.ctx(), &touch, crate::haptics::Kind::Detent);
                let painter = ui.painter();
                gear::glass(painter, cx, r, m.u(0.25));
                let down = touch.is_pointer_button_down_on();
                gear::key_cap(painter, cx, r.shrink(m.u(0.06)), None, down);
                let screen = Rect::from_min_max(
                    r.min + vec2(m.u(0.42), m.u(0.42)),
                    pos2(r.right() - m.u(0.42), r.bottom() - m.u(2.15)),
                );
                gear::glass(painter, cx, screen, m.u(0.2));
                let strength = if off { 0.35 } else { 1.0 };
                picture(
                    painter,
                    screen.shrink(m.u(0.28)),
                    (way, levels),
                    next,
                    strength,
                );
                let words = r.shrink2(vec2(m.u(0.25), 0.0));
                let row = |from: f32, to: f32| {
                    words
                        .with_min_y(r.bottom() - m.u(from))
                        .with_max_y(r.bottom() - m.u(to))
                };
                let mid = Align2::CENTER_CENTER;
                let tone = gear::ink(cx, 0.95 * strength);
                gear::label(painter, cx, row(1.95, 1.15), mid, name, 11, tone);
                let says = if off { "Three sounds at most" } else { says };
                let tone = gear::ink(cx, 0.6);
                gear::label(painter, cx, row(1.15, 0.45), mid, says, 8, tone);
                if touch.clicked() {
                    picked = Some(way);
                }
            }
            picked.is_some()
        });
        if !closed {
            return;
        }
        let Some((dropped, way)) = self.dropped.take().zip(picked) else {
            return;
        };
        self.take_in(dropped, way, tick);
    }

    /// Makes of the dropped sound what was picked, in one step.
    fn take_in(&mut self, dropped: Dropped, way: Way, tick: u64) {
        let Dropped {
            key, path, decoded, ..
        } = dropped;
        let (bpm, bar) = (self.song.tempo_bpm, self.song.time_sig.bar_beats());
        let tempo = decoded.wave.as_ref().and_then(|w| w.data.meta.tempo);
        let Some(mut clip) = key.clip(&self.song).cloned() else {
            return;
        };
        let lanes = clip.file.sample.as_deref().map_or(1, SamplerSlot::lanes);
        if way == Way::Replace && lanes == 1 {
            self.slots.sample_picker.replace = Some(Replace { key, path, tempo });
            return;
        }
        let mut new = SamplerSlot::default();
        if !load_clip_sample(&mut new, &path, &self.files, tempo, bpm) {
            return self.drop_failed(&path, "");
        }
        leave_to_envelopes(&mut clip);
        let Some(slot) = clip.file.sample.as_deref_mut() else {
            return;
        };
        let samples = &mut self.audio.samples;
        samples.forget_missing();
        samples.absorb(decoded.samples);
        let fitted = |samples: &SampleCache, slot: &SamplerSlot| {
            let mut new = new.clone();
            let whole = sound_seconds(samples, slot)? * lasting(slot);
            new.fit_to(sound_seconds(samples, &new)?, whole);
            Some(new)
        };
        match way {
            Way::Replace => {
                // The lane that is worked on is another sound; the others stay.
                let lane = slot.picked();
                load_lane(slot, lane, &path, &self.files, (tempo, bpm), |_| samples);
            }
            Way::Comp => {
                let Some(lane) = fitted(samples, slot) else {
                    return;
                };
                match slot.file.comp.as_deref_mut() {
                    Some(comp) => {
                        comp.add(lane);
                    }
                    None => {
                        // Where the first one pauses the second one answers; else they take turns.
                        let whole = beats(samples, slot, bpm).unwrap_or(4.0);
                        let (pauses, real) = quiet(samples, slot, whole);
                        let first = if real {
                            Pattern::Answer
                        } else {
                            Pattern::Trade
                        };
                        let comp = Comp::new(lane, first.plan(2, &pauses));
                        slot.file.comp = Some(Box::new(comp));
                    }
                }
                let editor = &mut self.slots.audio_editor.editor;
                editor.tools.leave();
                editor.lane = audio_editor::COMP;
            }
            Way::Mix | Way::Add => {
                let after = way == Way::Add;
                let long = beats(samples, slot, bpm);
                let first = baked(samples, slot, None);
                let second = match after {
                    true => samples.heard(&new),
                    false => {
                        fitted(samples, slot).and_then(|b| baked(samples, &slot.solo(0), Some(b)))
                    }
                };
                let (Some(first), Some(second), Some(long)) = (first, second, long) else {
                    return self.sample_failed();
                };
                let sides = joined(&first, &second, after);
                let name = match after {
                    true => format!("{} + {}", slot.name, new.name),
                    false => format!("{} mix", slot.name),
                };
                let bytes = float32_wav(first.sample_rate, &sides);
                let title = self.song.title.clone();
                let Some(path) = self.files.keep_bounce(&title, &name, bytes) else {
                    return self.sample_failed();
                };
                self.files.take_flash();
                let mut made = SamplerSlot::default();
                if !load_clip_sample(&mut made, &path, &self.files, None, bpm) {
                    return self.sample_failed();
                }
                // It goes on with the tempo if the clip did.
                made.file.stretch_mode = slot.file.stretch_mode.min(1);
                made.file.id = slot.file.id;
                *slot = made;
                if after {
                    let more = second.frames() as f64 * bpm
                        / (60.0 * f64::from(second.sample_rate.max(1)));
                    let (was, offset) = (clip.visible_ticks() / f64::from(PPQ), clip.offset_beats);
                    clip.visible_len_beats = (long + more - offset).max(was);
                }
            }
        }
        let Some(target) = clip_mut(&mut self.song, key) else {
            return;
        };
        *target = clip;
        // Its new length is measured once its sound is there.
        let (song, samples) = (&self.song, &mut self.audio.samples);
        samples.load_live(song, song, &sample_cache::reader(&self.files));
        if let Some(clip) = clip_mut(&mut self.song, key) {
            fit_audio_clip(clip, &self.audio.samples, bpm, bar);
        }
        self.song_edited(SongEdit::Resync, tick);
        self.hear_comp(key);
    }

    /// Plays what the clip's lanes make now, once it is rendered, unless the song plays or it is long.
    fn hear_comp(&mut self, key: ClipKey) {
        let slot = key.clip(&self.song).and_then(|c| c.file.sample.as_deref());
        let Some(slot) = slot.filter(|s| s.lanes() > 1) else {
            return;
        };
        let seconds = sound_seconds(&self.audio.samples, slot).map(|s| s * lasting(slot));
        let short = seconds.is_some_and(|s| s <= DICE_PLAY_S);
        self.slots.audio_editor.editor.tools.audition = short.then_some((0.0, 1.0));
    }

    /// Key `ctl` of the `COMP` page for clip `key`; `seed` is the dice's. Whether it is one of them.
    pub(super) fn tap_comp(&mut self, key: ClipKey, ctl: Ctl, seed: u64, tick: u64) -> bool {
        let ours = matches!(
            ctl,
            Ctl::Pattern(_)
                | Ctl::CompDice
                | Ctl::CompTake(_)
                | Ctl::CompKeep
                | Ctl::LaneAll(_)
                | Ctl::LaneOut(_)
        );
        let bpm = self.song.tempo_bpm;
        let samples = &self.audio.samples;
        let slot = clip_mut(&mut self.song, key).and_then(|c| c.file.sample.as_deref_mut());
        let Some(slot) = slot.filter(|s| ours && s.lanes() > 1) else {
            return ours;
        };
        let pauses = match ctl {
            Ctl::Pattern(k) if Pattern::ALL[usize::from(k)].0 == Pattern::Answer => {
                let whole = beats(samples, slot, bpm).unwrap_or(4.0);
                quiet(samples, slot, whole).0
            }
            _ => Vec::new(),
        };
        if let Ctl::LaneOut(k) = ctl {
            slot.drop_lane(k.into());
            if slot.lanes() == 1 {
                self.slots.audio_editor.editor.tools.audition = None;
            }
            let bar = self.song.time_sig.bar_beats();
            if let Some(clip) = clip_mut(&mut self.song, key) {
                fit_audio_clip(clip, &self.audio.samples, bpm, bar);
            }
            self.song_edited(SongEdit::Resync, tick);
            return true;
        }
        let Some(comp) = slot.file.comp.as_deref_mut() else {
            return true;
        };
        let count = comp.count();
        let changed = match ctl {
            Ctl::Pattern(k) => {
                let plan = Pattern::ALL[usize::from(k)].0.plan(count, &pauses);
                comp.lay(plan)
            }
            Ctl::CompDice => comp.throw(seed),
            Ctl::CompTake(k) => comp.pick(k.into()),
            Ctl::LaneAll(lane) => {
                let lane = usize::from(lane).min(NAMES.len() - 1);
                comp.lay(vec![Part { end: 1.0, lane }])
            }
            _ => {
                if comp.keep() {
                    self.song_edited(SongEdit::Param, tick);
                }
                return true;
            }
        };
        if changed {
            self.song_edited(SongEdit::Resync, tick);
        }
        if changed || matches!(ctl, Ctl::CompTake(_)) {
            self.hear_comp(key);
        }
        true
    }

    /// What clip `key` plays by the plan in well `k`, as a file of its own, and its name.
    pub(super) fn comp_take(
        &mut self,
        key: ClipKey,
        k: usize,
    ) -> Option<(Option<PathBuf>, String)> {
        let mut slot = key.clip(&self.song)?.file.sample.as_deref()?.clone();
        let comp = slot.file.comp.as_deref_mut()?;
        comp.plan = comp.takes.get(k)?.as_ref()?.plan.clone();
        let render = self.audio.samples.heard(&slot)?;
        let cut = part(&render, false, (0.0, 1.0));
        let name = format!("{} comp", slot.name);
        let bytes = float32_wav(cut.sample_rate, &at_rate(&cut, cut.sample_rate));
        let title = self.song.title.clone();
        let file = self.files.keep_bounce(&title, &name, bytes);
        if file.is_some() {
            self.files.take_flash();
        }
        Some((file, name))
    }
}

/// What `way` makes of the sound that is there and the new one, whose lane would be `next`, in `r`.
fn picture(
    painter: &egui::Painter,
    r: Rect,
    (way, levels): (Way, &[Vec<f32>; 2]),
    next: Color32,
    strength: f32,
) {
    let inks = [COLORS[0], next].map(|c| c.gamma_multiply(strength));
    let bars = |r: Rect, sound: usize, (from, to): (f32, f32), ink: Color32| {
        let n = ((r.width() / 5.0) as usize).max(1);
        for i in 0..n {
            let t = (i as f32 + 0.5) / n as f32;
            let at = ((from + t * (to - from)) * BARS as f32) as usize;
            let level = levels[sound][at.min(BARS - 1)].powf(0.7);
            let bar = Rect::from_center_size(
                pos2(r.left() + t * r.width(), r.center().y),
                vec2(3.0, (r.height() * level).max(2.0)),
            );
            painter.rect_filled(bar, 0.0, ink);
        }
    };
    let (left, right) = r.split_left_right_at_fraction(0.5);
    match way {
        Way::Comp => {
            let (up, low) = r.split_top_bottom_at_fraction(0.5);
            for (lane, r) in [up, low].into_iter().enumerate() {
                let r = r.shrink2(vec2(0.0, 3.0));
                let w = r.width() / 4.0;
                for q in 0..4 {
                    let t = q as f32 / 4.0;
                    let part =
                        Rect::from_min_size(r.min + vec2(w * q as f32, 0.0), vec2(w, r.height()));
                    let on = (q % 2 == 1) == (lane == 1);
                    if on {
                        let plate = part.shrink2(vec2(1.0, 0.0));
                        painter.rect_filled(plate, 4.0, inks[lane].gamma_multiply(0.25));
                    }
                    let ink = if on { inks[lane] } else { SILENT };
                    bars(part.shrink(2.0), lane, (t, t + 0.25), ink);
                }
            }
        }
        Way::Mix => {
            bars(r, 1, (0.0, 1.0), inks[1]);
            bars(r, 0, (0.0, 1.0), inks[0].gamma_multiply(0.85));
        }
        Way::Add => {
            bars(left.with_max_x(left.right() - 3.0), 0, (0.0, 1.0), inks[0]);
            bars(right.with_min_x(right.left() + 3.0), 1, (0.0, 1.0), inks[1]);
        }
        Way::Replace => bars(r, 1, (0.0, 1.0), inks[1]),
    }
}
