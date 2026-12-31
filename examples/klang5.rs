//! Does FM's tone stand in the same phase to the osc it bends? Hits in every way to play, and a long note.
//! `cargo run --profile test --example klang5 -- <folder>`; mono f32 at 48 kHz, a hit every 5120 samples.
use honeydew::audio_engine::SongAudioEngine;
use honeydew::song::mods::{self, ModKind, ModSource};
use honeydew::song::{ChannelKind, Song};
use honeydew_audio::device::AudioRenderer;
use honeydew_audio::{fm_tone as t, wavetable_osc as w};

fn main() {
    let folder = std::env::args().nth(1).expect("a folder");
    let mono = (w::PLAY, 0.5);
    #[allow(clippy::type_complexity)]
    let ways: [(&str, Vec<(usize, f32)>, bool); 8] = [
        ("poly", vec![], false),
        ("poly_overlap", vec![], true),
        ("mono", vec![mono], false),
        ("mono_overlap", vec![mono], true),
        ("mono_glide", vec![mono, (w::GLIDE, 0.4)], true),
        ("fine", vec![(w::FINE, 0.55)], false),
        ("drift", vec![(w::DRIFT, 0.3)], false),
        (
            "unison",
            vec![(w::UNISON, 2.0 / 7.0), (w::DETUNE, 0.2)],
            false,
        ),
    ];
    for (name, set, overlap) in ways {
        for fm in [false, true] {
            for long in [false, true] {
                let mut song = Song::default();
                song.add_channel(ChannelKind::Rack);
                let ch = &mut song.channels[1];
                let id = ch.rack.add(w::WAVETABLE_OSC);
                let osc = ch.rack.get_mut(id).unwrap();
                set.iter().for_each(|&(k, v)| osc.params[k] = v);
                if fm {
                    let mut m = ModSource::new(ModKind::Fm, &[]);
                    m.params[mods::FM_AMOUNT] = 0.4;
                    m.params[mods::FM_RATIO] = mods::knob_at(13, t::RATIOS.len());
                    m.params[mods::FM_BITE] = 0.0;
                    ch.file.mods.push(m);
                }
                let mut engine = SongAudioEngine::new(&song, 48_000.0).unwrap();
                let mut out = vec![0.0; 128 * 2];
                let mut all = Vec::new();
                let mut last = None;
                // Two keys by turns, so that every other hit is the same.
                for hit in 0..if long { 1 } else { 16 } {
                    let key = if hit % 2 == 0 { 58 } else { 61 };
                    engine.note_on(1, key, 1.0);
                    for block in 0..if long { 1500 } else { 40 } {
                        if !long && !overlap && block == 32 {
                            engine.note_off(1, key);
                        }
                        if overlap
                            && block == 4
                            && let Some(old) = last
                        {
                            engine.note_off(1, old);
                        }
                        engine.render(&mut out, 2);
                        all.extend(
                            out.chunks(2)
                                .flat_map(|v| (0.5 * (v[0] + v[1])).to_le_bytes()),
                        );
                    }
                    last = Some(key);
                }
                let name = format!("{folder}/{name}_{}_{}.f32", u8::from(fm), u8::from(long));
                std::fs::write(name, all).unwrap();
            }
        }
    }
}
