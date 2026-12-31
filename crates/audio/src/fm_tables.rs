//! The wavetables of the MOD bar's FM: start points for bending, each a way from calm to wild (chosen by ear by the owner,
//! 31.12.; `examples/klang8.rs` played them against the older ones). Made from maths, with no sampled content.
//!
//! A song keeps a table as one number. Below [`FIRST`] they are the Wavetable Osc's items, which songs from before play on;
//! new ones are only ever added at the end of [`NEW`].

use std::f64::consts::{PI, TAU};
use std::sync::{Arc, OnceLock};

use crate::wavetable::FrameTable;
use crate::wavetable_osc;

const FRAMES: usize = 33;
const POINTS: usize = 2048;

/// The number of the first table of [`NEW`].
pub const FIRST: usize = 32;
/// The one a new FM has: it starts on a sine.
pub const BASIC: usize = FIRST;
/// The osc's items that are still offered: nothing new was better than these two.
const VOWELS: usize = 6;
const SCRAMBLE: usize = 18;
/// What the list offers, in its order.
pub const OFFERED: [usize; 12] = [
    BASIC,
    FIRST + 1,
    FIRST + 2,
    FIRST + 3,
    FIRST + 4,
    FIRST + 5,
    FIRST + 6,
    FIRST + 7,
    FIRST + 8,
    FIRST + 9,
    VOWELS,
    SCRAMBLE,
];

/// A value at place `z` (0 … 1) of the way and `p` (0 … 1) of the cycle.
type Shape = fn(f64, f64) -> f64;
const NEW: [(&str, Shape); 10] = [
    ("Basic Shapes", |z, p| basic(z, p)),
    // A sine leans over, ever further, and stays round until late.
    ("Lean", |z, p| {
        let k = 0.94 * z.powf(0.7);
        let mut y = 0.0;
        // Leaning on itself, solved in steps.
        for _ in 0..60 {
            y = 0.5 * y + 0.5 * sin(p - k * y / TAU);
        }
        y
    }),
    // A sine folded back at its tops, again and again.
    ("Fold", |z, p| {
        let much = 0.25 + 1.6 * z;
        sin(much * sin(p) + 0.12 * z)
    }),
    // A bump that gets narrower: a kick in each cycle, and rest between.
    ("Kick", |z, p| {
        let wide = 0.2 * (0.045_f64).powf(z);
        let x = (p - 0.5) / wide;
        let bump = (-0.5 * x * x).exp();
        sin(p) * (1.0 - rise(z, 0.0, 0.15)) + 1.4 * bump * rise(z, 0.0, 0.15) - 0.9 * x * bump * z
    }),
    // Overtones come one after the other, each taking the place of the one before.
    ("Stack", |z, p| {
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
    ("Zap", |z, p| {
        let fast = 1.0 + 9.0 * z.powf(1.3);
        let fade = (1.0 - p.powi(2)).powf(0.4 + 2.0 * z);
        sin(fast * p) * fade * (1.0 - p.powi(24))
    }),
    // FM in FM: a sine bent by itself, then by its fourth too.
    ("Deep", |z, p| {
        let (a, b) = (1.7 * rise(z, 0.0, 0.5), 3.4 * rise(z, 0.3, 1.0));
        sin(p + (a * sin(p + 0.25) + b * sin(4.0 * p + 0.1)) / TAU)
    }),
    // A sine and its third wound round each other, ever tighter.
    ("Twist", |z, p| {
        let (a, b) = (0.42 * z, 0.16 * rise(z, 0.35, 1.0));
        sin(p + a * sin(2.0 * p + 0.15) + b * sin(7.0 * p)) + 0.45 * z * sin(3.0 * p + a * sin(p))
    }),
    // Far apart overtones over a sine, a struck sheet.
    ("Metal", |z, p| {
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
    ("Growl", |z, p| {
        (1..=40)
            .map(|h| {
                let x = (f64::from(h) * 0.618_034 + 0.21).fract();
                let there = 1.0 - rise(f64::from(h), 2.0 + 14.0 * z, 6.0 + 34.0 * z);
                let (much, at) = match h {
                    1 => (1.0, 0.0),
                    _ => (
                        there * (0.35 + 0.9 * x) / f64::from(h).powf(0.6),
                        0.5 * (f64::from(h) * 0.754_877).fract() + 0.35 * z * x,
                    ),
                };
                much * sin(f64::from(h) * p + at)
            })
            .sum()
    }),
];

fn sin(x: f64) -> f64 {
    (TAU * x).sin()
}

/// Smooth from 0 to 1 while `x` goes from `a` to `b`.
fn rise(x: f64, a: f64, b: f64) -> f64 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Sine, triangle, a saw that rises, square and pulse, each on a quarter of the way and as loud as the next, their edges
/// rounded, so that what they bend does not click at them.
fn basic(z: f64, p: f64) -> f64 {
    let at = z * 4.0;
    let k = (at as usize).min(3);
    let part = at - k as f64;
    // What brings each to the loudness of the sine.
    static EVEN: OnceLock<[f64; 5]> = OnceLock::new();
    let even = EVEN.get_or_init(|| {
        std::array::from_fn(|k| {
            let cycle = (0..POINTS).map(|n| wave(k, n as f64 / POINTS as f64));
            (POINTS as f64 / cycle.map(|v| v * v).sum::<f64>()).sqrt()
        })
    });
    let one = |k: usize, much: f64| match much > 0.0 {
        true => much * even[k] * wave(k, p),
        false => 0.0,
    };
    one(k, 1.0 - part) + one(k + 1, part)
}

/// The waves of [`basic`].
fn wave(k: usize, p: f64) -> f64 {
    let soft = |h: usize| (-(h as f64 / 22.0).powf(1.5)).exp();
    let pulse = |w: f64| -> f64 {
        (1..=80)
            .map(|h| {
                let x = PI * h as f64;
                soft(h) * (x * w).sin() / h as f64 * (TAU * h as f64 * (p - w / 2.0)).cos()
            })
            .sum()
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
        3 => pulse(0.5),
        _ => pulse(0.25),
    }
}

fn cycles(f: Shape) -> Vec<Vec<f32>> {
    (0..FRAMES)
        .map(|i| {
            let z = i as f64 / (FRAMES - 1) as f64;
            let cycle: Vec<f64> = (0..POINTS)
                .map(|n| f(z, n as f64 / POINTS as f64))
                .collect();
            let mean = cycle.iter().sum::<f64>() / POINTS as f64;
            let top = cycle.iter().fold(1e-6_f64, |t, v| t.max((v - mean).abs()));
            cycle
                .iter()
                .map(|v| ((v - mean) / top * 0.99) as f32)
                .collect()
        })
        .collect()
}

/// The name of table `number`.
pub fn name(number: usize) -> &'static str {
    match number.checked_sub(FIRST) {
        Some(k) => NEW[k.min(NEW.len() - 1)].0,
        None => wavetable_osc::table_name(number),
    }
}

/// App thread: table `number`, built on first use. One of a newer app is the last there is.
pub fn table(number: usize) -> Arc<FrameTable> {
    static BUILT: [OnceLock<Arc<FrameTable>>; NEW.len()] = [const { OnceLock::new() }; NEW.len()];
    let Some(k) = number.checked_sub(FIRST) else {
        return wavetable_osc::table(number);
    };
    let k = k.min(NEW.len() - 1);
    let built = BUILT[k].get_or_init(|| {
        let table = FrameTable::from_cycles(&cycles(NEW[k].1));
        Arc::new(table.expect("a built-in table builds"))
    });
    Arc::clone(built)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_table_is_clean_and_goes_somewhere() {
        let mut names = Vec::new();
        for number in OFFERED {
            let (name, table) = (name(number), table(number));
            assert!(!names.contains(&name), "{name} twice");
            names.push(name);
            let last = table.frames() - 1;
            let [first, end] = [0, last].map(|k| table.outline(k, 256));
            assert!(first.iter().chain(&end).all(|v| v.is_finite()), "{name}");
            let apart = (first.iter().zip(&end)).fold(0.0_f32, |t, (a, b)| t.max((a - b).abs()));
            assert!(apart > 0.05, "{name}: {apart}");
        }
    }

    #[test]
    fn basic_shapes_starts_on_a_sine_and_its_saw_rises() {
        let all = cycles(NEW[0].1);
        for (n, v) in all[0].iter().enumerate() {
            let sine = 0.99 * sin(n as f64 / POINTS as f64) as f32;
            assert!((v - sine).abs() < 1e-3, "{n}");
        }
        // From its lowest shortly after the start to its highest shortly before the end.
        let saw = &all[FRAMES / 2];
        assert!(saw[POINTS / 4] < saw[POINTS / 2] && saw[POINTS / 2] < saw[3 * POINTS / 4]);
        assert_eq!(name(BASIC), "Basic Shapes");
    }
}
