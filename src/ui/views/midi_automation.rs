//! A note clip's editor in the automation view (the transport's A): instead of the piano roll, tabs at the left for the
//! channel's automation lanes and the automation editor of the picked lane, with the clip's notes as ghost notes
//! behind the curve so it can be drawn against them. A lane with no clip under the note clip gets one, as long as it.

use std::collections::HashMap;

use eframe::egui::{self, Align2, Id, Rect, Sense, pos2, vec2};

use super::{AppCtx, held_clip};
use crate::metrics::FontSize;
use crate::song::{Event, LaneKind, PPQ};
use crate::ui::automation::{AutomationEditor, Options};
use crate::ui::preview::ClipKey;
use crate::ui::widgets;

/// The tab column's width in U, and one tab's height.
const TAB_W: f32 = 4.2;
const TAB_H: f32 = 2.4;

/// What the view keeps between frames.
#[derive(Default)]
pub struct State {
    /// Each channel's picked automation lane, by channel index.
    lane: HashMap<usize, usize>,
    /// The automation editor behind the tabs: its snap, selection and each clip's view.
    editor: AutomationEditor,
}

/// The automation lanes of channel `channel`: (lane index, name).
fn lanes(app: &AppCtx, channel: usize) -> Vec<(usize, String)> {
    let ch = &app.song.channels[channel];
    (ch.lanes.iter().enumerate())
        .filter(|(_, l)| l.kind == LaneKind::Automation)
        .map(|(i, l)| {
            let name = (l.target)
                .and_then(|t| app.song.automation_label(channel, t))
                .filter(|_| l.label.is_empty())
                .unwrap_or_else(|| l.label.clone());
            (i, name)
        })
        .collect()
}

/// Draws the view for the note clip (`lane`, `clip`) of `channel` in `app.regions.editor`.
pub fn show(
    state: &mut State,
    ui: &mut egui::Ui,
    app: &mut AppCtx,
    channel: usize,
    (lane, clip): (usize, u32),
) {
    let (m, c) = (app.cx.m, &app.cx.theme.colors);
    let rect = app.regions.editor;
    let tabs = Rect::from_min_max(rect.min, pos2(rect.left() + m.u(TAB_W), rect.bottom()));
    let body = Rect::from_min_max(pos2(tabs.right(), rect.top()), rect.max);
    let painter = ui.painter_at(rect);
    painter.rect_filled(rect, 0.0, c.background.to_color32());
    let list = lanes(app, channel);
    let Some(&(first, _)) = list.first() else {
        painter.text(
            rect.center(),
            Align2::CENTER_CENTER,
            "No automation yet. Record knob moves with REC, or add a track from CONTROL.",
            m.font_id(FontSize::Pt10),
            c.text.to_color32().gamma_multiply(0.7),
        );
        return;
    };
    let picked = (state.lane.get(&channel).copied())
        .filter(|p| list.iter().any(|l| l.0 == *p))
        .unwrap_or(first);
    // The tabs: one per lane, the picked one lit.
    let ink =
        crate::theme::channel_color(app.song.channels[channel].hue, app.cx.theme).to_color32();
    for (i, (index, name)) in list.iter().enumerate() {
        let at = Rect::from_min_size(
            pos2(tabs.left(), tabs.top() + i as f32 * m.u(TAB_H)),
            vec2(tabs.width(), m.u(TAB_H)),
        );
        if at.top() >= tabs.bottom() {
            break;
        }
        let on = *index == picked;
        if on {
            painter.rect_filled(at.shrink(m.u(0.1)), m.u(0.4), ink);
        }
        let color = if on {
            c.background.to_color32()
        } else {
            c.text.to_color32()
        };
        widgets::truncated(
            &painter,
            at.shrink2(vec2(m.u(0.3), 0.0)),
            Align2::CENTER_CENTER,
            name,
            m.font_id(FontSize::Pt8),
            color,
            5,
        );
        if ui
            .interact(
                at,
                Id::new(("midi_auto_tab", channel, *index)),
                Sense::click(),
            )
            .clicked()
        {
            state.lane.insert(channel, *index);
            crate::haptics::fine(ui.ctx());
        }
    }
    // The picked lane's clip under the note clip: the one that covers its start, else a new one as long as the note clip.
    let notes = &app.song.channels[channel].lanes[lane];
    let Some(note_clip) = notes.clips.iter().find(|c| c.id == clip) else {
        return;
    };
    let (start, loop_beats) = (note_clip.start_tick, note_clip.loop_len_beats);
    let ghosts_from: Vec<(u32, u32, u8)> = note_clip
        .events
        .iter()
        .filter_map(|e| match *e {
            Event::Note {
                pos,
                len_beats,
                key,
                ..
            } => Some((pos, (len_beats * f64::from(PPQ)) as u32, key)),
            Event::Drum {
                pos,
                len_beats,
                pad,
                ..
            } => Some((
                pos,
                (len_beats * f64::from(PPQ)) as u32,
                pad.saturating_mul(4),
            )),
            _ => None,
        })
        .collect();
    let covers = |cl: &crate::song::Clip| {
        let from = f64::from(cl.start_tick);
        (from..from + cl.visible_ticks()).contains(&f64::from(start))
    };
    let existing = app.song.channels[channel].lanes[picked]
        .clips
        .iter()
        .find(|cl| covers(cl))
        .map(|cl| cl.id);
    let id = match existing {
        Some(id) => id,
        None => {
            let id = app.song.channels[channel].lanes[picked]
                .add_clip(start, loop_beats)
                .id;
            app.song_edited(true);
            id
        }
    };
    let key = ClipKey {
        channel,
        lane: picked,
        id,
    };
    let origin = app.song.channels[channel].lanes[picked]
        .clips
        .iter()
        .find(|cl| cl.id == id)
        .map_or(start, |cl| cl.start_tick);
    state.editor.ghosts = ghosts_from
        .into_iter()
        .map(|(pos, len, key)| ((start + pos).saturating_sub(origin), len, key))
        .collect();
    if held_clip(app.song, channel, Some(&(picked, id)), LaneKind::Automation).is_none() {
        return;
    }
    let opts = Options {
        playhead: app.snapshot.map_or(0, |s| s.transport_tick),
        lead: app.audio.playhead_lead(),
        playing: app.playing,
        armed: app.armed,
        previewing: app.previewing,
        covered: app.covered,
        continuous: app.settings.continuous_scroll,
        init: None,
        sample_rate: app.audio.sample_rate().map_or(0.0, |r| r as f32),
    };
    state.editor.value_snap = app.settings.automation_value_snap;
    state.editor.snap.size = app.settings.grid_size;
    let out = state.editor.show(ui, &app.cx, body, app.song, key, &opts);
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
}
