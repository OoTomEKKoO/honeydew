use super::*;

const SR: f32 = 48_000.0;

fn menu(i: usize, count: usize) -> f32 {
    i as f32 / (count - 1) as f32
}

fn params(kind: usize, character: usize, option: usize) -> [f32; PARAMS] {
    let mut p = DEFAULTS;
    set_kind(&mut p, kind);
    p[CHARACTER] = menu(character, CHARACTERS.len());
    p[OPTION] = menu(option, 3);
    p[SHAPE] = shape_rest(kind);
    p
}

/// How much louder a wave of `hz` and height `height` comes out, dB.
fn measured(p: &[f32; PARAMS], hz: f32, height: f32) -> f32 {
    let mut state = FilterState::new(p, SR);
    let frames = 9_600;
    let w = f64::from(TAU * hz / SR);
    let (mut c, mut s) = (0.0, 0.0);
    for t in 0..2 * frames {
        let phase = w * t as f64;
        let y = state.process_frame(height * phase.sin() as f32, 0.0).0;
        if t >= frames {
            let share = 1.0 - (TAU as f64 * (t - frames) as f64 / frames as f64).cos();
            c += f64::from(y) * phase.cos() * share;
            s += f64::from(y) * phase.sin() * share;
        }
    }
    let got = 2.0 * (c * c + s * s).sqrt() / frames as f64 / f64::from(height);
    20.0 * got.max(1e-6).log10() as f32
}

/// Every type on its own thread: it is much to compute.
fn each_type(test: impl Fn(usize) + Sync) {
    std::thread::scope(|scope| {
        for kind in 0..KINDS.len() {
            let test = &test;
            scope.spawn(move || test(kind));
        }
    });
}

/// What the window draws is what is heard: every type, character and key, against waves sent through.
#[test]
fn the_picture_is_the_sound() {
    each_type(|kind| {
        for (character, character_name) in CHARACTERS.iter().enumerate() {
            for option in 0..3 {
                let mut p = params(kind, character, option);
                p[LEVEL] = 2.0 / 3.0;
                p[RESO] = 0.45;
                p[SHAPE] = 0.6;
                let setup = sides(&p, 0.0, SR, Quality::Full)[0];
                for hz in [90.0, 700.0, 1013.0, 2300.0, 9000.0] {
                    let (seen, heard) = (setup.db(hz), measured(&p, hz, 1e-4));
                    if seen > -70.0 {
                        let name = (KINDS[kind], character_name, option, hz);
                        assert!(
                            (seen - heard).abs() < 0.5,
                            "{name:?}: {seen} drawn, {heard} heard"
                        );
                    }
                }
            }
        }
    });
}

/// Every setting at its ends, with loud noise and hard turns: nothing breaks or runs away, and it falls silent.
#[test]
fn nothing_runs_away() {
    each_type(|kind| {
        let mut seed = 1_u32;
        let mut noise = move || {
            seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            seed as f32 / u32::MAX as f32 * 2.0 - 1.0
        };
        for (character, character_name) in CHARACTERS.iter().enumerate() {
            let mut state = FilterState::new(&params(kind, character, 1), SR);
            let mut top = 0.0_f32;
            for turn in 0..12 {
                let mut p = params(kind, character, turn % 3);
                for knob in [CUTOFF, RESO, SHAPE, DRIVE, STEREO] {
                    p[knob] = if noise() > 0.0 {
                        1.0
                    } else {
                        0.5 + 0.5 * noise()
                    };
                }
                state.refresh(&p, SR);
                for _ in 0..2400 {
                    let (l, r) = state.process_frame(noise(), noise());
                    top = top.max(l.abs()).max(r.abs());
                }
            }
            let name = (KINDS[kind], character_name);
            assert!(top.is_finite() && top < 60.0, "{name:?}: {top}");
            let mut later = || {
                let end = (0..80_000).map(|_| state.process_frame(0.0, 0.0).0);
                end.skip(76_000).fold(0.0_f32, |top, y| top.max(y.abs()))
            };
            let (first, then) = (later(), later());
            assert!(
                then < 1e-4 || then < 0.8 * first,
                "{name:?}: {first}, then {then}"
            );
        }
    });
}

fn spectrum_line(y: &[f32], hz: f32) -> f32 {
    let w = f64::from(TAU * hz / SR);
    let n = y.len() as f64;
    let (c, s) = (y.iter().enumerate()).fold((0.0, 0.0), |(c, s), (t, y)| {
        let share = f64::from(*y) * (1.0 - (TAU as f64 * t as f64 / n).cos());
        (
            c + share * (w * t as f64).cos(),
            s + share * (w * t as f64).sin(),
        )
    });
    20.0 * (2.0 * (c * c + s * s).sqrt() / n).max(1e-9).log10() as f32
}

/// DRIVE is no louder, and what it adds does not fold back into the range.
#[test]
fn drive_keeps_the_level_and_folds_nothing_back() {
    for (character, character_name) in CHARACTERS.iter().enumerate() {
        for drive in [0.25, 0.6, 1.0] {
            let mut p = params(LOW_PASS, character, 0);
            (p[CUTOFF], p[RESO], p[DRIVE]) = (1.0, 0.0, drive);
            let mut state = FilterState::new(&p, SR);
            let hz = 1370.0;
            let play = |state: &mut FilterState, n: usize| -> Vec<f32> {
                (0..n)
                    .map(|t| 0.45 * (f64::from(TAU * hz / SR) * t as f64).sin() as f32)
                    .map(|x| state.process_frame(x, x).0)
                    .collect()
            };
            play(&mut state, 48_000);
            let y = play(&mut state, 48_000);
            let loud = 20.0
                * (y.iter().map(|y| y * y).sum::<f32>() / 48_000.0)
                    .sqrt()
                    .log10();
            let name = (character_name, drive);
            assert!((loud + 9.9).abs() < 2.5, "{name:?}: {loud} dB");
            // Folded partials lie at 48 kHz less a partial's pitch.
            let folded = (20..40)
                .map(|k| (SR - k as f32 * hz).abs())
                .filter(|f| (f / hz).fract() > 0.02 && (f / hz).fract() < 0.98)
                .map(|f| spectrum_line(&y, f))
                .fold(-200.0, f32::max);
            assert!(folded < -58.0, "{name:?}: {folded} dB folded back");
        }
    }
}

#[test]
fn an_untouched_low_pass_wide_open_changes_nothing() {
    let mut p = params(LOW_PASS, CLEAN, 0);
    (p[CUTOFF], p[RESO]) = (1.0, 0.0);
    for hz in [50.0, 1000.0, 8000.0] {
        assert!(measured(&p, hz, 0.5).abs() < 0.3, "{hz}");
    }
}

/// The envelope opens it at a key, the keys carry it along, and the window hears it.
#[test]
fn it_follows_the_keys_and_the_window_hears_it() {
    let mut p = params(LOW_PASS, CLEAN, 1);
    (p[ENV_AMOUNT], p[KEY]) = (0.8, 1.0);
    let mut effect = crate::AudioEffect::new(FILTER, SR).unwrap();
    for (i, v) in p.iter().enumerate() {
        effect.set_parameter(i, *v).unwrap();
    }
    let context = crate::ProcessContext {
        sample_rate: SR,
        tempo_bpm: 120.0,
        start_beat: 0.0,
        playing: true,
    };
    let run = |effect: &mut crate::AudioEffect, blocks: usize| {
        for b in 0..blocks {
            let mut l: Vec<f32> = (0..512)
                .map(|t| (TAU * 1000.0 * (b * 512 + t) as f32 / SR).sin())
                .collect();
            let mut r = l.clone();
            effect.process(&mut l, &mut r, context).unwrap();
        }
    };
    run(&mut effect, 2);
    assert!(
        view::heard(effect.analysis())
            .unwrap()
            .levels
            .iter()
            .all(|l| *l == [view::QUIET; 2])
    );
    effect.filter_notes(1 << 72, 0);
    effect.filter_notes(1 << 72, 1);
    view::look();
    run(&mut effect, 20);
    let heard = view::heard(effect.analysis()).unwrap();
    assert!(heard.octaves > 1.2, "{}", heard.octaves);
    let at = (0..view::BANDS)
        .max_by(|a, b| heard.levels[*a][0].total_cmp(&heard.levels[*b][0]))
        .unwrap();
    assert!((view::band_hz(at as f32) / 1000.0 - 1.0).abs() < 0.02);
    assert!(heard.levels[at][0].abs() < 1.0, "{}", heard.levels[at][0]);
}

/// What a type costs: `cargo test --release -p honeydew-audio filter::tests::cost -- --ignored --nocapture`.
#[test]
#[ignore = "a benchmark"]
fn cost() {
    for (kind, name) in KINDS.iter().enumerate() {
        let line: Vec<String> = (0..CHARACTERS.len())
            .map(|character| {
                let mut p = params(kind, character, 1);
                p[DRIVE] = 0.5;
                let mut state = FilterState::new(&p, SR);
                let begun = std::time::Instant::now();
                let mut sum = 0.0;
                for t in 0..48_000 {
                    let x = (t as f32 * 0.03).sin();
                    sum += state.process_frame(x, x).0;
                }
                let took = begun.elapsed().as_secs_f32() * 100.0;
                format!("{took:.2} %{}", if sum.is_nan() { "!" } else { "" })
            })
            .collect();
        println!("{:10} {}", name, line.join("  "));
    }
}

/// GROWL bends the cut-off as quick as a tone: the partials it makes stand at the key's own pitch, and every note begins the
/// same.
#[test]
fn growl_is_in_tune_and_every_note_alike() {
    let mut p = params(LOW_PASS, LADDER, 1);
    (p[CUTOFF], p[RESO], p[GROWL], p[GROWL_PITCH]) = (0.55, 0.4, 0.6, 0.25);
    let mut state = FilterState::new(&p, SR);
    let hz = 440.0 * 2.0_f32.powf((45.0 - 69.0) / 12.0);
    let mut play = |hit: u32| -> Vec<f32> {
        state.reset();
        state.set_notes(1 << 45, hit);
        state.set_notes(1 << 45, hit + 1);
        (0..48_000)
            .map(|t| 0.4 * (f64::from(TAU * 4.0 * hz / SR) * t as f64).sin() as f32)
            .map(|x| state.process_frame(x, x).0)
            .collect()
    };
    let (one, two) = (play(0), play(5));
    assert_eq!(one, two);
    // The sine at four times the key gets neighbours a key's pitch away.
    let (own, beside) = (spectrum_line(&one, 4.0 * hz), spectrum_line(&one, 5.0 * hz));
    let between = spectrum_line(&one, 4.5 * hz);
    assert!(
        beside > own - 30.0 && beside > between + 25.0,
        "{own} {beside} {between}"
    );
}

/// DROPS turn a click into a fall: the high comes first and what lies at the cut-off last, as loud as it went in.
#[test]
fn drops_draw_a_click_out() {
    let mut p = params(DROPS, CLEAN, 1);
    (p[CUTOFF], p[RESO]) = (0.4, 0.5);
    let mut state = FilterState::new(&p, SR);
    let y: Vec<f32> = (0..24_000)
        .map(|t| state.process_frame(f32::from(t == 0), 0.0).0)
        .collect();
    let power = |part: &[f32]| part.iter().map(|y| y * y).sum::<f32>();
    let all = power(&y);
    assert!((0.7..1.1).contains(&all), "{all}");
    assert!(power(&y[..200]) < 0.97 * all && power(&y[12_000..]) < 1e-3 * all);
}

/// One side worked out for both comes to what two would, and they part and meet again without a step.
#[test]
fn a_mono_sound_costs_one_side_and_sounds_the_same() {
    for (kind, character) in [
        (LOW_PASS, LADDER),
        (COMB, WARM),
        (DROPS, CLEAN),
        (VOWEL, ACID),
    ] {
        let mut p = params(kind, character, 1);
        (p[CUTOFF], p[RESO], p[DRIVE]) = (0.5, 0.6, 0.5);
        let mut one = FilterState::new(&p, SR);
        let mut two = FilterState::new(&p, SR);
        let mut seed = 1_u32;
        for t in 0..40_000 {
            seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            let x = (seed >> 16) as f32 / 65_536.0 - 0.5;
            // Apart for a while in the middle, then silent, then alike again.
            let (l, r) = match t {
                9_000..12_000 => (x, 0.3 * x),
                12_000..14_000 => (0.0, 0.0),
                _ => (x, x),
            };
            if t == 6_000 {
                p[CUTOFF] = 0.7;
                one.refresh(&p, SR);
                two.refresh(&p, SR);
            }
            two.sides_apart();
            let (a, b) = (one.process_frame(l, r), two.process_frame(l, r));
            assert_eq!(a, b, "{kind} {character} {t}");
        }
    }
}

/// HOLD keeps the envelope up, a module of before has none, and AMOUNT goes over the whole range only in a new one.
#[test]
fn hold_and_the_wide_amount_are_a_new_modules_only() {
    let mut p = DEFAULTS;
    (p[ENV_AMOUNT], p[ATTACK], p[DECAY], p[SUSTAIN], p[HOLD]) = (1.0, 0.0, 0.2, 0.0, 0.5);
    let after = |p: &[f32; PARAMS], frames: usize| {
        let mut state = FilterState::new(p, SR);
        state.set_notes(1 << 60, 0);
        state.set_notes(1 << 60, 1);
        (0..frames).for_each(|_| {
            state.process_frame(0.0, 0.0);
        });
        state.octaves()
    };
    let held = crate::wavetable_osc::envelope_seconds(0.5) * SR;
    assert!((after(&p, held as usize) - 10.0).abs() < 0.01);
    upgrade(&mut p, 17);
    assert_eq!((p[HOLD], p[RANGE]), (0.0, 0.0));
    let was = after(&p, held as usize);
    assert!(was < 3.0, "{was}");
    assert_eq!(env_octaves(&p), 5.0);
}

/// A lower quality is the same filter, a little coarser: as loud, and it changes without a click.
#[test]
fn a_lower_quality_sounds_nearly_the_same() {
    let mut p = DEFAULTS;
    (p[CUTOFF], p[RESO], p[DRIVE]) = (0.5, 0.4, 0.3);
    p[CHARACTER] = 0.25;
    let saw = |i: usize| 0.4 * ((i as f32 * 110.0 / SR).fract() - 0.5);
    let loud = |quality| {
        let mut state = FilterState::new(&p, SR);
        state.set_quality(quality);
        state.reset();
        let sum: f32 = (0..48_000)
            .map(|i| state.process_frame(saw(i), saw(i)).0)
            .skip(24_000)
            .map(|y| y * y)
            .sum();
        10.0 * (sum / 24_000.0).log10()
    };
    let full = loud(Quality::Full);
    for quality in [Quality::Eco, Quality::Low] {
        assert!(
            (loud(quality) - full).abs() < 0.7,
            "{quality:?}: {} {full}",
            loud(quality)
        );
    }
    let mut state = FilterState::new(&p, SR);
    let (mut last, mut most) = (0.0_f32, [0.0_f32; 2]);
    for i in 0..48_000 {
        if i == 30_000 {
            state.set_quality(Quality::Low);
        }
        let y = state.process_frame(saw(i), saw(i)).0;
        let part = &mut most[usize::from(i >= 30_000)];
        *part = part.max((y - last).abs());
        last = y;
    }
    assert!(most[1] < 1.3 * most[0], "{most:?}");
}
