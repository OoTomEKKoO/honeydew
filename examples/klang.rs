//! Scratch: renders what the owner complains about, for measuring. Not kept.
use honeydew::audio_engine::SongAudioEngine;
use honeydew::song::mods::{self, ModKind, ModSource, ModTarget};
use honeydew::song::{AutomationTarget, ChannelKind, Song, TableData};
use honeydew_audio::device::AudioRenderer;
use honeydew_audio::{filter as f, fm_tone as t, wavetable_osc as w};
const SR: f32 = 48_000.0;
fn base(pos: f32) -> (Song, i32) {
    let mut song = Song {
        tempo_bpm: 145.0,
        ..Song::default()
    };
    song.add_channel(ChannelKind::Rack);
    let id = song.channels[1].rack.add(w::WAVETABLE_OSC);
    song.channels[1].rack.get_mut(id).unwrap().params[w::POSITION] = pos;
    (song, id)
}
fn save(name: &str, song: &Song, key: u8, on: usize, total: usize, block: usize, repeat: usize) {
    let mut e = SongAudioEngine::new(song, SR).unwrap();
    let mut out = vec![0.0; block * 2];
    let mut mono: Vec<f32> = Vec::new();
    // Settle, so that a first note is as any other.
    for _ in 0..(9600 / block) {
        e.render(&mut out, 2);
    }
    for _ in 0..repeat {
        e.note_on(1, key, 1.0);
        let mut n = 0;
        let mut down = true;
        while n < total {
            if down && n >= on {
                e.note_off(1, key);
                down = false;
            }
            e.render(&mut out, 2);
            mono.extend(out.chunks(2).map(|c| 0.5 * (c[0] + c[1])));
            n += block;
        }
    }
    let b: Vec<u8> = mono.iter().flat_map(|v| v.to_le_bytes()).collect();
    std::fs::write(
        format!("{}/{name}.f32", std::env::args().nth(1).unwrap()),
        b,
    )
    .unwrap();
}
fn main() {
    for (n, key) in [("saw29", 29), ("saw33", 33), ("saw45", 45), ("saw69", 69)] {
        save(n, &base(0.5).0, key, 48000, 48000, 256, 1);
    }
    // Psy bass: a saw, LADDER, the bar's ENVELOPE on CUTOFF, against the filter's own.
    for own in [false, true] {
        for block in [16, 128, 256, 512, 1024] {
            let (mut song, _) = base(0.5);
            let ch = &mut song.channels[1];
            let id = ch.rack.add(f::FILTER);
            let p = &mut ch.rack.get_mut(id).unwrap().params;
            p[f::CHARACTER] = 0.5;
            p[f::CUTOFF] = 0.25;
            p[f::RESO] = 0.2;
            let to = ch.id;
            if own {
                p[f::ENV_AMOUNT] = 1.0;
                p[f::ATTACK] = 0.0;
                p[f::DECAY] = 0.48;
                p[f::SUSTAIN] = 0.0;
            } else {
                let mut m = ModSource::new(ModKind::Envelope, &[]);
                m.params[mods::RATE] = 0.0;
                m.params[mods::SKEW] = 0.36;
                m.params[mods::SUSTAIN] = 0.0;
                m.targets.push(ModTarget {
                    channel: to,
                    target: AutomationTarget {
                        instance_id: id,
                        param: f::CUTOFF as i32,
                    },
                    depth: 0.5,
                });
                ch.file.mods.push(m);
            }
            save(
                &format!("psy_{own}_{block}"),
                &song,
                29,
                4096,
                5120,
                block,
                8,
            );
        }
    }
    // FM: the carrier over the tone, by table, amount, ratio, wave.
    #[allow(clippy::type_complexity)]
    let tables: Vec<(String, Option<Vec<Vec<f32>>>, f32)> =
        [("sine", 0.0), ("saw", 0.5), ("square", 0.75)]
            .map(|(n, p)| (n.to_owned(), None, p))
            .into_iter()
            .chain([3u64, 17, 40, 77].map(|s| {
                let (n, c) = honeydew_audio::wavetable_factory::random_table(s, None);
                (n.replace(' ', "_"), Some(c), 0.7)
            }))
            .collect();
    for (name, table, pos) in &tables {
        for amount in [0.0, 0.1, 0.3, 0.6, 1.0] {
            for (rn, ratio) in [("1", 13), ("3", 16), ("7", 21)] {
                for wave in [0, 2] {
                    let (mut song, id) = base(*pos);
                    let ch = &mut song.channels[1];
                    if let Some(c) = table {
                        let m = ch.rack.get_mut(id).unwrap();
                        m.params[w::TABLE] = 1.0;
                        m.file.tables[0] = TableData::new(
                            name,
                            c[0].len(),
                            honeydew_audio::wavetable::quantize(c),
                        );
                    }
                    let mut m = ModSource::new(ModKind::Fm, &[]);
                    m.params[mods::FM_AMOUNT] = amount;
                    m.params[mods::FM_RATIO] = ratio as f32 / (t::RATIOS.len() - 1) as f32;
                    m.params[mods::FM_BITE] = 0.0;
                    m.picks[mods::SHAPE] = wave;
                    ch.file.mods.push(m);
                    save(
                        &format!("fm_{name}_{amount}_{rn}_{wave}"),
                        &song,
                        45,
                        24576,
                        24576,
                        256,
                        1,
                    );
                }
            }
        }
    }
    // Sixty dice.
    for s in 0..60u64 {
        let (n, c) = honeydew_audio::wavetable_factory::random_table(s * 7919 + 5, None);
        let b: Vec<u8> = c.iter().flatten().flat_map(|v| v.to_le_bytes()).collect();
        std::fs::write(
            format!(
                "{}/dice_{s:02}_{}.tab",
                std::env::args().nth(1).unwrap(),
                n.replace(' ', "_")
            ),
            b,
        )
        .unwrap();
    }
}
