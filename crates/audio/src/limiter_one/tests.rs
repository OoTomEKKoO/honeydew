use super::*;
use std::f32::consts::TAU;

const FS: f32 = 48_000.0;

/// A beat: a kick on it, a bass between, and a bright noise, at about `level`.
fn beat(seconds: f32, level: f32) -> Vec<f32> {
    let mut seed = 1u32;
    (0..(seconds * FS) as usize)
        .map(|i| {
            let t = i as f32 / FS;
            let b = (t * 2.0).fract() * 0.5;
            seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            let noise = seed as f32 / u32::MAX as f32 - 0.5;
            let kick =
                (TAU * (50.0 * b + 4.0 * (1.0 - (-38.0 * b).exp()))).sin() * (-b * 9.0).exp();
            let bass = 0.4 * (TAU * 55.0 * t).sin() * (b * 20.0).min(1.0);
            level * (kick + bass + 0.25 * noise * (-((t * 8.0).fract()) * 5.0).exp())
        })
        .collect()
}

fn with(set: &[(usize, f32)]) -> LimiterOneState {
    let mut p = DEFAULTS;
    set.iter().for_each(|&(k, v)| p[k] = v);
    LimiterOneState::new(&p, FS)
}

fn run(s: &mut LimiterOneState, x: &[f32]) -> Vec<f32> {
    x.iter().map(|&x| s.process_frame(x, x).0).collect()
}

/// LUFS of `x` on both sides.
fn loudness(x: &[f32]) -> f32 {
    let [mut a, mut b] = k_weighting(FS.into());
    let sum: f64 = (x.iter()).map(|&v| b.run(a.run(v.into())).powi(2)).sum();
    lufs(2.0 * sum / x.len() as f64) as f32
}

/// The highest point between the samples, by a long interpolation.
fn true_peak(x: &[f32]) -> f32 {
    let mut top = 0.0f32;
    for i in (16..x.len() - 16).filter(|&i| x[i].abs().max(x[i + 1].abs()) > 0.5) {
        for part in [0.0, 0.25, 0.5, 0.75] {
            let y: f32 = (-15i32..=16)
                .map(|k| {
                    let d = part - k as f32;
                    let window = 0.5 + 0.5 * (std::f32::consts::PI * d / 17.0).cos();
                    let sinc = match d.abs() < 1e-6 {
                        true => 1.0,
                        false => (std::f32::consts::PI * d).sin() / (std::f32::consts::PI * d),
                    };
                    x[(i as i32 + k) as usize] * sinc * window
                })
                .sum();
            top = top.max(y.abs());
        }
    }
    top
}

#[test]
fn nothing_gets_over_the_ceiling() {
    for (k, name) in TARGETS.iter().enumerate() {
        for (bite, ceiling) in [(0.0, 1.0), (0.5, 0.95), (1.0, 0.5)] {
            let mut s = with(&[
                (TARGET, target_value(k)),
                (AUTO, 0.0),
                (LOUD, loud_value(14.0)),
                (BITE, bite),
                (CEILING, ceiling),
                (BODY, 1.0),
            ]);
            let out = run(&mut s, &beat(2.0, 0.9));
            let top = gain(ceiling_db(ceiling));
            let sample = out.iter().fold(0.0f32, |m, v| m.max(v.abs()));
            assert!(sample <= top + 1e-5, "{name}: {sample} over {top}");
            let between = db(true_peak(&out) / top);
            assert!(
                between < 0.15,
                "{name}, bite {bite}: {between} dB between the samples"
            );
        }
    }
}

#[test]
fn what_is_quiet_enough_for_safe_goes_through_as_it_is() {
    let mut s = with(&[(TARGET, 0.0), (BODY, 1.0), (BITE, 1.0), (LOUD, 1.0)]);
    let late = s.latency();
    // Low tones and high ones, under the ceiling.
    let x: Vec<f32> = (0..24_000)
        .map(|i| {
            let t = i as f32 / FS;
            0.4 * (TAU * 60.0 * t).sin() + 0.3 * (TAU * 2000.0 * t).sin()
        })
        .collect();
    let out = run(&mut s, &x);
    let level = |v: &[f32]| (v.iter().map(|x| x * x).sum::<f32>() / v.len() as f32).sqrt();
    let off = db(level(&out[12_000..]) / level(&x[12_000 - late..24_000 - late]));
    assert!(off.abs() < 0.1, "{off} dB");
    assert_eq!(s.found(), None);
}

#[test]
fn auto_finds_the_level_it_is_for_and_keeps_it() {
    for (k, level) in LEVELS.iter().enumerate() {
        let Some(level) = *level else { continue };
        for loud in [0.08, 0.6] {
            let mut s = with(&[(TARGET, target_value(k))]);
            let out = run(&mut s, &beat(14.0, loud));
            let heard = loudness(&out[(10.0 * FS) as usize..]);
            let most = if k == MAX { 2.0 } else { 0.8 };
            assert!(
                (heard - level).abs() < most,
                "{}, from {loud}: {heard}",
                TARGETS[k]
            );
        }
    }
}

#[test]
fn a_break_stays_quiet_and_the_song_keeps_what_was_found() {
    let mut s = with(&[]);
    run(&mut s, &beat(14.0, 0.2));
    let (was, heard) = s.found().unwrap();
    run(&mut s, &beat(20.0, 0.04));
    let (now, _) = s.found().unwrap();
    assert!((now - was).abs() < 0.2, "{was} then {now}");
    // Another one that begins with the break, as an export does.
    let mut again = with(&[(LOUD, loud_value(now)), (HEARD, heard_value(heard))]);
    run(&mut again, &beat(10.0, 0.04));
    assert!((again.found().unwrap().0 - now).abs() < 0.2);
    let out = run(&mut again, &beat(4.0, 0.2));
    assert!((loudness(&out[24_000..]) + 8.0).abs() < 1.0);
}

#[test]
fn before_is_the_sound_as_it_came() {
    let mut s = with(&[]);
    s.set_before(true);
    let x = beat(1.0, 0.5);
    let out = run(&mut s, &x);
    let late = s.latency();
    for i in 24_000..x.len() {
        assert!((out[i] - x[i - late]).abs() < 1e-3);
    }
}

#[test]
fn plain_and_limited_lie_on_each_other() {
    // Half and half of a sound it does nothing to: as loud as the whole, no comb.
    let x: Vec<f32> = (0..24_000)
        .map(|i| 0.2 * (TAU * 3000.0 * i as f32 / FS).sin())
        .collect();
    let level = |wet: f32| {
        let mut s = with(&[(TARGET, 0.0)]);
        s.mixed(wet, 1.0);
        let out = run(&mut s, &x);
        out[12_000..].iter().map(|x| x * x).sum::<f32>()
    };
    let (half, whole) = (level(0.5), level(1.0));
    assert!((half / whole - 1.0).abs() < 0.03, "{half} {whole}");
}
