//! Is every hit of an FM lead the same? One key in sixteenths, the phase's RAND at 0.
//! `cargo run --profile test --example klang3 -- <folder>`; mono f32 at 48 kHz, a hit every 5120 samples.
use honeydew::audio_engine::SongAudioEngine;
use honeydew::song::mods::{self, ModKind, ModSource};
use honeydew::song::{ChannelKind, Song};
use honeydew_audio::device::AudioRenderer;
use honeydew_audio::{fm_tone as t, wavetable_osc as w};

fn main() {
    let folder = std::env::args().nth(1).expect("a folder");
    // The gap between two notes in blocks of 128 (2.7 ms), the ratio's place, whether FM is on.
    for gap in [2, 8, 20, 30] {
        for (name, ratio) in [
            ("off", None),
            ("1", Some(13)),
            ("3", Some(16)),
            ("3.5", Some(17)),
        ] {
            let mut song = Song::default();
            song.add_channel(ChannelKind::Rack);
            let ch = &mut song.channels[1];
            ch.rack.add(w::WAVETABLE_OSC);
            if let Some(ratio) = ratio {
                let mut m = ModSource::new(ModKind::Fm, &[]);
                m.params[mods::FM_AMOUNT] = 0.4;
                m.params[mods::FM_RATIO] = mods::knob_at(ratio, t::RATIOS.len());
                m.params[mods::FM_BITE] = 0.0;
                ch.file.mods.push(m);
            }
            let mut engine = SongAudioEngine::new(&song, 48_000.0).unwrap();
            let mut out = vec![0.0; 128 * 2];
            let mut all = Vec::new();
            for _ in 0..12 {
                engine.note_on(1, 58, 1.0);
                for block in 0..40 {
                    if block == 40 - gap {
                        engine.note_off(1, 58);
                    }
                    engine.render(&mut out, 2);
                    all.extend(
                        out.chunks(2)
                            .flat_map(|v| (0.5 * (v[0] + v[1])).to_le_bytes()),
                    );
                }
            }
            std::fs::write(format!("{folder}/hit_{name}_{gap}.f32"), all).unwrap();
        }
    }
}
