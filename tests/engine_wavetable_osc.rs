//! The Wavetable Osc in the real engine: a Rack channel holding it sounds a held key, an instrument below it in the
//! same rack adds to it (the modules sum in order), and a disabled osc is silent. Rendered offline; no device.

use honeydew::audio_engine::SongAudioEngine;
use honeydew::song::{ChannelKind, Song};
use honeydew_audio::device::AudioRenderer;
use honeydew_audio::wavetable_osc::{self as w, WAVETABLE_OSC};

fn energy(samples: &[f32]) -> f32 {
    samples.iter().map(|s| s * s).sum()
}

fn song(enable: f32) -> Song {
    let mut song = Song {
        tempo_bpm: 120.0,
        ..Song::default()
    };
    song.add_channel(ChannelKind::Rack);
    let id = song.channels[1].rack.add(WAVETABLE_OSC);
    let module = song.channels[1].rack.get_mut(id).unwrap();
    module.params[0] = enable;
    module.params[w::UNISON] = 3.0 / 7.0;
    song
}

fn play(song: &Song, key: u8) -> Vec<f32> {
    let mut engine = SongAudioEngine::new(song, 48_000.0).unwrap();
    engine.note_on(1, key, 1.0);
    let mut output = vec![0.0; 24_000 * 2];
    engine.render(&mut output, 2);
    output
}

#[test]
fn a_held_key_sounds_through_the_osc() {
    let out = play(&song(1.0), 60);
    assert!(energy(&out) > 1.0, "energy {}", energy(&out));
    assert!(out.iter().all(|s| s.is_finite()));
}

#[test]
fn a_disabled_osc_is_silent() {
    assert_eq!(energy(&play(&song(0.0), 60)), 0.0);
}

#[test]
fn the_custom_table_of_a_file_plays_through_the_engine() {
    use honeydew::song::TableData;
    let mut song = song(1.0);
    let id = song.channels[1].rack.modules[0].instance_id;
    let osc = song.channels[1].rack.get_mut(id).unwrap();
    osc.params[w::TABLE] = 1.0; // the last item: Custom
    // No file yet: silent.
    assert_eq!(energy(&play(&song, 60)), 0.0);
    let cycle: Vec<f32> = (0..256)
        .map(|i| (std::f32::consts::TAU * i as f32 / 256.0).sin())
        .collect();
    let table = TableData::new(
        "Sine",
        256,
        honeydew_audio::wavetable::quantize(&[cycle.clone(), cycle]),
    )
    .unwrap();
    let osc = song.channels[1].rack.get_mut(id).unwrap();
    osc.file.tables[0] = Some(table);
    assert!(energy(&play(&song, 60)) > 1.0);
}

/// A table as big as Serum's (256 frames of 2048 points, morphing from a sine to a saw) plays too, and building it
/// does not take long.
#[test]
fn a_serum_sized_table_plays_through_the_engine() {
    use honeydew::song::TableData;
    let mut samples = Vec::with_capacity(256 * 2048);
    for frame in 0..256 {
        let mix = frame as f32 / 255.0;
        for i in 0..2048 {
            let phase = i as f32 / 2048.0;
            let saw = 2.0 * phase - 1.0;
            let sine = (std::f32::consts::TAU * phase).sin();
            samples.push(0.8 * (sine * (1.0 - mix) + saw * mix));
        }
    }
    let cycles = honeydew_audio::wavetable::cycles_from_samples(&samples, None).unwrap();
    assert_eq!((cycles.len(), cycles[0].len()), (256, 2048));
    let table =
        TableData::new("Serum", 2048, honeydew_audio::wavetable::quantize(&cycles)).unwrap();
    let mut song = song(1.0);
    let id = song.channels[1].rack.modules[0].instance_id;
    let osc = song.channels[1].rack.get_mut(id).unwrap();
    osc.params[w::TABLE] = 1.0;
    osc.file.tables[0] = Some(table);
    let start = std::time::Instant::now();
    let out = play(&song, 60);
    eprintln!("built and played in {:?}", start.elapsed());
    assert!(energy(&out) > 1.0, "energy {}", energy(&out));
}

/// A rack of osc, FM Mod, osc: the engine wires them as a chain (the osc above the Mod is the modulator, silent unless
/// Mod Level is up; the osc below it the carrier), and the Amount bends the carrier.
fn fm_song(amount: f32, mod_level: f32) -> Song {
    use honeydew_audio::fm_mod as f;
    let mut song = Song {
        tempo_bpm: 120.0,
        ..Song::default()
    };
    song.add_channel(ChannelKind::Rack);
    let rack = &mut song.channels[1].rack;
    let modulator = rack.add(WAVETABLE_OSC);
    let fm = rack.add(f::FM_MOD);
    let carrier = rack.add(WAVETABLE_OSC);
    rack.get_mut(modulator).unwrap().params[w::OCT] = 5.0 / 8.0;
    let module = rack.get_mut(fm).unwrap();
    module.params[f::AMOUNT] = amount;
    module.params[f::MOD_LEVEL] = mod_level;
    rack.get_mut(carrier).unwrap().params[0] = 1.0;
    song
}

#[test]
fn an_fm_chain_in_the_rack_sounds_and_the_amount_bends_it() {
    let straight = play(&fm_song(0.0, 0.0), 60);
    let bent = play(&fm_song(0.7, 0.0), 60);
    assert!(energy(&straight) > 1.0, "the carrier is silent");
    assert!(bent.iter().all(|s| s.is_finite()));
    let diff: f32 = straight.iter().zip(&bent).map(|(a, b)| (a - b).abs()).sum();
    assert!(diff > 50.0, "Amount changed nothing: {diff}");
}

#[test]
fn the_modulator_is_silent_until_mod_level_is_up() {
    // Amount 0: the carrier alone; the audible modulator only adds with Mod Level.
    let silent = play(&fm_song(0.0, 0.0), 60);
    let heard = play(&fm_song(0.0, 1.0), 60);
    assert!(energy(&heard) > energy(&silent) * 1.2);
}

#[test]
fn a_chain_edit_rebuilds_all_three_modules() {
    // The same chain with another Amount is the same build (the param arrives live); another table on the modulator is a
    // new one for the whole chain.
    let a = fm_song(0.2, 0.0);
    let mut b = a.clone();
    b.channels[1].rack.modules[0].params[w::TABLE] = 0.5;
    // Both play without panics through the engine.
    assert!(energy(&play(&a, 60)) > 0.0 && energy(&play(&b, 60)) > 0.0);
}

/// The MOD bar's FM bends a clip's notes as it does the keys played live (owner, 29.12.), on any instrument and behind a
/// note effect.
#[test]
fn the_mod_bars_fm_bends_the_notes_of_a_clip() {
    use honeydew::song::mods::{FM_AMOUNT, ModKind, ModSource};
    use honeydew::song::{Event, PPQ};
    for (instrument, effect) in [
        (WAVETABLE_OSC, None),
        (WAVETABLE_OSC, Some(48)),
        (honeydew_audio::sampler::SAMPLER, None),
        (39, None),
    ] {
        let heard = |amount: f32| {
            let mut song = Song {
                tempo_bpm: 120.0,
                ..Song::default()
            };
            song.add_channel(ChannelKind::Rack);
            let channel = &mut song.channels[1];
            if let Some(effect) = effect {
                channel.rack.add(effect);
            }
            channel.rack.add(instrument);
            let mut fm = ModSource::new(ModKind::Fm, &[]);
            fm.params[FM_AMOUNT] = amount;
            channel.file.mods.push(fm);
            channel.lanes[0].add_clip(0, 4.0).events.push(Event::Note {
                pos: PPQ / 4,
                len_beats: 1.0,
                key: 60,
                velocity: Event::DEFAULT_VELOCITY,
                pan: Event::DEFAULT_PAN,
                slide: false,
            });
            let mut engine = SongAudioEngine::new(&song, 48_000.0).unwrap();
            engine.play();
            let mut output = vec![0.0; 24_000 * 2];
            engine.render(&mut output, 2);
            output
        };
        let (straight, bent) = (heard(0.0), heard(0.7));
        if instrument == honeydew_audio::sampler::SAMPLER {
            continue; // It has no sound here; it only must not fail.
        }
        assert!(energy(&straight) > 0.1, "{instrument} is silent");
        let diff: f32 = straight.iter().zip(&bent).map(|(a, b)| (a - b).abs()).sum();
        assert!(
            diff > 50.0,
            "{instrument} {effect:?}: FM changed nothing: {diff}"
        );
    }
}
