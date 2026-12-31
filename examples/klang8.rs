//! The listening page for FM's wavetables: today's against new ones, played by the app's own engine.
//! `cargo run --profile test --example klang8 -- <folder>`; the folder gets stereo f32 at 48 kHz for `tools/fork/klang/seite.py`.
//! With `second` after it: the second round, Basic Shapes, what takes the place of the stairs, and the die.
use honeydew::audio_engine::SongAudioEngine;
use honeydew::song::mods::{self, ModKind, ModSource};
use honeydew::song::{ChannelKind, Song, TableData};
use honeydew_audio::device::AudioRenderer;
use honeydew_audio::{fm_tone as t, wavetable_osc as w};
use std::f64::consts::TAU;

const FRAMES: usize = 33;
const POINTS: usize = 2048;
/// A sixteenth at 144 beats a minute, in frames.
const STEP: usize = 5000;

fn sin(x: f64) -> f64 {
    (TAU * x).sin()
}

/// Smooth from 0 to 1 while `x` goes from `a` to `b`.
fn rise(x: f64, a: f64, b: f64) -> f64 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// A cycle of partials: how loud each is, and where it starts, in cycles.
fn partials(p: f64, top: usize, of: impl Fn(usize) -> (f64, f64)) -> f64 {
    (1..=top)
        .map(|h| {
            let (much, at) = of(h);
            much * sin(h as f64 * p + at)
        })
        .sum()
}

/// The new tables: a value at place `z` (0 … 1) of the way and `p` (0 … 1) of the cycle.
type Shape = fn(f64, f64) -> f64;
const NEW: [(&str, Shape); 11] = [
    // A sine leans over, ever further, and stays round until late.
    ("lean", |z, p| {
        let k = 0.94 * z.powf(0.7);
        let mut y = 0.0;
        // Leaning on itself, solved in steps.
        for _ in 0..60 {
            y = 0.5 * y + 0.5 * sin(p - k * y / TAU);
        }
        y
    }),
    // A sine folded back at its tops, again and again.
    ("fold", |z, p| {
        let much = 0.25 + 1.6 * z;
        sin(much * sin(p) + 0.12 * z)
    }),
    // A bump that gets narrower: a kick in each cycle, and rest between.
    ("kick", |z, p| {
        let wide = 0.2 * (0.045_f64).powf(z);
        let x = (p - 0.5) / wide;
        let bump = (-0.5 * x * x).exp();
        sin(p) * (1.0 - rise(z, 0.0, 0.15)) + 1.4 * bump * rise(z, 0.0, 0.15) - 0.9 * x * bump * z
    }),
    // Overtones come one after the other, each taking the place of the one before.
    ("stack", |z, p| {
        const ALL: [(f64, f64); 5] = [(2.0, 0.8), (3.0, 0.7), (5.0, 0.55), (7.0, 0.45), (9.0, 0.4)];
        let at = z * 5.0;
        let mut y = sin(p);
        for (k, (h, much)) in ALL.iter().enumerate() {
            let near = (1.0 - (at - k as f64 - 1.0).abs()).max(0.0);
            y += much * near.sqrt() * sin(h * p);
        }
        y
    }),
    // A sine started again by the key, ever quicker, dying away before the cycle ends.
    ("zap", |z, p| {
        let fast = 1.0 + 9.0 * z.powf(1.3);
        let fade = (1.0 - p.powi(2)).powf(0.4 + 2.0 * z);
        sin(fast * p) * fade * (1.0 - p.powi(24))
    }),
    // A mouth: two peaks that go from "oh" over "ah" and "eh" to "ee".
    ("talk", |z, p| {
        const MOUTH: [(f64, f64); 4] = [(2.0, 4.0), (4.0, 6.5), (3.0, 9.0), (1.5, 13.0)];
        let x = z * 3.0;
        let k = (x as usize).min(2);
        let part = rise(x - k as f64, 0.0, 1.0);
        let one = MOUTH[k].0 + (MOUTH[k + 1].0 - MOUTH[k].0) * part;
        let two = MOUTH[k].1 + (MOUTH[k + 1].1 - MOUTH[k].1) * part;
        partials(p, 18, |h| {
            let h = h as f64;
            let near = |c: f64, wide: f64| (-0.5 * ((h - c) / wide).powi(2)).exp();
            let own = if h == 1.0 { 0.7 } else { 0.0 };
            (own + near(one, 0.7) + 0.55 * near(two, 0.8), 0.07 * h)
        })
    }),
    // FM in FM: a sine bent by itself, then by its fourth too.
    ("deep", |z, p| {
        let (a, b) = (1.7 * rise(z, 0.0, 0.5), 3.4 * rise(z, 0.3, 1.0));
        sin(p + (a * sin(p + 0.25) + b * sin(4.0 * p + 0.1)) / TAU)
    }),
    // Stairs with round edges: two steps, three, up to eight.
    ("stairs", |z, p| {
        let n = 2.0 + 6.0 * z;
        let round = 0.32 - 0.2 * z;
        let x = n * p;
        let up = rise(x.fract(), 0.5 - round, 0.5 + round);
        let ramp = (x.floor() + up) / n;
        // Back down in a slope, not on an edge.
        let back = rise(p, 0.86, 1.0);
        sin(p) * (1.0 - rise(z, 0.0, 0.12))
            + (2.0 * ramp - 1.0) * (1.0 - 2.0 * back) * rise(z, 0.0, 0.12)
    }),
    // The same few overtones all the way, their places in the cycle turning: the sound swirls, and the end is the start.
    ("swirl", |z, p| {
        sin(p)
            + 0.75 * sin(2.0 * p + z)
            + 0.5 * sin(3.0 * p - z)
            + 0.45 * sin(5.0 * p + 2.0 * z)
            + 0.35 * sin(8.0 * p - 2.0 * z)
            + 0.25 * sin(13.0 * p + 3.0 * z)
    }),
    // Far apart overtones over a sine, a struck sheet.
    ("metal", |z, p| {
        let of =
            |h: f64, much: f64, from: f64, to: f64| much * rise(z, from, to) * sin(h * p + 0.1 * h);
        0.8 * sin(p)
            + 0.4 * sin(5.0 * p)
            + 0.35 * sin(7.0 * p + 0.3)
            + of(11.0, 0.35, 0.0, 0.35)
            + of(17.0, 0.35, 0.25, 0.6)
            + of(23.0, 0.32, 0.45, 0.85)
            + of(31.0, 0.3, 0.7, 1.0)
    }),
    // Something alive: a slow wander that takes on more and more turns.
    ("growl", |z, p| {
        partials(p, 40, |h| {
            let x = (h as f64 * 0.618_034 + 0.21).fract();
            let there = 1.0 - rise(h as f64, 2.0 + 14.0 * z, 6.0 + 34.0 * z);
            let much = if h == 1 {
                1.0
            } else {
                there * (0.35 + 0.9 * x) / (h as f64).powf(0.6)
            };
            (
                much,
                if h == 1 {
                    0.0
                } else {
                    0.5 * (h as f64 * 0.754_877).fract() + 0.35 * z * x
                },
            )
        })
    }),
];

/// Sine, triangle, a saw that rises, square, pulse: each on a quarter of the way.
fn basic() -> Vec<Vec<f32>> {
    let mut all = honeydew_audio::wavetable_factory::basic_shapes();
    let saw: Vec<f32> = all[16].iter().map(|v| -v).collect();
    for i in 9..24 {
        let (from, to, part) = if i <= 16 {
            (all[8].clone(), saw.clone(), (i - 8) as f32 / 8.0)
        } else {
            (saw.clone(), all[24].clone(), (i - 16) as f32 / 8.0)
        };
        all[i] = from
            .iter()
            .zip(&to)
            .map(|(a, b)| a + (b - a) * part)
            .collect();
    }
    all
}

fn data(cycles: &[Vec<f32>]) -> TableData {
    let len = cycles[0].len();
    let even: Vec<Vec<f32>> = (cycles.iter())
        .map(|c| {
            let mean = c.iter().sum::<f32>() / len as f32;
            let top = c.iter().fold(1e-6_f32, |t, v| t.max((v - mean).abs()));
            c.iter().map(|v| (v - mean) / top * 0.99).collect()
        })
        .collect();
    TableData::new("x", len, honeydew_audio::wavetable::quantize(&even)).unwrap()
}

fn shaped(f: Shape) -> TableData {
    let cycles: Vec<Vec<f32>> = (0..FRAMES)
        .map(|i| {
            let z = i as f64 / (FRAMES - 1) as f64;
            (0..POINTS)
                .map(|n| f(z, n as f64 / POINTS as f64) as f32)
                .collect()
        })
        .collect();
    data(&cycles)
}

enum Wave<'a> {
    /// The item of a table of today's.
    Old(usize),
    New(&'a TableData),
}

/// What is played.
struct Tune {
    keys: Vec<u8>,
    step: usize,
    gate: f32,
    amount: f32,
    ratio: usize,
    osc: Vec<(usize, f32)>,
    /// How the amount falls, and to where.
    fall: (f32, f32),
    /// POSITION from and to, over the whole of it.
    way: (f32, f32),
}

fn play(tune: &Tune, wave: &Wave) -> Vec<f32> {
    let mut song = Song {
        tempo_bpm: 144.0,
        ..Song::default()
    };
    song.add_channel(ChannelKind::Rack);
    let ch = &mut song.channels[1];
    let osc = ch.rack.add(w::WAVETABLE_OSC);
    let m = ch.rack.get_mut(osc).unwrap();
    tune.osc.iter().for_each(|&(k, v)| m.params[k] = v);
    let mut m = ModSource::new(ModKind::Fm, &[]);
    m.params[mods::FM_AMOUNT] = tune.amount;
    m.params[mods::FM_RATIO] = mods::knob_at(tune.ratio, t::RATIOS.len());
    m.params[mods::FM_BITE] = 0.0;
    (m.params[mods::FM_DECAY], m.params[mods::FM_SUSTAIN]) = tune.fall;
    m.params[mods::FM_POSITION] = tune.way.0;
    m.picks[mods::SHAPE] = t::TABLE as u8;
    match wave {
        Wave::Old(item) => m.ours = *item as u8,
        Wave::New(data) => m.table = Some((*data).clone()),
    }
    let id = mods::INSTANCE + m.id;
    ch.file.mods.push(m);
    let mut e = SongAudioEngine::new(&song, 48_000.0).unwrap();
    let mut out = vec![0.0; 9600 * 2];
    e.render(&mut out, 2);
    let (mut all, whole) = (Vec::new(), (tune.keys.len() * tune.step) as f32);
    for &key in &tune.keys {
        if key > 0 {
            e.note_on(1, key, 1.0);
        }
        let (mut n, mut down) = (0, key > 0);
        while n < tune.step {
            if down && n as f32 >= tune.gate * tune.step as f32 {
                e.note_off(1, key);
                down = false;
            }
            let at = all.len() as f32 / 2.0 / whole;
            let place = tune.way.0 + (tune.way.1 - tune.way.0) * at;
            e.set_param(1, id, mods::FM_POSITION as i32, place.clamp(0.0, 1.0));
            let many = 128.min(tune.step - n);
            let mut out = vec![0.0; many * 2];
            e.render(&mut out, 2);
            all.extend(out);
            n += many;
        }
    }
    all
}

fn ratio(name: &str) -> usize {
    t::RATIOS.iter().position(|r| r.0 == name).unwrap()
}

/// A plucked lead, a rolling bass, long notes.
fn tune(kind: usize) -> Tune {
    let short = vec![
        (w::ATTACK, 0.0),
        (w::DECAY, 0.62),
        (w::SUSTAIN, 0.0),
        (w::RELEASE, 0.35),
    ];
    match kind {
        0 => Tune {
            keys: [
                53, 53, 65, 53, 56, 53, 65, 54, 53, 53, 60, 53, 58, 56, 54, 53,
            ]
            .repeat(4),
            step: STEP,
            gate: 0.8,
            amount: 0.36,
            ratio: ratio("1 : 1"),
            osc: short,
            fall: (0.75, 0.35),
            way: (0.0, 1.0),
        },
        1 => Tune {
            keys: [0, 29, 29, 29]
                .repeat(8)
                .into_iter()
                .chain([0, 32, 32, 29, 0, 27, 27, 29].repeat(4))
                .collect(),
            step: STEP,
            gate: 0.75,
            amount: 0.42,
            ratio: ratio("2 : 1"),
            osc: vec![
                (w::ATTACK, 0.0),
                (w::DECAY, 0.68),
                (w::SUSTAIN, 0.0),
                (w::RELEASE, 0.2),
            ],
            fall: (0.62, 0.15),
            way: (0.0, 1.0),
        },
        _ => Tune {
            keys: vec![41, 44, 36, 39],
            step: 16 * STEP,
            gate: 0.96,
            amount: 0.3,
            ratio: ratio("1 : 1"),
            osc: vec![(w::ATTACK, 0.12), (w::SUSTAIN, 1.0), (w::RELEASE, 0.3)],
            fall: (1.0, 1.0),
            way: (0.0, 1.0),
        },
    }
}

/// The spectrum of `re` and `im`, or back from it.
fn fft(re: &mut [f64], im: &mut [f64], inverse: bool) {
    let n = re.len();
    if n == 1 {
        return;
    }
    let half =
        |x: &[f64], at: usize| -> Vec<f64> { x.iter().skip(at).step_by(2).copied().collect() };
    let (mut a, mut b) = (half(re, 0), half(im, 0));
    let (mut c, mut d) = (half(re, 1), half(im, 1));
    fft(&mut a, &mut b, inverse);
    fft(&mut c, &mut d, inverse);
    let way = if inverse { 1.0 } else { -1.0 };
    for k in 0..n / 2 {
        let (s, o) = (way * TAU * k as f64 / n as f64).sin_cos();
        let (x, y) = (o * c[k] - s * d[k], o * d[k] + s * c[k]);
        (re[k], im[k]) = (a[k] + x, b[k] + y);
        (re[k + n / 2], im[k + n / 2]) = (a[k] - x, b[k] - y);
    }
}

/// Takes the fizz out of a cycle: above the 16th partial none is louder than a saw's of that height would be, `loose` times,
/// and from the `top`th on it falls once more as quick. An edge stays an edge; only what is grass between them goes.
fn mown(cycle: &[f32], loose: f64, top: f64) -> Vec<f32> {
    let n = cycle.len();
    let mut re: Vec<f64> = cycle.iter().map(|v| f64::from(*v)).collect();
    let mut im = vec![0.0; n];
    fft(&mut re, &mut im, false);
    let loud = |re: &[f64], im: &[f64], h: usize| re[h].hypot(im[h]);
    // The power of the low ones, as a saw would share it out.
    let low: f64 = (1..=16)
        .map(|h| loud(&re, &im, h).powi(2))
        .sum::<f64>()
        .sqrt()
        / 1.26;
    for h in 17..n / 2 {
        let x = h as f64;
        let most = loose * low / x * (top / x).min(1.0);
        let g = (most / loud(&re, &im, h).max(1e-12)).min(1.0);
        for k in [h, n - h] {
            re[k] *= g;
            im[k] *= g;
        }
    }
    fft(&mut re, &mut im, true);
    re.iter().map(|v| (*v / n as f64) as f32).collect()
}

/// Five waves, eight frames apart, each blended into the next.
fn five(wave: fn(usize, f64) -> f64) -> TableData {
    let all: Vec<Vec<f32>> = (0..5)
        .map(|k| {
            let y: Vec<f64> = (0..POINTS)
                .map(|n| wave(k, n as f64 / POINTS as f64))
                .collect();
            let mean = y.iter().sum::<f64>() / POINTS as f64;
            let rms = (y.iter().map(|v| (v - mean).powi(2)).sum::<f64>() / POINTS as f64).sqrt();
            y.iter().map(|v| ((v - mean) / rms) as f32).collect()
        })
        .collect();
    let cycles: Vec<Vec<f32>> = (0..FRAMES)
        .map(|i| {
            let (k, part) = ((i / 8).min(3), i as f32 / 8.0 - (i / 8).min(3) as f32);
            all[k]
                .iter()
                .zip(&all[k + 1])
                .map(|(a, b)| a + (b - a) * part)
                .collect()
        })
        .collect();
    data(&cycles)
}

/// The known waves with their edges rounded, so that FM does not click at them.
fn round(k: usize, p: f64) -> f64 {
    let soft = |h: usize| (-(h as f64 / 22.0).powf(1.5)).exp();
    let pulse = |w: f64| {
        (1..=80).map(move |h| {
            let x = std::f64::consts::PI * h as f64;
            soft(h) * (x * w).sin() / h as f64 * (TAU * h as f64 * (p - w / 2.0)).cos()
        })
    };
    match k {
        0 => sin(p),
        1 => (0..20)
            .map(|i| (2 * i + 1, 1.0 - 2.0 * (i % 2) as f64))
            .map(|(h, s)| s * sin(h as f64 * p) / (h * h) as f64)
            .sum(),
        2 => (1..=80)
            .map(|h| -soft(h) * sin(h as f64 * p) / h as f64)
            .sum(),
        3 => pulse(0.5).sum(),
        _ => pulse(0.25).sum(),
    }
}

/// The same five as an old synth bends them out of a sine: all belly, never thin.
fn full(k: usize, p: f64) -> f64 {
    match k {
        0 => sin(p),
        1 => {
            (1.35 * sin(p)).sin() * 0.6
                + 0.4 * (1.0 - 4.0 * ((p + 0.25).fract() - 0.5).abs()) * -1.0
        }
        2 => NEW[0].1(0.9, p),
        3 => (3.2 * sin(p)).tanh(),
        _ => (3.6 * (sin(p) - 0.45)).tanh() + 0.5 * sin(p),
    }
}

/// What takes the place of the stairs. A sine cut into pieces that turn round, one after the other.
fn chop(z: f64, p: f64) -> f64 {
    let many = 8.0;
    let piece = (p * many).floor();
    // Every other piece, from the end of the cycle on, plays a higher tone.
    let there = rise(
        z,
        (1.0 - (piece + 1.0) / many) * 0.8,
        (1.0 - (piece + 1.0) / many) * 0.8 + 0.2,
    );
    let x = (p * many).fract();
    let bell = (std::f64::consts::PI * x).sin().powi(2);
    let high = 1.0 + piece % 3.0;
    sin(p) * (1.0 - 0.75 * there * bell) + 0.95 * there * bell * sin(high * x)
}

/// A sine and its third wound round each other, ever tighter.
fn twist(z: f64, p: f64) -> f64 {
    let (a, b) = (0.42 * z, 0.16 * rise(z, 0.35, 1.0));
    sin(p + a * sin(2.0 * p + 0.15) + b * sin(7.0 * p)) + 0.45 * z * sin(3.0 * p + a * sin(p))
}

/// The Wavetable Osc alone with `table`, POSITION all the way.
fn alone(cycles: &[Vec<f32>]) -> Vec<f32> {
    let mut song = Song {
        tempo_bpm: 144.0,
        ..Song::default()
    };
    song.add_channel(ChannelKind::Rack);
    let id = song.channels[1].rack.add(w::WAVETABLE_OSC);
    let m = song.channels[1].rack.get_mut(id).unwrap();
    m.params[w::TABLE] = w::table_value(w::CUSTOM_TABLE);
    (m.params[w::SUSTAIN], m.params[w::RELEASE]) = (1.0, 0.3);
    m.file.tables[0] = TableData::new(
        "x",
        cycles[0].len(),
        honeydew_audio::wavetable::quantize(cycles),
    );
    let mut e = SongAudioEngine::new(&song, 48_000.0).unwrap();
    let mut all = Vec::new();
    let keys = [41, 53, 36, 48];
    for (i, key) in keys.into_iter().enumerate() {
        e.note_on(1, key, 1.0);
        for n in 0..12 * STEP / 128 {
            let part = n as f32 / (12 * STEP / 128) as f32;
            e.set_param(
                1,
                id,
                w::POSITION as i32,
                if i % 2 == 0 { part } else { 1.0 - part },
            );
            if n == 11 * STEP / 128 {
                e.note_off(1, key);
            }
            let mut out = vec![0.0; 256];
            e.render(&mut out, 2);
            all.extend(out);
        }
    }
    all
}

/// The page of the second round.
fn second(put: &(dyn Fn(&str, Vec<f32>) + Sync)) {
    let steps = |kind: usize, wave: &Wave| {
        let mut all = Vec::new();
        for k in 0..5 {
            let mut t = tune(kind);
            t.keys = t.keys[..16].to_vec();
            t.way = (0.25 * k as f32, 0.25 * k as f32);
            all.extend(play(&t, wave));
        }
        all
    };
    let (soft, belly) = (five(round), five(full));
    let (chop, twist) = (shaped(chop), shaped(twist));
    let crush = honeydew_audio::wavetable_factory::NAMES
        .iter()
        .position(|n| *n == "Bit Crush")
        .unwrap();
    std::thread::scope(|s| {
        for (name, kind) in [("lead", 0), ("bass", 1)] {
            for (end, wave) in [
                ("old", Wave::Old(w::BASIC_TABLE)),
                ("round", Wave::New(&soft)),
                ("full", Wave::New(&belly)),
            ] {
                let steps = &steps;
                s.spawn(move || put(&format!("b_{name}_{end}"), steps(kind, &wave)));
            }
        }
        for (end, wave) in [
            ("old", Wave::Old(2 * crush)),
            ("chop", Wave::New(&chop)),
            ("twist", Wave::New(&twist)),
        ] {
            s.spawn(move || put(&format!("st_{end}"), play(&tune(1), &wave)));
        }
        for seed in 1..=4u64 {
            s.spawn(move || {
                let (_, old) = honeydew_audio::wavetable_factory::random_table(1000 + seed, None);
                let cut = |a: f64, b: f64| -> Vec<Vec<f32>> {
                    old.iter().map(|c| mown(c, a, b)).collect()
                };
                // Fewer needles leave room: as loud as the app would make it.
                let level = |x: Vec<Vec<f32>>| -> Vec<Vec<f32>> {
                    let top = x.iter().flatten().fold(1e-6_f32, |t, v| t.max(v.abs()));
                    x.iter()
                        .map(|c| c.iter().map(|v| 0.98 * v / top).collect())
                        .collect()
                };
                put(&format!("di{seed}_old"), alone(&old));
                put(&format!("di{seed}_half"), alone(&level(cut(2.0, 160.0))));
                put(&format!("di{seed}_soft"), alone(&level(cut(0.8, 48.0))));
            });
        }
    });
}

fn main() {
    let folder = std::env::args().nth(1).expect("a folder");
    let put = |name: &str, x: Vec<f32>| {
        let b: Vec<u8> = x.iter().flat_map(|v| v.to_le_bytes()).collect();
        std::fs::write(format!("{folder}/{name}.st"), b).unwrap();
    };
    if std::env::args().nth(2).is_some_and(|a| a == "second") {
        return second(&put);
    }
    let old = |name: &str| {
        let place = honeydew_audio::wavetable_factory::NAMES
            .iter()
            .position(|n| *n == name);
        Wave::Old(2 * place.expect("a table"))
    };
    let pairs = [
        ("lean", "Sine to Saw", 0),
        ("fold", "Saw to Square", 1),
        ("kick", "Pulse Width", 0),
        ("stack", "Organ Bars", 1),
        ("zap", "Hard Sync", 0),
        ("talk", "Vowels", 2),
        ("deep", "FM Sweep", 2),
        ("stairs", "Bit Crush", 1),
        ("swirl", "Phase Scramble", 2),
        ("metal", "Hollow Bell", 0),
        ("growl", "Reed to Brass", 2),
    ];
    std::thread::scope(|s| {
        let put = &put;
        for (name, was, kind) in pairs {
            let was = old(was);
            s.spawn(move || {
                let shape = NEW.iter().find(|n| n.0 == name).unwrap().1;
                let table = shaped(shape);
                put(
                    &format!("{name}_new"),
                    play(&tune(kind), &Wave::New(&table)),
                );
                put(&format!("{name}_old"), play(&tune(kind), &was));
                // All with the same tune, to tell them apart.
                put(&format!("{name}_same"), play(&tune(2), &Wave::New(&table)));
            });
        }
    });
    let basic = data(&basic());
    // The saw alone, then the whole way.
    let mut saw = tune(0);
    saw.way = (0.5, 0.5);
    put("saw_old", play(&saw, &Wave::Old(w::BASIC_TABLE)));
    put("saw_new", play(&saw, &Wave::New(&basic)));
    put("basic_old", play(&tune(1), &Wave::Old(w::BASIC_TABLE)));
    put("basic_new", play(&tune(1), &Wave::New(&basic)));
}
