//! Audio files dropped on the app ([`file_drag`]): from outside it, or a browser's file dragged onto the playlist.
//!
//! A file from outside the app is kept in the user's `My Samples` first, as `Import` keeps one, and the clip refers to
//! the copy (`PTH1`); a browser's file is in the library already, and so are the files SONGS' `Send to playlist` sends
//! (#106), which make clips as files dropped off the playlist do. The files then decode on the worker while the app goes
//! on as it was, with no loading screen (owner, 29.12.), and each becomes an audio clip once it is there:
//! - dropped on an audio track: there, at the snapped beat, the files one after another;
//! - dropped between channels: a new Audio channel for each file, inserted there in order, its clip at the snapped beat
//!   (beat 0 off the grid);
//! - dropped elsewhere, or where the drop's position is unknown: new Audio channels at the end, their clips at the
//!   playhead.
//!
//! One drop is one undo step, and an ordinary song edit in a live session. The last new channel becomes the current one.
//! A file that does not decode makes nothing, and the drop ends on a message naming it.
//!
//! #117: Tesla's `Send to arranger as audio clip` is sent as SONGS' `Send to playlist` sends: its file kept in the user's
//! `My Recordings` first, as Tesla's `Save` keeps one there.
//!
//! #167 (a Honeydew change): the notes of Tesla's `Convert to score and dump to piano roll` become a new clip at the
//! playhead ([`HoneydewApp::place_score`]).

use std::path::PathBuf;
use std::sync::mpsc::{Receiver, TryRecvError};

use eframe::egui;

use super::{HoneydewApp, SongEdit};
use crate::metrics::Metrics;
use crate::project_files::IMPORT_FAILED;
use crate::song::{Channel, ChannelKind, Clip, Event, Lane, LaneKind, PPQ, SynthKind};
use crate::ui::UiCtx;
use crate::ui::clips::{ClipRef, end_tick};
use crate::ui::file_drag::{self, Dropped, Place};
use crate::ui::modules_browser::tag_tint;
use crate::ui::preview::ClipKey;
use crate::ui::sample_tags::TagIndex;
use crate::ui::views::sample_picker::{
    Decoded, Replace, drop_clip, drop_decode, drop_decode_pad, drop_decode_slicer,
    drop_decode_table, drop_slicer, drop_table, load_sample,
};
use crate::ui::views::{Nav, Overlay, preset_picker};

/// The failure message's tag.
const FAILED_TAG: &str = "file_drop";

/// A drop decoding on the worker.
pub(super) struct Importing {
    done: Receiver<Vec<(PathBuf, Decoded)>>,
    place: Option<Place>,
    /// The playhead at the drop: where clips off the playlist go.
    tick: u64,
    /// The song's channels at the drop, by their ids: the song may be edited until the files are there.
    channels: Vec<i32>,
    /// The editor of what it becomes opens: a sound dragged inside the app (owner, 28.12.).
    edit: bool,
}

impl HoneydewApp {
    /// After the screens, each frame: the drag's curtain, drop target and name ([`file_drag::end_frame`]); a drop
    /// starts its import, and an import whose decode landed makes its clips. A drop while one imports is dropped.
    pub(super) fn file_drop(&mut self, ctx: &egui::Context, m: &Metrics, tick: u64) {
        // #117: what Tesla sent to the arranger this frame (the module docs).
        for sent in os_plugkit::embed::take_sent() {
            let bytes = std::fs::read(&sent).ok();
            let kept = bytes.and_then(|b| self.files.keep_saved(&sent, b));
            let _ = std::fs::remove_file(&sent);
            file_drag::send(ctx, kept.into_iter().collect());
        }
        for notes in os_plugkit::embed::take_scored() {
            self.place_score(&notes, tick);
        }
        let cx = UiCtx {
            theme: &self.theme,
            m,
        };
        // The file beside the one a card plays comes the way a dropped one does.
        let stepped = file_drag::take_step(ctx).and_then(|step| {
            // Our own sounds are no files.
            let from = match crate::project_files::built_in(&step.from) {
                Some(own) => {
                    let own = own.split_once('/').map_or("", |(_, own)| own);
                    PathBuf::from(crate::content::ROOT).join(own)
                }
                None => self.files.resolve(&step.from)?,
            };
            let to = crate::ui::views::sample_picker::neighbour_file(&from, step.by)?;
            Some(Dropped::Library(to, step.place))
        });
        if let Some(dropped) = file_drag::end_frame(ctx, &cx).or(stepped)
            && self.importing.is_none()
        {
            let edit = matches!(dropped, Dropped::Library(..));
            let (paths, place) = match dropped {
                // ponytail: the copies are made on the UI thread, before the loading screen can show; move them to the
                // worker if dropping very large files stalls the window.
                Dropped::External(files, place) => {
                    let kept = files.iter().filter_map(|f| self.files.keep_dropped(f));
                    (kept.collect(), place)
                }
                Dropped::Library(path, place) => {
                    // The browser the file came from stays closed after the drop.
                    self.nav.overlays.retain(|o| {
                        !matches!(
                            o,
                            Overlay::ModulesBrowser { .. }
                                | Overlay::PresetPicker { .. }
                                | Overlay::SamplePicker { .. }
                                | Overlay::TrackSamplePicker { .. }
                                | Overlay::ClipSamplePicker(_)
                                | Overlay::SampleBrowser
                                | Overlay::MainMenu(_)
                        )
                    });
                    (vec![path], Some(place))
                }
                Dropped::Sent(paths) => (paths, None),
            };
            // On a drum editor's row: the first file is that pad's sample (the others are left). On a Slicer's card:
            // the first file is its loop.
            let pad = match place {
                Some(Place::Pad { channel, pad }) => paths
                    .first()
                    .and_then(|p| drop_decode_pad(&self.song, (channel, pad), p, &self.files)),
                Some(Place::Slicer {
                    channel,
                    instance_id,
                }) => paths.first().and_then(|p| {
                    drop_decode_slicer(&self.song, (channel, instance_id), p, &self.files)
                }),
                Some(Place::Wavetable {
                    channel,
                    instance_id,
                }) => paths.first().and_then(|p| {
                    drop_decode_table(&self.song, (channel, instance_id), p, &self.files)
                }),
                _ => None,
            };
            if !paths.is_empty() {
                self.importing = Some(Importing {
                    done: pad.unwrap_or_else(|| drop_decode(&self.song, paths, &self.files)),
                    place,
                    tick,
                    channels: self.song.channels.iter().map(|c| c.id).collect(),
                    edit,
                });
            }
            ctx.request_repaint();
        }
        let Some(importing) = &self.importing else {
            return;
        };
        let picks = match importing.done.try_recv() {
            Err(TryRecvError::Empty) => {
                ctx.request_repaint_after(std::time::Duration::from_millis(16));
                return;
            }
            done => done.unwrap_or_default(),
        };
        let Importing {
            place,
            tick,
            channels,
            edit,
            ..
        } = self.importing.take().expect("importing");
        let Ok(place) = self.still_there(place, &channels) else {
            return;
        };
        let edit = edit && crate::ui::sheet::styled(&cx);
        let made = self.place_clips(picks, place, tick);
        if let Some(key) = made.filter(|_| edit) {
            self.navigate(Nav::EditClip(key));
        }
        ctx.request_repaint();
    }

    /// `place` in the song as it is now, `channels` the ids of its channels at the drop; `Err`: its channel is gone.
    fn still_there(&self, place: Option<Place>, channels: &[i32]) -> Result<Option<Place>, ()> {
        let Some(mut place) = place else {
            return Ok(None);
        };
        if let Place::Track { channel, .. }
        | Place::Pad { channel, .. }
        | Place::Slicer { channel, .. }
        | Place::Wavetable { channel, .. } = &mut place
        {
            let id = channels.get(*channel).ok_or(())?;
            let now = self.song.channels.iter().position(|c| c.id == *id);
            *channel = now.ok_or(())?;
        }
        Ok(Some(place))
    }

    /// Decodes the files `paths` (already kept in the user's folders) and places them as `place` says, as a drop does;
    /// bounce to audio ([`super::bounce`]) hands its rendered file in this way. Ignored while an import runs.
    pub(super) fn import_paths(
        &mut self,
        ctx: &egui::Context,
        paths: Vec<PathBuf>,
        place: Option<Place>,
        tick: u64,
    ) {
        if self.importing.is_some() || paths.is_empty() {
            return;
        }
        self.importing = Some(Importing {
            done: drop_decode(&self.song, paths, &self.files),
            place,
            tick,
            channels: self.song.channels.iter().map(|c| c.id).collect(),
            edit: false,
        });
        ctx.request_repaint();
    }

    /// #167 (a Honeydew change): the notes of Tesla's `Convert to score` as a new clip at song tick `tick` (the
    /// playhead) on the selected channel when its main track is a notes track, else on the first channel after it with
    /// one, else on a new MiniSynth channel at the end. It never lies over a clip: it takes that channel's first shown
    /// notes track with room under its span, else a new track of the channel. Its loop is fitted to the notes, its
    /// track current, one undo step. Each note's start and end are in beats from the clip's start, its velocity MIDI's
    /// (as a MIDI file's).
    pub(super) fn place_score(&mut self, notes: &[os_plugkit::embed::NoteOut], tick: u64) {
        let song = &mut self.song;
        let has_notes = |c: &Channel| c.lanes.first().is_some_and(|l| l.kind == LaneKind::Notes);
        let found =
            (self.selected_channel..song.channels.len()).find(|&c| has_notes(&song.channels[c]));
        let minisynth = ChannelKind::Synth(SynthKind::MiniSynth);
        let Some(channel) = found.or_else(|| song.insert_channel(song.channels.len(), minisynth))
        else {
            return self.navigate(Nav::Open(preset_picker::channel_limit_message()));
        };
        let bar = song.time_sig.bar_beats();
        let start = u32::try_from(tick).unwrap_or(u32::MAX);
        // The clip first, for its span.
        let mut clip = Lane::new(LaneKind::Notes)
            .add_clip(start, f64::from(bar))
            .clone();
        clip.events = (notes.iter())
            .map(|n| Event::Note {
                pos: (n.start * f64::from(PPQ)).round() as u32,
                len_beats: (n.end - n.start).max(0.0),
                key: n.key,
                velocity: (f64::from(n.velocity) * 0.007874 * 255.0) as u8,
                pan: Event::DEFAULT_PAN,
                slide: false,
            })
            .collect();
        clip.events.sort_by_key(Event::pos);
        clip.fit_loop(bar);
        let span = f64::from(start)..end_tick(&clip);
        let room = |l: &Lane| {
            let clear = |c: &Clip| end_tick(c) <= span.start || f64::from(c.start_tick) >= span.end;
            l.kind == LaneKind::Notes && !l.hidden && l.clips.iter().all(clear)
        };
        let ch = &mut song.channels[channel];
        let lane = match ch.lanes.iter().position(room) {
            Some(lane) => lane,
            None => ch.add_lane(LaneKind::Notes),
        };
        let new = ch.lanes[lane].add_clip(start, clip.loop_len_beats);
        new.events = clip.events;
        let at = ClipRef {
            channel,
            lane,
            id: new.id,
        };
        (self.main_screen.clips).make_current(song, &mut self.selected_channel, at);
        self.song_edited(SongEdit::Final, tick);
    }

    /// The message of a dropped file that did not load.
    pub(super) fn drop_failed(&mut self, path: &std::path::Path, error: &str) {
        let lines = [
            IMPORT_FAILED.to_owned(),
            format!("{}: {error}", path.display()),
        ];
        self.navigate(Nav::Open(Overlay::Message {
            tag: FAILED_TAG,
            lines: lines.to_vec(),
            confirm: None,
            extra: None,
        }));
    }

    /// Gives pad `pad` of drum channel `channel` the dropped file `path`, as its decode (`decoded`) left it, as a pick into the
    /// pad does ([`crate::ui::views::sample_picker::show`]): the sample cache takes the decode, the song counts as changed,
    /// and no undo step. `false` for a file the pad does not take.
    fn drop_pad(
        &mut self,
        (channel, pad): (usize, usize),
        path: &std::path::Path,
        decoded: Decoded,
    ) -> bool {
        let Some(kit) = (self.song.channels.get_mut(channel)).and_then(|c| c.drum_kit.as_mut())
        else {
            return false;
        };
        // A pad past the last one is the new-pad row under the kit: the file makes a pad of its own (Tag 4).
        let at = (pad < kit.slots.len()).then_some(pad);
        if decoded.wave.is_none() || load_sample(kit, at, path, &self.files).is_none() {
            return false;
        }
        self.audio.samples.forget_missing();
        self.audio.samples.absorb(decoded.samples);
        self.files.song_changed();
        true
    }

    /// Makes the clips of a drop's decoded files `picks`, in drop order, at `place` (see the module docs): one final
    /// edit. A track no longer an audio track (an undo since the drop) drops as off the playlist does.
    /// Returns the last clip made.
    fn place_clips(
        &mut self,
        picks: Vec<(PathBuf, Decoded)>,
        place: Option<Place>,
        tick: u64,
    ) -> Option<ClipKey> {
        // The open audio editor's clip: the app asks before it replaces, as `Replace sample...` does.
        if let Some(Place::Clip(key)) = place {
            let (path, decoded) = picks.into_iter().next()?;
            match &decoded.wave {
                // Two sounds: what becomes of them is asked.
                Some(_) if self.has_sound(key) => self.ask_drop(key, path, decoded),
                Some(wave) => {
                    let tempo = wave.data.meta.tempo;
                    self.slots.sample_picker.replace = Some(Replace { key, path, tempo });
                }
                None => self.drop_failed(&path, &decoded.error.unwrap_or_default()),
            }
            return None;
        }
        // A pad's sample (a drop on a drum editor's row): the pad's slot, no undo step.
        if let Some(Place::Pad { channel, pad }) = place {
            if let Some((path, decoded)) = picks.into_iter().next() {
                let error = decoded.error.clone().unwrap_or_default();
                if self.drop_pad((channel, pad), &path, decoded) {
                    self.song_edited(SongEdit::Untracked, tick);
                } else {
                    self.drop_failed(&path, &error);
                }
            }
            return None;
        }
        // A Slicer's loop (a drop on its card): its `PATH`, one final edit, as the picker's pick is.
        if let Some(Place::Slicer {
            channel,
            instance_id,
        }) = place
        {
            if let Some((path, decoded)) = picks.into_iter().next() {
                let error = decoded.error.clone().unwrap_or_default();
                let (song, files) = (&mut self.song, &self.files);
                let at = (channel, instance_id);
                if drop_slicer(song, at, &path, decoded, files, &mut self.audio.samples) {
                    self.song_edited(SongEdit::Final, tick);
                } else {
                    self.drop_failed(&path, &error);
                }
            }
            return None;
        }
        // A Wavetable Osc's table (a drop on its picture): one final edit.
        if let Some(Place::Wavetable {
            channel,
            instance_id,
        }) = place
        {
            if let Some((path, decoded)) = picks.into_iter().next() {
                let error = decoded.error.clone().unwrap_or_default();
                if drop_table(&mut self.song, (channel, instance_id), &path, &decoded) {
                    self.song_edited(SongEdit::Final, tick);
                } else {
                    self.drop_failed(&path, &error);
                }
            }
            return None;
        }
        let song = &mut self.song;
        let audio = |c: usize, l: usize| {
            let lane = song.channels.get(c).and_then(|ch| ch.lanes.get(l));
            lane.is_some_and(|l| l.kind == LaneKind::Audio)
        };
        let (mut at, track, mut start) = match place {
            Some(Place::Track {
                channel,
                lane,
                tick,
            }) if audio(channel, lane) => (None, Some((channel, lane)), tick),
            Some(Place::Insert { at, tick }) => (Some(at.min(song.channels.len())), None, tick),
            _ => (
                Some(song.channels.len()),
                None,
                u32::try_from(tick).unwrap_or(u32::MAX),
            ),
        };
        let beats = (song.tempo_bpm, song.time_sig.bar_beats());
        // A new track takes the colour its sound has in the browser, if it has one there (owner, 27.12.).
        let tags = at.map(|_| TagIndex::load(self.files.user_dir()));
        let (mut new, mut id) = (None, None);
        let (mut made, mut failed, mut full) = (false, Vec::new(), false);
        for (path, decoded) in picks {
            if decoded.wave.is_none() {
                let why = decoded.error.unwrap_or_default();
                failed.push(format!("{}: {why}", path.display()));
                continue;
            }
            let lane = match (track, at) {
                (Some((channel, lane)), _) => &mut song.channels[channel].lanes[lane],
                (None, Some(index)) => {
                    let Some(index) = song.insert_channel(index, ChannelKind::AudioClip) else {
                        full = true;
                        break;
                    };
                    (at, new) = (Some(index + 1), Some(index));
                    let name = path.file_name().unwrap_or_default().to_string_lossy();
                    if let Some(tag) = tags.as_ref().and_then(|t| t.tag(&path, &name)) {
                        song.channels[index].hue = tag_tint(tag).hue();
                    }
                    &mut song.channels[index].lanes[0]
                }
                (None, None) => unreachable!("a track or a channel index"),
            };
            let samples = &mut self.audio.samples;
            if let Some(end) = drop_clip(lane, start, &path, decoded, &self.files, samples, beats) {
                made = true;
                id = lane.clips.iter().map(|c| c.id).max();
                // On a track the next file follows; each new channel's clip starts at the drop.
                if track.is_some() {
                    start = end;
                }
            }
        }
        if made {
            self.song_edited(SongEdit::Final, tick);
        }
        // After the edit, which re-keys the selection as it was: the new channel is the current one.
        self.selected_channel = new.unwrap_or(self.selected_channel);
        if full {
            self.navigate(Nav::Open(preset_picker::channel_limit_message()));
        } else if !failed.is_empty() {
            let lines = std::iter::once(IMPORT_FAILED.to_owned()).chain(failed);
            self.navigate(Nav::Open(Overlay::Message {
                tag: FAILED_TAG,
                lines: lines.collect(),
                confirm: None,
                extra: None,
            }));
        }
        let (channel, lane) = track.or(new.map(|c| (c, 0)))?;
        Some(ClipKey {
            channel,
            lane,
            id: id?,
        })
    }
}
