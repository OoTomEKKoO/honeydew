//! The MOD bar's sources as they play ([`crate::song::mods`]), beside the Modulators ([`super::modulation`]): each hears
//! the notes of its channel (the song's: of every channel) and adds its signal to its targets. Nothing here allocates
//! once built.

use super::SongAudioEngine;
use crate::song::mods::{
    self, BEND, DEPTH, FADE, FROM, ModKind, ModSource, PARAMS, PLAYS, RATE, RATES, RELEASE, SKEW,
    SMOOTH, STARTS, SUSTAIN, chosen,
};

/// Index of the first target's depth among a source's params ([`Source::set`]), as (depth + 1) / 2.
pub(crate) const DEPTHS: i32 = 32;
/// Index of the first step's.
pub(crate) const STEPS: i32 = 64;

/// Index of the first value of an MSEG's points, three each: past every step's.
pub(crate) const NODES: i32 = 1 << 13;
const _: () = assert!(STEPS as usize + mods::MAX_STEPS <= NODES as usize);

/// What a channel's last note was.
#[derive(Clone, Copy, Default)]
pub(super) struct Struck {
    pub count: u32,
    pub key: u8,
    pub velocity: f32,
}

/// The frames of a segment while an envelope is on its way.
const FINE: usize = 64;

/// The envelope's last stage.
const OUT: usize = 3;

/// What of a source goes on through an edit.
#[derive(Clone, Copy)]
struct State {
    /// Beats and seconds since the last note; NaN before the first.
    beats: f64,
    secs: f32,
    /// Cycles of an MSEG since the last note: the held part of it goes round.
    turns: f64,
    /// Cycles since it was built, of one that runs on by itself.
    free: f64,
    /// The envelope's stage (rise, hold, fall, release), how long it is in it and the level that began on.
    stage: usize,
    stage_secs: f32,
    from: f32,
    level: f32,
    /// The last note's velocity and height, 0 … 1.
    note: (f32, f32),
    /// The signal as it goes out, smoothed; NaN: takes the next as it is.
    out: f32,
}

pub(super) struct Source {
    pub channel: usize,
    /// Its channel's id.
    owner: i32,
    pub plan: ModSource,
    /// By target of the plan, its place among the engine's; `usize::MAX`: gone.
    pub targets: Vec<usize>,
    /// The channel FOLLOW hears.
    pub hears: usize,
    seen: u32,
    state: State,
    phase: f32,
}

pub(crate) use mods::time;

/// How much of the way to its goal a one-pole goes in `secs`, that takes `tau` for 63 % of it.
fn way(secs: f32, tau: f32) -> f32 {
    1.0 - (-secs / tau.max(1e-5)).exp()
}

impl Source {
    pub fn new(channel: usize, owner: i32, plan: ModSource, hears: usize) -> Self {
        Self {
            channel,
            owner,
            targets: Vec::with_capacity(plan.targets.len()),
            plan,
            hears,
            seen: 0,
            state: State {
                beats: f64::NAN,
                secs: f32::NAN,
                turns: 0.0,
                free: 0.0,
                stage: OUT,
                stage_secs: f32::INFINITY,
                from: 0.0,
                level: 0.0,
                note: (0.0, 0.5),
                out: f32::NAN,
            },
            phase: 0.0,
        }
    }

    /// It runs without the transport.
    pub fn free(&self) -> bool {
        self.plan.on
            && (matches!(
                self.plan.kind,
                ModKind::Envelope | ModKind::Follow | ModKind::Touch
            ) || self.plan.picks[STARTS] == 1
                || self.plan.freerun()
                || self.plan.kind == ModKind::Random && self.plan.picks[PLAYS] == 2)
    }

    /// It is on its way quicker than a block shows.
    fn moves(&self, struck: u32) -> bool {
        self.plan.on
            && self.plan.kind == ModKind::Envelope
            && !self.plan.targets.is_empty()
            && (self.seen != struck
                || self.state.stage_secs < self.plan.times()[self.state.stage] + 0.02)
    }

    /// One of its knobs, live.
    fn set(&mut self, index: i32, value: f32) {
        let Ok(at) = usize::try_from(index) else {
            return;
        };
        let (depths, steps) = (DEPTHS as usize, STEPS as usize);
        if at < PARAMS {
            self.plan.params[at] = value;
        } else if let Some(k) = at.checked_sub(NODES as usize) {
            if let Some(node) = self.plan.nodes.get_mut(k / 3) {
                node[k % 3] = value;
            }
        } else if let Some(v) = at
            .checked_sub(steps)
            .and_then(|k| self.plan.steps.get_mut(k))
        {
            *v = value;
        } else if let Some(t) = (at.checked_sub(depths)).and_then(|k| self.plan.targets.get_mut(k))
        {
            t.depth = 2.0 * value - 1.0;
        }
    }

    /// The next `secs` seconds (`beats` beats) at `song`'s beat while it rolls; `struck` and `down`: the notes it hears;
    /// `peak`: how loud what it follows was. The offset for a depth of 1, or `None` while it moves nothing.
    fn step(
        &mut self,
        song: Option<f64>,
        (secs, beats): (f32, f64),
        (struck, down): (Struck, bool),
        peak: f32,
    ) -> Option<f32> {
        let s = &mut self.state;
        if std::mem::replace(&mut self.seen, struck.count) != struck.count {
            (s.beats, s.secs, s.turns) = (0.0, 0.0, 0.0);
            // Legato: a key played while another is held lets the envelope run on.
            let runs = self.plan.picks[STARTS] == 1 && s.stage != OUT && !s.out.is_nan();
            if self.plan.kind != ModKind::Envelope || !runs {
                (s.stage, s.stage_secs, s.from) = (0, 0.0, s.level);
            }
            s.note = (struck.velocity, f32::from(struck.key) / 127.0);
        } else {
            s.beats += beats;
            s.secs += secs;
            s.turns += beats / self.plan.cycle();
        }
        let plan = &self.plan;
        if beats > 0.0 {
            let bpm = 60.0 * beats / f64::from(secs);
            s.free += f64::from(secs) / plan.cycle_secs(bpm);
        }
        if plan.kind == ModKind::Fm {
            // The tone is its module's; nothing goes to a knob.
            return None;
        }
        let p = &plan.params;
        let on_note = plan.picks[STARTS] == 1;
        let clock = match plan.kind {
            ModKind::Envelope | ModKind::Follow | ModKind::Touch => Some(0.0),
            // A throw for every note.
            ModKind::Random if plan.picks[PLAYS] == 2 => {
                Some((f64::from(struck.count) + 0.5) * chosen(&RATES, p[RATE]).1)
            }
            _ if plan.freerun() => Some(0.0),
            _ if on_note => Some(s.beats).filter(|b| b.is_finite()),
            _ => song,
        };
        let Some(clock) = clock.filter(|_| plan.on) else {
            s.out = f32::NAN;
            return None;
        };
        let mut turns = clock / plan.cycle();
        if plan.kind == ModKind::Curve && on_note && plan.picks[PLAYS] > 0 {
            let [a, b] = plan.hold.map(f64::from);
            if plan.picks[PLAYS] == 1 && down && s.turns >= b && b - a > 1e-3 {
                s.turns = a + (s.turns - b) % (b - a);
            }
            // It ends where the curve does.
            turns = s.turns.min(1.0 - 1e-6);
        }
        if plan.freerun() {
            turns = s.free;
        }
        self.phase = turns as f32;
        let now = match plan.kind {
            ModKind::Random => plan.throw(8.0 * turns),
            ModKind::Envelope => {
                let times = plan.times();
                // A hit that is let go at once rises all the way too.
                if !down && (1..OUT).contains(&s.stage) {
                    (s.stage, s.stage_secs, s.from) = (OUT, 0.0, s.level);
                }
                s.stage_secs += secs;
                if s.stage == 0 && s.stage_secs >= times[0] {
                    let next = if down { 1 } else { OUT };
                    // Its top is always heard, however short the way up is beside a block.
                    (s.stage, s.stage_secs, s.from) = (next, 0.0, 1.0);
                } else if s.stage == 1 && s.stage_secs >= times[1] {
                    (s.stage, s.stage_secs) = (2, s.stage_secs - times[1]);
                }
                let k = s.stage;
                let part = (s.stage_secs / times[k].max(1e-6)).min(1.0);
                let (goal, bend) = [(1.0, 0), (1.0, 1), (p[SUSTAIN], 1), (0.0, 2)][k];
                s.level = s.from + (goal - s.from) * plan.stage(bend, part);
                // Where that is in its window ([`crate::ui::widgets::envelope`]); held, it goes on through the room it has.
                self.phase = match k {
                    0 | 1 => k as f32 + part.min(0.999),
                    2 if part < 1.0 => 2.0 + part,
                    2 => 3.8 - 0.8 * (-(s.stage_secs - times[2]) / 0.6).exp(),
                    _ if part < 1.0 => 4.0 + part,
                    _ => f32::NAN,
                };
                s.level
            }
            ModKind::Follow => {
                let heard = (peak * 10.0_f32.powf((36.0 * p[RATE] - 12.0) / 20.0)).min(1.0);
                // What it hears is shown beside what it makes of it.
                self.phase = heard;
                let heard = if heard < mods::opens_at(p[BEND]) {
                    0.0
                } else {
                    heard
                };
                let tau = match heard > s.level {
                    true => time(p[SKEW], 0.001, 0.3),
                    false => time(p[RELEASE], 0.02, 2.0),
                };
                s.level += (heard - s.level) * way(secs, tau);
                s.level
            }
            ModKind::Touch => {
                self.phase = f32::NAN;
                match plan.picks[FROM] {
                    0 => p[RATE],
                    1 => s.note.0,
                    _ => s.note.1,
                }
            }
            _ => plan.at(self.phase),
        };
        let tau = mods::tau(p[SMOOTH]);
        s.out = match s.out.is_nan() {
            true => now,
            false => s.out + (now - s.out) * way(secs, tau),
        };
        let fade = 4.0 * p[FADE] * p[FADE];
        let come = match fade > 0.0 && s.secs.is_finite() {
            true => (s.secs / fade).min(1.0),
            false => 1.0,
        };
        Some(plan.swing(s.out) * come * p[DEPTH])
    }

    /// Its signal and where in its cycle it is, NaN while it moves nothing.
    pub fn shown(&self) -> (f32, f32) {
        match self.state.out.is_nan() {
            true => (f32::NAN, f32::NAN),
            false => (self.state.out, self.phase),
        }
    }
}

impl SongAudioEngine {
    /// A note, a pad or a clip's hit on `channel`, for the sources that go by notes.
    pub(super) fn struck(&mut self, channel: usize, key: u8, velocity: f32) {
        if let Some(s) = self.modulation.struck.get_mut(channel) {
            *s = Struck {
                count: s.count.wrapping_add(1),
                key,
                velocity,
            };
        }
        // The song's sources hear every track.
        if channel != 0 {
            self.struck(0, key, velocity);
        }
    }

    /// A knob of a source ([`mods::instance`]).
    pub(super) fn set_mod(&mut self, channel: usize, instance_id: i32, index: i32, value: f32) {
        let id = instance_id - mods::INSTANCE;
        for s in self.modulation.plans.iter_mut() {
            if (s.channel, s.plan.id) == (channel, id) {
                s.set(index, value);
            }
        }
    }

    /// The most frames the next segment may have: an envelope on its way is followed closely, or it would go up and down in
    /// steps of 20 ms (owner, 30.12.).
    pub(super) fn mods_step(&self) -> usize {
        let m = &self.modulation;
        let moves = m.plans.iter().any(|s| {
            let struck = m.struck.get(s.channel).map_or(0, |s| s.count);
            s.moves(struck)
        });
        if moves { FINE } else { super::BLOCK_FRAMES }
    }

    /// The sources' next `frames` frames, added to their targets' sums.
    pub(super) fn run_mods(&mut self, on: bool, frames: usize) {
        let secs = frames as f32 / self.sample_rate;
        let beats = f64::from(secs) * f64::from(self.tempo_bpm) / 60.0;
        let song = on.then(|| self.beat());
        for at in 0..self.modulation.plans.len() {
            let source = &self.modulation.plans[at];
            let struck = (self.modulation.struck.get(source.channel))
                .copied()
                .unwrap_or_default();
            let down = match source.channel {
                0 => self.sounding.iter().any(|&k| k != 0),
                c => self.sounding.get(c).is_some_and(|&k| k != 0),
            };
            let peak = (self.channel_meters.get(source.hears))
                .map_or(0.0, |m| m.peak_left.max(m.peak_right));
            let m = &mut self.modulation;
            // An engine that is left (no frames) lets go of everything.
            let offset = match frames {
                0 => None,
                _ => m.plans[at].step(song, (secs, beats), (struck, down), peak),
            };
            if let Some(offset) = offset {
                let source = &m.plans[at];
                for (&t, to) in source.targets.iter().zip(&source.plan.targets) {
                    if let Some(t) = m.targets.get_mut(t) {
                        t.sum += offset * to.depth;
                        t.shown_sum += offset * to.depth;
                        t.live = true;
                    }
                }
            }
            let source = &m.plans[at];
            let (signal, phase) = match source.plan.kind {
                // FM's envelope runs in the voices of what it bends.
                ModKind::Fm if down => {
                    let id = mods::instance(source.plan.id);
                    let tone = (self.instruments.get(source.channel))
                        .and_then(|all| all.iter().find(|(i, _)| *i == id));
                    let place = tone.and_then(|(_, t)| t.analysis().first());
                    (0.0, place.copied().unwrap_or(f32::NAN))
                }
                _ => source.shown(),
            };
            let first = m.shown.len() - 2 * m.plans.len() + 2 * at;
            m.shown[first].value = signal;
            m.shown[first + 1].value = phase;
        }
    }

    /// The sources that `old` played too go on where they are.
    pub(super) fn adopt_mods(&mut self, old: &Self) {
        for s in &mut self.modulation.plans {
            let same = (old.modulation.plans.iter())
                .find(|o| (o.owner, o.plan.id, o.plan.kind) == (s.owner, s.plan.id, s.plan.kind));
            if let Some(o) = same {
                s.state = o.state;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use honeydew_audio::device::AudioRenderer;

    use super::*;
    use crate::song::mods::{ModTarget, SWINGS, knob_at};
    use crate::song::{AutomationTarget, ChannelKind, Song, SynthKind};

    const PAN: AutomationTarget = AutomationTarget {
        instance_id: 0,
        param: 1,
    };

    /// A song with one synth whose Pan `source` moves all the way.
    fn song(mut source: ModSource) -> Song {
        let mut song = Song::default();
        song.add_channel(ChannelKind::Synth(SynthKind::MiniSynth));
        source.targets.push(ModTarget {
            channel: song.channels[1].id,
            target: PAN,
            depth: 0.5,
        });
        song.channels[1].file.mods.push(source);
        song
    }

    /// Pan after each of `n` blocks of 256 frames.
    fn pans(engine: &mut SongAudioEngine, n: usize) -> Vec<f32> {
        let mut out = vec![0.0; 512];
        (0..n)
            .map(|_| {
                engine.render(&mut out, 2);
                engine.audio.channel_parameter(1, 1).unwrap()
            })
            .collect()
    }

    fn span(v: &[f32]) -> (f32, f32) {
        v.iter()
            .fold((1.0, 0.0), |(a, b), &v| (f32::min(a, v), f32::max(b, v)))
    }

    #[test]
    fn an_lfo_swings_its_target_while_the_song_plays_and_lets_it_go() {
        let mut engine =
            SongAudioEngine::new(&song(ModSource::new(ModKind::Lfo, &[])), 48_000.0).unwrap();
        assert_eq!(span(&pans(&mut engine, 100)), (0.5, 0.5));
        engine.play();
        let (low, high) = span(&pans(&mut engine, 200));
        assert!(low < 0.03 && high > 0.97, "{low} {high}");
        // Half the depth, set as a knob sets it.
        engine.set_param(1, mods::instance(1), DEPTH as i32, 0.5);
        let (low, high) = span(&pans(&mut engine, 200)[20..]);
        assert!((0.24..0.28).contains(&low) && (0.72..0.76).contains(&high));
        engine.stop();
        assert_eq!(span(&pans(&mut engine, 5)[1..]), (0.5, 0.5));
    }

    #[test]
    fn an_envelope_runs_on_a_key_without_the_song() {
        let mut engine =
            SongAudioEngine::new(&song(ModSource::new(ModKind::Envelope, &[])), 48_000.0).unwrap();
        pans(&mut engine, 4);
        engine.note_on(1, 60, 1.0);
        let (_, high) = span(&pans(&mut engine, 8));
        assert!(high > 0.9, "{high}");
        engine.note_off(1, 60);
        let last = *pans(&mut engine, 400).last().unwrap();
        assert!((last - 0.5).abs() < 0.01, "{last}");
    }

    #[test]
    fn touch_hears_how_hard_a_key_was_and_an_edit_keeps_it() {
        let mut touch = ModSource::new(ModKind::Touch, &[]);
        touch.picks[FROM] = 1;
        let song = song(touch);
        let mut engine = SongAudioEngine::new(&song, 48_000.0).unwrap();
        engine.note_on(1, 60, 0.6);
        let last = *pans(&mut engine, 40).last().unwrap();
        assert!((last - 0.8).abs() < 0.01, "{last}");
        let mut next = SongAudioEngine::new(&song, 48_000.0)
            .unwrap()
            .adopting_edit(false, Vec::new());
        next.take_over(&mut engine);
        let last = *pans(&mut next, 2).last().unwrap();
        assert!((last - 0.8).abs() < 0.01, "{last}");
    }

    /// QUALITY and `Eco sound` reach what bends at a higher rate, and only that; a full song is the same to the bit.
    #[test]
    fn a_lower_quality_changes_fm_and_filter_one_and_nothing_else() {
        use honeydew_audio::instrument::Quality;
        let play = |fine: bool, quality: Quality, eco: bool| {
            let mut song = Song::default();
            song.add_channel(ChannelKind::Rack);
            let rack = &mut song.channels[1].rack;
            rack.add(honeydew_audio::wavetable_osc::WAVETABLE_OSC);
            if fine {
                let filter = rack.add(honeydew_audio::filter::FILTER);
                rack.get_mut(filter).unwrap().params[honeydew_audio::filter::DRIVE] = 0.8;
            }
            song.channels[1].file.quality = quality;
            let mut engine = SongAudioEngine::new(&song, 48_000.0).unwrap();
            engine.set_eco(eco);
            engine.note_on(1, 72, 0.8);
            let mut out = vec![0.0; 2 * 9600];
            engine.render(&mut out, 2);
            out
        };
        let full = play(true, Quality::Full, false);
        assert_eq!(full, play(true, Quality::Full, false));
        let eco = play(true, Quality::Eco, false);
        let low = play(true, Quality::Low, false);
        assert!(full != eco && eco != low && full != low);
        // The switch is ECO for whoever is full, and takes LOW from nobody.
        assert_eq!(low, play(true, Quality::Low, true));
        let plain = play(false, Quality::Full, false);
        assert!(plain.iter().any(|v| *v != 0.0));
        assert_eq!(plain, play(false, Quality::Low, true));
    }

    #[test]
    fn steps_and_motion_go_round() {
        let mut steps = ModSource::new(ModKind::Steps, &[]);
        steps.params[RATE] = knob_at(7, RATES.len());
        steps.picks[SWINGS] = 1;
        steps.steps = vec![1.0, 0.0];
        let mut engine = SongAudioEngine::new(&song(steps), 48_000.0).unwrap();
        engine.play();
        // A beat is 24 000 frames, 93.75 blocks.
        let v = pans(&mut engine, 188);
        assert!(v[50] > 0.99 && (v[150] - 0.5).abs() < 0.01);
        let mut motion = ModSource::new(ModKind::Motion, &[]);
        (motion.beats, motion.steps) = (2.0, vec![0.5, 1.0]);
        let mut engine = SongAudioEngine::new(&song(motion), 48_000.0).unwrap();
        engine.play();
        let v = pans(&mut engine, 280);
        assert!(v[180] > 0.95 && v[195] < 0.6, "{} {}", v[180], v[195]);
    }
}
