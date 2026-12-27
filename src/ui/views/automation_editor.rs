//! The automation editor view: the clip of an automation lane in the editor area, drawn and edited by
//! [`AutomationEditor`]. It opens on a clip's `Edit`, has `Undo` and `Preview`, and goes back to the playlist once its
//! clip is gone.

use std::collections::HashMap;

use eframe::egui;

use super::{AppCtx, Nav, held_clip};
use crate::song::{LaneKind, Song};
use crate::theme::channel_color;
use crate::ui::automation::{AutomationEditor, Options};
use crate::ui::housing;
use crate::ui::preview::ClipKey;
use crate::ui::step_seq::deck::full_name;
use crate::ui::widgets::gear;

/// What the automation editor keeps between frames.
#[derive(Default)]
pub struct State {
    /// Each channel's current automation lane and clip id, by channel index (the app re-keys them when channels or
    /// tracks move, `app/tracks.rs`).
    pub(crate) clips: HashMap<usize, (usize, u32)>,
    /// The editor: its snap, the selection and every clip's view, shared by the channels.
    pub(crate) editor: AutomationEditor,
    /// The init value of the shown clip's target while the song holds its automated value for the frame (the app sets
    /// it each frame, [`Options::init`]).
    pub(crate) init: Option<f32>,
}

impl State {
    /// The clip `channel`'s editor edits, while it is an automation clip.
    pub fn current(&self, song: &Song, channel: usize) -> Option<ClipKey> {
        held_clip(
            song,
            channel,
            self.clips.get(&channel),
            LaneKind::Automation,
        )
    }
}

/// Draws `channel`'s automation editor in `app.regions.editor`, on the clip the app points it at
/// ([`super::Slots::follow`], which collapses the editor once that clip is gone). Each gesture or op is one final edit; a
/// ruler tap moves the playhead.
pub fn show(state: &mut State, ui: &mut egui::Ui, app: &mut AppCtx, channel: usize) -> Option<Nav> {
    let Some(key) = state.current(app.song, channel) else {
        state.clips.remove(&channel);
        return None;
    };
    let opts = Options {
        playhead: app.snapshot.map_or(0, |s| s.transport_tick),
        lead: app.audio.playhead_lead(),
        playing: app.playing,
        armed: app.armed,
        previewing: app.previewing,
        covered: app.covered,
        continuous: app.settings.continuous_scroll,
        init: state.init,
        ghosts: app.settings.automation_ghosts && housing::state(ui.ctx()).on,
        sample_rate: app.audio.sample_rate().map_or(0.0, |r| r as f32),
    };
    let rect = match housing::state(ui.ctx()).on {
        true => tools(state, ui, app, key),
        false => app.regions.editor,
    };
    // The value snap is an app setting: the snap menu's pick is saved with the settings.
    state.editor.value_snap = app.settings.automation_value_snap;
    // So is the grid size (#53).
    state.editor.snap.size = app.settings.grid_size;
    let out = (state.editor).show(ui, &app.cx, rect, app.song, key, &opts);
    app.settings.automation_value_snap = state.editor.value_snap;
    app.settings.grid_size = state.editor.snap.size;
    if out.edited {
        app.song_edited(true);
    }
    if let Some(tick) = out.seek {
        app.set_playhead(tick);
    }
    if out.play {
        app.play();
    }
    if out.dropped.is_some() {
        app.seek = out.dropped;
    }
    None
}

/// The housing's lower part under the curve: how a finger writes it (single points, a drawn stroke, a stroke in steps), the
/// clip's name and the keys every editor ends in. Returns the curve's place over it.
fn tools(state: &mut State, ui: &mut egui::Ui, app: &mut AppCtx, key: ClipKey) -> egui::Rect {
    let (cx, m) = (&app.cx.clone(), app.cx.m);
    let whole = app.regions.editor;
    let block = whole.with_min_y(m.round_px(whole.bottom() - m.u(1.7)));
    let channel = &app.song.channels[key.channel];
    let ink = channel_color(channel.hue, cx.theme).to_color32();
    ui.interact(
        block,
        egui::Id::new("automation block"),
        egui::Sense::click_and_drag(),
    );
    housing::block_at(ui.painter(), cx, block);
    let mut bar = block.shrink2(egui::vec2(m.u(0.2), m.u(0.12)));
    bar.max.x = housing::tail(ui, cx, bar, ink) - m.u(0.05);
    let rail = bar.with_max_x(bar.left() + (bar.width() * 0.56).min(m.u(9.6)));
    // The channel's own notes behind the curve.
    let ghosts = bar
        .with_min_x(rail.right() + m.u(0.14))
        .with_max_x(rail.right() + m.u(0.14) + (bar.width() * 0.2).min(m.u(3.0)));
    let (draw, stepped) = (state.editor.draw, state.editor.stepped);
    let on = |on: bool| on.then_some(ink);
    let keys = [
        gear::Key::new("POINTS", on(!draw)),
        gear::Key::new("DRAW", on(draw && !stepped)),
        gear::Key::new("STEPS", on(draw && stepped)),
    ];
    if let Some(k) = gear::rail(ui, cx, egui::Id::new("automation tools"), rail, &keys).tapped {
        crate::haptics::fine(ui.ctx());
        (state.editor.draw, state.editor.stepped) = (k > 0, k == 2);
    }
    let shown = app.settings.automation_ghosts;
    let key_of = [gear::Key::new("NOTES", on(shown))];
    let id = egui::Id::new("automation ghosts");
    if gear::rail(ui, cx, id, ghosts, &key_of).tapped.is_some() {
        crate::haptics::fine(ui.ctx());
        app.settings.automation_ghosts = !shown;
    }
    let channel = &app.song.channels[key.channel];
    let room = bar
        .with_min_x(ghosts.right() + m.u(0.2))
        .with_max_x(bar.right() - m.u(0.2));
    let lane = &channel.lanes[key.lane];
    let name = (lane.clips.iter().find(|c| c.id == key.id)).map_or(channel.name.as_str(), |c| {
        crate::ui::clips::clip_name(channel, lane, c)
    });
    full_name(ui.painter(), cx, room, name, ink);
    whole.with_max_y(block.top())
}
