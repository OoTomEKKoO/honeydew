//! The built-in wavetables (Honeydew's own designs, made from maths, with no sampled content): each is a row of
//! [`FRAMES`] single-cycle frames that [`crate::wavetable::FrameTable::from_cycles`] turns into band-limited tables.
//! Their names only say what the morph is drawn to evoke.

use std::f64::consts::{PI, TAU};

/// Frames in every built-in table.
pub const FRAMES: usize = 32;
/// Points in every generated cycle (the table resamples them to its own frame length).
const POINTS: usize = 1024;
/// The partials the additive recipes use (well below the 512 that fit in [`POINTS`]).
const PARTIALS: usize = 200;

/// The menu names, in order.
pub const NAMES: [&str; 12] = [
    "Sine to Saw",
    "Saw to Square",
    "Pulse Width",
    "Vowels",
    "Harmonic Sweep",
    "FM Sweep",
    "Hard Sync",
    "Organ Bars",
    "Bit Crush",
    "Phase Scramble",
    "Hollow Bell",
    "Reed to Brass",
];

/// A cycle from partial amplitudes `amp(h)` (h = 1..) and phases `phase(h)` in radians.
fn additive(amp: impl Fn(usize) -> f64, phase: impl Fn(usize) -> f64) -> Vec<f32> {
    additive_of(POINTS, PARTIALS, amp, phase)
}

fn additive_of(
    points: usize,
    partials: usize,
    amp: impl Fn(usize) -> f64,
    phase: impl Fn(usize) -> f64,
) -> Vec<f32> {
    // One turn of a sine, read at whole places.
    let turn: Vec<f64> = (0..points)
        .map(|n| (TAU * n as f64 / points as f64).sin())
        .collect();
    let mut cycle = vec![0.0_f64; points];
    for h in 1..=partials {
        let (a, p) = (amp(h), phase(h));
        if a.abs() < 1e-9 {
            continue;
        }
        let (sin, cos) = (a * p.cos(), a * p.sin());
        let mut at = 0;
        for v in &mut cycle {
            *v += sin * turn[at] + cos * turn[(at + points / 4) % points];
            at = (at + h) % points;
        }
    }
    cycle.into_iter().map(|v| v as f32).collect()
}

/// A cycle from a function of the phase in 0..1.
fn shape(f: impl Fn(f64) -> f64) -> Vec<f32> {
    (0..POINTS)
        .map(|n| f(n as f64 / POINTS as f64) as f32)
        .collect()
}

/// Frame `i`'s place in the row, 0…1.
fn t(i: usize) -> f64 {
    i as f64 / (FRAMES - 1) as f64
}

/// A deterministic pseudo-random number in 0..1 for `n` (so a table is the same on every run).
fn hash(n: u64) -> f64 {
    let mut x = n.wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ 0xD1B5_4A32_D192_ED03;
    x ^= x >> 33;
    x = x.wrapping_mul(0xFF51_AFD7_ED55_8CCD);
    x ^= x >> 33;
    (x >> 11) as f64 / (1_u64 << 53) as f64
}

/// The name of [`basic_shapes`].
pub const BASIC: &str = "Basic Shapes";
/// Points in each of its cycles.
const BASIC_POINTS: usize = crate::wavetable::FRAME_LEN;
/// Frames between one standard wave of [`basic_shapes`] and the next.
const BASIC_STEP: usize = 8;

/// The Wavetable Osc's one standard table: sine, triangle, saw, square and a narrow pulse, each exactly on a quarter of the
/// way and blended into the next.
pub fn basic_shapes() -> Vec<Vec<f32>> {
    // With every partial a table holds: a low saw reaches as high as the ear does (it ended at 9 kHz, owner, 30.12.).
    fn full(amp: impl Fn(usize) -> f64, phase: impl Fn(usize) -> f64) -> Vec<f32> {
        additive_of(BASIC_POINTS, BASIC_POINTS / 2 - 1, amp, phase)
    }
    // A pulse that rises at 0 and falls at `w`: the square is the one of half the cycle.
    let pulse = |w: f64| {
        let turn = move |h: usize| PI * h as f64 * w;
        full(
            move |h| turn(h).sin() / h as f64,
            move |h| PI / 2.0 - turn(h),
        )
    };
    let sine = full(|h| if h == 1 { 1.0 } else { 0.0 }, |_| 0.0);
    let triangle = full(
        |h| match h % 4 {
            1 => 1.0 / (h * h) as f64,
            3 => -1.0 / (h * h) as f64,
            _ => 0.0,
        },
        |_| 0.0,
    );
    let saw = full(|h| 0.6 / h as f64, |_| 0.0);
    let waves = [sine, triangle, saw, pulse(0.5)];
    (0..=4 * BASIC_STEP)
        .map(|i| {
            let (k, f) = (i / BASIC_STEP, (i % BASIC_STEP) as f32 / BASIC_STEP as f32);
            match (waves.get(k), waves.get(k + 1)) {
                (Some(a), Some(b)) => a.iter().zip(b).map(|(a, b)| a + (b - a) * f).collect(),
                // The square narrows.
                _ => pulse(0.5 - 0.38 * (i - 3 * BASIC_STEP) as f64 / BASIC_STEP as f64),
            }
        })
        .collect()
}

/// Every factory table's name: [`BASIC`], then [`NAMES`].
pub fn names() -> impl Iterator<Item = &'static str> {
    std::iter::once(BASIC).chain(NAMES)
}

/// The factory table `name` as a sound: its frames one after the other, as a wavetable file has them.
pub fn sample(name: &str) -> Option<crate::sample::SampleData> {
    let cycles = match name {
        BASIC => basic_shapes(),
        name => cycles(NAMES.iter().position(|n| *n == name)?)?,
    };
    let top = (cycles.iter().flatten()).fold(1e-6_f32, |t, v| t.max(v.abs()));
    let left: Vec<f32> = cycles.iter().flatten().map(|v| v / top * 0.9).collect();
    Some(crate::sample::SampleData {
        sample_rate: crate::builtin_drums::RATE,
        left: left.into(),
        right: None,
        ..Default::default()
    })
}

/// The frames of built-in table `index`, or `None` past [`NAMES`].
pub fn cycles(index: usize) -> Option<Vec<Vec<f32>>> {
    let frame: Box<dyn Fn(usize) -> Vec<f32>> = match index {
        // The harmonics of a saw open one by one: a sine that grows brighter and brighter.
        0 => Box::new(|i| {
            let top = 1.0 + t(i) * (PARTIALS as f64 - 1.0);
            additive(
                |h| {
                    if (h as f64) <= top {
                        1.0 / h as f64
                    } else {
                        0.0
                    }
                },
                |_| 0.0,
            )
        }),
        // Even harmonics fade out: a saw becomes a square.
        1 => Box::new(|i| {
            additive(
                |h| (1.0 / h as f64) * if h % 2 == 0 { 1.0 - t(i) } else { 1.0 },
                |_| 0.0,
            )
        }),
        // A pulse narrows from half to a twentieth of the cycle.
        2 => Box::new(|i| {
            let w = 0.5 - 0.45 * t(i);
            additive(
                |h| (PI * h as f64 * w).sin() / (PI * h as f64),
                |h| PI * h as f64 * w - PI / 2.0,
            )
        }),
        // A saw through two formants that move from one vowel to the next: a, e, i, o, u.
        3 => Box::new(|i| {
            const VOWELS: [(f64, f64); 5] = [
                (8.0, 12.0),
                (5.0, 22.0),
                (3.0, 26.0),
                (5.0, 9.0),
                (3.0, 8.0),
            ];
            let x = t(i) * (VOWELS.len() - 1) as f64;
            let (k, f) = ((x.floor() as usize).min(VOWELS.len() - 2), x.fract());
            let (a, b) = (VOWELS[k], VOWELS[k + 1]);
            let (f1, f2) = (a.0 + (b.0 - a.0) * f, a.1 + (b.1 - a.1) * f);
            let bump = |h: f64, c: f64, w: f64| (-((h - c) / w).powi(2)).exp();
            additive(
                |h| {
                    let h = h as f64;
                    (1.0 / h.sqrt()) * (bump(h, f1, 1.6) + 0.7 * bump(h, f2, 2.4)) + 0.02 / h
                },
                |_| 0.0,
            )
        }),
        // One bright partial climbs the harmonic series over the fundamental.
        4 => Box::new(|i| {
            let at = 1.0 + t(i) * 31.0;
            additive(
                |h| {
                    let h = h as f64;
                    (if h == 1.0 { 1.0 } else { 0.0 }) + 0.8 * (-((h - at) / 0.8).powi(2)).exp()
                },
                |_| 0.0,
            )
        }),
        // Phase modulation with a growing index: sin(x + I·sin(2x)).
        5 => Box::new(|i| {
            let index = 6.0 * t(i);
            shape(|p| (TAU * p + index * (2.0 * TAU * p).sin()).sin())
        }),
        // A sawtooth read faster and faster and cut at the cycle's end, as in hard sync.
        6 => Box::new(|i| {
            let ratio = 1.0 + 3.5 * t(i);
            shape(|p| 2.0 * (ratio * p).fract() - 1.0)
        }),
        // Drawbars: the first nine partials of an organ, brought in from the lowest to the highest.
        7 => Box::new(|i| {
            additive(
                |h| {
                    if h > 9 {
                        return 0.0;
                    }
                    let open = (t(i) * 9.0 - (h as f64 - 1.0)).clamp(0.0, 1.0);
                    (open + if h == 1 { 1.0 } else { 0.0 }).min(1.0) / (h as f64).sqrt()
                },
                |_| 0.0,
            )
        }),
        // A saw with fewer and fewer levels.
        8 => Box::new(|i| {
            let levels = (64.0 * (1.0 - t(i)) + 3.0 * t(i)).round().max(2.0);
            shape(|p| ((2.0 * p - 1.0) * levels / 2.0).round() * 2.0 / levels)
        }),
        // The same loud partials with phases that drift from ordered to scrambled: the look changes, and the sound
        // turns from a saw to something rougher.
        9 => Box::new(|i| {
            additive(
                |h| 1.0 / (h as f64).powf(0.9),
                |h| t(i) * TAU * hash(h as u64),
            )
        }),
        // Partials at the ratios of a struck bell, thinning out as the frames go on.
        10 => Box::new(|i| {
            const BELL: [usize; 8] = [1, 2, 3, 4, 5, 7, 9, 12];
            additive(
                |h| {
                    BELL.iter().position(|&b| b == h).map_or(0.0, |k| {
                        (1.0 - t(i) * k as f64 / 8.0).max(0.0) / (1.0 + k as f64 * 0.4)
                    })
                },
                |h| h as f64,
            )
        }),
        // A thin odd-harmonic reed that fills with even harmonics and brightens into brass.
        11 => Box::new(|i| {
            additive(
                |h| {
                    let h = h as f64;
                    let tilt = 1.0 / h.powf(1.6 - 0.9 * t(i));
                    if (h as usize).is_multiple_of(2) {
                        tilt * t(i)
                    } else {
                        tilt
                    }
                },
                |_| 0.0,
            )
        }),
        _ => return None,
    };
    Some((0..FRAMES).map(frame).collect())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::wavetable::FrameTable;

    #[test]
    fn every_built_in_table_builds_into_loud_distinct_frames() {
        let factory = NAMES.iter().enumerate().map(|(index, name)| {
            let cycles = cycles(index).unwrap_or_else(|| panic!("{name} has no recipe"));
            assert_eq!(cycles.len(), FRAMES, "{name}");
            (*name, cycles)
        });
        for (name, cycles) in factory.chain([(BASIC, basic_shapes())]) {
            let frames = cycles.len();
            assert!(cycles.iter().flatten().all(|v| v.is_finite()), "{name}");
            let table = FrameTable::from_cycles(&cycles).expect(name);
            let (first, last) = (table.outline(0, 256), table.outline(frames - 1, 256));
            let rms = |v: &[f32]| (v.iter().map(|x| x * x).sum::<f32>() / v.len() as f32).sqrt();
            assert!(
                (rms(&first) - crate::wavetable::FRAME_RMS).abs() < 0.02,
                "{name}: {}",
                rms(&first)
            );
            assert!(
                (rms(&last) - crate::wavetable::FRAME_RMS).abs() < 0.02,
                "{name}: {}",
                rms(&last)
            );
            let apart = first
                .iter()
                .zip(&last)
                .map(|(a, b)| (a - b).abs())
                .fold(0.0, f32::max);
            assert!(
                apart > 0.05,
                "{name}: first and last frame are the same wave ({apart})"
            );
            // Neighbouring frames are close: a morph, not a jump. Measured as the RMS of their difference, since an edge
            // that moves (a pulse) differs by its whole height at a few points however small the step is.
            let step = (0..frames - 1)
                .map(|i| {
                    let (a, b) = (table.outline(i, 256), table.outline(i + 1, 256));
                    let diff: Vec<f32> = a.iter().zip(&b).map(|(a, b)| a - b).collect();
                    rms(&diff)
                })
                .fold(0.0, f32::max);
            assert!(
                step < 0.6,
                "{name}: neighbouring frames differ by {step} RMS"
            );
        }
        assert!(cycles(NAMES.len()).is_none());
    }

    #[test]
    fn the_tables_are_the_same_on_every_run() {
        for (index, name) in NAMES.iter().enumerate() {
            assert_eq!(cycles(index), cycles(index), "{name}");
        }
    }
}

/// The sources of [`random_table`]'s numbers.
struct Draw(u64);
impl Draw {
    fn next(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(1);
        hash(self.0)
    }

    fn between(&mut self, from: f64, to: f64) -> f64 {
        from + (to - from) * self.next()
    }

    /// Around 0, mostly within ±1, now and then well past it.
    fn normal(&mut self) -> f64 {
        (-2.0 * self.next().max(1e-12).ln()).sqrt() * (TAU * self.next()).cos()
    }

    fn whole(&mut self, from: usize, to: usize) -> usize {
        (from + (self.next() * (to - from + 1) as f64) as usize).min(to)
    }
}

/// The frames of a random table: enough for a smooth way, small enough to be kept in a song.
pub const RANDOM_FRAMES: usize = 33;
/// The partials a random table has at the most.
const RANDOM_PARTIALS: usize = POINTS / 2 - 2;

/// A table no one has heard before, by `seed`, and a name for it (owner, 31.12.: only the extreme kind, truly by chance, not
/// from a list, and no rule that makes them all alike). `unlike`: the cycles of the table it takes the place of; of a few
/// throws the one furthest from it is taken. The key's own partial is always there, so a chord stays a chord.
pub fn random_table(seed: u64, unlike: Option<&[Vec<f32>]>) -> (String, Vec<Vec<f32>>) {
    let mut draw = Draw(seed.wrapping_mul(0x5851_F42D_4C95_7F2D));
    let old = unlike.map(portrait);
    let mut best = (f64::MIN, Vec::new());
    for _ in 0..3 {
        let frames = mown(tidy(thrown(&mut draw)));
        let score = moves(&frames) + old.as_ref().map_or(0.0, |o| apart(o, &portrait(&frames)));
        if score > best.0 {
            best = (score, frames);
        }
    }
    const FIRST: [&str; 16] = [
        "Ka", "Lu", "Mo", "Ne", "Ori", "Va", "Zu", "Te", "Sil", "Bra", "Fe", "Ny", "Ru", "Ha",
        "Ilo", "Do",
    ];
    const LAST: [&str; 16] = [
        "ra", "mon", "lis", "vek", "tan", "ro", "nix", "du", "sha", "len", "bor", "mi", "gan",
        "tor", "wen", "ka",
    ];
    let frames = best.1;
    let mut name = FIRST[draw.whole(0, 15)].to_owned();
    (0..draw.whole(1, 2)).for_each(|_| name += LAST[draw.whole(0, 15)]);
    (name, frames)
}

/// How loud the partials of a table are against one another, in dB, at its start, in its middle and at its end.
fn portrait(cycles: &[Vec<f32>]) -> Vec<f64> {
    let mut all = Vec::new();
    for at in [0, cycles.len() / 2, cycles.len() - 1] {
        let cycle = &cycles[at];
        let mut re: Vec<f64> = (0..POINTS)
            .map(|n| f64::from(cycle[n * cycle.len() / POINTS]))
            .collect();
        let mut im = vec![0.0; POINTS];
        crate::wavetable::fft(&mut re, &mut im, false);
        let power = |h: usize| re[h] * re[h] + im[h] * im[h];
        let sum: f64 = (1..POINTS / 2).map(power).sum::<f64>().max(1e-12);
        // The low partials one by one, the higher ones as the ear takes them together.
        let mut from = 1;
        while from < POINTS / 2 {
            let to = (from + 1).max(from * 9 / 8);
            let part: f64 = (from..to.min(POINTS / 2)).map(power).sum();
            all.push(10.0 * (part / sum).max(1e-5).log10());
            from = to;
        }
    }
    all
}

/// How far two [`portrait`]s are from each other: 1 for about 20 dB everywhere.
fn apart(a: &[f64], b: &[f64]) -> f64 {
    let all: f64 = a.iter().zip(b).map(|(a, b)| (a - b).powi(2)).sum();
    (all / a.len().min(b.len()).max(1) as f64).sqrt() / 20.0
}

/// One throw: a few pictures of partials and the way from one to the next, then up to three things done to the wave. How
/// many, how much and how strongly is up to chance each time, and so is how much the pictures have in common.
fn thrown(d: &mut Draw) -> Vec<Vec<f64>> {
    // What they have in common.
    let (slope, kin) = (d.between(0.1, 1.5), d.next());
    let (rough, full) = (d.between(0.0, 2.2), d.between(0.12, 1.4).min(1.0));
    let (loose, turn) = (d.next() * d.next(), 1.5 * d.normal());
    let bow = d.between(0.3, 1.1);
    let lattice = (d.next() > 0.5).then(|| (d.between(1.5, 9.0), d.next(), d.between(0.4, 1.0)));
    let common: Vec<(f64, f64, f64)> = (0..RANDOM_PARTIALS)
        .map(|_| (d.normal(), d.next(), d.between(-PI, PI)))
        .collect();
    let mut pictures: Vec<Vec<f64>> = (0..d.whole(2, 6))
        .map(|_| {
            let top = d.between(1.5, 9.0).exp2();
            let steep = d.between(1.0, 6.0);
            let slope = slope + (1.0 - kin) * d.between(-0.6, 0.6);
            // Peaks: some narrow as a whistle, some wide as a vowel.
            let peaks: Vec<(f64, f64, f64)> = (0..d.whole(0, 6))
                .map(|_| {
                    let at = d.between(0.5, 8.0).exp2();
                    (at, 0.4 + at * d.between(0.02, 0.35), d.between(0.05, 0.8))
                })
                .collect();
            let mut levels: Vec<f64> = (0..RANDOM_PARTIALS)
                .map(|k| {
                    let h = (k + 1) as f64;
                    let mut a = h.powf(-slope) * (-(h / top).powf(steep)).exp();
                    a += peaks
                        .iter()
                        .map(|&(at, wide, much)| much * (-0.5 * ((h - at) / wide).powi(2)).exp())
                        .sum::<f64>();
                    if let Some((apart, at, deep)) = lattice {
                        a *= 1.0 - deep * (0.5 - 0.5 * (TAU * (h / apart + at)).cos());
                    }
                    let (own, there, _) = common[k];
                    let mix = |a: f64, b: f64| if d_pick(kin, there, k) { a } else { b };
                    let (own, there) = (mix(own, d.normal()), mix(there, d.next()));
                    match there < full {
                        true => a * (rough * own).exp(),
                        false => a * 1e-3,
                    }
                })
                .collect();
            let most = levels.iter().copied().fold(1e-9, f64::max);
            levels[0] = levels[0].max(0.35 * most);
            let power = levels.iter().map(|v| v * v).sum::<f64>().sqrt();
            levels.iter_mut().for_each(|v| *v /= power);
            levels
        })
        .collect();
    // Mostly from dull to bright, so that POSITION opens and closes it.
    if d.next() < 0.7 {
        let bright = |a: &[f64]| -> f64 {
            let up: f64 = a.iter().enumerate().map(|(k, v)| k as f64 * v).sum();
            up / a.iter().sum::<f64>()
        };
        pictures.sort_by(|a, b| bright(a).total_cmp(&bright(b)));
    }
    let sharp = d.next();
    let mut table: Vec<Vec<f64>> = (0..RANDOM_FRAMES)
        .map(|i| {
            let z = i as f64 / (RANDOM_FRAMES - 1) as f64;
            let at = z * (pictures.len() - 1) as f64;
            let k = (at as usize).min(pictures.len() - 2);
            // Even, or resting at each picture for a while.
            let part = at - k as f64;
            let rest = part * part * (3.0 - 2.0 * part);
            let part = part + (rest - part) * sharp;
            let mut re = vec![0.0; POINTS];
            let mut im = vec![0.0; POINTS];
            for h in 1..=RANDOM_PARTIALS {
                let [a, b] = [k, k + 1].map(|k| (pictures[k][h - 1] + 1e-5).ln());
                let level = (a + (b - a) * part).exp();
                // The phases turn on the way: the shape moves though the partials may not.
                let phase = match h {
                    1 => 0.0,
                    _ => loose * common[h - 1].2 + turn * z * ((h as f64).powf(bow) - 1.0),
                };
                re[h] = level * phase.sin();
                im[h] = -level * phase.cos();
            }
            crate::wavetable::fft(&mut re, &mut im, true);
            re
        })
        .collect();
    for _ in 0..d.whole(0, 3) {
        done_to(&mut table, d);
    }
    table
}

/// Whether partial `k`, which chance gave `there`, is as all the pictures have it when they have `kin` in common.
fn d_pick(kin: f64, there: f64, k: usize) -> bool {
    (there * 7.31 + k as f64 * 0.618_034).fract() < kin
}

/// Does one thing to the whole `table`, ever more or ever less on the way through it.
fn done_to(table: &mut [Vec<f64>], d: &mut Draw) {
    let (from, to) = (d.next() * d.next(), d.next());
    let (a, b, c) = (d.next(), d.next(), d.next());
    // A slow wave of its own that leads it about.
    let lead: Vec<(f64, f64, f64)> = (0..d.whole(1, 4))
        .map(|_| (d.whole(1, 9) as f64, d.next(), d.between(-1.0, 1.0)))
        .collect();
    let led = |x: f64| -> f64 {
        let all = lead
            .iter()
            .map(|&(h, at, much)| much * (TAU * (h * x + at)).sin());
        all.sum::<f64>() / lead.len() as f64
    };
    let kind = d.next() * 6.0;
    let last = (table.len() - 1) as f64;
    for (i, cycle) in table.iter_mut().enumerate() {
        let much = from + (to - from) * i as f64 / last;
        let top = cycle.iter().fold(1e-9_f64, |t, v| t.max(v.abs()));
        let old: Vec<f64> = cycle.iter().map(|v| v / top).collect();
        let read = |x: f64| {
            let at = x.rem_euclid(1.0) * POINTS as f64;
            let k = at as usize % POINTS;
            old[k] + (old[(k + 1) % POINTS] - old[k]) * at.fract()
        };
        for (n, v) in cycle.iter_mut().enumerate() {
            let x = n as f64 / POINTS as f64;
            *v = match kind as usize {
                // Read back and forth, led by the slow wave.
                0 => read(x + 0.4 * much * led(x)),
                // Bent by itself.
                1 => read(x + (0.05 + 0.5 * a) * much * read(x * (1.0 + (4.0 * b).floor()))),
                // Folded back on itself, off its middle.
                2 => (0.5 * PI * ((1.0 + (2.0 + 8.0 * a) * much) * old[n] + b * much)).sin(),
                // Times another wave.
                3 => old[n] * (1.0 - much + much * 1.6 * led(x)),
                // Read faster and let down before it ends.
                4 => {
                    let fast = 1.0 + (1.0 + 9.0 * a) * much;
                    read(x * fast)
                        * (1.0 - (x * (1.0 - b)).powf(2.0 + 6.0 * c))
                        * (1.0 - x.powi(16))
                }
                // Held in steps, more and fewer of them.
                _ => {
                    let steps = (3.0 + 60.0 * a * a) * (1.0 + 3.0 * b * much);
                    let held = read((x * steps).floor() / steps);
                    old[n] + (held - old[n]) * much.sqrt()
                }
            };
        }
    }
}

/// `table` with nothing under or over it in the way: no offset, the key's own partial always in it, every frame as loud as
/// the next, and nothing over full scale.
fn tidy(mut table: Vec<Vec<f64>>) -> Vec<Vec<f32>> {
    let turn = |n: usize| TAU * n as f64 / POINTS as f64;
    let mut most = 0.0_f64;
    for cycle in &mut table {
        let mean = cycle.iter().sum::<f64>() / POINTS as f64;
        cycle.iter_mut().for_each(|v| *v -= mean);
        let (mut s, mut c, mut power) = (0.0, 0.0, 0.0);
        for (n, v) in cycle.iter().enumerate() {
            s += v * turn(n).sin();
            c += v * turn(n).cos();
            power += v * v;
        }
        let rms = (power / POINTS as f64).sqrt().max(1e-9);
        let own = 2.0 * s.hypot(c) / POINTS as f64;
        let short = (0.35 * rms - own).max(0.0);
        let (ps, pc) = match own > 1e-6 {
            true => (s / s.hypot(c), c / s.hypot(c)),
            false => (1.0, 0.0),
        };
        for (n, v) in cycle.iter_mut().enumerate() {
            *v += short * (ps * turn(n).sin() + pc * turn(n).cos());
        }
        let rms = (cycle.iter().map(|v| v * v).sum::<f64>() / POINTS as f64).sqrt();
        cycle.iter_mut().for_each(|v| *v /= rms.max(1e-9));
        most = cycle.iter().fold(most, |t, v| t.max(v.abs()));
    }
    let scale = 0.98 / most.max(1.0);
    (table.into_iter())
        .map(|c| c.into_iter().map(|v| (v * scale) as f32).collect())
        .collect()
}

/// Takes the fizz out of a finished table (owner, 31.12.: "a little smoother"): above the 16th partial none is louder than
/// twice a saw's of that height, and from the 160th on it falls once more as quick. An edge stays an edge; only what is grass
/// between them goes. The whole comes back to full scale.
fn mown(table: Vec<Vec<f32>>) -> Vec<Vec<f32>> {
    let n = POINTS;
    let mut all: Vec<Vec<f64>> = (table.iter())
        .map(|cycle| {
            let mut re: Vec<f64> = cycle.iter().map(|v| f64::from(*v)).collect();
            let mut im = vec![0.0; n];
            crate::wavetable::fft(&mut re, &mut im, false);
            let loud = |re: &[f64], im: &[f64], h: usize| re[h].hypot(im[h]);
            // The power of the low ones, as a saw would share it out.
            let low = (1..=16).map(|h| loud(&re, &im, h).powi(2)).sum::<f64>();
            let low = low.sqrt() / 1.26;
            for h in 17..n / 2 {
                let x = h as f64;
                let most = 2.0 * low / x * (160.0 / x).min(1.0);
                let g = (most / loud(&re, &im, h).max(1e-12)).min(1.0);
                for k in [h, n - h] {
                    re[k] *= g;
                    im[k] *= g;
                }
            }
            crate::wavetable::fft(&mut re, &mut im, true);
            re
        })
        .collect();
    let top = all.iter().flatten().fold(1e-9_f64, |t, v| t.max(v.abs()));
    all.iter_mut()
        .map(|c| c.iter().map(|v| (0.98 * v / top) as f32).collect())
        .collect()
}

/// 1 and more for a table that sounds different at its start, in its middle and at its end.
fn moves(table: &[Vec<f32>]) -> f64 {
    let far = |a: &[f32], b: &[f32]| {
        let d: f32 = a.iter().zip(b).map(|(a, b)| (a - b) * (a - b)).sum();
        let own: f32 = a.iter().map(|v| v * v).sum();
        f64::from((d / own.max(1e-9)).sqrt())
    };
    let last = table.len() - 1;
    let (a, b, c) = (&table[0], &table[last / 2], &table[last]);
    ((far(a, b) + far(b, c)) / 0.7).min(1.0)
}

#[cfg(test)]
mod random_tests {
    use super::*;

    #[test]
    fn random_tables_are_clean_move_and_differ() {
        let mut seen: Vec<Vec<f32>> = Vec::new();
        for seed in 0..24 {
            let (name, frames) = random_table(seed, None);
            assert!(!name.is_empty());
            assert_eq!(frames.len(), RANDOM_FRAMES);
            for f in &frames {
                assert_eq!(f.len(), POINTS);
                let mean = f.iter().sum::<f32>() / f.len() as f32;
                let rms = (f.iter().map(|v| v * v).sum::<f32>() / f.len() as f32).sqrt();
                let peak = f.iter().fold(0.0_f32, |t, v| t.max(v.abs()));
                assert!(mean.abs() < 1e-3 && peak <= 1.0, "{seed}: {mean} {peak}");
                // Neither silent nor a needle.
                assert!(rms > 0.05 && peak / rms < 14.0, "{seed}: {rms} {peak}");
            }
            let moved: f32 = (frames[0].iter().zip(&frames[RANDOM_FRAMES / 2]))
                .map(|(a, b)| (a - b).abs())
                .sum();
            assert!(moved / POINTS as f32 > 0.01, "{seed}: {moved}");
            for other in &seen {
                let d: f32 = frames[RANDOM_FRAMES / 2]
                    .iter()
                    .zip(other)
                    .map(|(a, b)| (a - b).abs())
                    .sum();
                assert!(d / POINTS as f32 > 0.01, "{seed} is like another");
            }
            seen.push(frames[RANDOM_FRAMES / 2].clone());
            assert_eq!(random_table(seed, None).0, name);
        }
    }

    /// The die gives another kind of sound with every throw (owner, 31.12.).
    #[test]
    fn a_throw_is_far_from_the_one_before_and_from_all_others() {
        let mut old: Option<Vec<Vec<f32>>> = None;
        let mut all = Vec::new();
        for seed in 100..140 {
            let (_, new) = random_table(seed, old.as_deref());
            all.push(portrait(&new));
            old = Some(new);
        }
        let mut far: Vec<f64> = (1..all.len())
            .map(|k| apart(&all[k - 1], &all[k]))
            .collect();
        far.sort_by(f64::total_cmp);
        assert!(far[0] > 0.35 && far[far.len() / 2] > 0.7, "{far:?}");
        for (i, a) in all.iter().enumerate() {
            for b in &all[..i] {
                // Of all 780 pairs. It was 0.25 before the throws were mown ("etwas glatter", owner, 31.12.), which
                // brings the tops of all of them nearer to each other; the nearest pair stands at 0.235.
                assert!(apart(a, b) > 0.2, "{i}: {}", apart(a, b));
            }
        }
    }
}
