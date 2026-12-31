//! `Freeze track` (Honeydew's own, owner 30.12.): a track rendered once and played as that audio, so that its instruments
//! and effects cost nothing. The track itself stays as it is. What the engine gets is [`Song::as_played`], a copy in which a
//! frozen channel is its audio behind its own strip: Level, Pan, Mute, Solo and the sends go on working, their
//! automation too.
//!
//! There is one rule: the audio is only ever what the track would play. Whatever the track is changed by takes its
//! audio away ([`Song::thaw_changed`]), so that nothing is heard that is not there, and nothing has to be locked.

use std::hash::{DefaultHasher, Hash, Hasher};
use std::sync::Arc;

use super::{AutomationTarget, Channel, ChannelKind, Clip, Lane, LaneKind, PPQ, Song};

/// The Level that lets a signal through as it is.
pub const UNITY: f32 = 0.8531;

/// A track's audio.
#[derive(Clone, Debug, PartialEq)]
pub struct Frozen {
    /// The audio as a clip, from where the track starts on.
    pub clip: Arc<Clip>,
    /// What the track was when it was rendered ([`Song::seal`]).
    pub seal: u64,
}

/// `target` is part of a channel's strip, behind its rack: what goes on working while it is frozen.
fn strip(target: AutomationTarget) -> bool {
    target.instance_id == 0 && ((0..=3).contains(&target.param) || target.param >= 0x1000)
}

fn of_strip(lane: &Lane) -> bool {
    lane.kind == LaneKind::Automation && lane.target.is_some_and(strip)
}

impl Channel {
    /// Whether it can be frozen: it makes a sound of its own, and has clips.
    pub fn freezes(&self) -> bool {
        !matches!(self.kind, ChannelKind::Master | ChannelKind::EffectTrack)
            && self.sounding().next().is_some()
    }

    /// The clips that play.
    fn sounding(&self) -> impl Iterator<Item = &Clip> {
        (self.lanes.iter())
            .filter(|l| l.kind != LaneKind::Automation)
            .flat_map(|l| &l.clips)
            .filter(|c| !c.muted && c.loop_ticks().is_some())
    }
}

impl Song {
    /// Every track at full quality, for a render.
    pub fn full_quality(&mut self) {
        for channel in &mut self.channels {
            channel.file.quality = Default::default();
        }
    }

    /// Whether a track is set to less than full quality.
    pub fn eases(&self) -> bool {
        (self.channels.iter()).any(|c| c.file.quality != Default::default())
    }

    /// Where channel `channel`'s clips start and end, in ticks.
    pub fn sounding_span(&self, channel: usize) -> Option<(u32, u32)> {
        let end = |c: &Clip| (f64::from(c.start_tick) + c.visible_ticks()).ceil() as u32;
        (self.channels.get(channel)?.sounding())
            .map(|c| (c.start_tick, end(c)))
            .reduce(|a, b| (a.0.min(b.0), a.1.max(b.1)))
            .filter(|(start, end)| start < end)
    }

    /// A number for all that channel `channel`'s audio hangs on: its clips, its rack and the tempo, not its strip and not
    /// how it looks.
    pub fn seal(&self, channel: usize) -> u64 {
        let Some(mut c) = self.channels.get(channel).cloned() else {
            return 0;
        };
        c.rack.frozen = None;
        (c.name, c.hue, c.zipped) = (String::new(), 0.0, false);
        c.params.0[..4].fill(0.0);
        c.lanes.retain(|l| !of_strip(l));
        for lane in &mut c.lanes {
            (lane.hidden, lane.collapsed) = (false, false);
            (lane.label, lane.file) = (String::new(), Default::default());
            for clip in &mut lane.clips {
                clip.file.zoom = Default::default();
            }
        }
        c.rack.modules.iter_mut().for_each(|m| m.minimized = false);
        let own = c.id;
        let file = &mut c.file;
        file.mods.retain_mut(|s| {
            s.targets.retain(|t| t.channel == own && !strip(t.target));
            !s.targets.is_empty() || s.kind == super::mods::ModKind::Fm
        });
        (file.view, file.input_monitoring, file.record_armed) = ([0.0; 2], false, false);
        (file.names, file.rack_order) = (Default::default(), Default::default());
        (file.sends, file.guid) = (Vec::new(), [0; 16]);
        // It is rendered at full quality whatever it is set to.
        file.quality = Default::default();
        let mut hash = DefaultHasher::new();
        crate::flm::channel_bytes(&c)
            .unwrap_or_default()
            .hash(&mut hash);
        self.tempo_bpm.to_bits().hash(&mut hash);
        let tempo = self.master().lanes.iter().filter(|l| {
            l.kind == LaneKind::Automation && l.target == Some(super::tempo::TEMPO_TARGET)
        });
        for clip in tempo.flat_map(|l| &l.clips) {
            (clip.start_tick, clip.muted).hash(&mut hash);
            (
                clip.visible_len_beats.to_bits(),
                clip.loop_len_beats.to_bits(),
            )
                .hash(&mut hash);
            format!("{:?}", clip.events).hash(&mut hash);
        }
        hash.finish()
    }

    /// Every frozen channel is taken to be what its audio was rendered from: a song just read.
    pub fn seal_frozen(&mut self) {
        for k in 0..self.channels.len() {
            if self.channels[k].rack.frozen.is_some() {
                let seal = self.seal(k);
                self.channels[k].rack.frozen.as_mut().expect("it is").seal = seal;
            }
        }
    }

    /// Takes the audio from every frozen channel that is not what it was when it was rendered. Returns their names
    /// and what they played.
    pub fn thaw_changed(&mut self) -> Vec<(String, Frozen)> {
        let gone: Vec<usize> = (self.channels.iter().enumerate())
            .filter_map(|(k, c)| Some((k, c.rack.frozen.as_ref()?.seal)))
            .filter(|&(k, seal)| self.seal(k) != seal)
            .map(|(k, _)| k)
            .collect();
        (gone.into_iter())
            .filter_map(|k| {
                let channel = &mut self.channels[k];
                Some((channel.name.clone(), channel.rack.frozen.take()?))
            })
            .collect()
    }

    /// The song to render channel `channel`'s audio from: the channel alone, its strip letting all through.
    pub fn to_freeze(&self, channel: usize) -> Self {
        let mut song = self.clone();
        let Some(id) = song.channels.get(channel).map(|c| c.id) else {
            return song;
        };
        for (k, c) in song.channels.iter_mut().enumerate() {
            for s in &mut c.file.mods {
                s.targets
                    .retain(|t| !((t.channel == id || t.channel == 0) && strip(t.target)));
            }
            (c.file.modulations)
                .retain(|m| !((m.channel == id || m.channel == 0) && strip(m.target)));
            if k != channel && k != 0 {
                continue;
            }
            c.params.0[..3].copy_from_slice(&[UNITY, 0.5, 0.0]);
            c.lanes
                .retain(|l| !of_strip(l) || l.target == Some(super::tempo::TEMPO_TARGET));
        }
        let c = &mut song.channels[channel];
        c.file.sends = vec![Default::default()];
        c.output_bus = -1;
        song
    }

    /// The song as the engine plays it, each frozen channel as its audio; `None` when it is as it stands.
    pub fn as_played(&self) -> Option<Self> {
        if self.channels.iter().all(|c| c.rack.frozen.is_none()) {
            return None;
        }
        // The song is no longer and no shorter than with the tracks themselves.
        let end = (self.channels.iter().flat_map(|c| &c.lanes))
            .flat_map(|l| &l.clips)
            .filter(|c| c.loop_ticks().is_some())
            .map(|c| f64::from(c.start_tick) + c.visible_ticks())
            .fold(0.0, f64::max);
        let mut song = self.clone();
        for c in &mut song.channels {
            let Some(frozen) = c.rack.frozen.take() else {
                continue;
            };
            let mut clip = Clip::clone(&frozen.clip);
            let beats = (end - f64::from(clip.start_tick)) / f64::from(PPQ);
            (clip.visible_len_beats, clip.loop_len_beats) = (beats, beats);
            clip.file.source_len_beats = beats;
            let mut lane = Lane::new(LaneKind::Audio);
            (lane.last_clip_id, clip.id) = (1, 1);
            lane.clips.push(clip);
            c.kind = ChannelKind::AudioClip;
            c.rack.modules.clear();
            c.drum_kit = None;
            c.params.0[4] = crate::params::CHANNEL_PARAMS[4].default;
            c.lanes.retain(of_strip);
            c.lanes.insert(0, lane);
            let own = c.id;
            // What moves its own knobs is in the audio.
            for s in &mut c.file.mods {
                s.targets.retain(|t| t.channel != own || strip(t.target));
            }
            c.file.modulations.clear();
            c.file.midi_sends.clear();
        }
        Some(song)
    }
}
