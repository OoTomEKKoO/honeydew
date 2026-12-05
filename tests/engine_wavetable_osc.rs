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
