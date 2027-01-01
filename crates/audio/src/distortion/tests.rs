use super::*;

const SR: f32 = 48_000.0;

fn menu(i: usize, count: usize) -> f32 {
    i as f32 / (count - 1) as f32
}

fn params(kind: usize) -> [f32; PARAMS] {
    let mut p = DEFAULTS;
    p[TYPE_A] = menu(kind, TYPES.len());
    p
}

fn wave(hz: f32, height: f32, t: usize) -> f32 {
    height * (std::f64::consts::TAU * f64::from(hz) * t as f64 / f64::from(SR)).sin() as f32
}

/// What `state` makes of a wave, after it has settled.
fn play(state: &mut DistortionState, hz: f32, height: f32, n: usize) -> Vec<f32> {
    let made: Vec<f32> = (0..n + 9_600)
        .map(|t| {
            state
                .process_frame(wave(hz, height, t), wave(hz, height, t))
                .0
        })
        .collect();
    made[9_600..].to_vec()
}

fn loudness(y: &[f32]) -> f32 {
    let square = y.iter().map(|y| y * y).sum::<f32>() / y.len() as f32;
    10.0 * square.max(1e-12).log10()
}

/// How high the wave of `hz` stands in `y`, dB.
fn line(y: &[f32], hz: f32) -> f32 {
    let w = std::f64::consts::TAU * f64::from(hz) / f64::from(SR);
    let n = y.len() as f64;
    let (c, s) = (y.iter().enumerate()).fold((0.0, 0.0), |(c, s), (t, y)| {
        // Four terms of Blackman and Harris: what stands beside does not reach over.
        let at = std::f64::consts::TAU * t as f64 / n;
        let share =
            0.35875 - 0.48829 * at.cos() + 0.14128 * (2.0 * at).cos() - 0.01168 * (3.0 * at).cos();
        let v = f64::from(*y) * share / 0.35875;
        (c + v * (w * t as f64).cos(), s + v * (w * t as f64).sin())
    });
    20.0 * (2.0 * (c * c + s * s).sqrt() / n).max(1e-9).log10() as f32
}

/// Every kind on its own thread: it is much to compute.
fn each_kind(test: impl Fn(usize) + Sync) {
    std::thread::scope(|scope| {
        for kind in 0..TYPES.len() {
            let test = &test;
            scope.spawn(move || test(kind));
        }
    });
}

/// DRIVE brings colour, not loudness.
#[test]
fn drive_is_made_up_for() {
    each_kind(|kind| {
        for drive in [0.0, 0.25, 0.5, 1.0] {
            let mut p = params(kind);
            (p[DRIVE], p[SHAPE]) = (drive, 0.4);
            let mut state = DistortionState::new(&p, SR);
            let y = play(&mut state, 220.0, USUAL, 24_000);
            let by = loudness(&y)
                - loudness(
                    &(0..24_000)
                        .map(|t| wave(220.0, USUAL, t))
                        .collect::<Vec<_>>(),
                );
            assert!(by.abs() < 2.5, "{} at {drive}: {by} dB", TYPES[kind]);
        }
    });
}

/// What bending adds belongs to the tone: nothing folds back into the range as a false one. RATE is made of false ones.
#[test]
fn it_bends_cleanly() {
    each_kind(|kind| {
        if kind == RATE {
            return;
        }
        let mut p = params(kind);
        p[DRIVE] = 0.5;
        let mut state = DistortionState::new(&p, SR);
        // So chosen that no overtone comes back upon another.
        let hz = 1370.0;
        let y = play(&mut state, hz, USUAL, 24_000);
        let own = line(&y, hz);
        let mut worst = (-200.0_f32, 0.0);
        for k in 18..200 {
            let folded = {
                let at = (k as f32 * hz) % SR;
                at.min(SR - at)
            };
            let near = (folded / hz).round() * hz;
            if (folded - near).abs() > 40.0 && folded > 60.0 && folded < 16_000.0 {
                worst = if line(&y, folded) > worst.0 {
                    (line(&y, folded), folded)
                } else {
                    worst
                };
            }
        }
        // Steps have no end of overtones.
        let least = if kind == BITS { -38.0 } else { -58.0 };
        assert!(
            worst.0 - own < least,
            "{}: {} dB at {} Hz",
            TYPES[kind],
            worst.0 - own,
            worst.1
        );
    });
}

/// Kinds, ways and knobs thrown about under loud noise: nothing breaks, and it falls silent after.
#[test]
fn nothing_runs_away() {
    each_kind(|kind| {
        let mut seed = 7_u32 + kind as u32;
        let mut noise = move || {
            seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            seed as f32 / u32::MAX as f32
        };
        let mut state = DistortionState::new(&params(kind), SR);
        let mut top = 0.0_f32;
        for _ in 0..24 {
            let mut p: [f32; PARAMS] = std::array::from_fn(|_| noise());
            p[TYPE_A] = menu(kind, TYPES.len());
            p[LEVEL] = 0.5;
            state.refresh(&p, SR);
            for _ in 0..2_400 {
                let (l, r) = state.process_frame(2.0 * noise() - 1.0, 2.0 * noise() - 1.0);
                top = top.max(l.abs()).max(r.abs());
            }
        }
        assert!(top.is_finite() && top < 12.0, "{}: {top}", TYPES[kind]);
        let end = (0..48_000).map(|_| state.process_frame(0.0, 0.0).0);
        let left = end.skip(40_000).fold(0.0_f32, |top, y| top.max(y.abs()));
        assert!(left < 1e-3, "{}: {left}", TYPES[kind]);
    });
}

/// With MIX at 0 the sound goes through as it is, whatever is set, and what lies outside the edges stays clean.
#[test]
fn what_is_not_bent_stays_as_it_was() {
    for (route, name) in ROUTES.iter().enumerate() {
        let mut p = params(FUZZ);
        (p[ROUTE], p[DRIVE], p[MIX], p[BLEND]) = (menu(route, 4), 1.0, 0.0, 0.5);
        (p[LOW], p[HIGH]) = (0.3, 0.7);
        let mut state = DistortionState::new(&p, SR);
        for hz in [50.0, 160.0, 632.0, 2500.0, 9000.0, 16_000.0] {
            let y = play(&mut state, hz, 0.5, 9_600);
            let by = loudness(&y) + 9.03;
            assert!(by.abs() < 0.3, "{name} at {hz} Hz: {by} dB");
        }
        // With little gain: at much of it even the breath a filter lets by is a loud one.
        (p[MIX], p[BLEND], p[DRIVE]) = (1.0, 0.0, 0.25);
        p[TYPE_A] = menu(CLIP, TYPES.len());
        let mut state = DistortionState::new(&p, SR);
        let y = play(&mut state, 40.0, 0.5, 24_000);
        let third = line(&y, 120.0) - line(&y, 40.0);
        let mut open = p;
        open[LOW] = 0.0;
        let mut state = DistortionState::new(&open, SR);
        let y = play(&mut state, 40.0, 0.5, 24_000);
        let bent = line(&y, 120.0) - line(&y, 40.0);
        if route != MID_SIDE {
            assert!(third < bent - 12.0, "{name}: {third}, open {bent}");
        }
    }
}

/// A kind changed while it sounds is no click: nothing jumps further than the waves themselves do.
#[test]
fn a_change_of_kind_is_no_click() {
    let mut state = DistortionState::new(&params(TUBE), SR);
    let mut last = 0.0;
    let mut jump = 0.0_f32;
    for t in 0..48_000 {
        if t % 6_000 == 0 {
            let mut p = params([TUBE, TAPE, CLIP, SINE][t / 6_000 % 4]);
            p[ROUTE] = menu(t / 6_000 % 4, 4);
            state.refresh(&p, SR);
        }
        let (y, _) = state.process_frame(wave(110.0, 0.4, t), wave(110.0, 0.4, t));
        if t > 200 {
            jump = jump.max((y - last).abs());
        }
        last = y;
    }
    assert!(jump < 0.08, "{jump}");
}

/// The small pictures show the wave that was, and one that is another.
#[test]
fn the_pictures_show_what_each_kind_does() {
    let all: Vec<_> = (0..TYPES.len())
        .map(|k| turn(k, 0.4, 0.5, 0.25, 48))
        .collect();
    for (k, one) in all.iter().enumerate() {
        assert!(one.iter().flatten().all(|v| v.abs() <= 1.0));
        assert!(
            one.iter().any(|[x, y]| (x - y).abs() > 0.03),
            "{}",
            TYPES[k]
        );
        for other in &all[..k] {
            assert_ne!(one, other, "{}", TYPES[k]);
        }
    }
}

#[test]
#[ignore = "a measurement"]
fn cost() {
    for (kind, name) in TYPES.iter().enumerate() {
        let mut p = params(kind);
        p[BLEND] = 0.5;
        let mut state = DistortionState::new(&p, SR);
        let from = std::time::Instant::now();
        let n = 48_000;
        let sum: f32 = (0..n)
            .map(|t| {
                state
                    .process_frame(wave(220.0, 0.4, t), wave(330.0, 0.4, t))
                    .0
            })
            .sum();
        let took = from.elapsed().as_secs_f32();
        println!(
            "{name:<12} {:.2} % of a core ({sum})",
            100.0 * took * SR / n as f32
        );
    }
}

/// A kind that is off leaves the other alone, whatever A - B says; both off, or in its half, the sound stays as it is.
#[test]
fn a_kind_can_be_switched_off() {
    let made = |set: &[(usize, f32)]| {
        let mut p = params(FUZZ);
        (p[ON_B], p[DRIVE]) = (1.0, 0.5);
        for &(i, v) in set {
            p[i] = v;
        }
        play(&mut DistortionState::new(&p, SR), 220.0, 0.4, 9_600)
    };
    let alone = made(&[(BLEND, 0.0)]);
    assert_eq!(made(&[(BLEND, 0.7), (ON_B, 0.0)]), alone);
    assert_eq!(made(&[(BLEND, 1.0), (ON_B, 0.0)]), alone);
    assert_ne!(made(&[(BLEND, 0.7)]), alone);
    for route in 0..ROUTES.len() {
        let route = (ROUTE, menu(route, ROUTES.len()));
        let y = made(&[(ON_A, 0.0), (ON_B, 0.0), (BLEND, 0.5), route]);
        let third = line(&y, 660.0) - line(&y, 220.0);
        assert!(third < -80.0, "{route:?}: {third}");
    }
}

/// Each has its own DRIVE.
#[test]
fn each_kind_has_its_own_drive() {
    let third = |blend: f32, a: f32, b: f32| {
        let mut p = params(TAPE);
        p[TYPE_B] = p[TYPE_A];
        (p[ON_B], p[BLEND], p[DRIVE], p[DRIVE_B]) = (1.0, blend, a, b);
        let y = play(&mut DistortionState::new(&p, SR), 220.0, 0.4, 24_000);
        line(&y, 660.0) - line(&y, 220.0)
    };
    assert!(third(0.0, 0.6, 0.0) > third(0.0, 0.1, 0.9) + 6.0);
    assert!(third(1.0, 0.0, 0.6) > third(1.0, 0.9, 0.1) + 6.0);
}

fn with(kind: usize, set: &[(usize, f32)]) -> DistortionState {
    let mut p = params(kind);
    for &(i, v) in set {
        p[i] = v;
    }
    DistortionState::new(&p, SR)
}

/// RATE folds back in tune with the key: nothing lies between the key's overtones.
#[test]
fn rate_follows_the_key() {
    let between = |key: Option<u8>| {
        let mut state = with(RATE, &[(SHAPE, 0.6)]);
        if let Some(key) = key {
            state.set_notes(1 << key);
        }
        // An A, 220 Hz; halfway between its overtones there is silence.
        let y = play(&mut state, 220.0, 0.4, 48_000);
        let all: f32 = loudness(&y);
        let tuned: f32 = (1..100)
            .map(|k| 10.0_f32.powf(line(&y, 220.0 * k as f32) / 10.0) / 2.0)
            .sum();
        let rest = 10.0_f32.powf(all / 10.0) - tuned;
        10.0 * (rest.max(1e-9) / tuned).log10()
    };
    let (free, tuned) = (between(None), between(Some(57)));
    assert!(tuned < -35.0 && free > -15.0, "{free} {tuned}");
}

/// PUNCH lets every stroke through that the bending flattens, also into the tail of the one before, and leaves a tone.
#[test]
fn punch_keeps_the_attack() {
    let strokes = |punch: f32| -> Vec<f32> {
        let mut state = with(CLIP, &[(DRIVE, 0.4), (PUNCH, punch)]);
        let y: Vec<f32> = (0..50_000)
            .map(|t| {
                // Sixteenths, loud and less loud in turn, each still sounding as the next one comes.
                let at = (t % 5_000) as f32;
                let high = if t / 5_000 % 2 == 0 { 0.8 } else { 0.5 };
                let x = high * (-at / 2_000.0).exp() * (0.03 * at).sin();
                state.process_frame(x, x).0
            })
            .collect();
        let peak = |y: &[f32]| y.iter().fold(0.0_f32, |m, y| m.max(y.abs()));
        (2..10)
            .map(|k| 20.0 * peak(&y[5_000 * k..5_000 * k + 800]).log10())
            .collect()
    };
    for (k, (with, without)) in strokes(1.0).iter().zip(strokes(0.0)).enumerate() {
        assert!(with - without > 4.0, "{k}: {without} {with}");
    }
    for hz in [45.0, 110.0, 440.0] {
        let tone = |punch: f32| loudness(&play(&mut with(CLIP, &[(PUNCH, punch)]), hz, 0.4, 9_600));
        assert!((tone(1.0) - tone(0.0)).abs() < 0.1, "{hz}");
    }
}

/// FEEDBACK sings an octave over the key and in tune.
#[test]
fn feedback_sings_on_the_key() {
    for key in [45.0, 57.0, 69.0_f32] {
        let hz = 440.0 * 2.0_f32.powf((key - 69.0) / 12.0);
        let mut ring = Ring::new(SR);
        ring.tune(hz, SR);
        ring.clear();
        // Struck once, it goes on by itself.
        let y: Vec<f32> = (0..144_000)
            .map(|t| {
                let _ = ring.run([0.5 * f32::from(u8::from(t < 20)); 2], 1.0);
                ring.turns[0][ring.at]
            })
            .collect();
        // Whichever of its overtones it sings on.
        let at = |k: i32, cents: i32| {
            let hz = 2.0 * k as f32 * hz * 2.0_f32.powf(cents as f32 / 1200.0);
            line(&y[120_000..], hz)
        };
        let all = (1..6).flat_map(|k| (-50..=50).step_by(2).map(move |c| (k, c)));
        let best = all.max_by(|a, b| at(a.0, a.1).total_cmp(&at(b.0, b.1)));
        let (k, cents) = best.unwrap();
        assert!(cents.abs() <= 10, "{key}: {cents} cents at {k}");
        assert!(at(k, cents) > -12.0, "{key}: {} dB at {k}", at(k, cents));
    }
}

/// It is as loud as the sound allows, and ends with it.
#[test]
fn feedback_ends_with_the_sound() {
    let mut state = with(TUBE, &[(FEEDBACK, 1.0)]);
    state.set_notes(1 << 45);
    let mut go = |height: f32, n: usize| -> Vec<f32> {
        let mut step = |t| {
            let x = wave(110.0, height, t);
            state.process_frame(x, x).0
        };
        (0..n).map(&mut step).collect()
    };
    let y = go(0.4, 48_000);
    assert!(y.iter().all(|y| y.abs() < 1.5));
    assert!(loudness(&go(0.01, 48_000)[24_000..]) < loudness(&y) - 12.0);
    assert!(loudness(&go(0.0, 48_000)[40_000..]) < -60.0);
}

/// One side worked out for both gives what both would have given, and a sound that parts later is heard on both.
#[test]
fn the_same_on_both_sides_is_worked_out_once() {
    each_kind(|kind| {
        let set = [
            (DRIVE, 0.4),
            (FEEDBACK, 0.5),
            (PUNCH, 0.5),
            (ON_B, 1.0),
            (BLEND, 0.4),
        ];
        let (mut once, mut twice) = (with(kind, &set), with(kind, &set));
        for t in 0..9_600 {
            let l = wave(220.0, 0.5, t);
            let r = if t < 4_800 { l } else { wave(330.0, 0.5, t) };
            // All frames but those at a tick take the long way.
            twice.same = false;
            let (a, b) = (once.process_frame(l, r), twice.process_frame(l, r));
            let far = (a.0 - b.0).abs().max((a.1 - b.1).abs());
            assert!(far < 1e-4, "{} at {t}: {far}", TYPES[kind]);
        }
    });
}

/// Sting's voice has the curves its sounds were made with.
#[test]
fn a_steady_one_stands_still() {
    let mut p = params(TUBE);
    p[DRIVE] = 0.3;
    let y = |mut state: DistortionState| play(&mut state, 110.0, 0.5, 4_800);
    assert_ne!(
        y(DistortionState::steady(&p, SR)),
        y(DistortionState::new(&p, SR))
    );
}
