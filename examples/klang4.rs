//! The Sampler's ways to play against the sound itself: a noisy, moving texture and a saw, on the key they were made at.
//! `cargo run --profile test --example klang4 -- <folder>`; stereo f32 at 48 kHz.
use honeydew::audio_engine::SongAudioEngine;
use honeydew::sample_cache::SampleCache;
use honeydew::song::{ChannelKind, Song, SynthKind};
use honeydew_audio::device::AudioRenderer;
use honeydew_audio::sampler as s;

fn wav(x: &[[f32; 2]]) -> Vec<u8> {
    let data: Vec<u8> = (x.iter().flatten())
        .flat_map(|v| ((v.clamp(-1.0, 1.0) * 32_000.0) as i16).to_le_bytes())
        .collect();
    let mut b = b"RIFF".to_vec();
    b.extend((36 + data.len() as u32).to_le_bytes());
    b.extend(b"WAVEfmt \x10\0\0\0\x01\0\x02\0");
    b.extend(48_000_u32.to_le_bytes());
    b.extend(192_000_u32.to_le_bytes());
    b.extend(b"\x04\0\x10\0data");
    b.extend((data.len() as u32).to_le_bytes());
    b.extend(data);
    b
}

/// Three seconds: a saw at the middle C, or crackling noise through a moving band, each side its own.
fn sound(kind: &str) -> Vec<[f32; 2]> {
    let mut seed = 1_u32;
    let mut noise = move || {
        seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        (seed >> 16) as f32 / 32_767.5 - 1.0
    };
    let mut low = [[0.0_f32; 2]; 2];
    let mut ring = 0.0;
    (0..144_000)
        .map(|n| {
            let t = n as f32 / 48_000.0;
            if kind == "saw" {
                let v: f32 = (1..70)
                    .map(|h| (std::f32::consts::TAU * 261.626 * h as f32 * t).sin() / h as f32)
                    .sum();
                return [0.3 * v; 2];
            }
            if n % 2311 == 0 {
                ring = 1.0;
            }
            ring *= 0.9985;
            let hz = 1500.0 * (1.5 * (std::f32::consts::TAU * 0.7 * t).sin()).exp2();
            let g = 2.0 * (std::f32::consts::PI * hz / 48_000.0).sin();
            std::array::from_fn(|c| {
                let x = noise() * (0.15 + ring);
                let [a, b] = low[c];
                let high = x - a - 0.25 * b;
                let b = b + g * high;
                low[c] = [a + g * b, b];
                0.35 * b + 0.15 * x
            })
        })
        .collect()
}

fn main() {
    let folder = std::env::args().nth(1).expect("a folder");
    let write = |name: &str, x: Vec<f32>| {
        let b: Vec<u8> = x.iter().flat_map(|v| v.to_le_bytes()).collect();
        std::fs::write(format!("{folder}/{name}.st"), b).unwrap();
    };
    let at = |k: usize| (s::MODE, k as f32 / 4.0);
    for kind in ["saw", "tex"] {
        let x = sound(kind);
        write(
            &format!("{kind}_original"),
            x.iter().flatten().copied().collect(),
        );
        let bytes = wav(&x);
        let ways: [(&str, Vec<(usize, f32)>); 10] = [
            ("repitch", vec![at(0)]),
            ("cycles_stand", vec![at(1), (s::C_POSITION, 0.4)]),
            ("cycles_go", vec![at(1), (s::C_SCAN, 0.75)]),
            ("spectral_stand", vec![at(3), (s::X_POSITION, 0.4)]),
            ("spectral_go", vec![at(3), (s::X_SCAN, 0.75)]),
            (
                "spectral_best_go",
                vec![at(3), (s::X_SCAN, 0.75), (s::CHARACTER, 1.0)],
            ),
            ("grains_start", vec![at(4), (s::G_POSITION, 0.4)]),
            (
                "grains_go",
                vec![at(4), (s::G_SCAN, 0.75), (s::G_SPREAD, 0.0)],
            ),
            (
                "grains_tiny",
                vec![
                    at(4),
                    (s::G_POSITION, 0.4),
                    (s::G_SPREAD, 0.0),
                    (s::G_SIZE, 0.0),
                    (s::DENSITY, 1.0),
                    (s::G_TIMING, 0.0),
                ],
            ),
            (
                "grains_tiny_up",
                vec![
                    at(4),
                    (s::G_POSITION, 0.4),
                    (s::G_SPREAD, 0.0),
                    (s::G_SIZE, 0.0),
                    (s::DENSITY, 1.0),
                    (s::G_TIMING, 0.0),
                ],
            ),
        ];
        for (name, set) in ways {
            let mut song = Song::default();
            song.add_channel(ChannelKind::Synth(SynthKind::Sampler));
            let module = &mut song.channels[1].rack.modules[0];
            let path = b"@L@\0tone.wav";
            let mut cstm = b"PATH".to_vec();
            cstm.extend((4 + path.len() as u32).to_le_bytes());
            cstm.extend((path.len() as u32).to_le_bytes());
            cstm.extend(path);
            module.file.custom_data = Some(cstm);
            set.iter().for_each(|&(k, v)| module.params[k] = v);
            let mut cache = SampleCache::default();
            cache.load(&song, &|_| Some(bytes.clone()));
            let mut engine = SongAudioEngine::with_samples(&song, 48_000.0, &cache).unwrap();
            let key = if name.ends_with("up") { 72 } else { 60 };
            engine.note_on(1, key, 1.0);
            let mut out = vec![0.0; 256 * 2];
            let mut all = Vec::new();
            for _ in 0..500 {
                engine.render(&mut out, 2);
                all.extend(&out);
            }
            write(&format!("{kind}_{name}"), all);
        }
    }
}
