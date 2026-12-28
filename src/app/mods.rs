//! What the app does for the MOD bar ([`crate::ui::mod_bar`]): a source's signal written into the song.

use super::*;
use crate::app::tracks::LaneShift;
use crate::song::PPQ;
use crate::song::points::{self, PointKey};
use crate::ui::mod_bar::{Asked, written};

impl HoneydewApp {
    /// `INTO SONG`: automation of all that the source moves, from the bar the transport is in; the source goes off, so
    /// that nothing is moved twice.
    pub(super) fn mods_asked(&mut self, tick: u64) {
        let Some(Asked::IntoSong((channel, id))) = self.slots.rack.mods.asked.take() else {
            return;
        };
        let owner = self.song.channels.iter().position(|c| c.id == channel);
        let source = owner.and_then(|c| {
            let k = (self.song.channels[c].file.mods.iter()).position(|s| s.id == id)?;
            Some((c, k, self.song.channels[c].file.mods[k].clone()))
        });
        let Some((owner, k, source)) = source else {
            return;
        };
        let bar = u64::from(self.song.time_sig.bar_beats() * PPQ).max(1);
        let start = tick / bar * bar;
        let bpm = self.song.tempo_bpm.max(1.0);
        let mut shifts = Vec::new();
        for t in &source.targets {
            let place = self.song.channels.iter().position(|c| c.id == t.channel);
            let Some(c) = place else { continue };
            let label = self.song.automation_label(c, t.target);
            let ch = &mut self.song.channels[c];
            let (Some(label), Some(base)) = (label, ch.param_mut(t.target).map(|v| *v)) else {
                continue;
            };
            let from = start as f64 / f64::from(PPQ);
            let (beats, points) = written(&source, t.depth, base, (from, bpm));
            let at = u32::try_from(start).unwrap_or(u32::MAX);
            let (lane, clip) = automation::add_lane(ch, (t.target, label), at, beats);
            shifts.push(LaneShift::new(c, lane, true));
            let clips = &mut self.song.channels[c].lanes[lane].clips;
            if let Some(clip) = clips.iter_mut().find(|k| k.id == clip) {
                // Control points, which the editor shows and moves, and the steps between them.
                let points = (points.into_iter())
                    .map(|(beat, value)| points::Point {
                        tick: (beat * f64::from(PPQ)).round() as u32,
                        value: points::raw(value).min(PointKey::Automation.max()),
                        ..Default::default()
                    })
                    .collect();
                points::set_points(clip, PointKey::Automation, points);
            }
        }
        if shifts.is_empty() {
            return;
        }
        self.song.channels[owner].file.mods[k].on = false;
        self.rekey(&shifts);
        self.song_edited(SongEdit::Final, tick);
        self.main_screen.a_view = true;
    }
}
