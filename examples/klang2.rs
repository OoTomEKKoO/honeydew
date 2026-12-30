//! The Wavetable Osc and Filter One alone, for measuring: unison, the start of a note, the filter's body and bite.
//! `cargo run --profile test --example klang2 -- <folder>`; stereo f32 at 48 kHz.
use honeydew::audio_engine::SongAudioEngine;
use honeydew::song::{ChannelKind, Song};
use honeydew_audio::device::AudioRenderer;
use honeydew_audio::{filter as f, wavetable_osc as w};

fn play(
    name: &str,
    keys: &[u8],
    osc: &[(usize, f32)],
    filter: Option<&[(usize, f32)]>,
    offset: usize,
) {
    let mut song = Song::default();
    song.add_channel(ChannelKind::Rack);
    let rack = &mut song.channels[1].rack;
    let id = rack.add(w::WAVETABLE_OSC);
    let p = &mut rack.get_mut(id).unwrap().params;
    p[w::POSITION] = 0.5;
    osc.iter().for_each(|&(k, v)| p[k] = v);
    if let Some(set) = filter {
        let id = rack.add(f::FILTER);
        let p = &mut rack.get_mut(id).unwrap().params;
        set.iter().for_each(|&(k, v)| p[k] = v);
    }
    let mut engine = SongAudioEngine::new(&song, 48_000.0).unwrap();
    let mut out = vec![0.0; 256 * 2];
    for _ in 0..20 + offset {
        engine.render(&mut out, 2);
    }
    keys.iter().for_each(|&k| engine.note_on(1, k, 1.0));
    let mut all = Vec::new();
    for _ in 0..375 {
        engine.render(&mut out, 2);
        all.extend(out.iter().flat_map(|v| v.to_le_bytes()));
    }
    let folder = std::env::args().nth(1).expect("a folder");
    std::fs::write(format!("{folder}/{name}.st"), all).unwrap();
}

fn main() {
    let uni = |n: f32, detune: f32, rand: f32| {
        [
            (w::UNISON, (n - 1.0) / 7.0),
            (w::DETUNE, detune),
            (w::RAND, rand),
            (w::SPREAD, 1.0),
        ]
    };
    play("one", &[45], &[], None, 0);
    for (n, rand) in [("uni0", 0.0), ("uni1", 1.0)] {
        play(n, &[45], &uni(7.0, 0.25, rand), None, 0);
    }
    play("chord1", &[45, 52, 57, 60], &[], None, 0);
    play("chord7", &[45, 52, 57, 60], &uni(7.0, 0.25, 0.0), None, 0);
    for (c, name) in ["clean", "warm", "ladder", "acid", "scream"]
        .iter()
        .enumerate()
    {
        let c = c as f32 / 4.0;
        for reso in [0.0, 0.3, 0.6, 0.9] {
            for drive in [0.0, 0.5] {
                let set = [
                    (f::CHARACTER, c),
                    (f::CUTOFF, 0.5),
                    (f::RESO, reso),
                    (f::DRIVE, drive),
                ];
                play(
                    &format!("flt_{name}_{reso}_{drive}"),
                    &[29],
                    &[],
                    Some(&set),
                    0,
                );
                let sine = [(w::POSITION, 0.0)];
                play(
                    &format!("sin_{name}_{reso}_{drive}"),
                    &[29],
                    &sine,
                    Some(&set),
                    0,
                );
            }
        }
        let open = [(f::CHARACTER, c), (f::CUTOFF, 1.0)];
        play(&format!("open_{name}"), &[45], &[], Some(&open), 0);
    }
}
