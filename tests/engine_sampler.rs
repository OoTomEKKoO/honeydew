//! The Sampler in the real engine: a loaded sound plays on its keys in every way to play, cut into slices each key has
//! its own part, and without a sound or switched off it is silent. Rendered offline; no device.

use honeydew::audio_engine::SongAudioEngine;
use honeydew::sample_cache::SampleCache;
use honeydew::song::{ChannelKind, Song, SynthKind};
use honeydew_audio::device::AudioRenderer;
use honeydew_audio::sampler as s;

const RATE: f32 = 48_000.0;

fn energy(samples: &[f32]) -> f32 {
    samples.iter().map(|s| s * s).sum()
}

/// A second of a 440 Hz tone whose second half is an octave higher.
fn sound() -> Vec<u8> {
    let samples = (0..44_100).map(|i| {
        let hz = if i < 22_050 { 440.0 } else { 880.0 };
        let v = (std::f32::consts::TAU * hz * i as f32 / 44_100.0).sin();
        (v * 16_000.0) as i16
    });
    let data: Vec<u8> = samples.flat_map(i16::to_le_bytes).collect();
    let mut bytes = b"RIFF".to_vec();
    bytes.extend((36 + data.len() as u32).to_le_bytes());
    bytes.extend(b"WAVEfmt \x10\0\0\0\x01\0\x01\0");
    bytes.extend(44_100_u32.to_le_bytes());
    bytes.extend(88_200_u32.to_le_bytes());
    bytes.extend(b"\x02\0\x10\0data");
    bytes.extend((data.len() as u32).to_le_bytes());
    bytes.extend(data);
    bytes
}

fn song(loaded: bool, sets: &[(usize, f32)]) -> Song {
    let mut song = Song {
        tempo_bpm: 120.0,
        ..Song::default()
    };
    song.add_channel(ChannelKind::Synth(SynthKind::Sampler));
    let module = &mut song.channels[1].rack.modules[0];
    assert_eq!(module.type_id, s::SAMPLER);
    if loaded {
        let path = b"@L@\0tone.wav";
        let mut cstm = b"PATH".to_vec();
        cstm.extend((4 + path.len() as u32).to_le_bytes());
        cstm.extend((path.len() as u32).to_le_bytes());
        cstm.extend(path);
        module.file.custom_data = Some(cstm);
    }
    for &(param, v) in sets {
        module.params[param] = v;
    }
    song
}

/// Half a second of `key`, one side of it.
fn play(song: &Song, key: u8) -> Vec<f32> {
    let bytes = sound();
    let mut cache = SampleCache::default();
    cache.load(song, &|_| Some(bytes.clone()));
    let mut engine = SongAudioEngine::with_samples(song, RATE, &cache).unwrap();
    engine.note_on(1, key, 1.0);
    let mut output = vec![0.0_f32; 24_000 * 2];
    engine.render(&mut output, 2);
    assert!(output.iter().all(|s| s.is_finite()));
    output.chunks_exact(2).map(|f| f[0]).collect()
}

/// The pitch of `x` by how often it goes up through zero.
fn pitch(x: &[f32]) -> f32 {
    let ups = x.windows(2).filter(|w| w[0] < 0.0 && w[1] >= 0.0).count();
    ups as f32 * RATE / x.len() as f32
}

fn mode(k: usize) -> (usize, f32) {
    (s::MODE, s::place(k, s::MODES.len()))
}

#[test]
fn a_held_key_sounds_in_every_way_to_play() {
    for k in 0..s::MODES.len() {
        let out = play(&song(true, &[mode(k)]), 60);
        assert!(energy(&out) > 1.0, "{}: {}", s::MODES[k], energy(&out));
    }
}

#[test]
fn a_key_an_octave_up_is_an_octave_higher() {
    let song = song(true, &[]);
    let part = |key| pitch(&play(&song, key)[2_000..10_000]);
    let (low, high) = (part(60), part(72));
    assert!((low - 440.0).abs() < 15.0, "{low}");
    assert!((high - 880.0).abs() < 25.0, "{high}");
}

#[test]
fn without_a_sound_or_switched_off_it_is_silent() {
    assert_eq!(energy(&play(&song(false, &[]), 60)), 0.0);
    assert_eq!(energy(&play(&song(true, &[(s::ENABLE, 0.0)]), 60)), 0.0);
}

/// Cut in two by a marker at the half, the first key plays the low tone and the next one the high tone.
#[test]
fn cut_into_slices_each_key_has_its_own() {
    let mut song = song(true, &[(s::SLICE, 1.0)]);
    let module = &mut song.channels[1].rack.modules[0];
    // Own markers, two of them, and no settings: a chunk as older songs with a Slicer have it.
    let mut data = vec![2, 1, 2, 0];
    data.extend(0_u32.to_le_bytes());
    data.extend(22_050_u32.to_le_bytes());
    data.extend([0, 0]);
    let blob = module.file.custom_data.as_mut().unwrap();
    blob.extend(b"HDSl");
    blob.extend((data.len() as u32).to_le_bytes());
    blob.extend(data);
    let root = (module.params[s::ROOT] * 127.0).round() as u8;
    let part = |key| pitch(&play(&song, key)[2_000..10_000]);
    let (first, second) = (part(root), part(root + 1));
    assert!((first - 440.0).abs() < 15.0, "{first}");
    assert!((second - 880.0).abs() < 25.0, "{second}");
    // Past the last slice there is nothing.
    assert_eq!(energy(&play(&song, root + 2)), 0.0);
}

/// A sound beside the first, as it lies in a song's file.
fn zone(keys: [u8; 2], root: u8) -> Vec<u8> {
    let path = b"@L@\0tone.wav";
    let mut body = (path.len() as u32).to_le_bytes().to_vec();
    body.extend(path);
    body.extend([1, keys[0], keys[1], 0, 0, 127, root, 0]);
    // TUNE, GAIN, PAN, FILTER, START.
    for v in [0.0_f32, 1.0, 0.0, 0.0, 0.0] {
        body.extend(v.to_le_bytes());
    }
    let mut chunk = b"HDZn".to_vec();
    chunk.extend((body.len() as u32).to_le_bytes());
    chunk.extend(body);
    chunk
}

/// A second sound on its own keys plays there at its own root, together with the first, which is on all of them.
#[test]
fn a_second_sound_plays_on_its_keys() {
    let mut song = song(true, &[]);
    let alone = energy(&play(&song, 84));
    let module = &mut song.channels[1].rack.modules[0];
    let blob = module.file.custom_data.as_mut().unwrap();
    blob.extend(zone([80, 90], 84));
    assert!(energy(&play(&song, 84)) > 1.5 * alone);
    let own = play(&song, 60);
    assert!((pitch(&own[2_000..10_000]) - 440.0).abs() < 15.0);
}
