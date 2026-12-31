//! A channel's instruments: one constructor per module type id. Each instrument lane appends its arm to
//! [`instrument`].

use std::collections::HashMap;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

use super::samples::{sampler_zones, shape_key};
use crate::flm::sf2d::Sf2d;
use crate::panels::cstm::settings_from_cstm;
use crate::params::{Role, module_spec};
use crate::sample_cache::SampleCache;
use crate::song::mods::{ModKind, ModSource};
use crate::song::plugin::PLUGIN_INSTRUMENT;
use crate::song::{Channel, ModuleInstance, TimeSig};
use honeydew_audio::dw_sampler::{DwSampler, DwZone};
use honeydew_audio::dwp::Cstm;
use honeydew_audio::fm_carrier::FmCarrier;
use honeydew_audio::fm_lanes;
use honeydew_audio::fm_mod::{FmLink, FmMod, FmPre, Modulator, SharedOsc};
use honeydew_audio::fm_tone;
use honeydew_audio::gmsynth::{self, GmSynth};
use honeydew_audio::instrument::{Instrument, InstrumentModule};
use honeydew_audio::minisynth::MiniSynth;
use honeydew_audio::soundfont::SoundFontPlayer;
use honeydew_audio::stream::Rings;
use honeydew_audio::supersaw::SuperSaw;
use honeydew_audio::three_osc::ThreeOsc;
use honeydew_audio::transistor_bass::TransistorBass;
use honeydew_audio::wavetable_osc::WavetableOsc;

/// The instrument for `module`'s type on `channel` at `sample_rate`, playing samples from `samples`; `None` for a type
/// without one yet. `origin` hears what it is built from besides its params ([`InstrumentModule::origin`]): the data a
/// type builds from (the DW Sampler's and SoundFont Player's `CSTM`, the Slicer's `CSTM` and first key) and each
/// sample it plays, by its identity, so a sample read again under the same path (an audio editor's rewrite) is a new
/// build. Its other settings arrive live ([`super::settings::rebuilds`]).
fn instrument(
    channel: &Channel,
    module: &ModuleInstance,
    sample_rate: f32,
    samples: &SampleCache,
    time_sig: TimeSig,
    origin: &mut DefaultHasher,
) -> Option<Box<dyn Instrument>> {
    let subdivision = time_sig.subdivision;
    match module.type_id {
        0 => Some(Box::new(MiniSynth::new(sample_rate).ok()?)),
        1 => Some(Box::new(dw_sampler(module, sample_rate, samples, origin))),
        2 => Some(Box::new(gm_synth(module, sample_rate))),
        19 => Some(Box::new(TransistorBass::new(sample_rate))),
        honeydew_audio::sting::STING => {
            Some(Box::new(honeydew_audio::sting::Sting::new(sample_rate)))
        }
        // The Custom shape: its `CSTM` `PATH`'s table, built once by the sample cache; without it (or a file that is
        // missing) the table is all zeros.
        39 => {
            let wave = shape_key(module).and_then(|key| samples.shape(&key));
            wave.as_ref().map(Arc::as_ptr).hash(origin);
            Some(Box::new(ThreeOsc::with_custom_wave(
                sample_rate,
                subdivision,
                wave,
            )))
        }
        23 => Some(Box::new(SuperSaw::new(sample_rate))),
        // The Wavetable Osc of the modular rack: its tables are built here, on the app thread.
        honeydew_audio::wavetable_osc::WAVETABLE_OSC => {
            Some(Box::new(wavetable_osc(module, sample_rate, origin)))
        }
        honeydew_audio::sampler::SAMPLER => Some(Box::new(super::slicer::sampler(
            module,
            sample_rate,
            samples,
            origin,
        ))),
        // An FM Mod with no osc on both sides of it (the chain ones are made by [`fm_chains`]) does nothing.
        honeydew_audio::fm_mod::FM_MOD => Some(Box::new(FmMod::new(None))),
        33 => Some(Box::new(super::slicer::instrument(
            channel,
            module,
            sample_rate,
            samples,
            origin,
        )?)),
        52 => Some(Box::new(soundfont_player(
            module,
            sample_rate,
            samples,
            origin,
        ))),
        // A hosted plugin (desktop only); its instance outlives engines, so the build is by which plugin it is.
        PLUGIN_INSTRUMENT => {
            module.file.plugin.as_ref().map(|p| p.uid()).hash(origin);
            let bar = time_sig.bar_beats();
            crate::plugins::instrument(channel, module, sample_rate, bar, super::BLOCK_FRAMES)
        }
        _ => None,
    }
}

/// The Wavetable Osc of `module`: its custom table (the file it took) built here on the app thread. The table's content
/// is part of what the osc is built from: a file taken after the osc was built (or another one) is a new build, else the
/// running osc would never hear it and stay silent.
fn wavetable_osc(
    module: &ModuleInstance,
    sample_rate: f32,
    origin: &mut DefaultHasher,
) -> WavetableOsc {
    let mut osc = WavetableOsc::new(sample_rate);
    module.file.tables[0].as_ref().map(|t| t.key).hash(origin);
    let custom = module.file.tables[0].as_ref().and_then(|data| {
        gmsynth::custom_table(data.key, || {
            honeydew_audio::wavetable::FrameTable::from_cycles(&data.cycles())
        })
    });
    osc.set_custom_table(custom);
    osc
}

/// The rack's FM chains: each FM Mod with a Wavetable Osc above it (the modulator) and one below it (the carrier), in
/// the order of `modules` (the instruments, top to bottom); an osc serves one Mod. For every chain the three modules
/// are built together around one [`FmLink`] (the Mod's settings and the modulator osc), and the hash of what the chain
/// is made of goes into the origin of all three, so that a change to any of them rebuilds the whole chain: the link is
/// shared, and one rebuilt module with the old link on the others would hear nothing.
fn fm_chains(
    channel: &Channel,
    modules: &[&ModuleInstance],
    sample_rate: f32,
    max_block: usize,
    samples: &SampleCache,
    time_sig: TimeSig,
) -> FmChains {
    use honeydew_audio::fm_mod::FM_MOD;
    use honeydew_audio::wavetable_osc::WAVETABLE_OSC;
    let mut chains = FmChains::default();
    let mut used = vec![false; modules.len()];
    for (m, module) in modules.iter().enumerate() {
        if module.type_id != FM_MOD {
            continue;
        }
        // Any instrument the engine builds itself (not a hosted plugin, not another Mod) can stand on either side.
        let free = |at: usize| {
            let t = modules[at].type_id;
            !used[at] && t != FM_MOD && t != PLUGIN_INSTRUMENT && !crate::song::plugin::is_plugin(t)
        };
        let above = (0..m).rev().find(|&at| free(at));
        let below = (m + 1..modules.len()).find(|&at| free(at));
        let (Some(above), Some(below)) = (above, below) else {
            continue;
        };
        let mut hash = DefaultHasher::new();
        // The modulator and the carrier: a Wavetable Osc is used as it is (voice for voice); any other instrument
        // is a mono-mixed modulator, or sits in a delay that the modulator moves ([`FmCarrier`]).
        modules[above].type_id.hash(&mut hash);
        let modulator = match modules[above].type_id {
            WAVETABLE_OSC => Some(Modulator::Wave(Box::new(wavetable_osc(
                modules[above],
                sample_rate,
                &mut hash,
            )))),
            _ => instrument(
                channel,
                modules[above],
                sample_rate,
                samples,
                time_sig,
                &mut hash,
            )
            .map(Modulator::other),
        };
        let Some(modulator) = modulator else {
            continue;
        };
        let link = FmLink::new(modulator, max_block);
        modules[below].type_id.hash(&mut hash);
        let carrier: Option<Box<dyn Instrument>> = match modules[below].type_id {
            WAVETABLE_OSC => Some(Box::new(
                wavetable_osc(modules[below], sample_rate, &mut hash).with_fm(link.clone()),
            )),
            _ => instrument(
                channel,
                modules[below],
                sample_rate,
                samples,
                time_sig,
                &mut hash,
            )
            .map(|inner| {
                Box::new(FmCarrier::new(inner, link.clone(), sample_rate, max_block))
                    as Box<dyn Instrument>
            }),
        };
        let Some(carrier) = carrier else {
            continue;
        };
        (used[above], used[below]) = (true, true);
        let ids = [modules[above], module, modules[below]].map(|m| m.instance_id);
        ids.hash(&mut hash);
        let origin = hash.finish();
        chains
            .built
            .insert(ids[0], Box::new(SharedOsc(link.clone())));
        chains
            .built
            .insert(ids[1], Box::new(FmMod::new(Some(link.clone()))));
        chains.built.insert(ids[2], carrier);
        chains.origin.extend(ids.map(|id| (id, origin)));
        chains.links.insert(ids[1], (link, ids[0]));
    }
    // The MOD bar's FM: one tone for an instrument no FM Mod has ([`fm_tone`]).
    for source in &channel.file.mods {
        let at = fm_carrier(channel, source)
            .filter(|_| source.kind == ModKind::Fm && source.on)
            .and_then(|id| modules.iter().position(|m| m.instance_id == id))
            .filter(|&at| !used[at]);
        let Some(at) = at else { continue };
        let table = source.tabled().then(|| source.frames());
        let link = fm_tone::FmToneModule::link(sample_rate, max_block, table);
        let mut hash = DefaultHasher::new();
        // Another wavetable is another tone.
        (
            source.tabled(),
            source.ours,
            source.table.as_ref().map(|t| t.key),
        )
            .hash(&mut hash);
        modules[at].type_id.hash(&mut hash);
        let carrier: Option<Box<dyn Instrument>> = match modules[at].type_id {
            WAVETABLE_OSC => Some(Box::new(
                wavetable_osc(modules[at], sample_rate, &mut hash).with_fm(link.clone()),
            )),
            // One for every key ([`fm_lanes`]); these have one voice for all keys, or cut each other off.
            kind => {
                let one = matches!(kind, 19 | 33) || kind == honeydew_audio::sting::STING;
                let all: Option<Vec<_>> = (0..if one { 1 } else { fm_lanes::LANES })
                    .map(|_| {
                        instrument(
                            channel,
                            modules[at],
                            sample_rate,
                            samples,
                            time_sig,
                            &mut hash,
                        )
                    })
                    .collect();
                all.map(|all| {
                    Box::new(fm_lanes::FmLanes::new(all, link.clone(), sample_rate))
                        as Box<dyn Instrument>
                })
            }
        };
        let Some(inner) = carrier else { continue };
        let carrier = fm_tone::Toned::new(inner, link.clone());
        let carrier = Box::new(carrier);
        used[at] = true;
        let id = crate::song::mods::instance(source.id);
        (id, modules[at].instance_id).hash(&mut hash);
        let origin = hash.finish();
        chains.built.insert(modules[at].instance_id, carrier);
        chains.origin.insert(modules[at].instance_id, origin);
        chains.tones.push((id, origin, link));
    }
    chains
}

/// The module the FM source `source` of `channel` bends, by its instance id: the one it names, else the first instrument that
/// can be bent.
pub(crate) fn fm_carrier(channel: &Channel, source: &ModSource) -> Option<i32> {
    let all = fm_carriers(channel);
    (all.iter().copied())
        .find(|&id| Some(id) == source.into)
        .or_else(|| all.first().copied())
}

/// The instruments of `channel` that an FM source can bend.
pub(crate) fn fm_carriers(channel: &Channel) -> Vec<i32> {
    (channel.rack.modules.iter())
        .filter(|m| {
            module_spec(m.type_id).is_some_and(|s| s.role == Role::Instrument)
                && m.type_id != honeydew_audio::fm_mod::FM_MOD
                && m.type_id != PLUGIN_INSTRUMENT
                && !crate::song::plugin::is_plugin(m.type_id)
        })
        .map(|m| m.instance_id)
        .collect()
}

/// The params of an FM source's module ([`fm_tone`]).
pub(super) fn fm_values(s: &ModSource) -> [f32; fm_tone::PARAMS] {
    use crate::song::mods::{FM_TYPE, PLAYS, SHAPE, SNAP, fm_param};
    let mut all = [0.0; fm_tone::PARAMS];
    all[0] = f32::from(u8::from(s.on));
    for (k, &v) in s.params.iter().enumerate() {
        if let Some(at) = fm_param(k) {
            all[at] = v;
        }
    }
    let pick = |k: usize, n: usize| (f32::from(s.picks[k]) / (n - 1) as f32).min(1.0);
    all[fm_tone::WAVE] = pick(SHAPE, fm_tone::WAVES.len() + 1);
    all[fm_tone::TYPE] = pick(FM_TYPE, fm_tone::TYPES.len());
    all[fm_tone::MULTIPLIER] = pick(PLAYS, honeydew_audio::fm_mod::MULTIPLIER_ITEMS.len());
    all[fm_tone::ALIAS] = pick(SNAP, honeydew_audio::fm_mod::TONE_ALIAS_ITEMS.len());
    all
}

/// What [`fm_chains`] built: the chains' modules by instance id, the hash each chain adds to its modules' origins, and
/// per Mod its link and its modulator's instance id.
#[derive(Default)]
struct FmChains {
    built: HashMap<i32, Box<dyn Instrument>>,
    origin: HashMap<i32, u64>,
    links: HashMap<i32, (Arc<FmLink>, i32)>,
    /// The MOD bar's FM: the pretended module's instance id, its origin and its link.
    tones: Vec<(i32, u64, Arc<FmLink>)>,
}

/// The DW Sampler with its `CSTM`'s zones ([`sampler_zones`]).
fn dw_sampler(
    module: &ModuleInstance,
    sample_rate: f32,
    samples: &SampleCache,
    origin: &mut DefaultHasher,
) -> DwSampler {
    let cstm = Cstm::read(module.file.custom_data.as_deref().unwrap_or_default());
    let zones: Vec<DwZone> = (sampler_zones(&cstm, samples).into_iter())
        .map(|(zone, sample)| DwZone { zone, sample })
        .collect();
    module.file.custom_data.hash(origin);
    for zone in &zones {
        zone.sample.ptr().hash(origin);
    }
    let sampler = DwSampler::new(sample_rate, zones, cstm.midi);
    stream(sampler.rings(), samples);
    sampler
}

/// The engine's streamer fills `rings` (an instrument's streamed samples), unless the engine renders offline: there
/// each voice reads its file as it needs it, so that a render never misses a frame.
fn stream(rings: Option<&Arc<Rings>>, samples: &SampleCache) {
    if let Some(rings) = rings.filter(|_| !crate::plugins::is_rendering()) {
        samples.streamer().register(rings);
    }
}

/// A GMSynth with `module`'s `CSTM` settings (shapes, PB RANGE, MW); a missing or short blob keeps the defaults. The
/// shapes are built here, on the app thread, before the synth takes them.
fn gm_synth(module: &ModuleInstance, sample_rate: f32) -> GmSynth {
    let mut synth = GmSynth::new(sample_rate);
    let blob = module.file.custom_data.as_deref();
    for (key, value) in blob
        .and_then(|blob| settings_from_cstm(2, blob))
        .into_iter()
        .flatten()
    {
        gmsynth::prepare_setting(key, value);
        synth.set_setting(key, value);
    }
    // The wavetables its oscillators took from files.
    for (key, value) in super::settings::custom_tables(&module.file) {
        synth.set_setting(key, value);
    }
    synth
}

/// A SoundFont Player playing the patch its `SF2D` names from the SoundFont `samples` loaded; silent without one.
fn soundfont_player(
    module: &ModuleInstance,
    sample_rate: f32,
    samples: &SampleCache,
    origin: &mut DefaultHasher,
) -> SoundFontPlayer {
    let sf2d = module.file.custom_data.as_deref().and_then(Sf2d::read);
    let bank = sf2d.and_then(|sf2d| Some((samples.soundfont(&sf2d.path)?, sf2d.patch)));
    module.file.custom_data.hash(origin);
    bank.as_ref()
        .map(|(font, _)| Arc::as_ptr(font))
        .hash(origin);
    let player = SoundFontPlayer::new(sample_rate, bank);
    stream(player.rings(), samples);
    player
}

/// `channel`'s instruments in rack order, by instance id, with scratch room for `max_block` frames. `time_sig` is
/// the song's TDIV (byte 0 is 3x Osc's D; a plugin's transport counts bars of byte 1). Their params
/// arrive with the engine's initial state. An instrument type without a constructor is left out (silent) and logged
/// once per process.
pub(super) fn build(
    channel: &Channel,
    sample_rate: f32,
    tempo_bpm: f32,
    max_block: usize,
    samples: &SampleCache,
    time_sig: TimeSig,
) -> Vec<(i32, InstrumentModule)> {
    let is_instrument = |module: &&ModuleInstance| {
        module_spec(module.type_id).is_some_and(|spec| spec.role == Role::Instrument)
    };
    let instruments: Vec<&ModuleInstance> =
        channel.rack.modules.iter().filter(is_instrument).collect();
    let FmChains {
        built: mut chained,
        origin: chain_origin,
        links,
        tones,
    } = fm_chains(
        channel,
        &instruments,
        sample_rate,
        max_block,
        samples,
        time_sig,
    );
    // The tones take their knobs here; their notes come from what they bend ([`fm_tone::Toned`]).
    let tones = tones.into_iter().map(|(id, origin, link)| {
        let tone = Box::new(fm_tone::FmToneModule::new(link));
        let mut wrapped = InstrumentModule::new(tone, max_block);
        wrapped.origin = origin;
        (id, wrapped)
    });
    let own = instruments.into_iter().filter_map(|module| {
        let mut origin = DefaultHasher::new();
        module.type_id.hash(&mut origin);
        chain_origin.get(&module.instance_id).hash(&mut origin);
        let built = match chained.remove(&module.instance_id) {
            Some(instrument) => Some(instrument),
            None => instrument(channel, module, sample_rate, samples, time_sig, &mut origin),
        };
        let Some(mut instrument) = built else {
            // A plugin that is not running is reported by the host.
            if !crate::song::plugin::is_plugin(module.type_id) {
                log_silent(module.type_id);
            }
            return None;
        };
        instrument.set_tempo_bpm(tempo_bpm);
        let mut wrapped = InstrumentModule::new(instrument, max_block);
        wrapped.origin = origin.finish();
        // `ADD1`: the reader keeps low ≤ high and low ≥ 0; a negative high hears nothing.
        let (low, high) = (module.file.key_low, module.file.key_high);
        wrapped.keys = (low.max(0) as u8, high.max(0) as u8);
        // An FM Mod runs the effects between its modulator and itself on the modulator's signal; the engine
        // sets which they are once the rack's effects are counted.
        wrapped.fm_pre = links.get(&module.instance_id).map(|(link, source)| FmPre {
            link: link.clone(),
            source: *source,
            effects: 0..0,
        });
        Some((module.instance_id, wrapped))
    });
    tones.chain(own).collect()
}

/// Logs a silent instrument type the first time this process meets it. Instrument type ids are below 64.
fn log_silent(type_id: u16) {
    static LOGGED: AtomicU64 = AtomicU64::new(0);
    let bit = 1 << (type_id % 64);
    if LOGGED.fetch_or(bit, Ordering::Relaxed) & bit == 0 {
        eprintln!("audio: instrument type {type_id} has no engine yet and stays silent");
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::flm::chunk::ContentPath;
    use crate::panels::cstm::GMSYNTH;
    use crate::sample_cache::SampleKey;
    use honeydew_audio::ProcessContext;

    #[test]
    fn gmsynth_takes_the_panels_cstm_keys() {
        let mut keys: Vec<u32> = GMSYNTH.iter().map(|field| field.n).collect();
        let routes = (0..gmsynth::MOD_SLOTS as u32).flat_map(|slot| {
            [
                gmsynth::MOD_SOURCE,
                gmsynth::MOD_TARGET,
                gmsynth::MOD_AMOUNT,
            ]
            .map(|field| gmsynth::MOD_BASE + 10 * slot + field)
        });
        // The page routes' DEST OFF and the filter's DRIVE close the blob, in that order.
        assert_eq!(
            keys.split_off(keys.len() - 2),
            [gmsynth::LFO_DEST_OFF, gmsynth::EG_DEST_OFF]
        );
        let drive = keys.pop();
        assert_eq!(drive, Some(gmsynth::FILTER_DRIVE));
        let keys = keys[..keys.len() - 3 * gmsynth::MOD_SLOTS].to_vec();
        let routed: Vec<u32> = GMSYNTH
            [GMSYNTH.len() - 3 * gmsynth::MOD_SLOTS - 3..GMSYNTH.len() - 3]
            .iter()
            .map(|field| field.n)
            .collect();
        assert_eq!(routed, routes.collect::<Vec<_>>());
        assert_eq!(
            keys,
            [
                gmsynth::WAVE_A,
                gmsynth::WAVE_B,
                gmsynth::PB_RANGE,
                gmsynth::MW_AMOUNT,
                gmsynth::MW_DEST,
                gmsynth::FILTER_EXTRA,
                gmsynth::FM_RANGE,
                gmsynth::LFO_MODE,
                gmsynth::LFO_LOW,
                gmsynth::LFO_HIGH,
                gmsynth::LFO_SYNC,
                gmsynth::LFO_KEYSYNC
            ]
        );
    }

    #[test]
    fn a_gmsynth_with_a_wavetable_from_a_file_plays_it_when_built_and_saves_its_id_as_a_setting() {
        use crate::panels::cstm::cstm_from_settings;
        use crate::song::TableData;
        use honeydew_audio::instrument::Instrument;
        let cycle: Vec<f32> = (0..256)
            .map(|i| (std::f32::consts::TAU * i as f32 / 256.0).sin())
            .collect();
        let table = TableData::new(
            "Sine",
            256,
            honeydew_audio::wavetable::quantize(&[cycle.clone(), cycle]),
        )
        .unwrap();
        let mut module = ModuleInstance::new(2, 1);
        let item = gmsynth::CUSTOM_ITEM as f32;
        module.file.custom_data = cstm_from_settings(
            2,
            &std::collections::HashMap::from([(gmsynth::WAVE_A, item)]),
            None,
        );
        // With no table the `Custom` oscillator is silent; with one it plays.
        let render = |module: &ModuleInstance| {
            let mut synth = gm_synth(module, 48_000.0);
            synth.note_on(60, 1.0, 0.5);
            let (mut l, mut r) = (vec![0.0; 2000], vec![0.0; 2000]);
            synth.process(
                &mut l,
                &mut r,
                honeydew_audio::ProcessContext {
                    sample_rate: 48_000.0,
                    tempo_bpm: 120.0,
                    start_beat: 0.0,
                    playing: false,
                },
            );
            l.iter().fold(0.0_f32, |m, x| m.max(x.abs()))
        };
        assert_eq!(render(&module), 0.0);
        module.file.tables[0] = Some(table);
        assert!(render(&module) > 0.05);
        // The id reaches the engine's settings of a song too, for a new engine to take over a running one.
        let mut song = crate::song::Song::default();
        song.add_channel(crate::song::ChannelKind::Synth(
            crate::song::SynthKind::GmSynth,
        ));
        song.channels[1].rack.modules[0].file.tables[0] = module.file.tables[0].clone();
        let saved = crate::audio_engine::settings::saved(&song);
        let id = saved.iter().find(|s| s.2 == gmsynth::CUSTOM_A).map(|s| s.3);
        assert!(id.is_some_and(|id| id >= 1.0), "{saved:?}");
        assert!(
            saved.iter().all(|s| s.2 != gmsynth::CUSTOM_B),
            "no table for B"
        );
    }

    #[test]
    fn a_new_gmsynth_seeds_its_fx_kinds_exactly_on_their_steps() {
        // FX 1 FLANGER, FX 2 DELAY, FX 3 LPF: exactly 1/9, 5/9 and 3/9, so the DSP's plain trunc(9v), and any reader of
        // A saved song, land on them.
        let module = ModuleInstance::new(2, 1);
        for (index, k) in [(46, 1), (53, 5), (60, 3)] {
            let v = module.params[index];
            assert_eq!(v, k as f32 / 9.0, "param {index}");
            assert_eq!((9.0 * v) as usize, k, "param {index}");
        }
    }

    #[test]
    fn gmsynth_defaults_match_the_registry() {
        let registry = &module_spec(2).unwrap().params;
        assert_eq!(registry.len(), gmsynth::PARAMS);
        for (index, (param, &dsp)) in registry.iter().zip(&gmsynth::DEFAULTS).enumerate() {
            assert_eq!(dsp, param.default, "param {index} ({})", param.name);
        }
    }

    /// A song whose channel 1 is a 3x Osc, its `CSTM` `PATH` naming `path` (none for `None`) as the sample picker writes
    /// it ([`crate::project_files::load_pick`]), with its samples loaded through `read`.
    fn three_osc_song(
        path: Option<ContentPath>,
        read: &crate::sample_cache::Reader<'_>,
    ) -> (crate::song::Song, SampleCache) {
        let mut song = crate::song::Song::default();
        song.add_channel(crate::song::ChannelKind::Synth(
            crate::song::SynthKind::ThreeXOsc,
        ));
        let module = &mut song.channels[1].rack.modules[0];
        assert_eq!(module.type_id, 39);
        if let Some(path) = path {
            let picked = std::path::Path::new("shape.wav");
            crate::project_files::load_pick(module, picked, &[], Some(path)).unwrap();
        }
        let mut samples = SampleCache::default();
        samples.load(&song, read);
        (song, samples)
    }

    /// Osc 1 alone on Shape `shape` (Custom 1.0, Saw 0.5) of `synth`, playing A4 for 0.1 s.
    fn play_a4(synth: &mut dyn Instrument, shape: f32) -> Vec<f32> {
        for (i, v) in [(1, shape), (22, 0.0), (23, 0.0)] {
            synth.set_parameter(i, v);
        }
        synth.note_on(69, 1.0, 0.5);
        let (mut left, mut right) = (vec![0.0; 4800], vec![0.0; 4800]);
        let context = ProcessContext {
            sample_rate: 48_000.0,
            tempo_bpm: 120.0,
            start_beat: 0.0,
            playing: false,
        };
        synth.process(&mut left, &mut right, context);
        left
    }

    fn app_path(relative: &str) -> ContentPath {
        ContentPath::Shorthand {
            root: crate::flm::chunk::ContentRoot::App,
            relative: relative.into(),
        }
    }

    #[test]
    fn three_osc_plays_the_shape_its_cstm_path_names() {
        use honeydew_audio::builtin_shapes::shape;
        let vowel = Some(app_path("Built-in/Shapes/Vowel A.wav"));
        let (song, samples) = three_osc_song(vowel, &|_| None);
        let build = || {
            let module = &song.channels[1].rack.modules[0];
            instrument(
                &song.channels[1],
                module,
                48_000.0,
                &samples,
                Default::default(),
                &mut DefaultHasher::new(),
            )
            .unwrap()
        };
        let played = play_a4(build().as_mut(), 1.0);
        let shape = shape("Vowel A").unwrap();
        let mut want = ThreeOsc::with_custom_shape(48_000.0, 4, Some(&shape));
        assert_eq!(played, play_a4(&mut want, 1.0));
        assert!(played.iter().any(|v| v.abs() > 0.05));
        assert_ne!(played, play_a4(build().as_mut(), 0.5), "not the Saw");
    }

    #[test]
    fn a_custom_table_is_built_once_and_shared_by_each_build() {
        use std::sync::Arc;
        let vowel = app_path("Built-in/Shapes/Vowel A.wav");
        let key = SampleKey::of_path(&vowel);
        let (song, mut samples) = three_osc_song(Some(vowel), &|_| None);
        let wave = samples.shape(&key).expect("built at load");
        // Only the table stays, and nothing is missing.
        assert!(samples.get(&key).is_none());
        assert_eq!(samples.missing().count(), 0);
        samples.load(&song, &|_| None);
        assert!(Arc::ptr_eq(&wave, &samples.shape(&key).unwrap()));
        let module = &song.channels[1].rack.modules[0];
        let built = instrument(
            &song.channels[1],
            module,
            48_000.0,
            &samples,
            Default::default(),
            &mut DefaultHasher::new(),
        )
        .unwrap();
        assert_eq!(
            Arc::strong_count(&wave),
            3,
            "the cache's, this one and the build's"
        );
        drop(built);
        // A song without it frees it.
        samples.load(&crate::song::Song::default(), &|_| None);
        assert!(samples.shape(&key).is_none());
        assert_eq!(Arc::strong_count(&wave), 1);
    }

    #[test]
    fn three_osc_custom_without_a_waveform_is_silent() {
        // The fresh table is all zeros; an unresolved path leaves it so.
        let missing = Some(app_path("3xOsc Shapes/Gone.wav"));
        for (path, gone) in [(None, 0), (missing, 1)] {
            let (song, samples) = three_osc_song(path, &|_| None);
            assert_eq!(samples.missing().count(), gone);
            let module = &song.channels[1].rack.modules[0];
            let mut built = instrument(
                &song.channels[1],
                module,
                48_000.0,
                &samples,
                Default::default(),
                &mut DefaultHasher::new(),
            )
            .unwrap();
            assert!(play_a4(built.as_mut(), 1.0).iter().all(|&v| v == 0.0));
            assert!(
                play_a4(built.as_mut(), 0.5).iter().any(|v| v.abs() > 0.05),
                "Saw sounds"
            );
        }
    }

    #[test]
    fn a_built_in_shape_path_keys_its_shape_without_the_extension() {
        let module = |path: ContentPath| {
            let (mut song, _) = three_osc_song(Some(path), &|_| None);
            song.channels[1].rack.modules.remove(0)
        };
        let builtin = SampleKey::Builtin("Built-in/Shapes/Vowel A".into());
        for path in [
            "Built-in/Shapes/Vowel A.wav",
            "Built-in\\Shapes\\Vowel A.wav",
        ] {
            assert_eq!(shape_key(&module(app_path(path))), Some(builtin.clone()));
        }
        let user = ContentPath::Shorthand {
            root: crate::flm::chunk::ContentRoot::User,
            relative: "Built-in/Shapes/Vowel A.wav".into(),
        };
        assert_eq!(
            shape_key(&module(user.clone())),
            Some(SampleKey::File(user))
        );
        let original = app_path("3xOsc Shapes/Basic/Saw.wav");
        assert_eq!(
            shape_key(&module(original.clone())),
            Some(SampleKey::File(original))
        );
    }

    /// The SoundFont Player's instrument for a song naming `bank` at `My SoundFonts/bank.sf2`, and the cache's view of it.
    fn soundfont_instrument(bank: &[u8]) -> (Box<dyn Instrument>, bool) {
        use crate::flm::chunk::{ContentPath, ContentRoot};
        use crate::flm::sf2d::Sf2d;
        let path = ContentPath::Shorthand {
            root: ContentRoot::User,
            relative: "My SoundFonts/bank.sf2".into(),
        };
        let mut song = crate::song::Song::default();
        song.add_channel(crate::song::ChannelKind::Synth(
            crate::song::SynthKind::SoundFontPlayer,
        ));
        let sf2d = Sf2d {
            path: path.clone(),
            patch: 0,
        };
        let module = &mut song.channels[1].rack.modules[0];
        module.file.custom_data = Some(sf2d.write(None).unwrap());
        let mut cache = SampleCache::default();
        cache.load(&song, &|p| (*p == path).then(|| bank.to_vec()));
        let module = &song.channels[1].rack.modules[0];
        let built = instrument(
            &song.channels[1],
            module,
            48_000.0,
            &cache,
            Default::default(),
            &mut DefaultHasher::new(),
        );
        (built.unwrap(), cache.soundfont(&path).is_some())
    }

    fn played(synth: &mut dyn Instrument) -> Vec<f32> {
        let (mut left, mut right) = (vec![0.0; 2048], vec![0.0; 2048]);
        synth.note_on(69, 1.0, 0.5);
        let context = ProcessContext {
            sample_rate: 48_000.0,
            tempo_bpm: 120.0,
            start_beat: 0.0,
            playing: false,
        };
        synth.process(&mut left, &mut right, context);
        [left, right].concat()
    }

    #[test]
    fn a_soundfont_player_naming_a_bank_the_engine_cannot_parse_builds_and_is_silent() {
        // The rack shows the error for such a bank (`sf2::presets` rejects what the engine rejects); the
        // engine itself builds the module without a SoundFont and renders nothing, finite and without a panic.
        let sine = include_bytes!("../../crates/audio/tests/fixtures/sine.sf2");
        let (mut whole, loaded) = soundfont_instrument(sine);
        assert!(loaded && played(whole.as_mut()).iter().any(|&s| s != 0.0));
        // Cut off in the samples (patch headers whole), cut off anywhere, and junk.
        let cut = crate::sf2::tests::cut_off_samples(&[("A", 0, 0)]);
        let half = sine[..sine.len() / 2].to_vec();
        for bank in [cut, half, b"junk".to_vec()] {
            let (mut synth, loaded) = soundfont_instrument(&bank);
            assert!(!loaded);
            assert!(played(synth.as_mut()).iter().all(|&s| s == 0.0));
        }
    }

    #[test]
    fn gmsynth_plays_its_cstm_shapes() {
        let render = |synth: &mut dyn Instrument| {
            let (mut left, mut right) = (vec![0.0; 2048], vec![0.0; 2048]);
            synth.note_on(69, 1.0, 0.5);
            let context = ProcessContext {
                sample_rate: 48_000.0,
                tempo_bpm: 120.0,
                start_beat: 0.0,
                playing: false,
            };
            synth.process(&mut left, &mut right, context);
            left
        };
        // waveA 18 (Sine), waveB 16 (Saw), PB RANGE 1/3, MW AMOUNT 0.5, MW DEST 1.0.
        let mut module = ModuleInstance::new(2, 1);
        let words: [u32; 5] = [
            18,
            16,
            (1.0_f32 / 3.0).to_bits(),
            0.5_f32.to_bits(),
            1.0_f32.to_bits(),
        ];
        module.file.custom_data = Some(words.iter().flat_map(|w| w.to_le_bytes()).collect());
        let mut song = crate::song::Song::default();
        song.add_channel(crate::song::ChannelKind::Synth(
            crate::song::SynthKind::GmSynth,
        ));
        let built = instrument(
            &song.channels[1],
            &module,
            48_000.0,
            &SampleCache::default(),
            Default::default(),
            &mut DefaultHasher::new(),
        );
        let mut built = built.unwrap();
        let mut sine = GmSynth::new(48_000.0);
        gmsynth::prepare_setting(gmsynth::WAVE_A, 18.0);
        gmsynth::prepare_setting(gmsynth::WAVE_B, 16.0);
        sine.set_setting(gmsynth::WAVE_A, 18.0);
        sine.set_setting(gmsynth::WAVE_B, 16.0);
        let played = render(built.as_mut());
        assert_eq!(played, render(&mut sine));
        assert_ne!(
            played,
            render(&mut GmSynth::new(48_000.0)),
            "not the default shape"
        );
    }
    /// A Wavetable Osc that takes a wavetable file after it was built must be built again: the table is part of its
    /// origin. Without it the running osc never heard the file and stayed silent (the owner's Serum wavetables).
    #[test]
    fn a_wavetable_osc_that_takes_a_file_is_a_new_build() {
        let mut song = crate::song::Song::default();
        song.add_channel(crate::song::ChannelKind::Rack);
        let id = song.channels[1]
            .rack
            .add(honeydew_audio::wavetable_osc::WAVETABLE_OSC);
        let origin = |song: &crate::song::Song| {
            let module = song.channels[1].rack.get(id).unwrap();
            let mut hasher = DefaultHasher::new();
            instrument(
                &song.channels[1],
                module,
                48_000.0,
                &SampleCache::default(),
                Default::default(),
                &mut hasher,
            )
            .unwrap();
            hasher.finish()
        };
        let before = origin(&song);
        let table = |scale: i16| crate::song::TableData::new("T", 256, vec![scale; 512]).unwrap();
        song.channels[1].rack.get_mut(id).unwrap().file.tables[0] = Some(table(1000));
        let first = origin(&song);
        assert_ne!(before, first, "a file is a new build");
        song.channels[1].rack.get_mut(id).unwrap().file.tables[0] = Some(table(2000));
        assert_ne!(first, origin(&song), "another file is too");
    }

    /// An osc, an FM Mod and an osc make one chain: the three are built together, and a file the modulator takes is a
    /// new build for all of them (they share one link, so one rebuilt alone would be cut off from the others). An FM Mod
    /// with no osc on one side makes no chain.
    #[test]
    fn an_fm_chain_is_built_together_and_rebuilt_together() {
        use honeydew_audio::fm_mod::FM_MOD;
        use honeydew_audio::wavetable_osc::WAVETABLE_OSC;
        let mut song = crate::song::Song::default();
        song.add_channel(crate::song::ChannelKind::Rack);
        let rack = &mut song.channels[1].rack;
        let ids = [WAVETABLE_OSC, FM_MOD, WAVETABLE_OSC].map(|t| rack.add(t));
        let origins = |song: &crate::song::Song| -> Vec<u64> {
            let built = build(
                &song.channels[1],
                48_000.0,
                120.0,
                256,
                &SampleCache::default(),
                Default::default(),
            );
            assert_eq!(built.len(), 3, "all three build");
            built.iter().map(|(_, module)| module.origin).collect()
        };
        let before = origins(&song);
        let table = crate::song::TableData::new("T", 256, vec![1000; 512]).unwrap();
        song.channels[1].rack.get_mut(ids[0]).unwrap().file.tables[0] = Some(table);
        let after = origins(&song);
        for (a, b) in before.iter().zip(&after) {
            assert_ne!(a, b, "every module of the chain is a new build");
        }
        // The same chain twice gives the same origins: nothing rebuilds for no reason.
        assert_eq!(after, origins(&song));
        // A Mod with an osc on one side only is no chain: it builds, and the osc keeps its own origin.
        song.channels[1].rack.remove(ids[2]);
        assert_eq!(origins_len(&song), 2);
    }

    /// Any instrument can stand above the Mod: a MiniSynth, a Mod and a Wavetable Osc are one chain of three.
    #[test]
    fn a_minisynth_above_the_mod_is_its_modulator() {
        use honeydew_audio::fm_mod::FM_MOD;
        use honeydew_audio::wavetable_osc::WAVETABLE_OSC;
        let mut song = crate::song::Song::default();
        song.add_channel(crate::song::ChannelKind::Rack);
        let rack = &mut song.channels[1].rack;
        let ids = [0, FM_MOD, WAVETABLE_OSC].map(|t| rack.add(t));
        let built = build(
            &song.channels[1],
            48_000.0,
            120.0,
            256,
            &SampleCache::default(),
            Default::default(),
        );
        assert_eq!(built.len(), 3);
        // The chain's hash is part of every module's origin: without the carrier the MiniSynth is no modulator and
        // builds differently, so it is a new build.
        let origin = |song: &crate::song::Song, id: i32| {
            let built = build(
                &song.channels[1],
                48_000.0,
                120.0,
                256,
                &SampleCache::default(),
                Default::default(),
            );
            built.iter().find(|(i, _)| *i == id).unwrap().1.origin
        };
        let with = origin(&song, ids[0]);
        song.channels[1].rack.remove(ids[2]);
        assert_ne!(with, origin(&song, ids[0]));
    }

    /// Any instrument can be the carrier below the Mod, and a Wavetable Osc the modulator above it: all three build,
    /// and the carrier renders through the FM delay (finite audio).
    #[test]
    fn a_minisynth_below_the_mod_is_a_carrier() {
        use honeydew_audio::fm_mod::FM_MOD;
        use honeydew_audio::wavetable_osc::WAVETABLE_OSC;
        let mut song = crate::song::Song::default();
        song.add_channel(crate::song::ChannelKind::Rack);
        let rack = &mut song.channels[1].rack;
        let ids = [WAVETABLE_OSC, FM_MOD, 0, 23].map(|t| rack.add(t));
        let mut built = build(
            &song.channels[1],
            48_000.0,
            120.0,
            256,
            &SampleCache::default(),
            Default::default(),
        );
        // The SuperSaw below the MiniSynth is no chain member (an Mod serves one pair): it builds on its own.
        assert_eq!(built.len(), 4);
        let context = ProcessContext {
            sample_rate: 48_000.0,
            tempo_bpm: 120.0,
            start_beat: 0.0,
            playing: false,
        };
        for (_, module) in &mut built {
            module.instrument.note_on(60, 1.0, 0.5);
        }
        let (mut l, mut r) = (vec![0.0; 256], vec![0.0; 256]);
        for _ in 0..8 {
            for (id, module) in &mut built {
                if *id == ids[2] || *id == ids[0] {
                    module.process(&mut l, &mut r, context);
                }
            }
        }
        assert!(l.iter().chain(&r).all(|s| s.is_finite()));
    }

    fn origins_len(song: &crate::song::Song) -> usize {
        build(
            &song.channels[1],
            48_000.0,
            120.0,
            256,
            &SampleCache::default(),
            Default::default(),
        )
        .len()
    }
}
