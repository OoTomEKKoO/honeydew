//! CYCLES: single turns cut out of the sound, one behind the other, played as an oscillator plays a wavetable. Whatever the
//! sound is, it is in tune on every key, as long as the key is held, and POSITION and SPEED go through how it changes.
//!
//! A turn is as long as the sound's own pitch says at its place; where it has none, as the nearest place that has one
//! ([`periods`]). Its end runs over into its beginning, and it is turned until it lies best over the one before, so that
//! going from one to the next changes the colour and cancels nothing. A sound in stereo has turns of its own on either side.

use super::source::Source;
use crate::wavetable::{FRAME_LEN, FrameTable};

/// How many turns are cut, at most: one for every [`EVERY`] seconds of the sound.
const MOST: usize = 128;
const EVERY: f64 = 0.015;
/// The pitches a turn is looked for in, in Hz.
const LOWEST: f64 = 32.0;
const HIGHEST: f64 = 1_000.0;
/// How sure a pitch must be to count.
const SURE: f32 = 0.8;

/// The length of a turn in frames at each of `n` places that has one, by how well the sound lies over itself moved by it.
fn found(source: &Source, n: usize) -> (Vec<Option<f64>>, f64) {
    let rate = source.rate;
    let (short, long) = ((rate / HIGHEST) as usize, (rate / LOWEST) as usize);
    // The sound is looked at in coarse steps first, about 11 kHz, then finely around what was found.
    let coarse = ((rate / 11_025.0).round() as usize).max(1);
    let level = coarse.ilog2() as usize;
    let at = |place: usize| place as f64 / n.max(1) as f64 * source.frames as f64;
    let found: Vec<Option<f64>> = (0..n)
        .map(|k| {
            // The pitch is looked for at every other place: its colour changes quicker than a sound's pitch.
            if k % 2 == 1 {
                return None;
            }
            let from = (at(k) as usize).min(source.frames.saturating_sub(2 * long + 2));
            let read = |i: usize| source.quick(level, (from + i) as f64 + 1.0).0;
            let many = long / coarse;
            let x: Vec<f32> = (0..2 * many + 1).map(|i| read(i * coarse)).collect();
            let fits = |lag: usize| {
                let (mut both, mut a, mut b) = (0.0_f32, 1e-9_f32, 1e-9_f32);
                for i in 0..many {
                    let (p, q) = (x[i], x[i + lag]);
                    both += p * q;
                    a += p * p;
                    b += q * q;
                }
                both / (a * b).sqrt()
            };
            let all: Vec<f32> = (0..=many).map(fits).collect();
            // The shortest one that fits nearly as well as the best: not two turns for one.
            let first = (short / coarse).max(2);
            let best = (first..many).map(|l| all[l]).fold(0.0, f32::max);
            if best < SURE {
                return None;
            }
            let lag = (first..many)
                .find(|&l| all[l] > 0.93 * best && all[l] >= all[l - 1] && all[l] >= all[l + 1])?;
            // Between two steps by the parabola through the three.
            let (a, b, c) = (all[lag - 1], all[lag], all[lag + 1]);
            let bow = a - 2.0 * b + c;
            let off = if bow.abs() > 1e-9 {
                0.5 * (a - c) / bow
            } else {
                0.0
            };
            Some((lag as f64 + f64::from(off.clamp(-0.5, 0.5))) * coarse as f64)
        })
        .collect();
    let mut sure: Vec<f64> = found.iter().flatten().copied().collect();
    sure.sort_by(f64::total_cmp);
    // A sound of noise alone: as if it were a low C.
    let usual = sure.get(sure.len() / 2).copied().unwrap_or(rate / 130.81);
    (found, usual)
}

/// The turn `source` has for most of its time, in frames; `None` for a sound without a pitch.
pub(super) fn tone(source: &Source) -> Option<f64> {
    let (found, usual) = found(source, 32);
    let sure = found.iter().flatten().count();
    (sure >= 5).then_some(usual)
}

/// The length of a turn in frames at each of `n` places; where there is none, as the nearest one.
fn periods(source: &Source, n: usize) -> Vec<f64> {
    let (found, usual) = found(source, n);
    let near = |k: usize| {
        (0..n)
            .filter_map(|j| found[j].map(|p| (j.abs_diff(k), p)))
            .min_by_key(|(d, _)| *d)
            .map(|(_, p)| p)
    };
    (0..n)
        .map(|k| {
            let own = near(k).unwrap_or(usual);
            // An octave off is a mistake of the ear, not of the sound.
            let octaves = (own / usual).log2().round();
            own / octaves.exp2()
        })
        .collect()
}

/// The turn that begins at `at` and is `long` frames, of its side `side`, its end run over into what comes before it.
fn turn(source: &Source, at: f64, long: f64, side: usize) -> Vec<f32> {
    (0..FRAME_LEN)
        .map(|n| {
            let t = n as f64 / FRAME_LEN as f64;
            let read = |at: f64| <[f32; 2]>::from(source.fine(0, at))[side];
            let b = (0.5 - 0.5 * (std::f64::consts::PI * t).cos()) as f32;
            read(at + t * long) * (1.0 - b) + read(at + (t - 1.0) * long) * b
        })
        .collect()
}

/// How far `x` is to be turned to lie best over `like`, in points.
fn over(x: &[f32], like: &[f32]) -> usize {
    const STEP: usize = 8;
    let few = |x: &[f32]| x.iter().copied().step_by(STEP).collect::<Vec<f32>>();
    let (a, b) = (few(x), few(like));
    let n = a.len();
    let fit = |by: usize| (0..n).map(|i| a[(i + by) % n] * b[i]).sum::<f32>();
    let best = (0..n)
        .map(|by| (fit(by), by))
        .max_by(|p, q| p.0.total_cmp(&q.0));
    best.map_or(0, |(_, by)| by * STEP)
}

/// The turns of a sound: each side has its own, of the same places and as long.
pub(super) struct Turns {
    pub left: FrameTable,
    /// `None` for a sound that is the same on both sides.
    pub right: Option<FrameTable>,
    /// How loud either side is beside the other at each place: every turn by itself is as loud as any.
    sides: Vec<[f32; 2]>,
}

impl Turns {
    /// How loud left and right are at `position` (0 … 1).
    pub fn sides(&self, position: f32) -> [f32; 2] {
        let (k, mix) = self.left.spot(position);
        let of = |k: usize| self.sides.get(k).copied().unwrap_or([1.0; 2]);
        let (a, b) = (of(k), of((k + 1).min(self.sides.len().max(1) - 1)));
        [0, 1].map(|c| a[c] + (b[c] - a[c]) * mix)
    }
}

/// The turns of `source`, made ready to be read at any pitch; `None` for a sound too short to have one.
pub(super) fn cut(source: &Source) -> Option<Turns> {
    if source.frames < 64 {
        return None;
    }
    let seconds = source.frames as f64 / source.rate;
    let n = ((seconds / EVERY) as usize).clamp(2, MOST);
    let periods = periods(source, n);
    let stereo = source.is_stereo();
    let (left, loud) = side(source, &periods, 0);
    let (right, other) = match stereo {
        true => side(source, &periods, 1),
        false => (Vec::new(), Vec::new()),
    };
    let sides = loud.iter().zip(&other).map(|(&l, &r)| {
        // Together as loud as two alike.
        let both = (0.5 * (l * l + r * r)).sqrt().max(1e-9);
        [l / both, r / both]
    });
    Some(Turns {
        left: FrameTable::from_cycles(&left)?,
        right: match stereo {
            true => Some(FrameTable::from_cycles(&right)?),
            false => None,
        },
        sides: sides.collect(),
    })
}

/// The turns of one side at every one of `periods`, each lying best over the one before, and how loud it was.
fn side(source: &Source, periods: &[f64], side: usize) -> (Vec<Vec<f32>>, Vec<f32>) {
    let n = periods.len();
    let mut cycles: Vec<Vec<f32>> = Vec::with_capacity(n);
    for (k, &long) in periods.iter().enumerate() {
        let last = (source.frames as f64 - long).max(0.0);
        let at = (k as f64 / n as f64 * source.frames as f64).clamp(long.min(last), last);
        let mut x = turn(source, at, long, side);
        // Its middle is nothing: a turn has no weight to one side.
        let mean = x.iter().sum::<f32>() / x.len() as f32;
        x.iter_mut().for_each(|v| *v -= mean);
        let by = match cycles.last() {
            Some(before) => over(&x, before),
            None => {
                // The first one begins where its own wave goes up through the middle.
                let sine: Vec<f32> = (0..FRAME_LEN)
                    .map(|n| (std::f32::consts::TAU * n as f32 / FRAME_LEN as f32).sin())
                    .collect();
                over(&x, &sine)
            }
        };
        x.rotate_left(by);
        cycles.push(x);
    }
    // Where the sound is all but silent, a turn is no tone but its noise made loud: the one before goes on.
    let loud = |x: &[f32]| x.iter().fold(0.0_f32, |p, v| p.max(v.abs()));
    let top = cycles.iter().map(|x| loud(x)).fold(0.0, f32::max);
    for k in 1..cycles.len() {
        if loud(&cycles[k]) < 0.004 * top {
            cycles[k] = cycles[k - 1].clone();
        }
    }
    let rms = |x: &Vec<f32>| (x.iter().map(|v| v * v).sum::<f32>() / x.len() as f32).sqrt();
    let loud = cycles.iter().map(rms).collect();
    (cycles, loud)
}
