use super::*;

const RATES: [f32; 3] = [44_100.0, 48_000.0, 96_000.0];

/// Params with band `b` on, its shape the `shape`th, at `hz`, `db` and its width knob at `wide`.
fn with(b: usize, shape: usize, at: f32, db: f32, wide: f32) -> Vec<f32> {
    let mut p = DEFAULTS.to_vec();
    p[band(b, ON)] = 1.0;
    p[band(b, SHAPE)] = shape as f32 / (shapes(b).len() - 1) as f32;
    p[band(b, FREQ)] = freq_value(at);
    p[band(b, GAIN)] = gain_value(db);
    p[band(b, WIDTH)] = wide;
    p
}

fn curve(p: &[f32], rate: f32) -> Curve {
    Curve::new(p, rate, None, 0, &[1.0; BANDS])
}

/// What a sine of `hz` comes out as, dB, left and right; `side`: the right one turned over.
fn measured(p: &[f32], rate: f32, hz: f32, side: bool) -> [f32; 2] {
    let mut eq = EqOneState::new(p, rate);
    let turn = std::f64::consts::TAU * f64::from(hz) / f64::from(rate);
    let (wait, n) = ((rate * 0.6) as usize, (rate * 0.4) as usize);
    let mut sums = [[0.0f64; 2]; 2];
    for i in 0..wait + n {
        let phase = turn * i as f64;
        let x = (0.5 * phase.sin()) as f32;
        let (l, r) = eq.process_frame(x, if side { -x } else { x }, None);
        if i >= wait {
            for (sum, y) in sums.iter_mut().zip([l, r]) {
                sum[0] += f64::from(y) * phase.sin();
                sum[1] += f64::from(y) * phase.cos();
            }
        }
    }
    sums.map(|[a, b]| (20.0 * ((a * a + b * b).sqrt() * 2.0 / n as f64 / 0.5).log10()) as f32)
}

/// The owner: "muss exakt rechnen". What sounds is what the knobs say, at every rate, and up to the top.
#[test]
fn a_bell_has_its_gain_at_its_place() {
    for rate in RATES {
        for hz in [30.0, 100.0, 1000.0, 5000.0, 12_000.0, 18_000.0] {
            for db in [-15.0, -4.5, 3.0, 12.0] {
                for octaves in [0.2, 1.0, 2.5] {
                    let p = with(2, BELL, hz, db, width_value(octaves));
                    let at = curve(&p, rate).db(hz);
                    assert!((at - db).abs() < 0.02, "{rate} {hz} {db} {octaves}: {at}");
                }
            }
        }
    }
}

/// A bell is as wide as it says, and the same up high: half its gain at half its width to both sides.
#[test]
fn a_bell_is_as_wide_as_it_says() {
    for hz in [60.0, 1000.0, 8000.0] {
        for octaves in [0.3, 1.0, 2.0f32] {
            for db in [-12.0, 9.0] {
                let p = with(3, BELL, hz, db, width_value(octaves));
                let c = curve(&p, 48_000.0);
                for side in [-0.5, 0.5] {
                    let at = c.db(hz * (side * octaves).exp2());
                    // Right under the top of the range it may be a little narrower; the window shows that.
                    let near = if hz * (side * octaves).exp2() > 12_000.0 {
                        0.7
                    } else {
                        0.35
                    };
                    assert!(
                        (at - 0.5 * db).abs() < near,
                        "{hz} {octaves} {db} {side}: {at}"
                    );
                }
            }
        }
    }
}

#[test]
fn a_shelf_has_half_its_gain_at_its_place_and_all_of_it_beyond() {
    for rate in RATES {
        for db in [-12.0, -3.0, 6.0, 15.0] {
            for hz in [80.0, 400.0, 3000.0] {
                let c = curve(&with(1, LOW_SHELF, hz, db, 0.5), rate);
                assert!((c.db(hz) - 0.5 * db).abs() < 0.05, "{rate} {db} {hz}");
                assert!((c.db(hz * 0.02) - db).abs() < 0.05);
                assert!(c.db((hz * 50.0).min(20_000.0)).abs() < 0.3);
            }
            for hz in [500.0, 3000.0, 8000.0] {
                let c = curve(&with(4, HIGH_SHELF, hz, db, 0.5), rate);
                let at = c.db(hz);
                assert!((at - 0.5 * db).abs() < 0.05, "{rate} {db} {hz}: {at}");
                assert!(c.db(hz * 0.02).abs() < 0.05);
                if hz < 2000.0 {
                    assert!((c.db(20_000.0) - db).abs() < 0.3, "{}", c.db(20_000.0));
                }
            }
        }
    }
}

/// A cut is 3 dB down at its place and falls as steeply as it says.
#[test]
fn a_cut_falls_as_steeply_as_it_says() {
    for rate in RATES {
        for (shape, slope) in [12.0, 24.0, 48.0f32].into_iter().enumerate() {
            for hz in [40.0, 200.0, 1000.0] {
                let c = curve(&with(LOW_CUT, shape, hz, 0.0, 0.5), rate);
                assert!((c.db(hz) + 3.01).abs() < 0.05, "{} {hz}", c.db(hz));
                let fall = c.db(hz / 4.0) - c.db(hz / 8.0);
                assert!((fall - slope).abs() < 0.3, "{slope}: {fall}");
                assert!(c.db(hz * 8.0).abs() < 0.1);
            }
            for hz in [300.0, 1000.0, 9000.0] {
                let c = curve(&with(HIGH_CUT, shape, hz, 0.0, 0.5), rate);
                assert!((c.db(hz) + 3.01).abs() < 0.05, "{} {hz}", c.db(hz));
                assert!(c.db(hz / 8.0).abs() < 0.1);
                if hz < 500.0 {
                    let fall = c.db(hz * 4.0) - c.db(hz * 8.0);
                    assert!((fall - slope).abs() < 0.5, "{slope}: {fall}");
                }
            }
        }
    }
}

/// The line in the window is what is heard.
#[test]
fn the_curve_is_what_sounds() {
    let mut p = with(1, LOW_SHELF, 120.0, 4.0, 0.5);
    for (b, shape, hz, db, wide) in [
        (LOW_CUT, 1, 35.0, 0.0, 0.6),
        (2, BELL, 430.0, -7.5, 0.4),
        (3, BELL, 3100.0, 5.0, 0.7),
        (4, HIGH_SHELF, 9000.0, 3.0, 0.5),
        (HIGH_CUT, 0, 15_000.0, 0.0, 0.5),
    ] {
        let one = with(b, shape, hz, db, wide);
        p[band(b, 0)..band(b, PER_BAND)].copy_from_slice(&one[band(b, 0)..band(b, PER_BAND)]);
    }
    p[OUT] = 0.625;
    let c = curve(&p, 48_000.0);
    for hz in [
        25.0, 50.0, 120.0, 300.0, 430.0, 900.0, 3100.0, 9000.0, 14_000.0, 19_000.0,
    ] {
        let [l, r] = measured(&p, 48_000.0, hz, false);
        assert!((l - c.db(hz)).abs() < 0.05, "{hz}: {l} and {}", c.db(hz));
        assert_eq!(l, r);
    }
}

/// With nothing set every bit goes through, also after something was.
#[test]
fn flat_it_is_not_there() {
    let sound = |i: usize| {
        (
            (i as f32 * 0.37).sin() * 0.7,
            (i as f32 * 0.113).cos() * 0.3,
        )
    };
    let mut eq = EqOneState::new(&DEFAULTS, 48_000.0);
    for i in 0..5000 {
        let (l, r) = sound(i);
        assert_eq!(eq.process_frame(l, r, None), (l, r));
    }
    let p = with(2, BELL, 800.0, 6.0, 0.5);
    eq.refresh(&p, 48_000.0);
    let moved = (0..5000).any(|i| eq.process_frame(sound(i).0, sound(i).1, None) != sound(i));
    assert!(moved);
    eq.refresh(&DEFAULTS, 48_000.0);
    for i in 0..48_000 {
        let (l, r) = sound(i);
        let out = eq.process_frame(l, r, None);
        assert!(i < 24_000 || out == (l, r), "{i}");
    }
}

/// MID works on what both sides have, SIDE on what they differ in.
#[test]
fn the_middle_and_the_sides_apart() {
    let mut p = with(2, BELL, 1000.0, -12.0, 0.6);
    for (v, middle, sides) in [(0.0, -12.0, 0.0), (0.5, -12.0, -12.0), (1.0, 0.0, -12.0)] {
        p[band(2, SIDE)] = v;
        let (m, s) = (
            measured(&p, 48_000.0, 1000.0, false)[0],
            measured(&p, 48_000.0, 1000.0, true)[0],
        );
        assert!(
            (m - middle).abs() < 0.05 && (s - sides).abs() < 0.05,
            "{v}: {m} {s}"
        );
    }
}

/// DYNAMIC: a balanced sound is left alone, and what stands out of it is brought down.
#[test]
fn a_dynamic_band_works_only_when_it_is_too_loud_there() {
    let mut p = with(2, BELL, 1000.0, -12.0, width_value(0.5));
    p[band(2, DYNAMIC)] = 1.0;
    let mut eq = EqOneState::new(&p, 48_000.0);
    // Pink: every octave as loud as the next.
    let mut noise = 1u32;
    let mut poles = [0.0f32; 7];
    let mut pink = || {
        noise = noise.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        let white = (noise >> 8) as f32 / 8_388_608.0 - 1.0;
        let mut sum = 0.1848 * white;
        for (p, (a, b)) in poles.iter_mut().zip([
            (0.99886, 0.055_517_9),
            (0.99332, 0.075_075_9),
            (0.969, 0.153_852),
            (0.8665, 0.310_485_6),
            (0.55, 0.532_952_2),
            (-0.7616, -0.016_898),
        ]) {
            *p = a * *p + b * white;
            sum += *p;
        }
        0.05 * sum
    };
    let mut share = |eq: &mut EqOneState, ring: f32| {
        let mut all = 0.0;
        for i in 0..96_000 {
            let tone = ring * (std::f32::consts::TAU * 1000.0 * i as f32 / 48_000.0).sin();
            let x = pink() + tone;
            eq.process_frame(x, x, None);
            if i >= 48_000 {
                all += eq.moved()[2] / 48_000.0;
            }
        }
        all
    };
    let calm = share(&mut eq, 0.0);
    let loud = share(&mut eq, 0.25);
    assert!(calm < 0.3, "{calm}");
    assert!(loud > 0.9, "{loud}");
}

/// A keyed band makes room while the other track sounds, and only then.
#[test]
fn a_keyed_band_makes_room_for_the_other_track() {
    let mut p = with(2, BELL, 60.0, -9.0, width_value(1.0));
    (p[band(2, DYNAMIC)], p[band(2, KEYED)]) = (1.0, 1.0);
    let mut eq = EqOneState::new(&p, 48_000.0);
    let tone = |i: usize| (std::f32::consts::TAU * 60.0 * i as f32 / 48_000.0).sin();
    let mut low = [0.0f32; 2];
    for i in 0..96_000 {
        // Half a second of it, and half a second none.
        let on = i % 48_000 < 24_000;
        let key = if on { 0.6 * tone(i) } else { 0.0 };
        eq.process_frame(0.5 * tone(i), 0.5 * tone(i), Some((key, key)));
        if i > 48_000 && [12_000, 47_000].contains(&(i % 48_000)) {
            low[usize::from(!on)] = eq.moved()[2];
        }
    }
    assert!(low[0] > 0.9 && low[1] < 0.1, "{low:?}");
}

/// SAME LEVEL: a lift sounds no louder than before.
#[test]
fn same_level_makes_up_for_what_is_added() {
    let mut p = with(3, BELL, 1000.0, 12.0, 0.9);
    p[SAME_LEVEL] = 1.0;
    let mut eq = EqOneState::new(&p, 48_000.0);
    let mut power = 0.0;
    for i in 0..48_000 * 8 {
        let x = 0.2 * (std::f32::consts::TAU * 1000.0 * i as f32 / 48_000.0).sin();
        let (l, _) = eq.process_frame(x, x, None);
        if i >= 48_000 * 7 {
            power += f64::from(l * l) / 48_000.0;
        }
    }
    let over = 10.0 * (power / 0.02).log10();
    assert!(over.abs() < 0.3, "{over}");
}

/// Everything moved at once, all the time: no clicks beyond the sound, nothing runs away.
#[test]
fn it_stays_calm_while_all_is_moved() {
    let mut eq = EqOneState::new(&DEFAULTS, 48_000.0);
    let mut p = DEFAULTS;
    let mut seed = 7u32;
    let mut top = 0.0f32;
    for i in 0..48_000 * 4 {
        if i % 200 == 0 {
            seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            let index = 1 + (seed >> 8) as usize % (PARAMS - 1);
            p[index] = (seed >> 4 & 255) as f32 / 255.0;
            eq.refresh(&p, 48_000.0);
            eq.listen(Some((seed >> 12) as usize % 24).filter(|b| *b < BANDS));
        }
        let x = 0.1 * (i as f32 * 0.05).sin();
        let (l, r) = eq.process_frame(x, -0.5 * x, None);
        assert!(l.is_finite() && r.is_finite());
        top = top.max(l.abs()).max(r.abs());
    }
    assert!(top < 30.0, "{top}");
}

/// A knob turned quickly makes no steps: of a low sine nothing but it is heard.
#[test]
fn a_turned_knob_does_not_crackle() {
    let mut eq = EqOneState::new(&with(2, BELL, 100.0, 0.0, 0.6), 48_000.0);
    let (mut before, mut bend) = ([0.0f32; 2], 0.0f32);
    for i in 0..48_000 {
        if i % 512 == 0 {
            let t = (i / 512) as f32 / 94.0;
            let p = with(
                2,
                BELL,
                100.0 * (1.0 + 20.0 * t),
                15.0 * (9.0 * t).sin(),
                0.6,
            );
            eq.refresh(&p, 48_000.0);
        }
        let x = 0.3 * (std::f32::consts::TAU * 80.0 * i as f32 / 48_000.0).sin();
        let (l, _) = eq.process_frame(x, x, None);
        if i > 10 {
            bend = bend.max((l - 2.0 * before[0] + before[1]).abs());
        }
        before = [l, before[0]];
    }
    // The sine itself, five times as loud, bends by 0.00016 a sample.
    assert!(bend < 0.0006, "{bend}");
}
