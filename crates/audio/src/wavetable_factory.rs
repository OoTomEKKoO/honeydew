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
    let mut cycle = vec![0.0_f64; POINTS];
    for h in 1..=PARTIALS {
        let (a, p) = (amp(h), phase(h));
        if a.abs() < 1e-9 {
            continue;
        }
        for (n, v) in cycle.iter_mut().enumerate() {
            *v += a * (TAU * (h * n) as f64 / POINTS as f64 + p).sin();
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
/// Frames between one standard wave of [`basic_shapes`] and the next.
const BASIC_STEP: usize = 8;

/// The Wavetable Osc's one standard table: sine, triangle, saw, square and a narrow pulse, each exactly on a quarter of the
/// way and blended into the next.
pub fn basic_shapes() -> Vec<Vec<f32>> {
    // A pulse that rises at 0 and falls at `w`: the square is the one of half the cycle.
    let pulse = |w: f64| {
        let turn = move |h: usize| PI * h as f64 * w;
        additive(
            move |h| turn(h).sin() / h as f64,
            move |h| PI / 2.0 - turn(h),
        )
    };
    let sine = additive(|h| if h == 1 { 1.0 } else { 0.0 }, |_| 0.0);
    let triangle = additive(
        |h| match h % 4 {
            1 => 1.0 / (h * h) as f64,
            3 => -1.0 / (h * h) as f64,
            _ => 0.0,
        },
        |_| 0.0,
    );
    let saw = additive(|h| 0.6 / h as f64, |_| 0.0);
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

/// One place on a random table's way: what its spectrum is made of. Every number is drawn from a range in which it sounds
/// like an instrument, so no table is picked from a list and none is noise.
#[derive(Clone, Copy)]
struct Colour {
    /// How fast the partials fall (1 is a saw), how much of the even ones there is, and where the top ends softly.
    tilt: f64,
    even: f64,
    top: f64,
    /// Hollows at every `1 / comb`-th partial and how deep they are, as a pulse has them.
    comb: f64,
    hollow: f64,
    /// Two resonances: the partial, the width in octaves and the gain.
    peaks: [(f64, f64, f64); 2],
    /// How much only every `Way::ring`-th partial is heard (bells, organs).
    ring: f64,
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

    fn colour(&mut self) -> Colour {
        let peak = |d: &mut Self| {
            let gain = d.between(-1.5, 7.0).max(0.0);
            (d.between(1.0, 5.2).exp2(), d.between(0.15, 0.7), gain)
        };
        Colour {
            tilt: self.between(0.65, 1.7),
            even: self.between(-0.4, 1.4).clamp(0.0, 1.0),
            top: self.between(3.0, 7.6).exp2(),
            comb: self.between(0.06, 0.5),
            hollow: self.between(-0.6, 1.0).max(0.0),
            peaks: [peak(self), peak(self)],
            ring: self.between(-1.0, 0.9).max(0.0),
        }
    }
}

impl Colour {
    fn mix(&self, to: &Self, t: f64) -> Self {
        let m = |a: f64, b: f64| a + (b - a) * t;
        let log = |a: f64, b: f64| m(a.ln(), b.ln()).exp();
        let peak = |k: usize| {
            let (a, b) = (self.peaks[k], to.peaks[k]);
            (log(a.0, b.0), m(a.1, b.1), m(a.2, b.2))
        };
        Self {
            tilt: m(self.tilt, to.tilt),
            even: m(self.even, to.even),
            top: log(self.top, to.top),
            comb: m(self.comb, to.comb),
            hollow: m(self.hollow, to.hollow),
            peaks: [peak(0), peak(1)],
            ring: m(self.ring, to.ring),
        }
    }

    /// The level of partial `h`.
    fn level(&self, h: usize, ring: usize) -> f64 {
        let n = h as f64;
        let mut level = n.powf(-self.tilt) * (-(n / self.top).powi(2)).exp();
        if h.is_multiple_of(2) {
            level *= self.even;
        }
        if h > 1 && h % ring != 1 % ring {
            level *= 1.0 - self.ring;
        }
        level *= 1.0 - self.hollow * (1.0 - (PI * n * self.comb).sin().abs());
        let lift: f64 = (self.peaks.iter())
            .map(|&(at, wide, gain)| gain * (-((n / at).log2() / wide).powi(2)).exp())
            .sum();
        level * (1.0 + lift)
    }
}

/// The frames of a random table: enough for a smooth way, small enough to be kept in a song.
pub const RANDOM_FRAMES: usize = 33;

/// The ways a random table can be made, each by a rule of its own, and the word its name begins with (owner, 29.12.:
/// one rule for all made them too alike).
const FAMILIES: [&str; 12] = [
    "Colour", "Glass", "Sync", "Fold", "Voice", "Phase", "Ring", "Steps", "Drawn", "Pulse",
    "Swarm", "Choir",
];

/// A table no one has heard before, by `seed`, and a name for it. The seed picks one of [`FAMILIES`], and that rule its own
/// numbers; every third table goes through a second rule on top. The key's own partial is always there, so a chord stays a
/// chord. Seeds in a row never give the same family twice.
pub fn random_table(seed: u64) -> (String, Vec<Vec<f32>>) {
    let mut draw = Draw(seed.wrapping_mul(0x5851_F42D_4C95_7F2D));
    let family = (seed % 12 * 5 % 12) as usize;
    let mut best = (f64::MIN, Vec::new());
    for _ in 0..8 {
        let frames = tidy(family_table(family, &mut draw));
        let score = moves(&frames);
        if score > best.0 {
            best = (score, frames);
        }
        if score >= 1.0 {
            break;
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
    let pick = |x: f64| ((x * 16.0) as usize).min(15);
    let name = format!(
        "{} {}{}",
        FAMILIES[family],
        FIRST[pick(draw.next())],
        LAST[pick(draw.next())]
    );
    (name, best.1)
}

/// The cycles of one table of `family`, as its rule makes them: not yet of one loudness.
fn family_table(family: usize, draw: &mut Draw) -> Vec<Vec<f64>> {
    let whole = |d: &mut Draw, from: usize, to: usize| {
        (from + (d.next() * (to - from + 1) as f64) as usize).min(to)
    };
    // The way through the table: straight on, there and back, late, or soon.
    let way = draw.next();
    let along = move |z: f64| match way {
        w if w < 0.45 => z,
        w if w < 0.6 => 1.0 - (2.0 * z - 1.0).abs(),
        w if w < 0.8 => z * z,
        _ => z.sqrt(),
    };
    let twist = (draw.next() > 0.66).then(|| (draw.between(0.05, 0.22), whole(draw, 1, 5)));
    let table = |cycle: &mut dyn FnMut(f64, f64) -> f64| -> Vec<Vec<f64>> {
        (0..RANDOM_FRAMES)
            .map(|k| {
                let z = along(k as f64 / (RANDOM_FRAMES - 1) as f64);
                (0..POINTS)
                    .map(|n| {
                        let x = n as f64 / POINTS as f64;
                        // The second rule: the cycle is read back and forth, more on its way.
                        let x = twist.map_or(x, |(by, turns)| {
                            (x + by * z * (TAU * turns as f64 * x).sin()).rem_euclid(1.0)
                        });
                        cycle(x, z)
                    })
                    .collect()
            })
            .collect()
    };
    let sine = |x: f64| (TAU * x).sin();
    let saw = |x: f64| 1.0 - 2.0 * x.rem_euclid(1.0);
    match family {
        // Three or four spectra, and the way from one to the next.
        0 => {
            let (levels, phases) = random_levels(draw);
            let made = frames_of(&levels, &phases);
            (made.into_iter())
                .map(|c| c.into_iter().map(f64::from).collect())
                .collect()
        }
        // FM of two sines on a third, in whole ratios: bells, glass, metal.
        1 => {
            let (r1, r2) = (whole(draw, 1, 7) as f64, whole(draw, 2, 13) as f64);
            let (a, b) = (draw.between(0.15, 0.9), draw.between(0.0, 0.5));
            let (a0, chain) = (draw.between(0.0, 0.12), draw.next() > 0.5);
            table(&mut |x, z| {
                let deep = a0 + (a - a0) * z;
                let second = b * z * sine(r2 * x);
                match chain {
                    true => sine(x + deep * sine(r1 * x + second)),
                    false => sine(x + deep * sine(r1 * x) + 0.6 * second),
                }
            })
        }
        // A wave that starts over with every cycle, ever faster.
        2 => {
            let (from, to) = (draw.between(1.0, 2.2), draw.between(4.0, 13.0));
            let (kind, soft) = (whole(draw, 0, 2), draw.between(0.0, 1.0));
            table(&mut |x, z| {
                let p = x * from * (to / from).powf(z);
                let v = match kind {
                    0 => saw(p),
                    1 => sine(p),
                    _ => saw(p) * sine(p),
                };
                // Its end is let down more or less softly.
                v * (1.0 - soft * x.powi(2)) + 0.25 * sine(x)
            })
        }
        // A wave that is turned up until it folds back on itself, off its middle.
        3 => {
            let (deep, off) = (draw.between(2.0, 9.0), draw.between(0.0, 0.8));
            let (second, odd) = (draw.between(0.0, 0.7), whole(draw, 2, 4) as f64);
            table(&mut |x, z| {
                let v = sine(x) + second * sine(odd * x);
                (0.5 * PI * ((1.0 + deep * z) * v + off * z)).sin()
            })
        }
        // Two resonances in every pulse, that go their own ways: a voice.
        4 => {
            let peak = |d: &mut Draw| {
                (
                    d.between(1.5, 5.0),
                    d.between(3.0, 26.0),
                    d.between(3.0, 11.0),
                )
            };
            let all = [peak(draw), peak(draw), peak(draw)];
            let cross = draw.next() > 0.5;
            table(&mut |x, z| {
                let mut v = 0.35 * sine(x);
                for (k, (a, b, fall)) in all.iter().enumerate() {
                    let z = if cross && k == 1 { 1.0 - z } else { z };
                    let at = a * (b / a).powf(z);
                    // The pulse begins at rest, so there is no edge.
                    v += (-fall * x).exp() * sine(at * x) * (1.0 - x) / (1.0 + k as f64 * 0.4);
                }
                v
            })
        }
        // Resonance by phase, as the CZ made it: a fast cosine under a window that falls.
        5 => {
            let (from, to) = (draw.between(1.0, 3.0), draw.between(6.0, 24.0));
            let kind = whole(draw, 0, 2);
            let body = draw.between(0.0, 0.8);
            table(&mut |x, z| {
                let window = match kind {
                    0 => 1.0 - x,
                    1 => 1.0 - (2.0 * x - 1.0).abs(),
                    _ => (2.0 - 2.0 * x).min(1.0),
                };
                let fast = (TAU * (from + (to - from) * z) * x).cos();
                window * (1.0 - fast) + body * sine(x)
            })
        }
        // One wave times another.
        6 => {
            let (a, b) = (whole(draw, 1, 5) as f64, whole(draw, 3, 17) as f64);
            let (hard, dry) = (draw.between(0.0, 5.0), draw.between(0.2, 0.7));
            table(&mut |x, z| {
                let ring = sine(a * x) * sine(b * x + 0.25 * z);
                let v = (1.0 - z) * sine(x) + z * ring;
                (v * (1.0 + hard * z)).tanh() + dry * z * sine(x)
            })
        }
        // Held values, as an old digital machine: their number and their heights change.
        7 => {
            let (few, many) = (whole(draw, 3, 7), whole(draw, 12, 40));
            let heights: Vec<f64> = (0..64).map(|_| draw.between(-1.0, 1.0)).collect();
            let smooth = draw.next() > 0.5;
            table(&mut |x, z| {
                let n =
                    few as f64 * (many as f64 / few as f64).powf(if smooth { z } else { 1.0 - z });
                let k = ((x * n) as usize).min(63);
                let held = heights[k] * z + (1.0 - z) * sine((k as f64 + 0.5) / n.ceil());
                0.8 * held + 0.35 * sine(x)
            })
        }
        // Four shapes drawn through a few points, and the way from one to the next.
        8 => {
            let shapes: Vec<Vec<f64>> = (0..4)
                .map(|_| {
                    let n = whole(draw, 3, 11);
                    (0..n).map(|_| draw.between(-1.0, 1.0)).collect()
                })
                .collect();
            let edges = draw.next();
            table(&mut |x, z| {
                let through = |all: &[f64]| {
                    let at = x * all.len() as f64;
                    let (k, t) = (at as usize % all.len(), at.fract());
                    let (a, b) = (all[k], all[(k + 1) % all.len()]);
                    let round = t * t * (3.0 - 2.0 * t);
                    let t = round + edges * ((8.0 * (t - 0.5)).clamp(-0.5, 0.5) + 0.5 - round);
                    a + (b - a) * t
                };
                let at = z * 2.999;
                let k = at as usize;
                let t = at.fract();
                through(&shapes[k]) * (1.0 - t) + through(&shapes[k + 1]) * t + 0.3 * sine(x)
            })
        }
        // Edges that go through one another: a pulse, its copy and their wander.
        9 => {
            let (a, b) = (draw.between(0.1, 0.5), draw.between(0.5, 0.96));
            let (c, d) = (draw.between(0.0, 1.0), draw.between(0.0, 1.0));
            let level = draw.between(0.3, 1.0);
            let sawed = draw.next() > 0.5;
            table(&mut |x, z| {
                let wide = a + (b - a) * z;
                let edge = |x: f64| if x.rem_euclid(1.0) < wide { 1.0 } else { -1.0 };
                let other = x + c + (d - c) * z;
                let second = if sawed { saw(other) } else { edge(2.0 * other) };
                edge(x) - level * second + 0.3 * sine(x)
            })
        }
        // A few far partials that come and go one after another over the key's own.
        10 => {
            let all: Vec<(f64, f64, f64, f64)> = (0..whole(draw, 6, 12))
                .map(|_| {
                    let at = draw.between(1.0, 5.6).exp2().round();
                    (at, draw.next(), draw.between(0.08, 0.35), draw.next())
                })
                .collect();
            table(&mut |x, z| {
                let far = all.iter().map(|&(h, at, wide, phase)| {
                    0.6 * (-((z - at) / wide).powi(2)).exp() * sine(h * x + phase)
                });
                0.7 * sine(x) + far.sum::<f64>()
            })
        }
        // Seven of one wave, that drift apart in their cycle: wide and hollow by turns.
        _ => {
            let kind = whole(draw, 0, 2);
            let drift: Vec<f64> = (0..7).map(|_| draw.between(-1.0, 1.0)).collect();
            let far = draw.between(0.2, 1.0);
            table(&mut |x, z| {
                let all = drift.iter().map(|d| {
                    let x = x + far * z * d;
                    match kind {
                        0 => saw(x),
                        1 => sine(x) + 0.5 * sine(3.0 * x) + 0.4 * sine(8.0 * x),
                        _ => 1.0 - 4.0 * (x.rem_euclid(1.0) - 0.5).abs(),
                    }
                });
                all.sum::<f64>() / 7.0 + 0.2 * sine(x)
            })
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

/// The levels of every frame's partials, and the phases they all share.
fn random_levels(draw: &mut Draw) -> (Vec<Vec<f64>>, Vec<f64>) {
    let stops = 3 + usize::from(draw.next() > 0.5);
    let colours: Vec<Colour> = (0..stops).map(|_| draw.colour()).collect();
    let ring = 2 + (draw.next() * 5.0) as usize;
    // All together (an edge, as a saw), slowly apart (a chirp), or a little loose.
    let (kind, bend) = (draw.next(), draw.between(0.002, 0.02));
    let phases = (1..=PARTIALS)
        .map(|h| match kind {
            k if k < 0.45 => 0.0,
            k if k < 0.75 => bend * (h * h) as f64,
            _ => draw.next() * PI * 0.8,
        })
        .collect();
    let frames = (0..RANDOM_FRAMES)
        .map(|i| {
            let at = i as f64 / (RANDOM_FRAMES - 1) as f64 * (stops - 1) as f64;
            let k = (at as usize).min(stops - 2);
            let colour = colours[k].mix(&colours[k + 1], at - k as f64);
            let mut levels: Vec<f64> = (1..=PARTIALS).map(|h| colour.level(h, ring)).collect();
            let top = levels.iter().copied().fold(0.0, f64::max);
            levels[0] = levels[0].max(0.3 * top);
            let power = levels.iter().map(|v| v * v).sum::<f64>().sqrt();
            levels.iter_mut().for_each(|v| *v /= power);
            levels
        })
        .collect();
    (frames, phases)
}

fn frames_of(levels: &[Vec<f64>], phases: &[f64]) -> Vec<Vec<f32>> {
    let mut cycles = vec![vec![0.0_f64; POINTS]; levels.len()];
    for (k, phase) in phases.iter().enumerate() {
        // The partial once, turned on from point to point; then in every frame as loud as it is there.
        let (turn, mut at) = (TAU * (k + 1) as f64 / POINTS as f64, *phase);
        for n in 0..POINTS {
            let v = at.sin();
            for (cycle, levels) in cycles.iter_mut().zip(levels) {
                cycle[n] += v * levels[k];
            }
            at += turn;
        }
    }
    let top = cycles.iter().flatten().fold(0.0_f64, |t, v| t.max(v.abs()));
    let scale = 0.98 / top.max(1e-9);
    (cycles.into_iter())
        .map(|c| c.into_iter().map(|v| (v * scale) as f32).collect())
        .collect()
}

#[cfg(test)]
mod random_tests {
    use super::*;

    #[test]
    fn random_tables_are_clean_move_and_differ() {
        let mut seen: Vec<Vec<f32>> = Vec::new();
        for seed in 0..24 {
            let (name, frames) = random_table(seed);
            assert!(!name.is_empty());
            assert_eq!(frames.len(), RANDOM_FRAMES);
            for f in &frames {
                assert_eq!(f.len(), POINTS);
                let mean = f.iter().sum::<f32>() / f.len() as f32;
                let rms = (f.iter().map(|v| v * v).sum::<f32>() / f.len() as f32).sqrt();
                let peak = f.iter().fold(0.0_f32, |t, v| t.max(v.abs()));
                assert!(mean.abs() < 1e-3 && peak <= 1.0, "{seed}: {mean} {peak}");
                // Neither silent nor a needle.
                assert!(rms > 0.05 && peak / rms < 9.0, "{seed}: {rms} {peak}");
            }
            // A second throw is another kind of sound.
            let kind = |seed: u64| random_table(seed).0.split(' ').next().unwrap().to_owned();
            assert_ne!(kind(seed), kind(seed + 1));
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
            assert_eq!(random_table(seed).0, name);
        }
    }
}
