use super::*;

const RATE: f32 = 48_000.0;

fn with(set: &[(usize, f32)]) -> [f32; PARAMS] {
    let mut p = DEFAULTS;
    // The echo alone, as it is.
    p[ROOM] = 0.0;
    p[DUCK] = 0.0;
    p[TONE] = 0.5;
    p[SIDES] = 0.0;
    for &(i, v) in set {
        p[i] = v;
    }
    p
}

fn context(frame: usize, playing: bool) -> ProcessContext {
    ProcessContext {
        sample_rate: RATE,
        tempo_bpm: 120.0,
        start_beat: frame as f64 / f64::from(RATE) * 2.0,
        playing,
    }
}

fn run(p: &[f32; PARAMS], x: &[[f32; 2]]) -> Vec<[f32; 2]> {
    let mut room = RoomOneState::new(p, RATE);
    (x.chunks(256).enumerate())
        .flat_map(|(k, part)| {
            room.prepare_block(context(256 * k, true));
            (part.iter())
                .map(|x| {
                    let y = room.process_frame(x[0], x[1]);
                    [y.0, y.1]
                })
                .collect::<Vec<_>>()
        })
        .collect()
}

/// A plucked chord at the start, `secs` long with what follows.
fn pluck(secs: f32) -> Vec<[f32; 2]> {
    (0..(secs * RATE) as usize)
        .map(|n| {
            let t = n as f32 / RATE;
            let v = [220.0, 277.2, 329.6, 660.0, 1320.0, 2640.0]
                .map(|hz: f32| (std::f32::consts::TAU * hz * t).sin() * 0.12)
                .iter()
                .sum::<f32>();
            let v = v * (-18.0 * t).exp() * (t * 500.0).min(1.0);
            [v, v]
        })
        .collect()
}

fn loud(x: &[[f32; 2]]) -> f32 {
    (x.iter().map(|v| v[0] * v[0] + v[1] * v[1]).sum::<f32>() / (2 * x.len()).max(1) as f32).sqrt()
}

fn db(a: f32, b: f32) -> f32 {
    20.0 * (a.max(1e-9) / b.max(1e-9)).log10()
}

/// Echo `k` of TIME 1/4 at 120 BPM.
fn echo(y: &[[f32; 2]], k: usize) -> &[[f32; 2]] {
    let t = (0.5 * RATE) as usize;
    &y[k * t..(k + 1) * t]
}

/// Loudness and cost of it all, to look at.
#[test]
#[ignore = "prints numbers"]
fn measures() {
    let quarter = (TIME, at(8, TIMES.len()));
    let x = pluck(4.0);
    let clean = run(&with(&[quarter, (BACK, 0.7), (ECHO, 0.75)]), &x);
    println!(
        "clean {:?}",
        (0..5)
            .map(|k| db(loud(echo(&clean, k)), loud(echo(&x, 0))))
            .collect::<Vec<_>>()
    );
    for (fx, name) in EFFECTS.iter().enumerate().skip(1) {
        let [a, b, c] = start(fx);
        for when in [ALL, BUILD] {
            let p = with(&[
                quarter,
                (BACK, 0.7),
                (ECHO, 0.75),
                (FX_1, at(fx, EFFECTS.len())),
                (FX_1 + 1, a),
                (FX_1 + 2, b),
                (FX_1 + 3, c),
                (FX_1 + WHEN, at(when, 4)),
            ]);
            let t = std::time::Instant::now();
            let y = run(&p, &x);
            let ms = t.elapsed().as_secs_f32() / 4.0 * 100.0;
            println!(
                "{:<8} {when} {:.1?} cost {ms:.2} %",
                name,
                (1..5)
                    .map(|k| db(loud(echo(&y, k)), loud(echo(&clean, k))))
                    .collect::<Vec<_>>()
            );
        }
    }
    let x = pluck(9.0);
    for (kind, name) in KINDS.iter().enumerate() {
        for long in [0.0, 0.5, 1.0] {
            let p = with(&[
                (ECHO, 0.0),
                (ROOM, 0.75),
                (KIND, at(kind, KINDS.len())),
                (LENGTH, long),
            ]);
            let t = std::time::Instant::now();
            let y = run(&p, &x);
            let ms = t.elapsed().as_secs_f32() / 9.0 * 100.0;
            let wet: Vec<[f32; 2]> = y
                .iter()
                .zip(&x)
                .map(|(y, x)| [y[0] - x[0], y[1] - x[1]])
                .collect();
            let peak = wet.iter().flatten().fold(0.0_f32, |a, v| a.max(v.abs()));
            let part = |a: f32, b: f32| {
                db(
                    loud(&wet[(a * RATE) as usize..(b * RATE) as usize]),
                    loud(echo(&x, 0)),
                )
            };
            println!(
                "{:<8} {:5.2}s  0-.1 {:.1} .1-.3 {:.1} .3-.6 {:.1} .6-1.2 {:.1} 2-3 {:.1} 7-9 {:.1} peak {peak:.2} cost {ms:.2} %",
                name,
                secs(kind, long),
                part(0.0, 0.1),
                part(0.1, 0.3),
                part(0.3, 0.6),
                part(0.6, 1.2),
                part(2.0, 3.0),
                part(7.0, 9.0)
            );
        }
    }
}

const QUARTER: (usize, f32) = (TIME, 8.0 / 13.0);

#[test]
fn the_first_echo_is_on_the_beat_and_as_loud_as_echo_says_whatever_repeats_is() {
    let mut x = vec![[0.0; 2]; RATE as usize * 2];
    x[0] = [1.0; 2];
    for back in [0.0, 0.5, 1.0] {
        let y = run(&with(&[QUARTER, (BACK, back), (ECHO, 0.75)]), &x);
        let first = (y.iter().skip(1)).position(|v| v[0].abs() > 0.1).unwrap() + 1;
        assert!(first.abs_diff(24_000) <= 1, "{back}: at {first}");
        let whole: f32 = y[23_990..24_010].iter().map(|v| v[0]).sum();
        assert!((whole - 1.0).abs() < 0.35, "{back}: {whole}");
        let next: f32 = y[47_900..48_400].iter().map(|v| v[0].abs()).sum();
        assert_eq!(back == 0.0, next < 1e-3, "{back}: {next}");
    }
}

#[test]
fn ping_pong_goes_left_right_left() {
    let y = run(
        &with(&[QUARTER, (BACK, 0.8), (ECHO, 0.75), (SIDES, 0.5)]),
        &pluck(2.0),
    );
    let side = |k: usize, s: usize| echo(&y, k).iter().map(|v| v[s] * v[s]).sum::<f32>();
    for k in 1..4 {
        let first = (k + 1) % 2;
        assert!(side(k, first) > 1000.0 * side(k, 1 - first), "echo {k}");
    }
}

/// Every effect leaves the echoes about as loud as they are; going round and round it neither dies nor grows.
#[test]
fn no_effect_makes_a_mess_of_the_loudness() {
    let x = pluck(4.0);
    let clean = run(&with(&[QUARTER, (BACK, 0.8), (ECHO, 0.75)]), &x);
    for (fx, name) in EFFECTS.iter().enumerate().skip(1) {
        let [a, b, c] = start(fx);
        for when in 0..WHENS.len() {
            let mut p = with(&[QUARTER, (BACK, 0.8), (ECHO, 0.75)]);
            p[FX_1..FX_1 + 5].copy_from_slice(&[at(fx, EFFECTS.len()), a, b, c, at(when, 4)]);
            let y = run(&p, &x);
            for k in 1..6 {
                let off = db(loud(echo(&y, k)), loud(echo(&clean, k)));
                let (least, most) = if when == BUILD {
                    (-16.0, 6.0)
                } else {
                    (-6.5, 7.0)
                };
                assert!(
                    (least..most).contains(&off),
                    "{} {when} echo {k}: {off}",
                    name
                );
            }
        }
    }
}

/// What PITCH plays is no later than the echo it plays.
#[test]
fn pitch_is_on_time_and_in_tune() {
    let mut p = with(&[QUARTER, (BACK, 0.0), (ECHO, 0.75)]);
    p[FX_1..FX_1 + 5].copy_from_slice(&[at(PITCH, EFFECTS.len()), 1.0, 0.0, 1.0, 0.0]);
    let x: Vec<[f32; 2]> = (0..RATE as usize)
        .map(|n| {
            let t = n as f32 / RATE;
            let v = (std::f32::consts::TAU * 440.0 * t).sin();
            [if (0.1..0.2).contains(&t) { v } else { 0.0 }; 2]
        })
        .collect();
    let y = run(&p, &x);
    let part = &y[24_000..];
    let all: f32 = part.iter().map(|v| v[0] * v[0]).sum();
    let middle = part
        .iter()
        .enumerate()
        .map(|(n, v)| n as f32 * v[0] * v[0])
        .sum::<f32>()
        / all
        / RATE;
    assert!((middle - 0.15).abs() < 0.012, "{middle}");
    let tone = |hz: f32| {
        let (mut a, mut b) = (0.0, 0.0);
        for (n, v) in part.iter().enumerate() {
            let t = std::f32::consts::TAU * hz * n as f32 / RATE;
            (a, b) = (a + v[0] * t.cos(), b + v[0] * t.sin());
        }
        a.hypot(b)
    };
    let near = (860..900).map(|hz| tone(hz as f32)).fold(0.0, f32::max);
    assert!(near > 8.0 * tone(440.0), "{near} {}", tone(440.0));
}

#[test]
fn shift_moves_a_tone_and_leaves_none_on_the_other_side() {
    let mut p = with(&[QUARTER, (BACK, 0.0), (ECHO, 0.75)]);
    p[FX_1..FX_1 + 5].copy_from_slice(&[at(SHIFT, EFFECTS.len()), 0.5, 0.0, 1.0, 0.0]);
    let by = 900.0 * 0.125 + 1.0;
    let turn = std::f32::consts::TAU / RATE;
    let x: Vec<[f32; 2]> = (0..2 * RATE as usize)
        .map(|n| [(turn * 1000.0 * n as f32).sin(); 2])
        .collect();
    let y = run(&p, &x);
    let tone = |hz: f32| {
        let (mut a, mut b) = (0.0, 0.0);
        for (n, v) in y.iter().enumerate().skip(48_000) {
            let t = (turn * hz * n as f32) % std::f32::consts::TAU;
            (a, b) = (a + v[0] * t.cos(), b + v[0] * t.sin());
        }
        a.hypot(b) / 24_000.0
    };
    let (up, down) = (tone(1000.0 + by), tone(1000.0 - by));
    assert!(up.max(down) > 0.9 && up.min(down) < 0.02, "{up} {down}");
}

/// Everything turned up, with noise into it for long: it stays within bounds.
#[test]
fn nothing_runs_away() {
    let mut dice = Dice(99);
    let x: Vec<[f32; 2]> = (0..(8.0 * RATE) as usize)
        .map(|_| [dice.next() - 0.5, dice.next() - 0.5])
        .collect();
    std::thread::scope(|s| {
        for (k, name) in KINDS.iter().enumerate() {
            let x = &x;
            s.spawn(move || {
                let mut p = [1.0; PARAMS];
                (p[KIND], p[HOLD], p[DUCK]) = (at(k, KINDS.len()), 0.0, 0.0);
                (p[ECHO], p[ROOM]) = (0.75, 0.75);
                p[FX_1] = at(1 + k, EFFECTS.len());
                p[FX_2] = at(12 - k % 4, EFFECTS.len());
                (p[FX_1 + WHEN], p[FX_2 + WHEN]) = (at(BUILD, 4), at(BUILD, 4));
                let y = run(&p, x);
                let most = y.iter().flatten().fold(0.0_f32, |a, v| a.max(v.abs()));
                assert!(most.is_finite() && most < 14.0, "{}: {most}", name);
            });
        }
    });
}

/// LENGTH is a length: a short and a long room are about as loud, and all kinds are.
#[test]
fn the_rooms_are_as_loud_as_each_other() {
    let x = pluck(3.0);
    for (kind, name) in KINDS.iter().enumerate() {
        for long in [0.25, 0.5, 0.75] {
            let p = with(&[
                (ECHO, 0.0),
                (ROOM, 0.75),
                (KIND, at(kind, KINDS.len())),
                (LENGTH, long),
            ]);
            let wet: Vec<[f32; 2]> = (run(&p, &x).iter().zip(&x))
                .map(|(y, x)| [y[0] - x[0], y[1] - x[1]])
                .collect();
            // The loudest quarter of a second.
            let most = wet.chunks(12_000).map(loud).fold(0.0, f32::max);
            let off = db(most, loud(&x[..12_000]));
            assert!((-9.0..4.0).contains(&off), "{} {long}: {off}", name);
            // And it ends.
            if secs(kind, long) < 1.0 {
                assert!(db(loud(&wet[120_000..]), most) < -60.0, "{}", name);
            }
        }
    }
}

#[test]
fn hold_keeps_what_is_there_and_takes_nothing_new() {
    let mut room = RoomOneState::new(
        &with(&[QUARTER, (BACK, 0.3), (ECHO, 0.75), (ROOM, 0.6)]),
        RATE,
    );
    let x = pluck(1.0);
    let mut last = 0.0;
    for second in 0..12 {
        if second == 1 {
            room.refresh(
                &with(&[QUARTER, (BACK, 0.3), (ECHO, 0.75), (ROOM, 0.6), (HOLD, 1.0)]),
                RATE,
            );
        }
        let y: Vec<[f32; 2]> = (x.iter())
            .map(|v| {
                let v = if second == 0 { *v } else { [0.0; 2] };
                let y = room.process_frame(v[0], v[1]);
                [y.0, y.1]
            })
            .collect();
        if second == 2 {
            last = loud(&y);
        }
        assert!(
            second < 2 || (loud(&y) - last).abs() < 0.15 * last,
            "{second}"
        );
    }
    assert!(last > 0.01);
}

#[test]
fn duck_makes_room_for_the_sound_and_comes_back() {
    // A chord that sounds for a second, with the echo of a pluck before it.
    let tone = |n: usize| (n as f32 * 0.03).sin() * 0.3;
    let x: Vec<[f32; 2]> = (0..4 * RATE as usize)
        .map(|n| [if n < 48_000 { tone(n) } else { 0.0 }; 2])
        .collect();
    for quiet in [1.0, 0.05] {
        let x: Vec<[f32; 2]> = x.iter().map(|v| v.map(|v| v * quiet)).collect();
        let set = [QUARTER, (BACK, 0.8), (ECHO, 0.75), (RETURN, 0.4)];
        let open = run(&with(&set), &x);
        let mut p = with(&set);
        p[DUCK] = 0.5;
        let ducked = run(&p, &x);
        let wet = |y: &[[f32; 2]], a: usize, b: usize| {
            let v: Vec<_> = (a..b).map(|n| [y[n][0] - x[n][0]; 2]).collect();
            loud(&v)
        };
        let under = db(wet(&ducked, 30_000, 46_000), wet(&open, 30_000, 46_000));
        let after = db(wet(&ducked, 96_000, 140_000), wet(&open, 96_000, 140_000));
        assert!((-13.0..-10.0).contains(&under), "{quiet}: {under}");
        assert!(after > -1.0, "{quiet}: {after}");
    }
}

/// Asleep it costs nothing, and wakes with the next sound.
#[test]
fn it_sleeps_in_silence_and_wakes() {
    let mut room = RoomOneState::new(&with(&[QUARTER, (BACK, 0.2), (ROOM, 0.5)]), RATE);
    let x = pluck(0.5);
    for v in &x {
        room.process_frame(v[0], v[1]);
    }
    for _ in 0..20 * RATE as usize {
        room.process_frame(0.0, 0.0);
    }
    assert!(room.quiet > RATE, "{}", room.quiet);
    let echo: f32 = (x.iter().chain(&vec![[0.0; 2]; 24_000]))
        .map(|v| (room.process_frame(v[0], v[1]).0 - v[0]).abs())
        .sum();
    assert!(echo > 10.0, "{echo}");
}
