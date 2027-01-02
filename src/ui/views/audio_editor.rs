//! The audio clip editor view: the clip of an audio lane in the editor area. It opens on a clip's `Edit` or on an audio
//! channel's `Edit`, has `Undo` and `Preview`, and goes back to the playlist once its clip is gone. [`AudioEditor`]
//! draws and edits it; its edits go through the funnel, one undo step each, but a region op goes to the app
//! ([`State::request`]), which saves the edited sample first. The clip's sample comes from the app's sample cache,
//! decoded on first sight.

use std::collections::HashMap;

use eframe::egui::{self, UiBuilder};

use super::{AppCtx, Nav, View, held_clip};
use crate::sample_cache;
use crate::song::{LaneKind, SamplerSlot, Song};
use crate::ui::audio_editor::{self, Action, At, AudioEditor, Transport};
use crate::ui::preview::ClipKey;
use crate::ui::sample_row::{Row, RowAction};

/// What the audio editor keeps between frames.
#[derive(Default)]
pub struct State {
    /// Each channel's current audio lane and clip id, by channel index (the app re-keys them when channels or tracks
    /// move, `app/tracks.rs`).
    pub(crate) clips: HashMap<usize, (usize, u32)>,
    /// The editor: its lane, snap, views and gestures.
    pub(crate) editor: AudioEditor,
    /// A region op for the app (`app/audio_edit.rs`): its envelope part and its audio part are one edit, made once the
    /// edited sample is saved.
    pub(crate) request: Option<(At, Action)>,
    /// What the editor's block asked for, as the clip's panel under the transport bar does: the app's to do.
    pub(crate) asked: Option<RowAction>,
    /// `COPY`: the clip for the playlist's clipboard, the app's to fill.
    pub(crate) copy: Option<ClipKey>,
    /// The block stands beside the sound: the app sets it.
    pub(crate) side: bool,
    /// The name the `New sample name` dialog's `SAVE` gave, for the app.
    pub(crate) named: Option<String>,
}

impl State {
    /// The clip `channel`'s editor edits, while it is an audio clip.
    pub fn current(&self, song: &Song, channel: usize) -> Option<ClipKey> {
        held_clip(song, channel, self.clips.get(&channel), LaneKind::Audio)
    }
}

/// The song ticks clip `key` plays over, which `LOOP` makes the song's play loop.
fn loop_of(song: &Song, key: ClipKey) -> Option<(u32, u32)> {
    let clip = key.clip(song)?;
    let end = crate::ui::clips::end_tick(clip).round() as u32;
    (end > clip.start_tick).then_some((clip.start_tick, end))
}

/// Draws `channel`'s audio editor in `app.regions.editor`, on the clip it holds for the channel (the app points it at the
/// playlist's current clip, [`super::Slots::follow`], which collapses the editor once that clip is gone).
pub fn show(state: &mut State, ui: &mut egui::Ui, app: &mut AppCtx, channel: usize) -> Option<Nav> {
    let Some(key) = state.current(app.song, channel) else {
        state.clips.remove(&channel);
        return None;
    };
    let at = (key.channel, key.lane, key.id);
    let clip = &app.song.channels[at.0].lanes[at.1].clips;
    let slot = (clip.iter().find(|c| c.id == at.2)).and_then(|c| c.file.sample.as_deref());
    let files = &*app.files;
    let samples = &mut app.audio.samples;
    let mut wave = |s: &SamplerSlot| samples.waveform(s, &sample_cache::reader(files));
    let sample = slot.and_then(|s| wave(s.worked()));
    state.editor.waves = match slot {
        Some(s) if s.lanes() > 1 => (0..s.lanes()).map(|k| wave(s.lane(k))).collect(),
        _ => Vec::new(),
    };
    let transport = Transport {
        tick: app.snapshot.map_or(0, |s| s.transport_tick),
        lead: app.audio.playhead_lead(),
        playing: app.playing,
        armed: app.armed,
        previewing: app.previewing,
        covered: app.covered,
    };
    let mut ui = ui.new_child(
        UiBuilder::new()
            .id(("audio_editor", channel))
            .max_rect(app.regions.editor),
    );
    // The grid size is an app setting (#53): the snap menu's pick is saved with the settings.
    state.editor.snap.size = app.settings.grid_size;
    // The app's look has the clip's panel in the editor's own block.
    let name = slot.map_or(String::new(), |s| s.worked().name.clone());
    let page = crate::app::slicing::page(
        app.song,
        &app.audio.samples,
        View::AudioEditor(channel),
        &state.editor,
        key,
    );
    let looped = loop_of(app.song, key);
    let muted = key.clip(app.song).is_some_and(|c| c.muted);
    let desk = &mut state.editor.desk;
    desk.muted = muted;
    desk.side = state.side;
    desk.row = Some((Row::of(slot.map(SamplerSlot::worked), "", page), name));
    desk.looped = looped.is_some() && app.song.play_loop == looped;
    let actions = (state.editor).show(&mut ui, &app.cx, app.song, at, sample.as_ref(), transport);
    app.settings.grid_size = state.editor.snap.size;
    crate::ui::file_drag::clip_card(&ui, &app.cx, key, app.regions.editor);
    state.asked = state.editor.desk.asked.take();
    if std::mem::take(&mut state.editor.desk.copy) {
        state.copy = Some(key);
    }
    if let Some(on) = state.editor.desk.set_mute.take() {
        let clips = &mut app.song.channels[at.0].lanes[at.1].clips;
        if let Some(clip) = clips.iter_mut().find(|c| c.id == at.2) {
            clip.muted = on;
            app.song_edited(true);
        }
    }
    if let Some(on) = state.editor.desk.set_loop.take() {
        app.song.play_loop = looped.filter(|_| on);
        app.song_edited(true);
    }
    for action in actions {
        match action {
            Action::SetPlayhead(tick) => app.set_playhead(tick),
            Action::Play => app.play(),
            Action::Seek(tick) => app.seek = Some(tick),
            // Its envelope part waits for its audio part: the app makes both, after the save.
            Action::Region { .. } => state.request = Some((at, action)),
            action => {
                // A plan is another sound under a clip that may be playing: it starts over with it.
                let plan = matches!(action, Action::Plan(_) | Action::Plays(_));
                if audio_editor::apply(app.song, at, &action) {
                    match plan {
                        true => app.resync_edited(),
                        false => app.song_edited(true),
                    }
                }
            }
        }
    }
    None
}
