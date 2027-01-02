//! The audio clip's panel in the app ([`crate::ui::sample_row`]): what its buttons and fields do to the current clip's
//! edit (warp markers and slices, [`ClipEdit`]) through the audio editor's pages ([`crate::ui::audio_editor::tools`]);
//! `TO CLIPS` and `TO PADS`, which make playlist clips or a drum track of the slices; and playing a slice as it is
//! tapped.

use std::path::Path;
use std::sync::Arc;

use honeydew_audio::clip_edit::{ClipEdit, Slice, WarpMode};
use honeydew_audio::sample::{SampleData, SampleMeta};
use honeydew_audio::wav_writer::float32_wav;

use super::HoneydewApp;
use crate::params::{DRUM_SLOT_PARAMS, menu_index};
use crate::sample_cache::{self, SampleCache, SampleKey};
use crate::song::flips::Flips;
use crate::song::{ChannelKind, Clip, DrumGrid, DrumKit, Event, PPQ, SamplerSlot, Song, clip_ops};
use crate::ui::audio_editor::tools::{Tool, Tools, stretched};
use crate::ui::audio_editor::{
    self, Action, AudioEditor, SLICE_FADE_TICKS, Wave, stretch_of, stretch_ratio,
};
use crate::ui::clips;
use crate::ui::drums::PAD_COUNT;
use crate::ui::file_drag::{self, Pull};
use crate::ui::preview::ClipKey;
use crate::ui::sample_row::{self, CUT_STEPS, Ctl, Page, clip_mut};
use crate::ui::views::{Nav, Overlay, SongEdit, View, sample_picker};
use honeydew_audio::device::AudioCommand;

/// A whole clip plays after `DICE` up to this long, in seconds.
pub(super) const DICE_PLAY_S: f64 = 12.0;
/// A tapped slice's render is waited for up to this long, in seconds.
const AUDITION_WAIT_S: f32 = 5.0;
/// A slice made into a file fades out over this long, in seconds, so that its end never clicks.
const END_FADE_S: f64 = 0.0015;

/// Cuts the clip `key` at the content beats `marks` that fall inside its window and gives every slice the fades.
/// Returns the ids of the clips now playing it (the first is `key`'s), empty if nothing was cut.
pub fn slice_at_marks(song: &mut Song, key: ClipKey, marks: &[f64]) -> Vec<u32> {
    let Some(clip) = key.clip(song) else {
        return Vec::new();
    };
    let level = (clip.file.sample.as_deref()).map_or(DRUM_SLOT_PARAMS[0].default, |s| s.params[0]);
    let level = crate::song::points::raw(level);
    let (start, offset, end) = (
        f64::from(clip.start_tick),
        clip.offset_beats,
        clips::end_tick(clip),
    );
    let mut cuts: Vec<u64> = marks
        .iter()
        .map(|b| start + (b - offset) * f64::from(PPQ))
        .filter(|&t| t > start + 1.0 && t < end - 1.0)
        .map(|t| t.round() as u64)
        .collect();
    cuts.sort_unstable();
    cuts.dedup();
    let Some(lane) = song
        .channels
        .get_mut(key.channel)
        .and_then(|c| c.lanes.get_mut(key.lane))
    else {
        return Vec::new();
    };
    let mut ids = vec![key.id];
    let mut current = key.id;
    for at in cuts {
        match clips::slice(lane, current, at) {
            Some(tail) => {
                ids.push(tail);
                current = tail;
            }
            None => continue,
        }
    }
    if ids.len() == 1 {
        return Vec::new();
    }
    {
        for &id in &ids {
            if let Some(clip) = lane.clips.iter_mut().find(|c| c.id == id) {
                clip.set_fades(level, SLICE_FADE_TICKS, SLICE_FADE_TICKS);
            }
        }
    }
    ids
}

/// The Level that plays a sample whose loudest frame is `peak` at full scale, as far as Level goes (+6 dB).
fn normal_level(peak: f32) -> f32 {
    let db = -20.0 * peak.max(1e-6).log10();
    (((db + 60.0) / 66.0).clamp(0.0, 1.0)).powf(1.0 / 0.6)
}

/// The clip length in beats, of whole bars of `bar` beats (a doubling of one) or of 1 or 2 beats, that is nearest to the
/// `beats` the clip has at the song's tempo: what a loop most likely is.
fn whole_bars(beats: f64, bar: f64) -> f64 {
    let bars = (0..8).map(|k| bar * f64::from(1u32 << k));
    let far = |l: &f64| (l / beats).ln().abs();
    ([1.0, 2.0].into_iter().chain(bars))
        .min_by(|a, b| far(a).total_cmp(&far(b)))
        .unwrap_or(bar)
}

/// The part `place` of a whole clip's `render`, as a sample of its own, its end faded; backwards for a clip that plays
/// its render `reverse`d.
pub(super) fn part(render: &SampleData, reverse: bool, place: (f64, f64)) -> SampleData {
    let frames = render.frames();
    let at = |share: f64| ((share * frames as f64).round() as usize).min(frames);
    let (a, b) = (at(place.0), at(place.1).max(at(place.0)));
    let fade = ((END_FADE_S * f64::from(render.sample_rate)) as usize).clamp(1, (b - a).max(1));
    let cut = |side: &Arc<[f32]>| -> Arc<[f32]> {
        let mut out = side[a..b].to_vec();
        if reverse {
            out.reverse();
        }
        let n = out.len();
        for (i, v) in out.iter_mut().skip(n.saturating_sub(fade)).enumerate() {
            *v *= 1.0 - (i + 1) as f32 / fade as f32;
        }
        out.into()
    };
    SampleData {
        sample_rate: render.sample_rate,
        left: cut(&render.left),
        right: render.right.as_ref().map(cut),
        meta: SampleMeta::default(),
    }
}

/// The clip the panel works on, as its actions need it.
struct Working {
    slot: SamplerSlot,
    /// The file's own frames.
    source: Arc<SampleData>,
    wave: Wave,
}

/// The page the panel shows for clip `key`: the audio editor's, while that is open on it.
fn tool(view: View, editor: &AudioEditor, key: ClipKey) -> Option<Tool> {
    let open = matches!(view, View::AudioEditor(c) if c == key.channel);
    Tools::of(editor.lane).filter(|_| open)
}

impl Working {
    fn of(song: &Song, samples: &SampleCache, key: ClipKey) -> Option<Self> {
        // The lane the editor works on, by itself.
        let slot = key.clip(song)?.file.sample.as_deref()?;
        let slot = slot.solo(slot.picked());
        let source = samples.get(&SampleKey::of_slot(&slot)?)?;
        let wave = Wave::new(
            source.frames(),
            source.sample_rate,
            song.tempo_bpm,
            slot.params[2],
            stretch_of(&slot),
            slot.file.reverse,
        );
        (wave.end().is_finite() && wave.end() > 0.0).then_some(Self { slot, source, wave })
    }
}

/// What the panel shows for clip `key`.
pub(crate) fn page(
    song: &Song,
    samples: &SampleCache,
    view: View,
    editor: &AudioEditor,
    key: ClipKey,
) -> Page {
    let page = || {
        let tool = tool(view, editor, key)?;
        let w = Working::of(song, samples, key)?;
        Some((editor.tools).page(&w.slot, tool, w.wave.end(), song.tempo_bpm))
    };
    page().unwrap_or_default()
}

impl Tools {
    /// The clip was cut anew: the takes, where there are any, stand beside that as their ORIGINAL, for the song to keep.
    fn recut(&mut self, slices: &[Slice], cut: bool) -> Option<Box<Flips>> {
        if !self.flips.kept.any() {
            return None;
        }
        self.flips.kept.recut(slices, cut);
        self.flips.store()
    }

    /// Key `ctl` of the `FLIP` page for all slices. Whether it did anything.
    fn flip_all(&mut self, edit: &mut ClipEdit, ctl: Ctl, seed: u64) -> bool {
        let flips = &mut self.flips.kept;
        match ctl {
            Ctl::Flip => flips.roll(edit, seed).is_some(),
            Ctl::FlipAgain => flips.again(edit),
            Ctl::Take(k) => flips.pick(edit, k.into()),
            _ => {
                flips.original(edit);
                true
            }
        }
    }

    /// Key `ctl` of the `FLIP` page for slice `i` alone, which is in focus; the wells still are whole takes.
    fn flip_focus(&mut self, edit: &mut ClipEdit, i: usize, ctl: Ctl, seed: u64) -> bool {
        let flips = &mut self.flips.kept;
        let original = flips.base.clone();
        match ctl {
            Ctl::Flip if !flips.locked(i) => {
                let Some((slice, made)) =
                    clip_ops::flip_one(edit, &original, i, &flips.amounts, seed)
                else {
                    return false;
                };
                let done = flips.one(edit, i, slice);
                self.thrown = done.then_some((i, made));
                done
            }
            // The knobs are this throw's.
            Ctl::FlipAgain => {
                let seed = self.thrown.filter(|t| t.0 == i && flips.open().is_some());
                let slice =
                    seed.and_then(|t| clip_ops::throw(edit, &original, i, &flips.amounts, t.1));
                slice.is_some_and(|s| flips.one(edit, i, s))
            }
            Ctl::Take(k) => {
                self.thrown = None;
                flips.pick(edit, k.into())
            }
            Ctl::Original => {
                self.thrown = None;
                let back = clip_ops::original_at(edit, &original, i);
                match back.filter(|_| flips.now.is_some() || edit.slices != original) {
                    Some(s) if s != edit.slices[i] => flips.one(edit, i, s),
                    _ => {
                        if flips.now.is_none() && edit.slices == original {
                            flips.original(edit);
                        }
                        true
                    }
                }
            }
            _ => false,
        }
    }
}

impl HoneydewApp {
    fn tool(&self, key: ClipKey) -> Option<Tool> {
        tool(self.nav.view, &self.slots.audio_editor.editor, key)
    }

    fn working(&self, key: ClipKey) -> Option<Working> {
        Working::of(&self.song, &self.audio.samples, key)
    }

    /// Field `ctl` of the panel at `v` for clip `key`: whether it is one of a page's, so that no slot value is meant.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn set_tool(
        &mut self,
        ctx: &eframe::egui::Context,
        key: ClipKey,
        ctl: Ctl,
        v: f32,
        done: bool,
        tick: u64,
    ) -> bool {
        let ours = matches!(
            ctl,
            Ctl::Bpm
                | Ctl::Tighten
                | Ctl::Swing
                | Ctl::Sens
                | Ctl::CutStep
                | Ctl::SliceGain
                | Ctl::SlicePitch
                | Ctl::SliceRepeat
                | Ctl::SliceDecay
                | Ctl::SliceFade
                | Ctl::SlicePart
        );
        if !ours {
            return false;
        }
        let (Some(tool), Some(w)) = (self.tool(key), self.working(key)) else {
            return true;
        };
        let end = w.wave.end();
        if ctl == Ctl::Bpm {
            self.keep_mode(key, &w, tool);
            let seconds = w.source.frames() as f64 / f64::from(w.source.sample_rate.max(1));
            self.stretch_to(key, &w, seconds * f64::from(sample_row::bpm_of(v)) / 60.0);
            self.drag_edit(true, done, tick);
            return true;
        }
        let editor = &mut self.slots.audio_editor.editor;
        let (snap, tools) = (editor.snap, &mut editor.tools);
        if ctl == Ctl::Sens {
            tools.wanted = Some(sample_row::hits_asked(v) - 1);
            let at = (key.channel, key.lane, key.id);
            tools.follow(at, tool, &w.source, ctx);
        }
        if ctl == Ctl::CutStep {
            tools.step = menu_index(v, CUT_STEPS.len());
        }
        let mut edit = tools.plan(&w.slot, tool, end);
        let stored = w.slot.file.edit.as_ref();
        let (mut touched, mut flips) = (true, None);
        match ctl {
            Ctl::Tighten => edit.tighten = v,
            Ctl::Swing => edit.swing = v,
            // The song's slices follow the setting; a clip that has none yet only shows where it would be cut.
            Ctl::Sens | Ctl::CutStep if tool == Tool::Slice => {
                touched = stored.is_some_and(|e| !e.slices.is_empty());
                tools.leave();
                tools.cut(&mut edit, end);
                flips = tools.recut(&edit.slices, touched);
            }
            Ctl::Sens => touched = edit.tighten > 0.0 || edit.swing > 0.0,
            // `FADE` without a picked slice is every slice's.
            Ctl::SliceFade if tools.picked.is_none() => {
                for s in &mut edit.slices {
                    sample_row::set_slice(s, ctl, v);
                }
            }
            _ => {
                let picked = tools.picked.and_then(|i| edit.slices.get_mut(i));
                touched = picked.is_some_and(|s| sample_row::set_slice(s, ctl, v));
            }
        }
        if tool == Tool::Warp {
            clip_ops::tighten(&mut edit, Tools::steps(snap, end));
        } else if done {
            let place = tools.picked.and_then(|i| edit.places().get(i).copied());
            tools.audition = place;
        }
        let kept = flips.is_some_and(|f| self.give_flips(key, f));
        if touched || kept {
            let changed = touched && self.give_plan(key, edit);
            self.drag_edit(changed || kept, done, tick);
        }
        true
    }

    /// Button `ctl` of the panel for clip `key`; `seed` is `DICE`'s.
    pub(super) fn tap_tool(&mut self, key: ClipKey, ctl: Ctl, seed: u64, tick: u64) {
        if self.tap_comp(key, ctl, seed, tick) {
            return;
        }
        let Some(w) = self.working(key) else {
            return;
        };
        if ctl == Ctl::Normalize {
            let sides = w
                .source
                .left
                .iter()
                .chain(w.source.right.iter().flat_map(|r| r.iter()));
            let peak = sides.fold(0.0f32, |p, v| p.max(v.abs()));
            if peak > 0.0 && sample_row::apply(&mut self.song, key, Ctl::Level, normal_level(peak))
            {
                self.song_edited(SongEdit::Final, tick);
            }
            return;
        }
        // `MODE` is on every page, and cuts nothing on the slices'.
        let mode = (ctl == Ctl::Mode).then_some(Tool::Warp);
        let Some(tool) = mode.or(self.tool(key)) else {
            return;
        };
        let (end, bar) = (w.wave.end(), f64::from(self.song.time_sig.bar_beats()));
        if ctl == Ctl::FitBars {
            // At Speed 1: Speed shortens what the length says.
            let beats = w.source.frames() as f64 / f64::from(w.source.sample_rate.max(1))
                * self.song.tempo_bpm
                / 60.0;
            self.keep_mode(key, &w, tool);
            if self.stretch_to(key, &w, whole_bars(beats, bar)) {
                self.song_edited(SongEdit::Final, tick);
            }
            return;
        }
        let editor = &mut self.slots.audio_editor.editor;
        let steps = Tools::steps(editor.snap, end);
        let tools = &mut editor.tools;
        let mut edit = tools.plan(&w.slot, tool, end);
        let stored = (w.slot.file.edit.as_ref()).is_some_and(|e| !e.slices.is_empty());
        let picked = tools.picked;
        let mut flips = None;
        match ctl {
            Ctl::Mode => {
                let all = WarpMode::ALL;
                let i = all.iter().position(|&m| m == edit.mode).unwrap_or(0);
                edit.mode = all[(i + 1) % all.len()];
            }
            Ctl::ClearWarp => {
                edit.pins.clear();
                (edit.tighten, edit.swing, tools.picked) = (0.0, 0.0, None);
            }
            Ctl::ToBeat => {
                let Some((i, pin)) = picked.and_then(|i| Some((i, *edit.pins.get(i)?))) else {
                    return;
                };
                let line = (pin.dst / steps.step).round() * steps.step;
                clip_ops::move_pin(&mut edit, i, line);
            }
            Ctl::PinAll => {
                for hit in edit.hits.clone() {
                    clip_ops::pin(&mut edit, hit);
                }
                tools.picked = None;
            }
            Ctl::Unpin => {
                if let Some(i) = picked.filter(|&i| i < edit.pins.len()) {
                    edit.pins.remove(i);
                }
                tools.picked = None;
            }
            Ctl::CutHits | Ctl::CutGrid => {
                tools.grid = ctl == Ctl::CutGrid;
                tools.leave();
                tools.cut(&mut edit, end);
                flips = tools.recut(&edit.slices, stored);
                if !stored {
                    if let Some(flips) = flips
                        && self.give_flips(key, flips)
                    {
                        self.song_edited(SongEdit::Param, tick);
                    }
                    return;
                }
            }
            Ctl::Dice => {
                clip_ops::dice(&mut edit, seed);
                tools.picked = None;
                let seconds = end * 60.0 / self.song.tempo_bpm;
                tools.audition = (seconds <= DICE_PLAY_S).then_some((0.0, 1.0));
            }
            Ctl::Flip | Ctl::FlipAgain | Ctl::Take(_) | Ctl::Original => {
                let focus = tools.focus().filter(|&i| i < edit.slices.len());
                let done = match focus {
                    Some(i) => tools.flip_focus(&mut edit, i, ctl, seed),
                    None => tools.flip_all(&mut edit, ctl, seed),
                };
                if !done {
                    // The knobs are the clip's, whether a take follows them or not.
                    if ctl == Ctl::FlipAgain {
                        self.store_flips(key, tick);
                    }
                    return;
                }
                flips = tools.flips.store();
                match focus.map(|i| i.min(edit.slices.len().saturating_sub(1))) {
                    // The slice at this place, whichever take it is of now.
                    Some(i) => {
                        tools.picked = Some(i);
                        let shown = tools.flips.shown(&edit);
                        tools.audition = shown.places().get(i).copied();
                    }
                    None => {
                        tools.picked = None;
                        let seconds = end * 60.0 / self.song.tempo_bpm;
                        tools.audition = (seconds <= DICE_PLAY_S).then_some((0.0, 1.0));
                    }
                }
            }
            Ctl::Keep => {
                tools.flips.keep();
                return self.store_flips(key, tick);
            }
            Ctl::FlipStore => return self.store_flips(key, tick),
            Ctl::Reset => {
                edit.slices.clear();
                let mut fresh = edit.clone();
                tools.cut(&mut fresh, end);
                flips = tools.recut(&fresh.slices, false);
                tools.leave();
            }
            Ctl::All => {
                tools.picked = None;
                return;
            }
            Ctl::SliceRev | Ctl::SliceMute | Ctl::Split | Ctl::Join => {
                let Some(i) = picked.filter(|&i| i < edit.slices.len()) else {
                    return;
                };
                match ctl {
                    Ctl::SliceRev => edit.slices[i].reverse ^= true,
                    Ctl::SliceMute => edit.slices[i].mute ^= true,
                    Ctl::Split => {
                        clip_ops::split(&mut edit, i, Some(steps.step));
                    }
                    _ => tools.picked = clip_ops::join(&mut edit, i).or(picked),
                }
                tools.audition = (tools.picked)
                    .filter(|_| ctl != Ctl::SliceMute)
                    .and_then(|i| edit.places().get(i).copied());
            }
            Ctl::ToClips => return self.slices_to_clips(key, edit, end, tick),
            Ctl::ToPads => return self.slices_to_pads(key, &w, edit, tick),
            _ => return,
        }
        let bare = edit.pins.is_empty() && edit.slices.is_empty();
        if matches!(ctl, Ctl::ClearWarp | Ctl::Reset) && bare && !stretched(&w.slot) {
            // As it was before anything was done.
            edit = ClipEdit::default();
        }
        let kept = flips.is_some_and(|f| self.give_flips(key, f));
        if self.give_plan(key, edit) {
            self.song_edited(SongEdit::Resync, tick);
        } else if kept {
            self.song_edited(SongEdit::Param, tick);
        }
    }

    /// Android's Back leaves the slice in focus first, while its editor stands in front. Whether there was one.
    pub(super) fn leave_focus(&mut self) -> bool {
        let rack = |o: &Overlay| matches!(o, Overlay::Rack(_));
        let front = self.nav.overlays.is_empty()
            || self.nav.rack_behind && self.nav.overlays.iter().all(rack);
        matches!(self.nav.view, View::AudioEditor(_))
            && front
            && !self.back_modal
            && self.slots.audio_editor.editor.leave_focus()
    }

    /// Keeps what the `FLIP` page has changed with the clip.
    fn store_flips(&mut self, key: ClipKey, tick: u64) {
        if let Some(flips) = self.slots.audio_editor.editor.tools.flips.store()
            && self.give_flips(key, flips)
        {
            self.song_edited(SongEdit::Param, tick);
        }
    }

    fn give_flips(&mut self, key: ClipKey, flips: Box<Flips>) -> bool {
        let slot = clip_mut(&mut self.song, key).and_then(|c| c.file.sample.as_deref_mut());
        slot.map(|s| s.work(|lane| lane.file.flips = Some(flips)))
            .is_some()
    }

    /// Gives clip `key` the plan `edit`; whether it changed.
    fn give_plan(&mut self, key: ClipKey, edit: ClipEdit) -> bool {
        clip_mut(&mut self.song, key).is_some_and(|c| audio_editor::set_plan(c, edit))
    }

    /// Before the clip's first stretch: it is stretched in the mode the page shows.
    fn keep_mode(&mut self, key: ClipKey, w: &Working, tool: Tool) {
        if w.slot.file.edit.is_none() && tool == Tool::Warp {
            let tools = &self.slots.audio_editor.editor.tools;
            let edit = tools.plan(&w.slot, tool, w.wave.end());
            if edit.mode != WarpMode::default() {
                self.give_plan(key, edit);
            }
        }
    }

    /// Stretches clip `key` to `len` beats (SYNC goes on), as its handle in the editor does.
    fn stretch_to(&mut self, key: ClipKey, w: &Working, len: f64) -> bool {
        let (rate, tempo) = (w.source.sample_rate, self.song.tempo_bpm);
        let action = Action::Stretch {
            len_beats: len,
            ratio: stretch_ratio(len, rate, tempo, w.source.frames().max(1)),
        };
        audio_editor::apply(&mut self.song, (key.channel, key.lane, key.id), &action)
    }

    /// A field's change of the song: ongoing while it drags, one step (with the new sound) on its release.
    fn drag_edit(&mut self, changed: bool, done: bool, tick: u64) {
        if done {
            self.row_drag = false;
            self.song_edited(SongEdit::Resync, tick);
        } else if changed {
            self.row_drag = true;
            self.song_edited(SongEdit::Ongoing, tick);
        }
    }

    /// `TO CLIPS`: the clip as one clip a slice, each playing its part of the edited sample; one undo step.
    fn slices_to_clips(&mut self, key: ClipKey, edit: ClipEdit, end: f64, tick: u64) {
        let reverse = key.clip(&self.song).and_then(|c| c.file.sample.as_deref());
        let reverse = reverse.is_some_and(|s| s.file.reverse);
        let marks: Vec<f64> = (edit.places().iter())
            .map(|p| if reverse { 1.0 - p.1 } else { p.0 } * end)
            .collect();
        if !slice_at_marks(&mut self.song, key, &marks).is_empty() {
            self.slots.audio_editor.editor.tools.picked = None;
            self.song_edited(SongEdit::Final, tick);
            // Where the clips are to be seen.
            self.navigate(Nav::Collapse);
        }
    }

    /// `TO PADS`: a drum track after the clip's own, a pad for each slice and a pattern that plays them as the clip does,
    /// which is muted; one undo step. Slices past the last pad stay together on it.
    fn slices_to_pads(&mut self, key: ClipKey, w: &Working, edit: ClipEdit, tick: u64) {
        let Some(clip) = key.clip(&self.song).cloned() else {
            return;
        };
        let render = (self.audio.samples.slot(&w.slot))
            .unwrap_or_else(|| sample_cache::rendered(&w.slot, &w.source));
        let reverse = w.slot.file.reverse;
        // Left to right, as they sound.
        let mut places: Vec<(f64, f64)> = (edit.places().into_iter())
            .map(|p| if reverse { (1.0 - p.1, 1.0 - p.0) } else { p })
            .filter(|p| p.1 > p.0)
            .collect();
        places.sort_by(|a, b| a.0.total_cmp(&b.0));
        if places.len() > PAD_COUNT {
            places.truncate(PAD_COUNT);
            places[PAD_COUNT - 1].1 = 1.0;
        }
        let Some(user) = self.files.user_dir().map(Path::to_path_buf) else {
            return self.sample_failed();
        };
        let name = match w.slot.name.is_empty() {
            true => "Slices",
            false => w.slot.name.as_str(),
        };
        // A folder of its own, never an older one's files.
        let folder = (1..)
            .map(|n| match n {
                1 => format!("{name} slices"),
                n => format!("{name} slices {n}"),
            })
            .map(|f| user.join("My Samples").join(f))
            .find(|f| !self.files.user_file_exists(&f.join("01.wav")));
        let folder = folder.unwrap_or_else(|| user.join("My Samples"));
        let mut kit = DrumKit::default();
        for (i, &place) in places.iter().enumerate() {
            let own = if reverse {
                (1.0 - place.1, 1.0 - place.0)
            } else {
                place
            };
            let cut = part(&render, reverse, own);
            let sides: Vec<Vec<f32>> = (std::iter::once(&cut.left).chain(&cut.right))
                .map(|c| c.to_vec())
                .collect();
            let path = folder.join(format!("{:02}.wav", i + 1));
            let bytes = float32_wav(cut.sample_rate, &sides);
            let written = self.files.write_user_file(&path, bytes).is_ok();
            let pad = sample_picker::load_sample(&mut kit, None, &path, &self.files);
            let Some(slot) = pad.filter(|_| written).and_then(|p| kit.slots.get_mut(p)) else {
                return self.sample_failed();
            };
            // As the clip plays it.
            slot.params[..3].copy_from_slice(&w.slot.params[..3]);
        }
        let Some(at) = (self.song).insert_channel(key.channel + 1, ChannelKind::Drums) else {
            let full = crate::ui::views::preset_picker::channel_limit_message();
            return self.navigate(Nav::Open(full));
        };
        let track = self.song.free_name(&format!("{name} pads"));
        let ch = &mut self.song.channels[at];
        (ch.name, ch.drum_kit) = (track, Some(kit));
        let lane = &mut ch.lanes[0];
        lane.grid = DrumGrid::Notes;
        lane.clips.clear();
        let pattern = lane.add_clip(clip.start_tick, clip.loop_len_beats);
        pattern.visible_len_beats = clip.visible_ticks() / f64::from(PPQ);
        (pattern.loop_len_beats, pattern.offset_beats) = (clip.loop_len_beats, clip.offset_beats);
        pattern.events = hits(&places, w.wave.end(), &clip);
        let id = pattern.id;
        lane.file.current_clip_id = id;
        if let Some(clip) = clip_mut(&mut self.song, key) {
            clip.muted = true;
        }
        self.song_edited(SongEdit::Final, tick);
        self.selected_channel = at;
        self.navigate(Nav::EditClip(ClipKey {
            channel: at,
            lane: 0,
            id,
        }));
    }

    /// What an open editor asks to be pulled out goes on as a dragged file ([`file_drag::start`]): a slice of `key`'s clip,
    /// written as a sound of its own, or a pad's sample.
    pub(super) fn pull_out(&mut self, ctx: &eframe::egui::Context, key: Option<ClipKey>) {
        // The editor asks on while the sound is held: one drag, one tick.
        let pull = file_drag::take_pull(ctx).filter(|_| !file_drag::dragging(ctx));
        let (path, name) = match pull {
            Some(Pull::Pad(pad)) => {
                let kit = (self.song.channels.get(self.selected_channel))
                    .and_then(|c| c.drum_kit.as_ref());
                let slot = kit.and_then(|k| k.slots.get(pad));
                let path = slot.and_then(|s| s.file.path.as_ref());
                let file = path.and_then(|p| file_drag::clip_file(&self.files, p));
                (file, slot.map(|s| s.name.clone()).unwrap_or_default())
            }
            Some(Pull::Slice(place)) => {
                let slot = key.and_then(|k| k.clip(&self.song)?.file.sample.as_deref());
                let Some(slot) = slot.map(|s| s.solo(s.picked())) else {
                    return;
                };
                let Some(render) = self.audio.samples.heard(&slot) else {
                    return;
                };
                let cut = part(&render, slot.file.reverse, place);
                let sides: Vec<Vec<f32>> = (std::iter::once(&cut.left).chain(&cut.right))
                    .map(|c| c.to_vec())
                    .collect();
                let name = format!("{} slice", slot.name);
                let bytes = float32_wav(cut.sample_rate, &sides);
                let title = self.song.title.clone();
                let file = self.files.keep_bounce(&title, &name, bytes);
                if file.is_some() {
                    self.files.take_flash();
                }
                (file, name)
            }
            // A take of `FLIP`, whole: a sample of its own, with all that was done to its slices in it.
            Some(Pull::Take(k)) => {
                let Some((w, slices)) = key.and_then(|key| {
                    let flips = &self.slots.audio_editor.editor.tools.flips;
                    Some((self.working(key)?, flips.slices(k)?.clone()))
                }) else {
                    return;
                };
                let mut slot = w.slot.clone();
                let plan = slot.file.edit.as_deref().cloned().unwrap_or_default();
                slot.file.edit = Some(Box::new(ClipEdit { slices, ..plan }));
                let render = sample_cache::rendered(&slot, &w.source);
                let cut = part(&render, slot.file.reverse, (0.0, 1.0));
                let sides: Vec<Vec<f32>> = (std::iter::once(&cut.left).chain(&cut.right))
                    .map(|c| c.to_vec())
                    .collect();
                let name = format!("{} flip", slot.name);
                let title = self.song.title.clone();
                let bytes = float32_wav(cut.sample_rate, &sides);
                let file = self.files.keep_bounce(&title, &name, bytes);
                if file.is_some() {
                    self.files.take_flash();
                }
                (file, name)
            }
            // A plan of `COMP`: what the clip would play by it.
            Some(Pull::Comp(k)) => {
                let Some(made) = key.and_then(|key| self.comp_take(key, k)) else {
                    return;
                };
                made
            }
            None => return,
        };
        match path {
            Some(path) => {
                crate::haptics::strong(ctx);
                file_drag::start(ctx, &path, &name);
            }
            None => crate::haptics::play(ctx, crate::haptics::Kind::Reject),
        }
    }

    /// Plays the slice that was picked or changed, once its render is there; not over a playing song.
    pub(super) fn audition_slice(&mut self, ctx: &eframe::egui::Context, key: Option<ClipKey>) {
        let Some(place) = self.slots.audio_editor.editor.tools.audition else {
            return;
        };
        // On the lanes' page all that the clip plays, on the slices' the one that is worked on.
        let comp = self.slots.audio_editor.editor.lane == audio_editor::COMP;
        let clip = key.filter(|&k| comp || self.tool(k) == Some(Tool::Slice));
        let slot = clip.and_then(|k| k.clip(&self.song)?.file.sample.as_deref());
        let slot = slot.map(|s| match comp {
            true => s.clone(),
            false => s.solo(s.picked()),
        });
        let (Some(slot), false) = (slot, self.main_screen.playing) else {
            self.slots.audio_editor.editor.tools.audition = None;
            return;
        };
        let Some(render) = self.audio.samples.slot(&slot) else {
            // One that never comes (it is over the memory budget) is not waited for.
            let tools = &mut self.slots.audio_editor.editor.tools;
            tools.waited += ctx.input(|i| i.stable_dt).min(0.1);
            if tools.waited > AUDITION_WAIT_S {
                (tools.audition, tools.waited) = (None, 0.0);
            }
            ctx.request_repaint();
            return;
        };
        let (_, reverse) = slot.outer();
        let slice = Arc::new(part(&render, reverse, place));
        self.slots.audio_editor.editor.tools.waited = 0.0;
        let tools = &mut self.slots.audio_editor.editor.tools;
        tools.audition = None;
        // As it lies in the picture, and from when: its light runs along.
        let seen = match reverse {
            true => (1.0 - place.1, 1.0 - place.0),
            false => place,
        };
        tools.lit = Some((seen, ctx.input(|i| i.time)));
        self.audio.send(AudioCommand::Preview(Some((slice, 0))));
    }
}

/// The pattern that plays the slices at `places`, left to right, on the pads 0, 1, 2 …, in a clip `end` beats long: those
/// that start inside the loop of `clip`.
fn hits(places: &[(f64, f64)], end: f64, clip: &Clip) -> Vec<Event> {
    let ticks = |share: f64| (share * end * f64::from(PPQ)).round() as u32;
    let last = clip.loop_ticks().unwrap_or(0.0);
    (places.iter().enumerate())
        .map(|(pad, place)| Event::Drum {
            chance: Event::ALWAYS,
            pos: ticks(place.0),
            len_beats: (place.1 - place.0) * end,
            pad: pad as u8,
            velocity: 255,
            pan: Event::DEFAULT_PAN,
            value: Event::DEFAULT_PITCH,
            repeat: 0,
        })
        .filter(|e| f64::from(e.pos()) < last)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::song::LaneKind;

    /// A song with one audio clip of 4 beats playing a slot, and its key.
    fn song_with_a_clip() -> (Song, ClipKey) {
        let mut song = Song::default();
        song.add_channel(ChannelKind::AudioClip);
        let lane = &mut song.channels[1].lanes[0];
        assert_eq!(lane.kind, LaneKind::Audio);
        let clip = lane.add_clip(0, 4.0);
        clip.visible_len_beats = 4.0;
        clip.file.sample = Some(Box::new(SamplerSlot::default()));
        let id = clip.id;
        (
            song,
            ClipKey {
                channel: 1,
                lane: 0,
                id,
            },
        )
    }

    #[test]
    fn slicing_cuts_the_clip_at_the_marks_and_fades_every_slice() {
        let (mut song, key) = song_with_a_clip();
        let ids = slice_at_marks(&mut song, key, &[1.0, 2.0, 3.0]);
        assert_eq!(ids.len(), 4);
        let lane = &song.channels[1].lanes[0];
        assert_eq!(lane.clips.len(), 4);
        for c in &lane.clips {
            assert_eq!(
                c.fades(),
                (SLICE_FADE_TICKS, SLICE_FADE_TICKS),
                "clip {}",
                c.id
            );
        }
        let mut starts: Vec<u32> = lane.clips.iter().map(|c| c.start_tick).collect();
        starts.sort_unstable();
        assert_eq!(starts, [0, 128, 256, 384]);
        // Marks outside the clip cut nothing.
        let (mut song, key) = song_with_a_clip();
        assert!(slice_at_marks(&mut song, key, &[0.0, 9.0]).is_empty());
        assert_eq!(song.channels[1].lanes[0].clips.len(), 1);
    }
}
