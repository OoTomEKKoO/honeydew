//! The Modulators' targets (Honeydew's own, `honeydew_audio::modulator`): each Modulator moves one param of the song,
//! its target ([`crate::song::Modulation`]), to its base plus Amount × its signal, held to 0…1. The base is the value the
//! automation or a control last set (`applied`), so they move the base and never the modulated value. The offsets of
//! several Modulators on one target add up.
//!
//! **Ruling (one block late).** A segment's offsets are set at the start of the next one, before any rack runs: the
//! racks may run in parallel, and none reads another's state while they do.
//!
//! The targets are modulated only while the transport rolls; stopped (and as an edit's engine takes over, which may
//! have removed the Modulator), each is set back to its base exactly. Nothing here allocates once built.
//!
//! The engine reports each target's value as the last segment set it, NaN while stopped ([`Modulations::shown`]), so
//! that its controls show it.
//!
//! **Controller links** (0.4.9). A plugin effect may be a source too: a
//! controller (Lemon Peak Controller, Lemon Formula Controller) whose output 0 ([`AudioEffect::control`]) its target
//! takes as its value, in place of its base, smoothed over [`SMOOTH_SECS`]; Modulators' offsets add to it. Saved as a
//! Modulator's target is (`HDMd`).

use honeydew_audio::AudioEffect;
use honeydew_audio::device::{Modulated, ModuleKey};
use honeydew_audio::modulator::MODULATOR;
use honeydew_audio::mseg::{MSEG, RANDOM};
use honeydew_audio::snake::SNAKE;

use super::{SongAudioEngine, position, strip_param};
use crate::song::plugin::PLUGIN_EFFECT;
use crate::song::{AutomationTarget, Song};

/// A controller link's smoothing time: a one-pole that covers 63 % of a step in it.
const SMOOTH_SECS: f32 = 0.01;

/// A Modulator of the song wired to its target: its channel index and instance id, and its target's channel index and
/// target ([`wired`]).
pub(super) struct Wire {
    pub source: (usize, i32),
    /// An MSEG's page that drives it (0 for any other Modulator).
    pub slot: u8,
    pub channel: usize,
    pub target: AutomationTarget,
}

/// Each Modulator (or plugin effect: a controller) on its channel's rack whose target names a channel of the song.
/// Whether the param exists is the engine's `initial` business ([`Modulations::new`]).
pub(super) fn wired(song: &Song) -> Vec<Wire> {
    let mut wires = Vec::new();
    for (c, ch) in song.channels.iter().enumerate() {
        for m in &ch.file.modulations {
            let modulator = ch.rack.get(m.modulator);
            let channel = song.channels.iter().position(|t| t.id == m.channel);
            if let (Some(_), Some(channel)) = (
                modulator.filter(|x| {
                    matches!(x.type_id, MODULATOR | MSEG | RANDOM | PLUGIN_EFFECT | SNAKE)
                }),
                channel,
            ) {
                wires.push(Wire {
                    source: (c, m.modulator),
                    slot: m.slot,
                    channel,
                    target: m.target,
                });
            }
        }
    }
    wires
}

#[derive(Clone, Copy)]
pub(super) struct Target {
    /// The param, as `initial` keys it: channel, instance id, index.
    param: (usize, i32, i32),
    /// Its place in `initial` (and `applied`).
    at: usize,
    /// Its Modulators' offsets, summed.
    pub(super) sum: f32,
    /// The same as its dot shows them (an idle MSEG's dot waits at its start).
    pub(super) shown_sum: f32,
    /// A controller's smoothed output, its value in place of the base.
    driven: Option<f32>,
    /// The value last set here; NaN once the base was set since.
    sent: f32,
    /// A Modulator that runs now moves it (while the transport is stopped, only an MSEG on notes or transients does).
    pub(super) live: bool,
}

/// The engine's modulated params and their Modulators.
#[derive(Default)]
pub(super) struct Modulations {
    /// Each Modulator: its channel, its instance id, its target's index in `targets`, for a controller its
    /// smoothed output (NaN until it has one) and, for an MSEG, its page.
    sources: Vec<(usize, i32, usize, f32, u8)>,
    pub(super) targets: Vec<Target>,
    /// By target, its value as the last segment set it; NaN while not modulated (the engine's
    /// `AudioRenderer::modulated`).
    pub(super) shown: Vec<Modulated>,
    /// The last segment modulated the targets: they may be off their bases.
    on: bool,
    /// By source, the notes struck at its channel as the last segment saw them: an MSEG is told whether a new one went down.
    keys: Vec<u32>,
    /// The MOD bar's sources ([`super::mod_sources`]).
    pub(super) plans: Vec<super::mod_sources::Source>,
    /// By channel, its last note; empty without such a source.
    pub(super) struck: Vec<super::mod_sources::Struck>,
}

impl Modulations {
    /// `wires`' Modulators that run and targets that `initial` holds.
    pub(super) fn new(
        wires: &[Wire],
        initial: &[(usize, i32, i32, f32)],
        runs: impl Fn(usize, i32) -> bool,
    ) -> Self {
        let mut this = Self::default();
        for wire in wires.iter().filter(|w| runs(w.source.0, w.source.1)) {
            let (instance_id, param) = (wire.target.instance_id, wire.target.param);
            let param = (wire.channel, instance_id, strip_param(instance_id, param));
            let Some(t) = this.target(initial, param) else {
                continue;
            };
            this.sources
                .push((wire.source.0, wire.source.1, t, f32::NAN, wire.slot));
            this.keys.push(0);
        }
        this
    }

    /// The place in `targets` of `param`, one more if it is new; `None` when the song has none such.
    fn target(
        &mut self,
        initial: &[(usize, i32, i32, f32)],
        param: (usize, i32, i32),
    ) -> Option<usize> {
        let at = position(initial, param)?;
        if let Some(t) = self.targets.iter().position(|t| t.at == at) {
            return Some(t);
        }
        self.targets.push(Target {
            param,
            at,
            sum: 0.0,
            shown_sum: 0.0,
            driven: None,
            sent: f32::NAN,
            live: false,
        });
        self.shown.push(Modulated {
            key: ModuleKey {
                channel: param.0,
                instance_id: param.1,
            },
            index: param.2,
            value: f32::NAN,
        });
        Some(self.targets.len() - 1)
    }

    /// With the MOD bar's sources of `song`; what they put out is reported after the targets, two values each: the signal
    /// (index 0) and where in its cycle it is (index 1).
    pub(super) fn with_mods(mut self, song: &Song, initial: &[(usize, i32, i32, f32)]) -> Self {
        let place = |id: i32| song.channels.iter().position(|c| c.id == id);
        for (c, ch) in song.channels.iter().enumerate() {
            for plan in &ch.file.mods {
                let hears = plan.hears.and_then(place).unwrap_or(c);
                let mut source = super::mod_sources::Source::new(c, ch.id, plan.clone(), hears);
                for t in &plan.targets {
                    let (id, param) = (t.target.instance_id, t.target.param);
                    let to = place(t.channel)
                        .and_then(|c| self.target(initial, (c, id, strip_param(id, param))));
                    source.targets.push(to.unwrap_or(usize::MAX));
                }
                self.plans.push(source);
            }
        }
        if !self.plans.is_empty() {
            self.struck = vec![Default::default(); song.channels.len()];
        }
        for s in &self.plans {
            for index in [0, 1] {
                self.shown.push(Modulated {
                    key: ModuleKey {
                        channel: s.channel,
                        instance_id: crate::song::mods::instance(s.plan.id),
                    },
                    index,
                    value: f32::NAN,
                });
            }
        }
        self
    }

    /// The base at `initial` index `at` was just set: its target, if it is one, takes its offset again from it.
    pub(super) fn based(&mut self, at: usize) {
        for t in self.targets.iter_mut().filter(|t| t.at == at) {
            t.sent = f32::NAN;
        }
    }

    /// `initial` index `at` is a target.
    pub(super) fn holds(&self, at: usize) -> bool {
        self.targets.iter().any(|t| t.at == at)
    }
}

impl SongAudioEngine {
    /// The start of a segment of `frames`, before any rack runs: with `on`, each target at its base (or its
    /// controller's output, smoothed) plus its Modulators' offsets as their last segment left them; else, once, at its
    /// base. Sets only what changed.
    pub(super) fn modulate(&mut self, on: bool, frames: usize) {
        // An MSEG on notes or transients runs without the transport, and so do its targets.
        let free = (self.modulation.sources.iter())
            .any(|&(c, id, ..)| self.audio.effect(c, id).is_some_and(AudioEffect::mseg_free))
            || frames > 0 && self.modulation.plans.iter().any(|s| s.free());
        if !on && !free && !self.modulation.on {
            return;
        }
        self.modulation.on = on || free;
        for t in &mut self.modulation.targets {
            t.sum = 0.0;
            t.shown_sum = 0.0;
            t.driven = None;
            t.live = false;
        }
        let step = 1.0 - (-(frames as f32) / (SMOOTH_SECS * self.sample_rate)).exp();
        for at in 0..self.modulation.sources.len() {
            let (channel, id, t, _, slot) = self.modulation.sources[at];
            // An MSEG hears the keys of its channel: whether any is down, and whether one was struck since the last
            // segment.
            let keys = self.sounding.get(channel).copied().unwrap_or(0);
            let hits = self.note_hits.get(channel).copied().unwrap_or(0);
            let prev = std::mem::replace(&mut self.modulation.keys[at], hits);
            if let Some(effect) = self.audio.effect_mut(channel, id) {
                effect.mseg_notes(keys != 0, hits != prev);
            }
            // A Snake is a note effect, with no audio of its own: its Custom page's offset for the step that runs is
            // in the slab the engine fills from its trace, where the transport stands.
            let snake = (self.meter_keys.iter())
                .position(|k| (k.channel, k.instance_id) == (channel, id))
                .map(|at| &self.note_slabs[at])
                .filter(|slab| slab.len() == honeydew_audio::analysis::SNAKE_LEN);
            if let Some(slab) = snake {
                match on {
                    true => {
                        let (to, glide) =
                            honeydew_audio::analysis::snake_modulation(slab, usize::from(slot));
                        // The Glide: a one-pole that is there (to a twentieth) after its seconds.
                        let held = &mut self.modulation.sources[at].3;
                        let way = 1.0
                            - (-3.0 * frames as f32 / (glide * self.sample_rate).max(1e-3)).exp();
                        *held = match held.is_nan() {
                            true => to,
                            false => *held + (to - *held) * way,
                        };
                        let offset = *held;
                        self.modulation.targets[t].sum += offset;
                        self.modulation.targets[t].shown_sum += offset;
                        self.modulation.targets[t].live = true;
                    }
                    false => self.modulation.sources[at].3 = f32::NAN,
                }
                continue;
            }
            let effect = self.audio.effect(channel, id);
            // A source runs with the transport; an MSEG on notes or transients, also without.
            let active = on || effect.is_some_and(AudioEffect::mseg_free);
            let held = &mut self.modulation.sources[at].3;
            match effect.and_then(AudioEffect::control).filter(|_| active) {
                Some(v) => {
                    *held = if held.is_nan() {
                        v
                    } else {
                        *held + (v - *held) * step
                    };
                    self.modulation.targets[t].driven = Some(*held);
                    self.modulation.targets[t].live = true;
                }
                None if active => {
                    let slot = usize::from(slot);
                    self.modulation.targets[t].sum += effect.map_or(0.0, |e| e.modulation_of(slot));
                    self.modulation.targets[t].shown_sum +=
                        effect.map_or(0.0, |e| e.modulation_shown_of(slot));
                    self.modulation.targets[t].live = true;
                }
                // Stopped: the next start takes the output as it is.
                None => *held = f32::NAN,
            }
        }
        self.run_mods(on, frames);
        for k in 0..self.modulation.targets.len() {
            let t = self.modulation.targets[k];
            let value = (t.driven.unwrap_or(self.applied[t.at]) + t.sum).clamp(0.0, 1.0);
            let dot = (t.driven.unwrap_or(self.applied[t.at]) + t.shown_sum).clamp(0.0, 1.0);
            self.modulation.shown[k].value = if t.live { dot } else { f32::NAN };
            if value.is_finite() && value != t.sent {
                self.modulation.targets[k].sent = value;
                let (channel, instance_id, index) = t.param;
                self.send_param(channel, instance_id, index, value);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use honeydew_audio::device::AudioRenderer;
    use honeydew_audio::modulator as m;

    use super::*;
    use crate::song::{ChannelKind, Modulation, SynthKind};

    const RATE: f32 = 48_000.0;
    /// B's Pan: its base is the centre.
    const PAN: AutomationTarget = AutomationTarget {
        instance_id: 0,
        param: 1,
    };
    /// The Cutoff of B's Filter (instance 3).
    const CUTOFF: AutomationTarget = AutomationTarget {
        instance_id: 3,
        param: 1,
    };

    /// Master, B (channel 1: a MiniSynth, a Filter and a Modulator set by `params` driving `target` on B) and A (channel
    /// 2, a MiniSynth); with `keyed`, A's output keys the Modulator.
    fn song(params: &[(usize, f32)], keyed: bool, target: AutomationTarget) -> Song {
        let mut song = Song::default();
        song.add_channel(ChannelKind::Synth(SynthKind::MiniSynth));
        song.add_channel(ChannelKind::Synth(SynthKind::MiniSynth));
        let (a, b) = (song.channels[2].id, song.channels[1].id);
        let ch = &mut song.channels[1];
        assert_eq!(ch.rack.add(9), CUTOFF.instance_id);
        let id = ch.rack.add(MODULATOR);
        let module = ch.rack.get_mut(id).unwrap();
        for &(p, v) in params {
            module.params[p] = v;
        }
        module.sidechain = keyed.then_some(a);
        ch.file.modulations.push(Modulation {
            modulator: id,
            slot: 0,
            channel: b,
            target,
        });
        song
    }

    /// B's `target` as the engine holds it.
    fn value(engine: &SongAudioEngine, target: AutomationTarget) -> f32 {
        let (id, p) = (target.instance_id, target.param as usize);
        match id {
            0 => engine.audio.channel_parameter(1, p),
            _ => engine.audio.effect(1, id).and_then(|e| e.parameter(p)),
        }
        .unwrap()
    }

    /// `frames` rendered in blocks of 256, B's `target` after each.
    fn values(engine: &mut SongAudioEngine, frames: usize, target: AutomationTarget) -> Vec<f32> {
        let mut output = vec![0.0; 256 * 2];
        (0..frames / 256)
            .map(|_| {
                engine.render(&mut output, 2);
                value(engine, target)
            })
            .collect()
    }

    #[test]
    fn an_envelope_keyed_by_a_burst_lifts_its_target_and_lets_it_back_to_its_base() {
        // An Envelope at +40 %, +12 dB, 1 ms attack and 10 ms release.
        let params = [
            (m::AMOUNT, 0.7),
            (m::GAIN, 0.75),
            (m::ATTACK, 0.0),
            (m::RELEASE, 0.0),
        ];
        let mut engine = SongAudioEngine::new(&song(&params, true, PAN), RATE).unwrap();
        let base = value(&engine, PAN);
        engine.play();
        let silent = values(&mut engine, 4096, PAN);
        assert!(silent.iter().all(|&p| p == base), "A is silent: {silent:?}");
        engine.note_on(2, 57, 1.0);
        let burst = values(&mut engine, 8192, PAN);
        assert!(burst.iter().any(|&p| p > base + 0.3), "{burst:?}");
        assert!(burst.iter().all(|&p| p <= base + 0.4 + 1e-6));
        engine.note_off(2, 57);
        // The MiniSynth's release, then the Envelope's.
        let after = values(&mut engine, 4 * 48_000, PAN);
        assert_eq!(after.last(), Some(&base));
    }

    /// A Snake with its Custom page on a target moves it step by step: each step's `(2v − 1) · Amount`, for as long as a
    /// held key keeps the sequence running, and the target is back at its base after.
    /// `song(..)` with an MSEG in place of the Modulator, its params set by `set`, its one target B's Pan.
    fn mseg_song(set: impl FnOnce(&mut [f32])) -> Song {
        use honeydew_audio::mseg::MSEG;
        let mut song = song(&[], false, PAN);
        let b = song.channels[1].id;
        let ch = &mut song.channels[1];
        ch.rack.modules.retain(|m| m.type_id != MODULATOR);
        ch.file.modulations.clear();
        let id = ch.rack.add(MSEG);
        // The first page's params, with the page's own indices.
        set(&mut ch.rack.get_mut(id).unwrap().params[honeydew_audio::mseg::page_base(0)..]);
        ch.file.modulations.push(Modulation {
            modulator: id,
            slot: 0,
            channel: b,
            target: PAN,
        });
        song
    }

    /// A Random modulator on a sample-and-hold, a quarter note a cycle (half a second at 120 BPM): B's Pan jumps to a new
    /// value each cycle and holds it, and stays inside the pan's range.
    #[test]
    fn a_random_modulator_holds_a_new_value_each_cycle_on_its_target() {
        use honeydew_audio::mseg as g;
        let mut song = mseg_song(|_| {});
        let ch = &mut song.channels[1];
        let id = ch.file.modulations[0].modulator;
        ch.rack.get_mut(id).unwrap().type_id = g::RANDOM;
        ch.rack.get_mut(id).unwrap().params = g::random_defaults();
        let at = g::page_base(0);
        ch.rack.get_mut(id).unwrap().params[at + g::R_SHAPE] = 1.0 / 6.0; // Sample & Hold
        let mut engine = SongAudioEngine::new(&song, RATE).unwrap();
        engine.play();
        let run = values(&mut engine, 2 * 48_000, PAN);
        let mut plateaus = run.clone();
        plateaus.dedup_by(|a, b| (*a - *b).abs() < 1e-3);
        assert!(
            plateaus.len() >= 3,
            "{} plateaus in {run:?}",
            plateaus.len()
        );
        assert!(run.iter().all(|v| (0.0..=1.0).contains(v)), "{run:?}");
        // The dot on the target's ring reports the live value, as an MSEG's does.
        assert!(!engine.modulation.shown[0].value.is_nan(), "the dot runs");
    }

    #[test]
    fn an_mseg_moves_its_target_along_its_curve_with_the_song_beat_and_reports_it_for_its_knob() {
        use honeydew_audio::mseg as g;
        // A ramp up over one bar (2 s at 120 BPM), Loop, Sync, Unipolar +50 %: B's Pan from the centre up to its end.
        let song = mseg_song(|p| {
            g::set_curve(p, &g::Curve::lines(&[(0.0, 0.0), (1.0, 1.0)]));
            p[g::AMOUNT] = 0.75;
        });
        let mut engine = SongAudioEngine::new(&song, RATE).unwrap();
        let base = value(&engine, PAN);
        engine.play();
        let run = values(&mut engine, 2 * 48_000, PAN);
        assert!(
            (run[2] - base).abs() < 0.05,
            "starts at the base: {:?}",
            &run[..4]
        );
        let mid = run[run.len() / 2];
        assert!(
            (mid - (base + 0.25)).abs() < 0.06,
            "half a bar, half the way: {mid}"
        );
        assert!(
            run.windows(2).take(300).all(|w| w[1] >= w[0] - 1e-3),
            "{run:?}"
        );
        // Its knob is told where the curve has it, and stopped it is back at the base.
        assert_eq!(engine.modulation.shown.len(), 1);
        assert!(!engine.modulation.shown[0].value.is_nan());
        engine.stop();
        let mut out = vec![0.0; 256 * 2];
        engine.render(&mut out, 2);
        assert_eq!(value(&engine, PAN), base);
    }

    #[test]
    fn an_msegs_second_page_drives_its_own_target_and_a_page_that_is_off_does_nothing() {
        use honeydew_audio::mseg as g;
        let ramp = |on: f32| {
            let mut song = mseg_song(|_| {});
            let ch = &mut song.channels[1];
            ch.file.modulations[0].slot = 1;
            let id = ch.file.modulations[0].modulator;
            let params = &mut ch.rack.get_mut(id).unwrap().params;
            let base = g::page_base(1);
            g::set_curve(
                &mut params[base..],
                &g::Curve::lines(&[(0.0, 0.0), (1.0, 1.0)]),
            );
            params[base] = on;
            params[base + g::AMOUNT] = 0.75;
            song
        };
        // Page 2 on: Pan rises along its ramp, though page 1 (which has the default triangle) is wired to nothing.
        let mut engine = SongAudioEngine::new(&ramp(1.0), RATE).unwrap();
        let base = value(&engine, PAN);
        engine.play();
        let run = values(&mut engine, 2 * 48_000, PAN);
        assert!(run[run.len() / 2] - base > 0.15, "{:?}", &run[..8]);
        // Page 2 off (the default): the target stays at its base.
        let mut engine = SongAudioEngine::new(&ramp(0.0), RATE).unwrap();
        let base = value(&engine, PAN);
        engine.play();
        let run = values(&mut engine, 2 * 48_000, PAN);
        assert!(run.iter().all(|v| (v - base).abs() < 1e-4), "{run:?}");
    }

    #[test]
    fn a_free_mseg_loop_moves_its_target_at_its_hz_with_the_transport_stopped() {
        use honeydew_audio::mseg as g;
        // A ramp up over a cycle at 2 Hz (half a second), Loop, Free, +100 %: the target rises and wraps while stopped.
        let song = mseg_song(|p| {
            g::set_curve(p, &g::Curve::lines(&[(0.0, 0.0), (1.0, 1.0)]));
            p[g::TRIGGER] = 1.0; // Free
            p[g::HZ] = g::hz_param(2.0);
            p[g::AMOUNT] = 1.0;
        });
        let mut engine = SongAudioEngine::new(&song, RATE).unwrap();
        let run = values(&mut engine, 24_000, PAN); // half a second
        let (min, max) = run
            .iter()
            .fold((f32::MAX, f32::MIN), |(a, b), &v| (a.min(v), b.max(v)));
        assert!(max - min > 0.3, "it moves with no transport: {min} … {max}");
    }

    #[test]
    fn an_mseg_envelope_restarts_on_every_note_even_the_same_key_struck_again_while_held() {
        use honeydew_audio::mseg as g;
        // A ramp up over 1/4 (0.5 s at 120 BPM) from 0 to 1.
        let song = mseg_song(|p| {
            g::set_curve(p, &g::Curve::lines(&[(0.0, 0.0), (1.0, 1.0)]));
            p[g::MODE] = 1.0;
            p[g::TRIGGER] = 2.0 / 3.0;
            p[g::RATE] = g::rate(6);
            p[g::AMOUNT] = 1.0;
        });
        let mut engine = SongAudioEngine::new(&song, RATE).unwrap();
        let base = value(&engine, PAN);
        engine.note_on(1, 60, 1.0);
        let first = values(&mut engine, 19_200, PAN); // 0.4 s: well up the ramp
        let high = *first.last().unwrap() - base;
        assert!(high > 0.2, "{high}");
        // The same key struck again, still held: the ramp starts over.
        engine.note_on(1, 60, 1.0);
        let second = values(&mut engine, 2_400, PAN); // 50 ms into the new ramp
        let low = *second.last().unwrap() - base;
        assert!(low < 0.5 * high, "restarted: {low} against {high}");
    }

    #[test]
    fn an_idle_envelopes_dot_waits_at_the_start_while_its_target_keeps_the_end() {
        use honeydew_audio::mseg as g;
        // An Envelope on MIDI, a ramp up over 1/4 of 0 to 1: after a note it ends at 1 and holds; the dot waits at 0.
        let song = mseg_song(|p| {
            g::set_curve(p, &g::Curve::lines(&[(0.0, 0.0), (1.0, 1.0)]));
            p[g::MODE] = 1.0;
            p[g::TRIGGER] = 2.0 / 3.0;
            p[g::RATE] = g::rate(6);
            p[g::AMOUNT] = 1.0;
        });
        let mut engine = SongAudioEngine::new(&song, RATE).unwrap();
        let base = value(&engine, PAN);
        values(&mut engine, 4_800, PAN);
        assert!(
            (engine.modulation.shown[0].value - base).abs() < 1e-3,
            "waits at the start"
        );
        engine.note_on(1, 60, 1.0);
        let run = values(&mut engine, 48_000, PAN);
        assert!(
            run.last().unwrap() - base > 0.3,
            "the target holds the end: {:?}",
            run.last()
        );
        assert!(
            (engine.modulation.shown[0].value - base).abs() < 1e-3,
            "the dot is back at the start: {}",
            engine.modulation.shown[0].value
        );
    }

    #[test]
    fn an_mseg_envelope_on_midi_moves_its_target_on_a_key_without_the_transport() {
        use honeydew_audio::mseg as g;
        // An Envelope on MIDI: a ramp up over 1/4 (0.5 s at 120 BPM), +100 % unipolar, the transport stopped.
        let song = mseg_song(|p| {
            g::set_curve(p, &g::Curve::lines(&[(0.0, 0.0), (1.0, 1.0)]));
            p[g::MODE] = 1.0;
            p[g::TRIGGER] = 2.0 / 3.0; // MIDI
            p[g::RATE] = g::rate(6);
            p[g::AMOUNT] = 1.0;
            p[g::POLARITY] = 0.0;
        });
        let mut engine = SongAudioEngine::new(&song, RATE).unwrap();
        let base = value(&engine, PAN);
        let before = values(&mut engine, 4_800, PAN);
        assert!(
            before.iter().all(|v| (v - base).abs() < 1e-4),
            "rests: {before:?}"
        );
        // It runs without the transport: its target is reported (at its base, the curve being at 0).
        assert!((engine.modulation.shown[0].value - base).abs() < 1e-3);
        engine.note_on(1, 60, 1.0);
        let run = values(&mut engine, 12_000, PAN);
        assert!(
            run.last().unwrap() - base > 0.1 && run.windows(2).all(|w| w[1] >= w[0] - 1e-3),
            "rises with the key: {run:?}"
        );
        assert!(!engine.modulation.shown[0].value.is_nan());
    }

    #[test]
    fn a_snakes_custom_page_moves_its_target_step_by_step() {
        use crate::song::Event;
        use honeydew_audio::snake as sn;
        let mut song = Song::default();
        song.add_channel(ChannelKind::Synth(SynthKind::MiniSynth));
        let b = song.channels[1].id;
        let id = song.channels[1].rack.insert(0, sn::SNAKE);
        {
            // 4n steps on the Rows shape; Custom: step 0 high, step 1 low, the rest in the middle; Amount +50 %.
            let params = &mut song.channels[1].rack.get_mut(id).unwrap().params;
            params[sn::SPEED] = 6.0 / 7.0;
            params[sn::SHAPE] = 0.0;
            params[sn::CUSTOM] = 1.0;
            params[sn::CUSTOM + 1] = 0.0;
            params[sn::MOD_AMOUNT] = 0.75;
        }
        song.channels[1].file.modulations.push(Modulation {
            modulator: id,
            slot: 0,
            channel: b,
            target: PAN,
        });
        // A key held for the first two beats.
        let lane = song.channels[1].add_lane(crate::song::LaneKind::Notes);
        song.channels[1].lanes[lane]
            .add_clip(0, 4.0)
            .events
            .push(Event::Note {
                pos: 0,
                len_beats: 2.0,
                key: 60,
                velocity: 255,
                pan: 127,
                slide: false,
            });
        let mut engine = SongAudioEngine::new(&song, RATE).unwrap();
        let base = value(&engine, PAN);
        engine.play();
        // At 120 BPM a beat is 24000 frames: render 256-frame blocks and gather the values over the first two beats.
        let seen = values(&mut engine, 2 * 24_000 - 2048, PAN);
        let high = seen.iter().copied().fold(f32::MIN, f32::max);
        let low = seen.iter().copied().fold(f32::MAX, f32::min);
        // +25 % of the range for step 0 (1 · 0.5 · 0.5 of the unit), −25 % for step 1; about, from the block it runs late.
        assert!(high > base + 0.2, "{high} over {base}");
        assert!(low < base - 0.2, "{low} under {base}");
        // The key lets go at beat 2, and the sequence ends there: the base is back well after.
        let after = values(&mut engine, 2 * 24_000, PAN);
        assert_eq!(after.last(), Some(&base));
    }

    /// The usual setup: Snake above a GM Synth, its Custom page on one of the synth's params. The engine reports the
    /// param modulated (what the knob shows) while a held key keeps the sequence running.
    #[test]
    fn a_snake_above_a_synth_moves_a_param_of_the_synth_and_reports_it_for_its_knob() {
        use crate::song::Event;
        use honeydew_audio::snake as sn;
        let mut song = Song::default();
        song.add_channel(ChannelKind::Synth(SynthKind::GmSynth));
        let b = song.channels[1].id;
        let synth = song.channels[1].rack.modules[0].instance_id;
        let id = song.channels[1].rack.insert(0, sn::SNAKE);
        {
            let params = &mut song.channels[1].rack.get_mut(id).unwrap().params;
            params[sn::SPEED] = 6.0 / 7.0;
            params[sn::SHAPE] = 0.0;
            params[sn::CUSTOM] = 1.0;
            params[sn::MOD_AMOUNT] = 1.0;
        }
        // The synth's Cutoff (a named knob the Lock menu offers too).
        let cutoff = crate::ui::targets::target_modules(&song.channels[1])
            .into_iter()
            .flat_map(|g| g.params)
            .find(|(t, n)| t.instance_id == synth && n == "Cutoff")
            .unwrap()
            .0;
        song.channels[1].file.modulations.push(Modulation {
            modulator: id,
            slot: 0,
            channel: b,
            target: cutoff,
        });
        let lane = song.channels[1].add_lane(crate::song::LaneKind::Notes);
        song.channels[1].lanes[lane]
            .add_clip(0, 4.0)
            .events
            .push(Event::Note {
                pos: 0,
                len_beats: 3.0,
                key: 60,
                velocity: 255,
                pan: 127,
                slide: false,
            });
        let mut engine = SongAudioEngine::new(&song, RATE).unwrap();
        engine.play();
        let mut output = vec![0.0; 256 * 2];
        let mut shown = Vec::new();
        for _ in 0..(24_000 / 256) {
            engine.render(&mut output, 2);
            shown.extend(engine.modulation.shown.iter().map(|m| (m.index, m.value)));
        }
        assert!(
            shown
                .iter()
                .any(|&(index, v)| index == cutoff.param && v.is_finite()),
            "the synth's Cutoff is reported modulated: {shown:?}"
        );
    }

    /// Every param the Lock menu offers (a GM Synth and a few effects) works as a Snake's target: the engine builds
    /// the wire and reports it modulated while the sequence runs.
    #[test]
    fn every_targetable_param_of_a_synth_and_some_effects_can_be_a_snakes_target() {
        use crate::song::Event;
        use honeydew_audio::snake as sn;
        let mut base = Song::default();
        base.add_channel(ChannelKind::Synth(SynthKind::GmSynth));
        for effect in [6, 9, 32, 13] {
            base.channels[1].rack.add(effect);
        }
        let id = base.channels[1].rack.insert(0, sn::SNAKE);
        let channel_id = base.channels[1].id;
        {
            let params = &mut base.channels[1].rack.get_mut(id).unwrap().params;
            params[sn::SPEED] = 6.0 / 7.0;
            params[sn::SHAPE] = 0.0;
            for i in 0..16 {
                params[sn::CUSTOM + i] = if i % 2 == 0 { 1.0 } else { 0.0 };
            }
            params[sn::MOD_AMOUNT] = 1.0;
        }
        let lane = base.channels[1].add_lane(crate::song::LaneKind::Notes);
        base.channels[1].lanes[lane]
            .add_clip(0, 4.0)
            .events
            .push(Event::Note {
                pos: 0,
                len_beats: 3.0,
                key: 60,
                velocity: 255,
                pan: 127,
                slide: false,
            });
        let targets: Vec<_> = crate::ui::targets::target_modules(&base.channels[1])
            .into_iter()
            .flat_map(|g| {
                g.params
                    .into_iter()
                    .map(move |(t, n)| (g.title.clone(), t, n))
            })
            .collect();
        assert!(targets.len() > 40, "{}", targets.len());
        let mut failed = Vec::new();
        for (module, target, name) in targets {
            let mut song = base.clone();
            song.channels[1].file.modulations.push(Modulation {
                modulator: id,
                slot: 0,
                channel: channel_id,
                target,
            });
            let mut engine = SongAudioEngine::new(&song, RATE).unwrap();
            let held = song.channels[1].param(target).unwrap();
            engine.play();
            let mut output = vec![0.0; 256 * 2];
            let mut moved = false;
            for _ in 0..(36_000 / 256) {
                engine.render(&mut output, 2);
                moved |= engine.modulation.shown.iter().any(|m| {
                    m.index == target.param && m.value.is_finite() && (m.value - held).abs() > 1e-4
                });
            }
            if !moved {
                failed.push(format!("{module} · {name} (base {held})"));
            }
        }
        assert!(failed.is_empty(), "no modulation reported for: {failed:#?}");
    }

    #[test]
    fn an_lfo_moves_its_target_sinusoidally_at_its_rate() {
        // A free 1 Hz sine at −50 %: Pan = 0.5 − 0.5·sin(2π t).
        let params = [(m::SOURCE, 0.5), (m::AMOUNT, 0.25)];
        let mut engine = SongAudioEngine::new(&song(&params, false, PAN), RATE).unwrap();
        engine.play();
        for (k, p) in values(&mut engine, 48_000, PAN).into_iter().enumerate() {
            // Set at the start of block k, from the signal at the end of block k − 1 (frame 256·k).
            let t = (256 * k) as f32 / RATE;
            let expected = 0.5 - 0.5 * (std::f32::consts::TAU * t).sin();
            assert!((p - expected).abs() < 1e-3, "block {k}: {p} vs {expected}");
        }
    }

    /// A Lemon Peak Controller after B's MiniSynth, linked to B's Volume, sets it to its output
    /// (the peak it follows), smoothed: down near 0 while B is quiet, up while a note plays. The link is saved.
    #[test]
    fn a_peak_controller_fed_a_burst_drives_its_linked_volume_and_the_link_is_saved() {
        const VOLUME: AutomationTarget = AutomationTarget {
            instance_id: 0,
            param: 0,
        };
        let mut song = Song::default();
        song.add_channel(ChannelKind::Synth(SynthKind::MiniSynth));
        let b = song.channels[1].id;
        let ch = &mut song.channels[1];
        let uid = crate::plugins::builtin::named("Lemon Peak Controller").uid;
        let id = crate::plugins::add(&mut ch.rack, b, uid, 1).unwrap();
        ch.file.modulations.push(Modulation {
            modulator: id,
            slot: 0,
            channel: b,
            target: VOLUME,
        });
        let read = crate::flm::read(&crate::flm::write(&song).unwrap()).unwrap();
        assert_eq!(
            read.channels[1].file.modulations,
            song.channels[1].file.modulations
        );
        crate::plugins::sync(&read);
        let mut engine = SongAudioEngine::new(&read, RATE).unwrap();
        let base = value(&engine, VOLUME);
        engine.play();
        let quiet = values(&mut engine, 8192, VOLUME);
        engine.note_on(1, 57, 1.0);
        let loud = values(&mut engine, 8192, VOLUME);
        let (low, high) = (
            quiet[quiet.len() - 1],
            loud.iter().copied().fold(0.0, f32::max),
        );
        assert!(low < 0.05 && low < base, "quiet: {quiet:?}");
        assert!(high > low + 0.3, "loud: {loud:?}");
        // Smoothed: no block jumps all the way at once.
        assert!(
            loud.windows(2).all(|w| (w[1] - w[0]).abs() < 0.3),
            "{loud:?}"
        );
    }

    #[test]
    fn removing_the_modulator_or_stopping_puts_the_base_back_exactly() {
        // A 20 Hz sine at +100 % on the Filter's Cutoff, an effect param the edit's engine takes over with its effect.
        let params = [(m::SOURCE, 0.5), (m::AMOUNT, 1.0), (m::RATE, 1.0)];
        let modulated = song(&params, false, CUTOFF);
        let mut engine = SongAudioEngine::new(&modulated, RATE).unwrap();
        let base = value(&engine, CUTOFF);
        engine.play();
        assert!(values(&mut engine, 2048, CUTOFF).iter().any(|&v| v != base));
        let mut without = modulated.clone();
        without.channels[1]
            .rack
            .modules
            .retain(|m| m.type_id != MODULATOR);
        let mut edited = SongAudioEngine::new(&without, RATE).unwrap().adopting();
        edited.take_over(&mut engine);
        assert!(values(&mut edited, 2048, CUTOFF).iter().all(|&v| v == base));
        // Stop, with it still there.
        let mut engine = SongAudioEngine::new(&modulated, RATE).unwrap();
        engine.play();
        assert!(values(&mut engine, 2048, CUTOFF).iter().any(|&v| v != base));
        engine.stop();
        assert!(values(&mut engine, 2048, CUTOFF).iter().all(|&v| v == base));
    }
}
