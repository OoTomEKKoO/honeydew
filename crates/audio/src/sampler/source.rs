//! What the sampler plays from: the sound, its octaves below for playing it faster without folding, and where it is hit.
//! All of it is made once on the app thread and shared by every sampler that plays the sound.

use std::sync::{Arc, Mutex, OnceLock, Weak};

use crate::sample::SampleData;
use crate::slicer::{Onsets, tempo};

/// Taps of the reading kernel, and how finely it is tabled between two frames.
pub(super) const TAPS: usize = 16;
const PHASES: usize = 256;
/// Taps of the filter before an octave is dropped, to either side.
const HALF: usize = 23;
/// At most so many octaves are kept.
const OCTAVES: usize = 7;
/// How much faster than its own rate a level is read at most. What folds then lies above what one hears, and nothing
/// under three quarters of the band is lost.
const FASTEST: f64 = 1.5;
/// Longer sounds are not looked through for hits and tempo.
const LOOKED_AT_SECONDS: usize = 40;

/// The zeroth Bessel function, for the Kaiser window.
fn bessel(x: f64) -> f64 {
    let (mut sum, mut term, mut k) = (1.0, 1.0, 1.0);
    while term > 1e-12 * sum {
        term *= (x / (2.0 * k)).powi(2);
        sum += term;
        k += 1.0;
    }
    sum
}

/// A sinc of `cut` of the band under a Kaiser window `half` wide, at `x` frames.
fn windowed(x: f64, cut: f64, half: f64, beta: f64) -> f64 {
    if x.abs() >= half {
        return 0.0;
    }
    let a = std::f64::consts::PI * x * cut;
    let sinc = if a.abs() < 1e-9 { 1.0 } else { a.sin() / a };
    cut * sinc * bessel(beta * (1.0 - (x / half).powi(2)).sqrt()) / bessel(beta)
}

/// The reading kernel: at a whole frame it is that frame itself.
fn kernel() -> &'static [[f32; TAPS]] {
    static KERNEL: OnceLock<Vec<[f32; TAPS]>> = OnceLock::new();
    KERNEL.get_or_init(|| {
        let half = TAPS as f64 / 2.0;
        (0..=PHASES)
            .map(|p| {
                let t = p as f64 / PHASES as f64;
                let raw: [f64; TAPS] =
                    std::array::from_fn(|k| windowed(k as f64 - (half - 1.0) - t, 1.0, half, 8.0));
                let sum: f64 = raw.iter().sum();
                raw.map(|v| (v / sum) as f32)
            })
            .collect()
    })
}

/// `x` at half its rate, what would fold filtered away first.
fn octave_down(x: &[f32]) -> Arc<[f32]> {
    let taps: Vec<f64> = (0..=HALF)
        .map(|k| windowed(k as f64, 0.46, HALF as f64 + 1.0, 8.0))
        .collect();
    let sum = taps[0] + 2.0 * taps[1..].iter().sum::<f64>();
    let taps: Vec<f32> = taps.iter().map(|t| (t / sum) as f32).collect();
    let at = |i: isize| match usize::try_from(i) {
        Ok(i) => x.get(i).copied().unwrap_or(0.0),
        Err(_) => 0.0,
    };
    (0..x.len().div_ceil(2))
        .map(|n| {
            let c = 2 * n as isize;
            let mut y = taps[0] * at(c);
            for (k, t) in taps.iter().enumerate().skip(1) {
                y += t * (at(c - k as isize) + at(c + k as isize));
            }
            y
        })
        .collect()
}

/// A sound made ready to be played by the sampler.
pub struct Source {
    /// Left and right from the sound's own rate downwards, each half the one before; right is left's for mono.
    levels: Vec<[Arc<[f32]>; 2]>,
    pub rate: f64,
    pub frames: usize,
    /// Where it is hit, in frames, in order.
    pub hits: Vec<usize>,
    /// How long it is in beats, when that can be told.
    pub beats: Option<f64>,
    /// How loud it is over all.
    pub loud: f32,
    /// How long a turn of its tone is, in frames; `None` without one.
    pub tone: Option<f64>,
    /// The turns CYCLES plays, cut when they are first asked for; none for a sound too short.
    cycles: OnceLock<Option<super::cycles::Turns>>,
}

impl Source {
    /// App thread or a worker: `sample` made ready, or the one that already is. It is kept as long as the sound is, so
    /// that what a worker made is there when the engine is built, and the audio thread never is the last to let go.
    pub fn of(sample: &Arc<SampleData>) -> Arc<Self> {
        type Made = Vec<(Weak<SampleData>, Arc<Source>)>;
        static MADE: Mutex<Made> = Mutex::new(Vec::new());
        let mut made = MADE.lock().unwrap_or_else(|e| e.into_inner());
        made.retain(|(of, _)| of.strong_count() > 0);
        let there = (made.iter())
            .find(|(of, _)| std::ptr::eq(of.as_ptr(), Arc::as_ptr(sample)))
            .map(|(_, is)| is.clone());
        if let Some(there) = there {
            return there;
        }
        // Others need not wait while it is made.
        drop(made);
        let new = Arc::new(Self::new(sample));
        let mut made = MADE.lock().unwrap_or_else(|e| e.into_inner());
        made.push((Arc::downgrade(sample), new.clone()));
        new
    }

    fn new(sample: &SampleData) -> Self {
        let _ = kernel();
        super::spectral::ready();
        let mut levels = vec![[
            sample.left.clone(),
            sample.right.clone().unwrap_or_else(|| sample.left.clone()),
        ]];
        while levels.len() < OCTAVES && levels[levels.len() - 1][0].len() > 4 * TAPS {
            let [left, right] = &levels[levels.len() - 1];
            let low = octave_down(left);
            let high = match Arc::ptr_eq(left, right) {
                true => low.clone(),
                false => octave_down(right),
            };
            levels.push([low, high]);
        }
        let (rate, frames) = (sample.sample_rate.max(1), sample.frames());
        let short = frames <= LOOKED_AT_SECONDS * rate as usize;
        let hits = match short && frames > 0 {
            true => Onsets::of(sample).clear(sample, 0.6, 512),
            false => Vec::new(),
        };
        let seconds = frames as f64 / f64::from(rate);
        let told = sample.meta.beats.filter(|&b| b > 0).map(f64::from);
        let beats = told.or_else(|| {
            let bpm = short.then(|| tempo(sample)).flatten()?;
            // A loop is whole beats, most often a power of two of them.
            let near = seconds * bpm / 60.0;
            let two = near.max(0.25).log2().round().exp2();
            Some(match (near / two - 1.0).abs() < 0.06 {
                true => two,
                false => near.round().max(1.0),
            })
        });
        let power = |x: &[f32]| x.iter().map(|v| v * v).sum::<f32>() / x.len().max(1) as f32;
        let [left, right] = &levels[0];
        let loud = (0.5 * (power(left) + power(right))).sqrt();
        let mut new = Self {
            levels,
            tone: None,
            loud,
            rate: f64::from(rate),
            frames,
            hits,
            beats,
            cycles: OnceLock::new(),
        };
        new.tone = (frames > 4_096)
            .then(|| super::cycles::tone(&new))
            .flatten();
        new
    }

    /// App thread: cuts the turns, if they are not there yet.
    pub(super) fn make_cycles(&self) {
        self.cycles.get_or_init(|| super::cycles::cut(self));
    }

    /// The turns, if they are there.
    pub(super) fn cycles(&self) -> Option<&super::cycles::Turns> {
        self.cycles.get()?.as_ref()
    }

    /// Whether its two sides are not the same.
    pub(super) fn is_stereo(&self) -> bool {
        let [left, right] = &self.levels[0];
        !Arc::ptr_eq(left, right) && left != right
    }

    /// The level to read when the sound runs `speed` frames of its own a frame.
    pub(super) fn level(&self, speed: f64) -> usize {
        let k = (speed.abs() / FASTEST).max(1.0).log2().ceil() as usize;
        k.min(self.levels.len() - 1)
    }

    /// The sound at frame `at`, read from `level` as finely as can be.
    #[inline]
    pub(super) fn fine(&self, level: usize, at: f64) -> (f32, f32) {
        let [left, right] = &self.levels[level];
        let at = at / (1_u32 << level) as f64;
        if !(at >= 0.0 && at < left.len() as f64) {
            return (0.0, 0.0);
        }
        let (i, t) = (at as usize, at.fract() * PHASES as f64);
        let (p, f) = (t as usize, t.fract() as f32);
        let table = kernel();
        let (a, b) = (&table[p], &table[p + 1]);
        let first = i as isize - (TAPS as isize / 2 - 1);
        let mono = Arc::ptr_eq(left, right);
        let (mut l, mut r) = (0.0, 0.0);
        if first >= 0 && first as usize + TAPS <= left.len() {
            let first = first as usize;
            let xl = &left[first..first + TAPS];
            for k in 0..TAPS {
                l += xl[k] * (a[k] + (b[k] - a[k]) * f);
            }
            if mono {
                return (l, l);
            }
            let xr = &right[first..first + TAPS];
            for k in 0..TAPS {
                r += xr[k] * (a[k] + (b[k] - a[k]) * f);
            }
            return (l, r);
        }
        // At the ends there is nothing outside.
        for k in 0..TAPS {
            if let Ok(n) = usize::try_from(first + k as isize)
                && n < left.len()
            {
                let w = a[k] + (b[k] - a[k]) * f;
                l += left[n] * w;
                r += right[n] * w;
            }
        }
        (l, r)
    }

    /// The sound at frame `at`, read from `level` on a cubic: for grains, of which many sound at once.
    #[inline]
    pub(super) fn quick(&self, level: usize, at: f64) -> (f32, f32) {
        let [left, right] = &self.levels[level];
        let at = at / (1_u32 << level) as f64;
        if !(at >= 1.0 && at + 2.0 < left.len() as f64) {
            return (0.0, 0.0);
        }
        let (i, t) = (at as usize, at.fract() as f32);
        let cubic = |x: &[f32]| {
            let (p0, p1, p2, p3) = (x[i - 1], x[i], x[i + 1], x[i + 2]);
            let c1 = 0.5 * (p2 - p0);
            let c2 = p0 - 2.5 * p1 + 2.0 * p2 - 0.5 * p3;
            let c3 = 0.5 * (p3 - p0) + 1.5 * (p1 - p2);
            ((c3 * t + c2) * t + c1) * t + p1
        };
        let l = cubic(left);
        (
            l,
            if Arc::ptr_eq(left, right) {
                l
            } else {
                cubic(right)
            },
        )
    }

    /// As [`Self::quick`] for a whole row of places, `step` frames after each other from `from` on. `false`, and nothing
    /// is read, when one of them is too near an end.
    pub(super) fn straight(
        &self,
        level: usize,
        from: f64,
        step: f64,
        left: &mut [f32],
        right: &mut [f32],
    ) -> bool {
        let [xl, xr] = &self.levels[level];
        let down = 1.0 / (1_u32 << level) as f64;
        let (from, step) = (from * down, step * down);
        let last = from + step * left.len() as f64;
        let (low, high) = (from.min(last), from.max(last));
        if !(low >= 2.0 && high + 3.0 < xl.len() as f64) {
            return false;
        }
        // Counted in whole numbers, 32 bits of them for the part between two frames.
        const ONE: f64 = 4_294_967_296.0;
        let (at, on) = ((from * ONE) as i64, (step * ONE) as i64);
        let read = |x: &[f32], to: &mut [f32]| {
            let mut at = at;
            for to in to {
                let i = (at >> 32) as usize;
                let t = (at as u32 >> 8) as f32 * (1.0 / 16_777_216.0);
                at += on;
                let Some(&[p0, p1, p2, p3]) = x[i - 1..].first_chunk() else {
                    continue;
                };
                let c1 = 0.5 * (p2 - p0);
                let c2 = p0 - 2.5 * p1 + 2.0 * p2 - 0.5 * p3;
                let c3 = 0.5 * (p3 - p0) + 1.5 * (p1 - p2);
                *to = ((c3 * t + c2) * t + c1) * t + p1;
            }
        };
        read(xl, left);
        if Arc::ptr_eq(xl, xr) {
            right.copy_from_slice(left);
        } else {
            read(xr, right);
        }
        true
    }

    /// The frames [`Self::alike`] compares, every so manieth.
    const STEP: usize = 4;
    const LONG: usize = 96;

    /// How much the sound goes on from `a` as it does from `b`: 0 not at all, 1 the same.
    pub(super) fn likeness(&self, a: f64, b: f64) -> f32 {
        let x = &self.levels[0][0];
        let from = |at: f64| {
            let at = at.max(0.0) as usize;
            let all = x.get(at..at + Self::STEP * Self::LONG);
            all.map(|x| x.iter().step_by(Self::STEP))
        };
        let (Some(a), Some(b)) = (from(a), from(b)) else {
            return 0.0;
        };
        let (mut both, mut p, mut q) = (0.0_f32, 1e-9_f32, 1e-9_f32);
        for (a, b) in a.zip(b) {
            both += a * b;
            p += a * a;
            q += b * b;
        }
        (both / (p * q).sqrt()).clamp(0.0, 1.0)
    }

    /// Near `want` (at most `reach` frames off), where the sound goes on most as it does from `like`: a grain set there
    /// adds to the one before instead of cancelling it.
    pub(super) fn alike(&self, like: f64, want: f64, reach: f64) -> f64 {
        const STEP: usize = Source::STEP;
        const LONG: usize = Source::LONG;
        let x = &self.levels[0][0];
        let span = LONG * STEP;
        let fits = |at: f64| at >= 0.0 && (at as usize) + span < x.len();
        if !fits(like) || !fits(want) || reach < 1.0 {
            return want;
        }
        // The part between two frames stays as it is, and the frame is searched: roughly, then to one.
        let (part, like) = (like.fract(), like as usize);
        let fit = |from: usize| {
            let (mut both, mut own) = (0.0_f32, 1e-9_f32);
            for n in 0..LONG {
                let (a, b) = (x[like + n * STEP], x[from + n * STEP]);
                both += a * b;
                own += b * b;
            }
            both / own.sqrt()
        };
        let middle = want as isize;
        let reach = (reach as isize).min(400);
        let search = |middle: isize, reach: isize, step: usize| {
            (middle - reach..=middle + reach)
                .step_by(step)
                .filter(|&at| fits(at as f64))
                .map(|at| (fit(at as usize), at))
                .max_by(|a, b| a.0.total_cmp(&b.0))
                .map_or(middle, |best| best.1)
        };
        search(search(middle, reach, STEP), STEP as isize - 1, 1) as f64 + part
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sine(hz: f64, frames: usize) -> Arc<SampleData> {
        let wave = |n: usize| (std::f64::consts::TAU * hz * n as f64 / 48_000.0).sin() as f32;
        Arc::new(SampleData {
            sample_rate: 48_000,
            left: (0..frames).map(wave).collect(),
            ..Default::default()
        })
    }

    #[test]
    fn a_whole_frame_is_read_as_it_is() {
        let sample = sine(5_000.0, 4_000);
        let s = Source::of(&sample);
        for n in [0, 1, 50, 2_000, 3_999] {
            assert!((s.fine(0, n as f64).0 - sample.left[n]).abs() < 1e-6, "{n}");
        }
    }

    #[test]
    fn between_two_frames_it_is_the_wave_itself() {
        let s = Source::of(&sine(9_000.0, 4_000));
        for n in 0..400 {
            let at = 1_000.0 + f64::from(n) * 0.37;
            let want = (std::f64::consts::TAU * 9_000.0 * at / 48_000.0).sin() as f32;
            assert!((s.fine(0, at).0 - want).abs() < 2e-3, "{at}");
        }
    }

    /// A tone two octaves up that no longer fits in the band is gone, not folded back; one that fits is as loud as it was.
    #[test]
    fn what_does_not_fit_is_gone() {
        let peak = |hz: f64, speed: f64| {
            let s = Source::of(&sine(hz, 48_000));
            let level = s.level(speed);
            (0..8_000)
                .map(|n| s.fine(level, 4_000.0 + f64::from(n) * speed).0.abs())
                .fold(0.0, f32::max)
        };
        assert!(peak(11_000.0, 4.0) < 0.003, "{}", peak(11_000.0, 4.0));
        assert!((peak(2_003.0, 4.0) - 1.0).abs() < 0.02);
    }

    #[test]
    fn a_sound_is_made_ready_once() {
        let sample = sine(100.0, 9_000);
        let (a, b) = (Source::of(&sample), Source::of(&sample));
        assert!(Arc::ptr_eq(&a, &b));
    }

    #[test]
    fn a_grain_is_set_where_the_wave_goes_on() {
        let s = Source::of(&sine(200.0, 48_000));
        // 200 Hz is 240 frames long: from 4,800 on it is as from any multiple of it.
        let at = s.alike(4_800.0, 9_700.0, 300.0);
        assert!(((at / 240.0).round() * 240.0 - at).abs() < 8.0, "{at}");
    }
}
