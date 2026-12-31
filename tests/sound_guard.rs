//! Guards the sound the owner called the one to keep (`STAENDE.md`, the sound reference `2bc7d7e`, 31.12.): scenes of the
//! Wavetable Osc with FM, Filter One, the Sampler and the envelopes are played by the real engine, and how loud each band
//! is in each part of the scene is held against what that state gave (`tests/fixtures/sound/reference.txt`).
//!
//! It is no rule against new sounds, only against changing these unheard. If one is to change, the owner hears it first
//! (`tools/fork/klang/`); then `SOUND_GUARD=write cargo test --test sound_guard` writes the scenes anew.

use honeydew::audio_engine::SongAudioEngine;
use honeydew::params::module_spec;
use honeydew::sample_cache::SampleCache;
use honeydew::song::mods::{self, ModKind, ModSource, ModTarget};
use honeydew::song::{AutomationTarget, ChannelKind, Song};
use honeydew_audio::device::AudioRenderer;
use honeydew_audio::{filter as f, fm_tone, sampler, wavetable_osc as w};

const RATE: f32 = 48_000.0;
/// How far a band may be from the reference, dB: what another machine's sine makes of it, and no more.
const NEAR: f32 = 0.35;
/// Bands this far under the loudest of the scene are not looked at.
const DEEP: f32 = 55.0;
/// Of a part of a scene, in frames, and its bands: two an octave.
const PART: usize = 4096;
const BANDS: usize = 18;

/// A module by its id, and what is set on it, by the names of its params: a number, or the item of a list.
type Module = (u16, &'static str);

struct Scene {
    name: &'static str,
    rack: Vec<Module>,
    mods: Vec<ModSource>,
    keys: Vec<&'static [u8]>,
    step: usize,
}

fn set(module: &mut honeydew::song::ModuleInstance, sets: &str) {
    let spec = module_spec(module.type_id).unwrap();
    for one in sets.split(',').filter(|s| !s.is_empty()) {
        let (name, v) = one.split_once('=').unwrap();
        let p = (spec.params.iter())
            .position(|p| p.name.eq_ignore_ascii_case(name))
            .unwrap_or_else(|| panic!("no param {name}"));
        let items = spec.params[p].kind.items();
        module.params[p] = match items.iter().position(|i| i.eq_ignore_ascii_case(v)) {
            Some(i) => i as f32 / (items.len() - 1) as f32,
            None => v.parse().unwrap_or_else(|_| panic!("{name}={v}")),
        };
    }
}

/// Two seconds in stereo: a saw that opens, noise beside it, and a knock each half second.
fn sound() -> Vec<u8> {
    let mut seed = 7_u32;
    let mut low = 0.0_f32;
    let n = 88_200;
    let data: Vec<u8> = (0..n)
        .flat_map(|i| {
            let t = i as f32 / 44_100.0;
            let saw = 2.0 * (130.81 * t).fract() - 1.0;
            low += (0.02 + 0.3 * t / 2.0) * (saw - low);
            seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            let noise = (seed >> 16) as f32 / 32_768.0 - 1.0;
            let knock = (-(t % 0.5) * 60.0).exp() * noise;
            let sides = [
                0.45 * low + 0.05 * noise + 0.3 * knock,
                0.45 * low - 0.05 * noise + 0.2 * knock,
            ];
            sides.map(|v| ((v * 24_000.0) as i16).to_le_bytes())
        })
        .flatten()
        .collect();
    let mut bytes = b"RIFF".to_vec();
    bytes.extend((36 + data.len() as u32).to_le_bytes());
    bytes.extend(b"WAVEfmt \x10\0\0\0\x01\0\x02\0");
    bytes.extend(44_100_u32.to_le_bytes());
    bytes.extend(176_400_u32.to_le_bytes());
    bytes.extend(b"\x04\0\x10\0data");
    bytes.extend((data.len() as u32).to_le_bytes());
    bytes.extend(data);
    bytes
}

fn play(scene: &Scene) -> Vec<f32> {
    let mut song = Song {
        tempo_bpm: 144.0,
        ..Song::default()
    };
    song.add_channel(ChannelKind::Rack);
    let ch = &mut song.channels[1];
    let mut ids = Vec::new();
    for (id, sets) in &scene.rack {
        let k = ch.rack.add(*id);
        let module = ch.rack.get_mut(k).unwrap();
        set(module, sets);
        if *id == sampler::SAMPLER {
            let path = b"@L@\0tone.wav";
            let mut cstm = b"PATH".to_vec();
            cstm.extend((4 + path.len() as u32).to_le_bytes());
            cstm.extend((path.len() as u32).to_le_bytes());
            cstm.extend(path);
            module.file.custom_data = Some(cstm);
        }
        ids.push(k);
    }
    for (k, m) in scene.mods.iter().enumerate() {
        let mut m = m.clone();
        m.id = k as i32 + 1;
        // Its target's module by its place in the rack.
        for t in &mut m.targets {
            t.channel = ch.id;
            t.target.instance_id = ids[t.target.instance_id as usize];
        }
        ch.file.mods.push(m);
    }
    let mut cache = SampleCache::default();
    cache.load(&song, &|_| Some(sound()));
    let mut e = SongAudioEngine::with_samples(&song, RATE, &cache).unwrap();
    let mut out = vec![0.0; 256];
    let mut all = Vec::new();
    (0..40).for_each(|_| e.render(&mut out, 2));
    for chord in &scene.keys {
        chord.iter().for_each(|&k| e.note_on(1, k, 1.0));
        for n in (0..scene.step).step_by(128) {
            if n == scene.step * 3 / 4 / 128 * 128 {
                chord.iter().for_each(|&k| e.note_off(1, k));
            }
            e.render(&mut out, 2);
            all.extend_from_slice(&out);
        }
    }
    all
}

fn fft(re: &mut [f32], im: &mut [f32]) {
    let n = re.len();
    let mut j = 0;
    for i in 1..n {
        let mut bit = n >> 1;
        while j & bit != 0 {
            j ^= bit;
            bit >>= 1;
        }
        j |= bit;
        if i < j {
            re.swap(i, j);
            im.swap(i, j);
        }
    }
    let mut size = 2;
    while size <= n {
        for start in (0..n).step_by(size) {
            for k in 0..size / 2 {
                let (s, c) = (-std::f32::consts::TAU * k as f32 / size as f32).sin_cos();
                let (a, b) = (start + k, start + k + size / 2);
                let (x, y) = (re[b] * c - im[b] * s, re[b] * s + im[b] * c);
                (re[b], im[b]) = (re[a] - x, im[a] - y);
                (re[a], im[a]) = (re[a] + x, im[a] + y);
            }
        }
        size *= 2;
    }
}

/// How loud each band of the middle is, then of the sides, dB, part by part.
fn portrait(x: &[f32]) -> Vec<Vec<f32>> {
    let window: Vec<f32> = (0..PART)
        .map(|i| 0.5 - 0.5 * (std::f32::consts::TAU * i as f32 / PART as f32).cos())
        .collect();
    (x.as_chunks::<{ 2 * PART }>().0.iter())
        .map(|part| {
            let side = |by: f32| -> Vec<f32> {
                let mut re: Vec<f32> = (part.as_chunks::<2>().0.iter().zip(&window))
                    .map(|(v, w)| 0.5 * (v[0] + by * v[1]) * w)
                    .collect();
                let mut im = vec![0.0; PART];
                fft(&mut re, &mut im);
                let edge = |b: usize| {
                    ((40.0 * 2.0_f32.powf(b as f32 / 2.0) * PART as f32 / RATE) as usize)
                        .min(PART / 2)
                };
                (0..BANDS)
                    .map(|b| {
                        let (from, to) = (
                            if b == 0 { 1 } else { edge(b) },
                            edge(b + 1).max(edge(b) + 1),
                        );
                        let power: f32 = (from..to).map(|k| re[k] * re[k] + im[k] * im[k]).sum();
                        10.0 * (power / (PART * PART) as f32 + 1e-12).log10()
                    })
                    .collect()
            };
            let mut both = side(1.0);
            both.extend(side(-1.0));
            both
        })
        .collect()
}

fn scenes() -> Vec<Scene> {
    const LINE: [&[u8]; 6] = [&[41], &[41], &[53], &[41], &[44], &[36]];
    let chord: Vec<&'static [u8]> = vec![&[48, 55, 60], &[46, 53, 58]];
    let scene = |name, rack: Vec<Module>, mods: Vec<ModSource>| Scene {
        name,
        rack,
        mods,
        keys: LINE.to_vec(),
        step: 4992,
    };
    let osc = |sets| (w::WAVETABLE_OSC, sets);
    let filter = |sets| (f::FILTER, sets);
    let tex = |sets| (sampler::SAMPLER, sets);
    let fm = |sets: &[(usize, f32)], wave: usize| {
        let mut m = ModSource::new(ModKind::Fm, &[]);
        sets.iter().for_each(|&(k, v)| m.params[k] = v);
        m.picks[mods::SHAPE] = wave as u8;
        m
    };
    let on = |mut m: ModSource, module: i32, param: usize, depth: f32| {
        let target = AutomationTarget {
            instance_id: module,
            param: param as i32,
        };
        m.targets.push(ModTarget {
            channel: 0,
            target,
            depth,
        });
        m
    };
    let ratio = |name: &str| {
        let k = fm_tone::RATIOS.iter().position(|r| r.0 == name).unwrap();
        mods::knob_at(k, fm_tone::RATIOS.len())
    };
    let (sine, saw) = (0, 2);
    let mut old_table = fm(
        &[(mods::FM_AMOUNT, 0.4), (mods::FM_POSITION, 0.5)],
        fm_tone::TABLE,
    );
    old_table.ours = 6;
    let mut one_x = fm(&[(mods::FM_AMOUNT, 0.5)], sine);
    one_x.picks[mods::SNAP] = 0;
    let envelope = ModSource::new(ModKind::Envelope, &[]);
    let mut mseg = ModSource::new(ModKind::Curve, &[]);
    mseg.picks[mods::STARTS] = 1;
    let mut all = vec![
        scene("osc_saw", vec![osc("WT Pos=0.5")], vec![]),
        scene(
            "osc_unison",
            vec![osc("WT Pos=0.5,Unison=7,Detune=0.4,Stereo=0.8,Vary=0.5")],
            vec![],
        ),
        scene(
            "osc_pull",
            vec![osc("WT Pos=0.4,Warp 1=Pull,Warp 1 Amount=0.6")],
            vec![],
        ),
        scene(
            "osc_shift_smear",
            vec![osc(
                "WT Pos=0.6,Warp 1=Shift,Warp 1 Amount=0.4,Warp 2=Smear,Warp 2 Amount=0.5",
            )],
            vec![],
        ),
        scene(
            "osc_envelope",
            vec![osc(
                "WT Pos=0.5,Attack=0.3,Hold=0.35,Decay=0.5,Sustain=0.3,Release=0.4,Decay Skew=0.2",
            )],
            vec![],
        ),
        scene(
            "osc_mono_glide",
            vec![osc("WT Pos=0.75,Play=MONO,Glide=0.4,Sub=0.5,Drift=0.3")],
            vec![],
        ),
        scene(
            "fm_sine",
            vec![osc("")],
            vec![fm(&[(mods::FM_AMOUNT, 0.5)], sine)],
        ),
        scene(
            "fm_saw_two",
            vec![osc("WT Pos=0.25")],
            vec![fm(
                &[(mods::FM_AMOUNT, 0.35), (mods::FM_RATIO, ratio("2 : 1"))],
                saw,
            )],
        ),
        scene(
            "fm_back_bite",
            vec![osc("")],
            vec![fm(
                &[
                    (mods::FM_AMOUNT, 0.4),
                    (mods::FM_FEEDBACK, 0.8),
                    (mods::FM_BITE, 0.8),
                ],
                sine,
            )],
        ),
        scene(
            "fm_over_time",
            vec![osc("")],
            vec![fm(
                &[
                    (mods::FM_AMOUNT, 0.7),
                    (mods::FM_DECAY, 0.5),
                    (mods::FM_SUSTAIN, 0.1),
                ],
                sine,
            )],
        ),
        scene(
            "fm_unison",
            vec![osc("Unison=7,Detune=0.3")],
            vec![fm(&[(mods::FM_AMOUNT, 0.4)], sine)],
        ),
        scene("fm_vowels", vec![osc("")], vec![old_table]),
        scene("fm_one_x", vec![osc("WT Pos=0.5")], vec![one_x]),
        scene(
            "env_cutoff",
            vec![
                osc("WT Pos=0.5"),
                filter("Cutoff=0.3,Resonance=0.5,Character=Ladder"),
            ],
            vec![on(envelope, 1, f::CUTOFF, 0.5)],
        ),
        scene(
            "mseg_position",
            vec![osc("")],
            vec![on(mseg, 0, w::POSITION, 0.6)],
        ),
        scene(
            "filter_env",
            vec![
                osc("WT Pos=0.5"),
                filter(
                    "Cutoff=0.25,Resonance=0.6,Character=Acid,Env Amount=0.8,Attack=0,Decay=0.45,Sustain=0",
                ),
            ],
            vec![],
        ),
        scene(
            "filter_growl",
            vec![
                osc("WT Pos=0.5"),
                filter("Cutoff=0.45,Resonance=0.5,Growl=0.6,Growl Pitch=2 x,Key Track=0.5"),
            ],
            vec![],
        ),
        scene(
            "filter_stereo",
            vec![
                osc("WT Pos=0.5,Unison=5"),
                filter("Cutoff=0.5,Resonance=0.5,Stereo=0.6,Character=Warm,Drive=0.4"),
            ],
            vec![],
        ),
        scene(
            "filter_wide_in",
            vec![
                osc("WT Pos=0.5,Unison=5,Stereo=1"),
                filter("Cutoff=0.5,Resonance=0.5,Character=Scream,Drive=0.4"),
            ],
            vec![],
        ),
        scene(
            "filter_morph",
            vec![
                osc("WT Pos=0.5"),
                filter("Type 2=Morph,Shape=0.4,Cutoff=0.5,Resonance=0.7"),
            ],
            vec![],
        ),
    ];
    const TYPES: [(&str, &str); 14] = [
        ("low_clean", "Type=Low Pass,Character=Clean"),
        ("low_warm", "Type=Low Pass,Character=Warm"),
        ("low_ladder", "Type=Low Pass,Character=Ladder,Drive=0.5"),
        ("low_acid", "Type=Low Pass,Character=Acid,Option=3"),
        ("low_scream", "Type=Low Pass,Character=Scream,Option=1"),
        ("band", "Type=Band Pass,Character=Warm,Shape=0.25"),
        ("high", "Type=High Pass,Character=Ladder"),
        ("notch", "Type=Notch,Shape=0.25"),
        ("bell", "Type=Bell,Shape=0.8"),
        ("tilt", "Type=Tilt,Shape=0.8"),
        ("comb", "Type=Comb,Shape=0.25"),
        ("phaser", "Type=Phaser,Shape=0.4"),
        ("vowel", "Type=Vowel,Shape=0.5"),
        ("reso", "Type=Resonator"),
    ];
    for (name, sets) in TYPES {
        all.push(Scene {
            name,
            rack: vec![osc("WT Pos=0.5"), (f::FILTER, sets)],
            mods: vec![],
            keys: vec![&[41], &[53]],
            step: 8192,
        });
    }
    const SAMPLER: [(&str, &str); 9] = [
        ("repitch", "Mode=Repitch"),
        ("cycles", "Mode=Cycles,Loop=Forward"),
        (
            "cycles_warp",
            "Mode=Cycles,Loop=Forward,Warp=0.4,Unison=0.6",
        ),
        ("grain_free", "Mode=Grains,Grain Density=FREE"),
        (
            "grain_no_gaps",
            "Mode=Grains,Grain Density=NO GAPS,Grain Overlap=0.6",
        ),
        (
            "grain_key",
            "Mode=Grains,Grain Density=KEY,Grain Formant=0.6",
        ),
        (
            "grain_tone",
            "Mode=Grains,Grain Density=NO GAPS,Grain Color=0.5,Swarm=0.4,Grain Glide=0.6",
        ),
        ("spectral", "Mode=Spectral,Spectral Scan=0.75"),
        (
            "spectral_still",
            "Mode=Spectral,Spectral Scan=0.5,Spectral Position=0.4,Life=0.6",
        ),
    ];
    for (name, sets) in SAMPLER {
        all.push(Scene {
            name,
            rack: vec![tex(sets)],
            mods: vec![],
            keys: chord.clone(),
            step: 16384,
        });
    }
    all
}

#[test]
fn the_sound_the_owner_chose_stays_as_it_is() {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/sound/reference.txt"
    );
    let all = scenes();
    let now: Vec<Vec<Vec<f32>>> = std::thread::scope(|s| {
        let work: Vec<_> = (all.iter())
            .map(|scene| s.spawn(move || portrait(&play(scene))))
            .collect();
        work.into_iter().map(|w| w.join().unwrap()).collect()
    });
    if std::env::var_os("SOUND_GUARD").is_some_and(|v| v == "write") {
        let mut text = String::new();
        for (scene, parts) in all.iter().zip(&now) {
            for part in parts {
                let row: Vec<String> = part.iter().map(|v| format!("{v:.1}")).collect();
                text += &format!("{} {}\n", scene.name, row.join(" "));
            }
        }
        std::fs::write(path, text).unwrap();
        return;
    }
    let reference = std::fs::read_to_string(path).unwrap();
    let mut wrong = Vec::new();
    for (scene, parts) in all.iter().zip(&now) {
        let was: Vec<Vec<f32>> = (reference.lines())
            .filter_map(|l| l.split_once(' ').filter(|l| l.0 == scene.name))
            .map(|(_, l)| l.split(' ').map(|v| v.parse().unwrap()).collect())
            .collect();
        assert_eq!(was.len(), parts.len(), "{}", scene.name);
        let top = was.iter().flatten().fold(-120.0_f32, |t, v| t.max(*v));
        assert!(top > -60.0, "{} is silent", scene.name);
        let off = (was.iter().flatten().zip(parts.iter().flatten()))
            .filter(|(a, b)| a.max(**b) > top - DEEP)
            .fold(0.0_f32, |m, (a, b)| m.max((a - b).abs()));
        if off > NEAR {
            wrong.push(format!("{}: {off:.1} dB", scene.name));
        }
    }
    assert!(wrong.is_empty(), "the sound changed: {}", wrong.join(", "));
}
