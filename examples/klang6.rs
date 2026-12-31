//! The "today" side of the listening page (`tools/fork/klang/neu.py`): the app's own engine, and those of the new ideas that
//! can be heard by setting it otherwise. `cargo run --profile test --example klang6 -- <folder>`; the folder holds
//! `tex.wav`, `texl.wav`, `texr.wav`, and gets stereo f32 at 48 kHz.
use honeydew::audio_engine::SongAudioEngine;
use honeydew::sample_cache::SampleCache;
use honeydew::song::mods::{self, ModKind, ModSource, ModTarget};
use honeydew::song::{AutomationTarget, ChannelKind, Song, SynthKind, TableData};
use honeydew_audio::device::AudioRenderer;
use honeydew_audio::{filter as f, fm_tone as t, sampler as s, wavetable_osc as w};

type Set = Vec<(usize, f32)>;
/// A sixteenth at 144.2 beats a minute, in frames.
const STEP: usize = 4992;
/// As in neu.py.
const PHASES: [f32; 7] = [0.986, 0.856, 0.305, 0.0, 0.232, 0.821, 0.231];
const LEAD: [u8; 16] = [
    53, 53, 65, 53, 56, 53, 65, 54, 53, 53, 60, 53, 58, 56, 54, 53,
];

#[derive(Clone, Default)]
struct Patch {
    osc: Set,
    table: Option<Vec<Vec<f32>>>,
    filter: Option<Set>,
    /// AMOUNT, the place of the ratio, the wave.
    fm: Option<(f32, usize, usize)>,
    /// An envelope or a swing on a knob of the osc or the filter: decay, depth.
    moves: Option<(bool, usize, f32, f32)>,
    block: usize,
}

impl Patch {
    fn song(&self) -> Song {
        let mut song = Song {
            tempo_bpm: 144.0,
            ..Song::default()
        };
        song.add_channel(ChannelKind::Rack);
        let ch = &mut song.channels[1];
        let osc = ch.rack.add(w::WAVETABLE_OSC);
        let m = ch.rack.get_mut(osc).unwrap();
        self.osc.iter().for_each(|&(k, v)| m.params[k] = v);
        if let Some(c) = &self.table {
            m.params[w::TABLE] = 1.0;
            m.file.tables[0] =
                TableData::new("x", c[0].len(), honeydew_audio::wavetable::quantize(c));
        }
        let mut on = osc;
        if let Some(set) = &self.filter {
            on = ch.rack.add(f::FILTER);
            let p = &mut ch.rack.get_mut(on).unwrap().params;
            set.iter().for_each(|&(k, v)| p[k] = v);
        }
        if let Some((amount, ratio, wave)) = self.fm {
            let mut m = ModSource::new(ModKind::Fm, &[]);
            m.params[mods::FM_AMOUNT] = amount;
            m.params[mods::FM_RATIO] = mods::knob_at(ratio, t::RATIOS.len());
            m.params[mods::FM_BITE] = 0.0;
            m.picks[mods::SHAPE] = wave as _;
            ch.file.mods.push(m);
        }
        if let Some((filter, param, decay, depth)) = self.moves {
            let mut m = ModSource::new(ModKind::Envelope, &[]);
            (
                m.params[mods::RATE],
                m.params[mods::SKEW],
                m.params[mods::SUSTAIN],
            ) = (0.0, decay, 0.0);
            let target = AutomationTarget {
                instance_id: if filter { on } else { osc },
                param: param as i32,
            };
            m.targets.push(ModTarget {
                channel: ch.id,
                target,
                depth,
            });
            ch.file.mods.push(m);
        }
        song
    }

    /// Keys one after the other, `step` frames each, held for `gate` of it; 0 is a rest.
    fn play(&self, keys: &[u8], step: usize, gate: f32) -> Vec<f32> {
        let mut e = SongAudioEngine::new(&self.song(), 48_000.0).unwrap();
        run(&mut e, keys, step, gate, self.block.max(16))
    }
}

fn run(e: &mut SongAudioEngine, keys: &[u8], step: usize, gate: f32, block: usize) -> Vec<f32> {
    let mut all = Vec::new();
    let mut out = vec![0.0; 9600 * 2];
    e.render(&mut out, 2);
    for &key in keys {
        if key > 0 {
            e.note_on(1, key, 1.0);
        }
        let (mut n, mut down) = (0, key > 0);
        while n < step {
            if down && n as f32 >= gate * step as f32 {
                e.note_off(1, key);
                down = false;
            }
            let many = block.min(step - n);
            let mut out = vec![0.0; many * 2];
            e.render(&mut out, 2);
            all.extend(out);
            n += many;
        }
    }
    all
}

fn sampler(
    bytes: &[u8],
    set: &[(usize, f32)],
    keys: &[u8],
    step: usize,
    lfo: Option<(usize, f32)>,
) -> Vec<f32> {
    let mut song = Song {
        tempo_bpm: 144.0,
        ..Song::default()
    };
    song.add_channel(ChannelKind::Synth(SynthKind::Sampler));
    let ch = &mut song.channels[1];
    let to = ch.id;
    let module = &mut ch.rack.modules[0];
    let path = b"@L@\0tone.wav";
    let mut cstm = b"PATH".to_vec();
    cstm.extend((4 + path.len() as u32).to_le_bytes());
    cstm.extend((path.len() as u32).to_le_bytes());
    cstm.extend(path);
    module.file.custom_data = Some(cstm);
    set.iter().for_each(|&(k, v)| module.params[k] = v);
    let id = module.instance_id;
    if let Some((param, depth)) = lfo {
        let mut m = ModSource::new(ModKind::Lfo, &[]);
        m.picks[mods::STARTS] = 1;
        m.params[mods::RATE] = mods::knob_at(3, mods::RATES.len());
        let target = AutomationTarget {
            instance_id: id,
            param: param as i32,
        };
        m.targets.push(ModTarget {
            channel: to,
            target,
            depth,
        });
        ch.file.mods.push(m);
    }
    let mut cache = SampleCache::default();
    cache.load(&song, &|_| Some(bytes.to_vec()));
    let mut e = SongAudioEngine::with_samples(&song, 48_000.0, &cache).unwrap();
    run(&mut e, keys, step, 0.95, 128)
}

/// The third page: what the first left open. Runs alone with `three` after the folder.
fn three(put: &dyn Fn(&str, Vec<f32>), read: &dyn Fn(&str) -> Vec<u8>) {
    // An envelope of the MOD bar on CUTOFF, on a lead whose filter does all the work.
    let keys = [53, 0, 53, 65, 0, 56, 0, 53, 60, 0, 58, 0, 56, 53, 0, 51].repeat(2);
    let q = Patch {
        osc: vec![
            (w::POSITION, 0.5),
            (w::SUSTAIN, 1.0),
            (w::RELEASE, 0.2),
            (w::ATTACK, 0.0),
        ],
        filter: Some(vec![(f::CHARACTER, 0.5), (f::CUTOFF, 0.36), (f::RESO, 0.4)]),
        moves: Some((true, f::CUTOFF, 0.36, 0.62)),
        ..Patch::default()
    };
    // `first`: how long the first step of a note is, so that the envelope stands at its top for so long.
    let play = |block: usize, first: usize| {
        let mut e = SongAudioEngine::new(&q.song(), 48_000.0).unwrap();
        let mut all = Vec::new();
        let mut render = |e: &mut SongAudioEngine, n: usize| {
            let mut out = vec![0.0; n * 2];
            e.render(&mut out, 2);
            all.extend(out);
        };
        for &key in &keys {
            if key > 0 {
                e.note_on(1, key, 1.0);
            }
            let (mut n, mut down) = (0, key > 0);
            while n < STEP {
                if down && n as f32 >= 0.85 * STEP as f32 {
                    e.note_off(1, key);
                    down = false;
                }
                let many = if n == 0 { first } else { block }.min(STEP - n);
                render(&mut e, many);
                n += many;
            }
        }
        all
    };
    put("steps3_old", play(512, 512));
    put("steps3_new", play(16, 16));
    put("steps3_punch", play(16, 480));
    // CYCLES with one turn for both sides, as today, and with one for each; nothing moves by itself.
    let mode = (s::MODE, 1.0 / 4.0);
    let keys = [41, 41, 53, 41, 44, 41, 48, 46].repeat(2);
    let side = |name: &str, place: f32, more: &[(usize, f32)]| {
        let set = [&[mode, (s::C_POSITION, place)][..], more].concat();
        sampler(&read(name), &set, &keys, 2 * STEP, None)
    };
    for (name, place) in [("turns3", 0.3), ("turns3b", 0.62)] {
        put(&format!("{name}_old"), side("tex", place, &[]));
        let alone = [(s::C_WIDTH, 0.0)];
        let (a, b) = (side("texl", place, &alone), side("texr", place, &alone));
        let both = a.chunks(2).zip(b.chunks(2));
        put(
            &format!("{name}_new"),
            both.flat_map(|(a, b)| [a[0], b[0]]).collect(),
        );
    }
}

fn main() {
    let folder = std::env::args().nth(1).expect("a folder");
    let put = |name: &str, x: Vec<f32>| {
        let b: Vec<u8> = x.iter().flat_map(|v| v.to_le_bytes()).collect();
        std::fs::write(format!("{folder}/{name}.st"), b).unwrap();
    };
    if std::env::args().nth(2).as_deref() == Some("three") {
        return three(&put, &|name| {
            std::fs::read(format!("{folder}/{name}.wav")).unwrap()
        });
    }
    let twice = [LEAD, LEAD].concat();
    let short = |more: &[(usize, f32)]| -> Set {
        [
            &[
                (w::DECAY, 0.62),
                (w::SUSTAIN, 0.0),
                (w::RELEASE, 0.35),
                (w::ATTACK, 0.0),
            ][..],
            more,
        ]
        .concat()
    };
    let p = Patch {
        block: 128,
        ..Patch::default()
    };
    // FM.
    let hits = Patch {
        osc: short(&[]),
        fm: Some((0.5, 13, 0)),
        ..p.clone()
    };
    put("hits", hits.play(&[45; 24], STEP, 0.9));
    for (name, fine) in [("fine_old", 0.55), ("fine_new", 0.5)] {
        put(
            name,
            Patch {
                osc: vec![(w::FINE, fine)],
                fm: Some((0.4, 13, 0)),
                ..p.clone()
            }
            .play(&[45], 230_000, 0.95),
        );
    }
    let lead = |amount, ratio, wave| Patch {
        osc: short(&[]),
        fm: Some((amount, ratio, wave)),
        ..p.clone()
    };
    put("fmsaw", lead(0.3, 13, 2).play(&twice, STEP, 0.8));
    put("fmtab", lead(0.5, 13, 2).play(&twice, STEP, 0.8));
    let osc = short(&[(w::UNISON, 6.0 / 7.0), (w::DETUNE, 0.25), (w::SPREAD, 1.0)]);
    put(
        "fmuni",
        Patch {
            osc,
            fm: Some((0.5, 13, 0)),
            ..p.clone()
        }
        .play(&twice, STEP, 0.8),
    );
    put("fmsin", lead(0.5, 15, 0).play(&twice, STEP, 0.8));
    // Many voices: each hit by an engine of its own, so that every one is the same.
    let uni = |rand| {
        short(&[
            (w::POSITION, 0.5),
            (w::UNISON, 6.0 / 7.0),
            (w::DETUNE, 0.3),
            (w::SPREAD, 1.0),
            (w::RAND, rand),
        ])
    };
    for (name, rand) in [("uni_old", 0.0), ("uni_new", 1.0)] {
        let one = |key| {
            Patch {
                osc: uni(rand),
                ..p.clone()
            }
            .play(&[key], 2 * STEP, 0.9)
        };
        put(
            name,
            [
                53, 53, 56, 53, 60, 58, 53, 51, 53, 53, 65, 53, 61, 60, 56, 53,
            ]
            .iter()
            .flat_map(|&k| one(k))
            .collect(),
        );
    }
    let long = [41_u8, 44, 48, 41];
    let sync = |x: f32| {
        vec![
            (w::WARP1_MODE, 4.0 / 32.0),
            (w::WARP1_AMOUNT, x),
            (w::RELEASE, 0.6),
        ]
    };
    let set = [
        sync(0.3),
        vec![
            (w::POSITION, 0.5),
            (w::UNISON, 6.0 / 7.0),
            (w::DETUNE, 0.3),
            (w::SPREAD, 1.0),
            (w::RAND, 1.0),
        ],
    ]
    .concat();
    put(
        "wide_old",
        Patch {
            osc: set,
            ..p.clone()
        }
        .play(&long, 48_000, 0.95),
    );
    let mut sum = vec![0.0_f32; 48_000 * 4 * 2];
    #[allow(clippy::needless_range_loop)]
    for k in 0..7 {
        let x = k as f32 / 3.0 - 1.0;
        let set = [
            sync(0.3 + 0.16 * x),
            vec![
                (w::POSITION, 0.5 + 0.22 * x),
                (w::FINE, 0.5 + 0.045 * x),
                (w::PHASE, PHASES[k]),
                (w::PAN, 0.5 + 0.5 * if k % 2 == 0 { x } else { -x }),
            ],
        ]
        .concat();
        let one = Patch {
            osc: set,
            ..p.clone()
        }
        .play(&long, 48_000, 0.95);
        sum.iter_mut().zip(one).for_each(|(a, b)| *a += 0.38 * b);
    }
    put("wide_new", sum);
    // The plain wave, the start of the note.
    put(
        "saw",
        Patch {
            osc: short(&[(w::POSITION, 0.5)]),
            ..p.clone()
        }
        .play(&[29, 29, 41, 29, 32, 29, 41, 30], 2 * STEP, 0.9),
    );
    for (name, a) in [("att_old", 0.163), ("att_new", 0.0)] {
        put(
            name,
            Patch {
                osc: short(&[(w::POSITION, 0.5), (w::ATTACK, a), (w::DECAY, 0.5)]),
                ..p.clone()
            }
            .play(&twice, STEP, 0.8),
        );
    }
    // Tables: four throws of today, and those neu.py made.
    let sweep = |c| {
        let osc = vec![(w::POSITION, 0.0), (w::RELEASE, 0.4)];
        Patch {
            osc,
            table: Some(c),
            moves: Some((false, w::POSITION, 0.88, 1.0)),
            ..p.clone()
        }
        .play(&[41], 62_000, 0.95)
    };
    let dice = |k: u64| honeydew_audio::wavetable_factory::random_table(k * 7919 + 5, None).1;
    put(
        "dice_old",
        [3, 11, 24, 38, 47]
            .iter()
            .flat_map(|&k| sweep(dice(k)))
            .collect(),
    );
    for name in ["dice", "wild", "bent"] {
        let Ok(b) = std::fs::read(format!("{folder}/{name}.tab")) else {
            continue;
        };
        let x: Vec<f32> = b
            .as_chunks::<4>()
            .0
            .iter()
            .map(|&c| f32::from_le_bytes(c))
            .collect();
        let tables = x.chunks(1024).map(<[f32]>::to_vec).collect::<Vec<_>>();
        put(
            &format!("{name}_new"),
            tables.chunks(32).flat_map(|c| sweep(c.to_vec())).collect(),
        );
    }
    let bend = vec![(w::POSITION, 0.5), (w::WARP1_MODE, 8.0 / 32.0)];
    put(
        "bent_old",
        (0..3)
            .flat_map(|_| {
                Patch {
                    osc: bend.clone(),
                    moves: Some((false, w::WARP1_AMOUNT, 0.88, 1.0)),
                    ..p.clone()
                }
                .play(&[41], 62_000, 0.95)
            })
            .collect(),
    );
    // The filter: a psy bass between the kicks.
    let bass = [0_u8, 29, 29, 29].repeat(8);
    let flt = |c: f32, cut, reso, amount, decay| {
        vec![
            (f::CHARACTER, c / 4.0),
            (f::CUTOFF, cut),
            (f::RESO, reso),
            (f::ENV_AMOUNT, amount),
            (f::ATTACK, 0.0),
            (f::DECAY, decay),
            (f::SUSTAIN, 0.0),
        ]
    };
    let osc = short(&[(w::POSITION, 0.5), (w::DECAY, 0.66), (w::RELEASE, 0.2)]);
    let on = |set| Patch {
        osc: osc.clone(),
        filter: Some(set),
        ..p.clone()
    };
    let hot = |c, cut, reso, amount, decay| {
        [flt(c, cut, reso, amount, decay), vec![(f::DRIVE, 0.45)]].concat()
    };
    put(
        "psy",
        on(hot(2.0, 0.3, 0.25, 0.85, 0.5)).play(&bass, STEP, 0.7),
    );
    put(
        "fat",
        on(flt(0.0, 0.3, 0.8, 0.75, 0.5)).play(&bass, STEP, 0.7),
    );
    put(
        "sat",
        on(hot(2.0, 0.42, 0.45, 0.5, 0.6)).play(&bass, STEP, 0.7),
    );
    put(
        "range",
        on(hot(2.0, 0.0, 0.35, 1.0, 0.45)).play(&bass, STEP, 0.7),
    );
    let acid = [
        29_u8, 29, 41, 32, 29, 44, 41, 30, 29, 41, 29, 53, 41, 32, 30, 41,
    ]
    .repeat(2);
    put(
        "acid",
        on(hot(3.0, 0.25, 0.85, 0.85, 0.58)).play(&acid, STEP, 0.7),
    );
    for (name, block) in [("steps_old", 512), ("steps_new", 16)] {
        let set = vec![(f::CHARACTER, 0.5), (f::CUTOFF, 0.18), (f::RESO, 0.5)];
        let q = Patch {
            osc: osc.clone(),
            filter: Some(set),
            moves: Some((true, f::CUTOFF, 0.3, 0.75)),
            block,
            ..p.clone()
        };
        put(name, q.play(&bass, STEP, 0.7));
    }
    // The Sampler.
    let read = |name: &str| std::fs::read(format!("{folder}/{name}.wav")).unwrap();
    let (tex, l, r) = (read("tex"), read("texl"), read("texr"));
    let at = |k: usize| (s::MODE, k as f32 / 4.0);
    let still = |more: &[(usize, f32)]| {
        [
            &[
                at(4),
                (s::G_POSITION, 0.3),
                (s::G_SCAN, 0.62),
                (s::G_SPREAD, 0.0),
            ][..],
            more,
        ]
        .concat()
    };
    let five = [60_u8];
    put("gran_old", sampler(&tex, &still(&[]), &five, 240_000, None));
    // Twenty grains of 71 ms a second, or eighty of them.
    put(
        "gran_new",
        sampler(
            &tex,
            &still(&[(s::DENSITY, 0.8), (s::G_TIMING, 0.0)]),
            &five,
            240_000,
            None,
        ),
    );
    let tiny = still(&[(s::G_SIZE, 0.0), (s::DENSITY, 1.0), (s::G_TIMING, 0.0)]);
    put(
        "tone_old",
        sampler(
            &tex,
            &tiny,
            &[60, 60, 67, 60, 63, 65, 60, 58],
            2 * STEP * 3 / 2,
            None,
        ),
    );
    put(
        "formant_old",
        sampler(&tex, &tiny, &[60], 240_000, Some((s::SEMI, 0.4))),
    );
    put(
        "spec",
        sampler(&tex, &[at(3), (s::X_POSITION, 0.3)], &five, 240_000, None),
    );
    put(
        "turns_old",
        sampler(&tex, &[at(1), (s::C_POSITION, 0.3)], &[41], 240_000, None),
    );
    let side = |x: &[u8]| {
        sampler(
            x,
            &[at(1), (s::C_POSITION, 0.3), (s::C_WIDTH, 0.0)],
            &[41],
            240_000,
            Some((s::C_POSITION, 0.2)),
        )
    };
    let (a, b) = (side(&l), side(&r));
    put(
        "turns_new",
        a.chunks(2)
            .zip(b.chunks(2))
            .flat_map(|(a, b)| [a[0], b[0]])
            .collect(),
    );
    // How loud a chord gets.
    let mut e = SongAudioEngine::new(
        &Patch {
            osc: uni(1.0)
                .into_iter()
                .chain([(w::SUSTAIN, 0.8), (w::RELEASE, 0.5)])
                .collect(),
            ..p.clone()
        }
        .song(),
        48_000.0,
    )
    .unwrap();
    let mut chord = Vec::new();
    for keys in [
        [41_u8, 48, 53, 56],
        [37, 44, 53, 56],
        [44, 51, 56, 60],
        [39, 46, 55, 58],
    ] {
        keys.iter().for_each(|&k| e.note_on(1, k, 1.0));
        chord.extend(run(&mut e, &[0], 52_000, 1.0, 128));
        keys.iter().for_each(|&k| e.note_off(1, k));
        chord.extend(run(&mut e, &[0], 2_000, 1.0, 128));
    }
    put("chord", chord);
}
