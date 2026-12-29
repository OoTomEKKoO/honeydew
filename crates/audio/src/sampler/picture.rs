//! What the Sampler's card draws, worked out by the voice's own laws: the curves of its drive and its shaper, its filter,
//! and the spectrum of the sound it plays. For the app thread.

use super::voice::bent;
use super::*;
use crate::filter_models;

/// What REPITCH's DRIVE makes of a wave at `x`.
pub fn taped(p: &[f32], x: f32) -> f32 {
    let warm = if item(p[CHARACTER], 3) == 1 {
        0.35
    } else {
        0.0
    };
    let gain = p[DRIVE] * p[DRIVE] * 30.0 + warm;
    if gain <= 1e-6 {
        return x;
    }
    bent(1, f64::from(x * (1.0 + gain))) as f32 / (1.0 + 0.6 * gain).sqrt()
}

/// REPITCH's AGE and TONE as a gain at `hz`.
pub fn aged(p: &[f32], hz: f32) -> f32 {
    let pole = |at: f32| 1.0 / (1.0 + (hz / at).powi(2)).sqrt();
    let dull = match p[AGE] > 1e-4 {
        true => pole(20_000.0 * 0.1_f32.powf(p[AGE])),
        false => 1.0,
    };
    let tone = 2.0 * p[TONE] - 1.0;
    let (low, high) = (10.0_f32.powf(-0.45 * tone), 10.0_f32.powf(0.45 * tone));
    // Below its corner a one-pole's low part is all there is, above it nothing.
    let share = pole(800.0).powi(2);
    dull * ((low * share).powi(2)
        + (high * (1.0 - share)).powi(2)
        + 2.0 * low * high * share * (1.0 - share))
        .sqrt()
}

/// What the shaper makes of a wave at `x`: its shape, its bias and the steps of CRUSH, mixed with what came in.
pub fn shaped(p: &[f32], x: f32) -> f32 {
    let kind = item(p[SHAPER], SHAPERS.len());
    if kind == 0 {
        return x;
    }
    let gain = 10.0_f64.powf(1.8 * f64::from(p[S_DRIVE]));
    let bias = f64::from(p[S_BIAS] - 0.5) * 1.2;
    let y = (bent(kind, f64::from(x) * gain + bias) - bent(kind, bias)) / gain.powf(0.4);
    let mut y = y as f32;
    if p[S_CRUSH] > 1e-3 {
        let steps = 2.0_f32.powf(15.0 - 12.5 * p[S_CRUSH]);
        y = (y * steps).round() / steps;
    }
    x + (y - x) * p[S_MIX]
}

/// The filter's gain at `hz` with its cutoff `octaves` away from the knob.
pub fn filtered(p: &[f32], octaves: f32, hz: f32) -> f32 {
    const RATE: f32 = 48_000.0;
    let Some((model, variant)) = filter_model(item(p[FILTER], FILTERS.len())) else {
        return 1.0;
    };
    let at = (cutoff_hz(p[CUTOFF]) * octaves.exp2()).clamp(20.0, 0.45 * RATE);
    let setup = filter_models::build(model, at, p[RESO], variant, RATE, RATE / 20.0);
    let (re, im) = setup.response(hz, RATE);
    re.hypot(im)
}

/// How far its envelope takes the cutoff at its top, in octaves.
pub fn filter_reach(p: &[f32]) -> f32 {
    8.0 * (2.0 * p[F_ENV] - 1.0)
}

/// The spectrum of `sample` in `bands` from 20 Hz to 20 kHz, evenly spaced to the ear: 0 … 1 over 60 dB under the loudest.
pub fn spectrum(sample: &SampleData, bands: usize) -> Vec<f32> {
    const SIZE: usize = 4096;
    let x = &sample.left;
    let pieces = (x.len() / SIZE).clamp(1, 24);
    let hop = x.len().saturating_sub(SIZE) / pieces.max(1);
    let mut power = vec![0.0_f64; SIZE / 2];
    for k in 0..pieces {
        let (mut re, mut im) = (vec![0.0; SIZE], vec![0.0; SIZE]);
        for (i, v) in re.iter_mut().enumerate() {
            let turn = std::f64::consts::TAU * i as f64 / SIZE as f64;
            let at = x.get(k * hop + i).copied().unwrap_or(0.0);
            *v = f64::from(at) * (0.5 - 0.5 * turn.cos());
        }
        crate::slicer::fft(&mut re, &mut im);
        for (sum, (a, b)) in power.iter_mut().zip(re.iter().zip(&im)) {
            *sum += a * a + b * b;
        }
    }
    let bin = sample.sample_rate as f32 / SIZE as f32;
    let loud: Vec<f64> = (0..bands)
        .map(|k| {
            let hz = |k: usize| 20.0 * 1000.0_f32.powf(k as f32 / bands as f32);
            let (a, b) = (hz(k) / bin, hz(k + 1) / bin);
            let (lo, hi) = (a.floor() as usize, (b.ceil() as usize).max(a as usize + 1));
            // The slope evens out what the ear hears as even.
            let part = power.get(lo..hi.min(power.len())).unwrap_or(&[]);
            part.iter().copied().fold(0.0, f64::max) * f64::from(hz(k)).sqrt()
        })
        .collect();
    let top = loud.iter().copied().fold(1e-12, f64::max);
    (loud.iter())
        .map(|v| (1.0 + (v / top).max(1e-12).log10() as f32 / 6.0).clamp(0.0, 1.0))
        .collect()
}

/// The rows of [`partials`].
pub const ROWS: usize = 24;

/// How loud the sound is (0 … 1 over 60 dB) at `columns` places over it, in [`ROWS`] bands from 60 Hz to 14 kHz each.
pub fn partials(sample: &SampleData, columns: usize) -> Vec<f32> {
    const SIZE: usize = 2048;
    let x = &sample.left;
    let bin = sample.sample_rate as f32 / SIZE as f32;
    let hz = |k: usize| 60.0 * (14_000.0_f32 / 60.0).powf(k as f32 / ROWS as f32);
    let mut out = Vec::with_capacity(columns * ROWS);
    for column in 0..columns {
        let mid = (column as f64 + 0.5) / columns as f64 * x.len() as f64;
        let from = mid as isize - SIZE as isize / 2;
        let (mut re, mut im) = (vec![0.0; SIZE], vec![0.0; SIZE]);
        for (i, v) in re.iter_mut().enumerate() {
            let at = usize::try_from(from + i as isize).ok();
            let at = at.and_then(|at| x.get(at)).copied().unwrap_or(0.0);
            let turn = std::f64::consts::TAU * i as f64 / SIZE as f64;
            *v = f64::from(at) * (0.5 - 0.5 * turn.cos());
        }
        crate::slicer::fft(&mut re, &mut im);
        for row in 0..ROWS {
            let (lo, hi) = (hz(row) / bin, hz(row + 1) / bin);
            let (lo, hi) = (lo as usize, (hi.ceil() as usize).max(lo as usize + 1));
            let loud = (lo..hi.min(SIZE / 2)).map(|k| re[k] * re[k] + im[k] * im[k]);
            // As in [`spectrum`]: even to the ear.
            out.push((loud.fold(0.0, f64::max) * f64::from(hz(row)).sqrt()) as f32);
        }
    }
    let top = out.iter().copied().fold(1e-12, f32::max);
    for v in &mut out {
        *v = (1.0 + (*v / top).max(1e-9).log10() / 6.0).clamp(0.0, 1.0);
    }
    out
}

/// What CYCLES makes of the turn `read` at `x` (a whole turn is 1), as the knobs stand.
pub fn turn(p: &[f32], read: &dyn Fn(f32) -> f32, x: f32) -> f32 {
    let odd = (2.0 - 2.0 * p[C_EVEN]).min(1.0);
    let even = (2.0 * p[C_EVEN]).min(1.0);
    let own = |x: f32| {
        let (a, b) = (read(x), read(x + 0.5));
        0.5 * (odd * (a - b) + even * (a + b))
    };
    let (fm, warp2) = (p[C_FM], p[C_WARP2]);
    let mut x = x + 0.9 * fm * fm * (std::f32::consts::TAU * 2.0 * x).sin();
    x = x.rem_euclid(1.0);
    if warp2 > 1e-3 {
        let kind = WARP2_MODES[item(p[C_WARP2_KIND], WARPS2.len())];
        x = crate::wavetable_osc::warp(kind, x, warp2);
    }
    let warp = p[C_WARP];
    let y = match item(p[CHARACTER], 3) {
        0 => own(bent_phase(x, warp)),
        1 => own(x * sync_turns(warp)),
        _ if warp > 1e-3 => {
            let v = f64::from(own(x) * 0.5 * (1.0 + 5.0 * warp));
            let y = 1.2 * bent(3, v) as f32;
            own(x) + (y - own(x)) * (8.0 * warp).min(1.0)
        }
        _ => own(x),
    };
    let fold = p[C_FOLD];
    if fold < 1e-3 {
        return y;
    }
    let k = 1.0 + 11.0 * fold * fold;
    let folded = 0.7 * k.powf(-0.3) * bent(3, f64::from(y * k)) as f32;
    y + (folded - y) * (6.0 * fold).min(1.0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Arc;

    #[test]
    fn a_new_samplers_curves_change_nothing() {
        let p = DEFAULTS;
        for x in [-0.8, 0.0, 0.3] {
            assert!((taped(&p, x) - x).abs() < 1e-6 && (shaped(&p, x) - x).abs() < 1e-6);
        }
        for hz in [50.0, 800.0, 12_000.0] {
            assert!((aged(&p, hz) - 1.0).abs() < 0.01, "{hz}: {}", aged(&p, hz));
            assert!((filtered(&p, 0.0, hz) - 1.0).abs() < 1e-6);
        }
    }

    #[test]
    fn the_filters_picture_falls_above_its_cutoff() {
        let mut p = DEFAULTS;
        p[FILTER] = place(1, FILTERS.len());
        p[CUTOFF] = 0.5;
        assert!(filtered(&p, 0.0, 100.0) > 0.8 && filtered(&p, 0.0, 8_000.0) < 0.01);
        assert!(filtered(&p, 4.0, 5_000.0) > 10.0 * filtered(&p, 0.0, 5_000.0));
    }

    #[test]
    fn a_sines_spectrum_stands_at_its_pitch() {
        let left: Arc<[f32]> = (0..48_000)
            .map(|i| (std::f32::consts::TAU * 1_000.0 * i as f32 / 48_000.0).sin())
            .collect();
        let sample = SampleData {
            sample_rate: 48_000,
            left,
            right: None,
            meta: Default::default(),
        };
        let bands = spectrum(&sample, 90);
        let top = (0..90).max_by(|&a, &b| bands[a].total_cmp(&bands[b]));
        // 1 kHz is log(50) / log(1000) of the way up.
        assert!((top.unwrap() as f32 / 90.0 - 0.566).abs() < 0.02);
        assert!(bands[10] < 0.4 && bands[85] < 0.4);
    }
}
