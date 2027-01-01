//! What Sting's grooves, engines and variations sound like, with the voice of the app (the fifth listening page).
//! `cargo run --profile test --example klang9 -- <folder> [only names that begin so]`; the folder gets stereo f32 at 48 kHz
//! for `tools/fork/klang/seite.py`. The pages before it set the old Sting against a draft of the new one: that program is
//! in commit 52cecb5, with the old Sting it needs.
use honeydew_audio::sting_line as sl;
use std::f32::consts::TAU;

const FS: f32 = 48_000.0;

/// How a line is played: the tempo and how many times.
#[derive(Clone, Copy)]
struct Play {
    bpm: f32,
    times: usize,
}

impl Play {
    fn frames(&self, steps: usize) -> usize {
        (self.step() * (steps * self.times) as f64) as usize
    }
    /// A sixteenth, in frames.
    fn step(&self) -> f64 {
        f64::from(FS) * 15.0 / f64::from(self.bpm)
    }
}

/// A note's key, its accent, how hard it is struck, and whether it is slid into.
type Strike = (f32, f32, f32, bool);

/// What the app's Sting would play: sixteen steps through FLIP and a groove, in minor over D, with the built voice.
fn played(
    patterns: &[sl::Pattern],
    bars: usize,
    bpm: f32,
    sound: &honeydew_audio::sting_voice::Sound,
    groove: &dyn Fn(i64) -> sl::Feel,
) -> Vec<f32> {
    const MINOR: [u8; 7] = [0, 2, 3, 5, 7, 8, 10];
    let mut voice = honeydew_audio::sting_voice::Voice::new(FS);
    voice.set(sound, &Default::default());
    let play = Play { bpm, times: bars };
    let (n, step) = (play.frames(16), play.step());
    let (mut l, mut r) = (vec![0.0; n], vec![0.0; n]);
    // What happens when: a strike, a hit of a roll, or the end of a note.
    let mut events: Vec<(usize, Option<Strike>, bool)> = vec![];
    let mut held = false;
    for k in 0..(16 * bars) as i64 {
        let s = patterns[k as usize / 16 % patterns.len()][k as usize % 16];
        let f = groove(k);
        let from = k as f64 + f64::from(f.late);
        let at = |x: f64| ((x * step).max(0.0) as usize).min(n);
        if !s.on {
            if held {
                events.push((at(from), None, false));
            }
            held = false;
            continue;
        }
        let key =
            50.0 + 12.0 * f32::from(s.degree / 7) + f32::from(MINOR[usize::from(s.degree % 7)]);
        let accent = (s.strength() + f.accent).min(1.0);
        events.push((at(from), Some((key, accent, f.hard, held)), false));
        held = s.slide || s.tie;
        if !held {
            let long = (0.5 * f64::from(f.long)).clamp(0.08, 0.95) / f64::from(s.hits);
            for h in 0..s.hits {
                let x = from + f64::from(h) / f64::from(s.hits);
                if h > 0 {
                    events.push((at(x), Some((key, accent, 0.85 * f.hard, false)), true));
                }
                events.push((at(x + long), None, false));
            }
        }
    }
    events.sort_by_key(|e| e.0);
    let mut now = 0;
    for (at, what, again) in events {
        voice.process(&mut l[now..at], &mut r[now..at], step as f32);
        now = at;
        match what {
            Some((_, _, hard, _)) if again => voice.again(hard),
            Some((key, accent, hard, slid)) => voice.note(key, accent, hard, slid),
            None => voice.close(),
        }
    }
    voice.process(&mut l[now..], &mut r[now..], step as f32);
    let mut x: Vec<f32> = l.iter().zip(&r).flat_map(|(a, b)| [*a, *b]).collect();
    let rms = (x.iter().map(|v| v * v).sum::<f32>() / x.len() as f32)
        .sqrt()
        .max(1e-6);
    x.iter_mut().for_each(|v| *v *= 0.13 / rms);
    beat(&mut x, play);
    x
}

/// A plain kick on every beat and a hat between, to hear a line in its place.
fn beat(x: &mut [f32], play: Play) {
    let four = play.step() * 4.0;
    let mut noise = 1u32;
    let mut last = 0.0;
    for (i, f) in x.chunks_mut(2).enumerate() {
        let t = (i as f64 % four) as f32 / FS;
        let phase = 48.0 * t + 6.0 * (1.0 - (-t * 38.0).exp());
        let kick = (TAU * phase).sin() * (-t * 9.0).exp() * (1.0 - (-t * 2500.0).exp());
        noise = noise.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        let white = (noise >> 8) as f32 / 8_388_608.0 - 1.0;
        let hiss = white - last;
        last = white;
        let u = ((i as f64 + four / 2.0) % four) as f32 / FS;
        let hat = hiss * 0.05 * (-u * 45.0).exp();
        for v in f {
            *v = 1.1 * *v + 0.55 * (1.5 * kick).tanh() + hat;
        }
    }
}

type Jobs = Vec<(String, Box<dyn Fn() -> Vec<f32> + Send + Sync>)>;

fn main() {
    let folder = std::env::args().nth(1).expect("a folder");
    let only = std::env::args().nth(2);
    let mut jobs: Jobs = vec![];
    pieces(&mut jobs);
    let next = std::sync::atomic::AtomicUsize::new(0);
    std::thread::scope(|sc| {
        for _ in 0..4 {
            sc.spawn(|| {
                loop {
                    let i = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                    let Some((name, job)) = jobs.get(i) else {
                        break;
                    };
                    if only.as_ref().is_some_and(|o| !name.starts_with(o.as_str())) {
                        continue;
                    }
                    let b: Vec<u8> = job().iter().flat_map(|v| v.to_le_bytes()).collect();
                    std::fs::write(format!("{folder}/{name}.st"), b).unwrap();
                }
            });
        }
    });
}

fn pieces(jobs: &mut Jobs) {
    use honeydew_audio::sting_voice as v;
    const ALL: [bool; 5] = [true; 5];
    let dice = |engine: usize| sl::Dice {
        engine,
        wild: 0.25,
        density: 0.68,
        range: 0.35,
        accent: 0.4,
        slide: 0.25,
        octave: 7,
    };
    let empty = [sl::Step::REST; 16];
    let calm = v::Sound {
        accent: 0.5,
        decay: 0.35,
        ..Default::default()
    };
    // A full line without rolls, so that only the groove moves.
    let mut tune = sl::throw(
        &empty,
        [true, true, true, false, false],
        11,
        sl::Dice {
            density: 0.8,
            accent: 0.25,
            ..dice(0)
        },
    );
    tune[0].accent = 2;
    sl::clean(&mut tune);
    for (g, name) in sl::GROOVES.iter().enumerate() {
        let name = name.to_lowercase().replace(' ', "");
        jobs.push((
            format!("n_groove_{name}"),
            Box::new(move || played(&[tune], 4, 126.0, &calm, &|n| sl::feel(g, 0.0, 1.0, n))),
        ));
    }
    jobs.push((
        "n_groove_morph".into(),
        Box::new(move || {
            played(&[tune], 8, 126.0, &calm, &|n| {
                sl::feel(0, (n / 16) as f32 / 7.0, 1.0, n)
            })
        }),
    ));
    let straight = |_: i64| sl::Feel::PLAIN;
    jobs.push((
        "n_groove_long".into(),
        Box::new(move || played(&[tune], 8, 126.0, &calm, &straight)),
    ));
    for (e, name) in sl::ENGINES.iter().enumerate() {
        let name = name.to_lowercase();
        // Four throws in a row, two bars each.
        let four: [sl::Pattern; 8] =
            std::array::from_fn(|k| sl::throw(&empty, ALL, 40 + k as u64 / 2, dice(e)));
        let sound = match e {
            1 => v::Sound {
                cutoff: 0.48,
                reso: 0.45,
                decay: 0.25,
                drive: 1,
                ..calm
            },
            2 => v::Sound {
                wave: 5,
                shape: 0.15,
                cutoff: 0.7,
                reso: 0.5,
                thick: 0.4,
                ..calm
            },
            3 => v::Sound {
                wave: 4,
                shape: 0.2,
                cutoff: 0.66,
                reso: 0.4,
                decay: 0.3,
                ..calm
            },
            _ => calm,
        };
        jobs.push((
            format!("n_engine_{name}"),
            Box::new(move || played(&four, 8, 132.0, &sound, &straight)),
        ));
    }
    // One line, and what comes near it.
    let first = sl::throw(&empty, ALL, 41, dice(0));
    let near: [sl::Pattern; 8] = std::array::from_fn(|k| match k {
        0 | 1 => first,
        7 => sl::fill(&first, 3),
        _ => sl::vary(&first, ALL, k as u64 / 2, dice(0)),
    });
    jobs.push((
        "n_same".into(),
        Box::new(move || played(&[first], 8, 132.0, &calm, &straight)),
    ));
    jobs.push((
        "n_vary".into(),
        Box::new(move || played(&near, 8, 132.0, &calm, &straight)),
    ));
}
