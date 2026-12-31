use super::*;
use crate::sample::SampleData;

const RATE: f32 = 48_000.0;

fn sound(frames: usize, f: impl Fn(f32) -> f32) -> Arc<SampleData> {
    Arc::new(SampleData {
        sample_rate: 48_000,
        left: (0..frames).map(|n| f(n as f32 / RATE)).collect(),
        ..Default::default()
    })
}

fn sine(hz: f32) -> Arc<SampleData> {
    sound(96_000, |t| 0.5 * (std::f32::consts::TAU * hz * t).sin())
}

/// Four hits a second, each a falling burst.
fn beats() -> Arc<SampleData> {
    sound(96_000, |t| {
        let into = (t * 4.0).fract() / 4.0;
        0.8 * (-into * 40.0).exp() * (std::f32::consts::TAU * 700.0 * into).sin()
    })
}

fn made(of: &Arc<SampleData>, starts: &[usize], set: &[(usize, f32)]) -> Sampler {
    let mut s = Sampler::new(RATE, Some(of), starts)
        .with_cycles()
        .with_space();
    set.iter().for_each(|&(i, v)| s.set_parameter(i, v));
    s
}

fn run(s: &mut Sampler, frames: usize) -> Vec<f32> {
    let context = ProcessContext {
        sample_rate: RATE,
        tempo_bpm: 120.0,
        start_beat: 0.0,
        playing: true,
    };
    let mut out = Vec::new();
    while out.len() < frames {
        let n = 480.min(frames - out.len());
        let (mut l, mut r) = (vec![0.0; n], vec![0.0; n]);
        s.process(&mut l, &mut r, context);
        out.extend(l);
    }
    out
}

fn peak(x: &[f32]) -> f32 {
    x.iter().fold(0.0, |p, v| p.max(v.abs()))
}

fn rms(x: &[f32]) -> f32 {
    (x.iter().map(|v| v * v).sum::<f32>() / x.len() as f32).sqrt()
}

/// The pitch by its upward crossings.
fn hz(x: &[f32]) -> f32 {
    let ups: Vec<usize> = (1..x.len())
        .filter(|&n| x[n - 1] <= 0.0 && x[n] > 0.0)
        .collect();
    let (a, b) = (ups[0], ups[ups.len() - 1]);
    (ups.len() - 1) as f32 * RATE / (b - a) as f32
}

fn step(x: &[f32]) -> f32 {
    x.windows(2).fold(0.0, |m, w| m.max((w[1] - w[0]).abs()))
}

/// On its root a new sampler gives the sound back as it is, once its shortest attack is over.
#[test]
fn a_new_sampler_changes_nothing() {
    let of = beats();
    let mut s = made(&of, &[], &[]);
    s.note_on(60, 1.0, 0.5);
    let out = run(&mut s, 40_000);
    for (n, (got, own)) in out.iter().zip(&*of.left).enumerate().skip(100) {
        assert!((got - own).abs() < 1e-4, "{n}: {got} {own}");
    }
}

#[test]
fn keys_speed_and_tuning_move_the_pitch() {
    let of = sine(440.0);
    let heard = |key: u8, set: &[(usize, f32)]| {
        let mut s = made(&of, &[], set);
        s.note_on(key, 1.0, 0.5);
        hz(&run(&mut s, 24_000)[2_000..])
    };
    assert!((heard(72, &[]) - 880.0).abs() < 1.0);
    assert!((heard(72, &[(KEY, 0.0)]) - 440.0).abs() < 0.5);
    assert!((heard(60, &[(SPEED, 0.25)]) - 220.0).abs() < 0.5);
    assert!((heard(60, &[(SEMI, 31.0 / 48.0)]) - 659.26).abs() < 1.0);
}

/// TEXTURE at half speed lasts twice as long at the same pitch, and is as loud as before.
#[test]
fn a_texture_keeps_the_pitch_and_not_the_time() {
    let of = sine(440.0);
    let set = [(MODE, place(TEXTURE, 5)), (T_SPEED, 0.25), (T_WIDTH, 0.0)];
    let mut s = made(&of, &[], &set);
    s.note_on(60, 1.0, 0.5);
    let out = run(&mut s, 180_000);
    let middle = &out[24_000..170_000];
    assert!((hz(middle) - 440.0).abs() < 3.0, "{}", hz(middle));
    let loud = rms(middle) / rms(&of.left);
    assert!((0.8..1.15).contains(&loud), "{loud}");
    // No holes: every hundredth of a second is about as loud as any other.
    let least = middle.chunks(480).map(rms).fold(f32::MAX, f32::min);
    assert!(least > 0.6 * rms(middle), "{least} {}", rms(middle));
}

#[test]
fn a_texture_in_beats_keeps_its_hits() {
    let of = beats();
    let set = [(MODE, place(TEXTURE, 5)), (CHARACTER, 1.0), (T_SPEED, 0.25)];
    let mut s = made(&of, &[], &set);
    assert!(!s.source.as_ref().unwrap().hits.is_empty());
    s.note_on(60, 1.0, 0.5);
    let out = run(&mut s, 120_000);
    // At half speed they come every half second.
    for k in 1..4 {
        let at = k * 24_000;
        let hit = peak(&out[at - 300..at + 1_500]);
        assert!(hit > 0.4, "{k}: {hit}");
    }
}

#[test]
fn grains_sound_and_stay_in_bounds() {
    for (character, of) in [(0.0, sine(300.0)), (0.5, beats()), (1.0, sine(300.0))] {
        for size in [0.0, 1.0] {
            let set = [
                (MODE, 1.0),
                (CHARACTER, character),
                (G_SIZE, size),
                (DENSITY, 1.0),
                (G_REVERSE, 0.5),
                (G_PITCH, 0.5),
            ];
            let mut s = made(&of, &[], &set);
            (60..68).for_each(|k| s.note_on(k, 1.0, 0.5));
            let out = run(&mut s, 48_000);
            assert!(
                rms(&out) > 0.01 && peak(&out) < 8.0,
                "{character} {size} {}",
                peak(&out)
            );
            let live = Playing::read(s.analysis(), 0);
            assert_eq!(live.heads.len(), 8);
            // In beats short ones leave gaps.
            assert!(!live.grains.is_empty() || (character, size) == (0.5, 0.0));
            assert!(live.grains.len() <= LIVE_GRAINS);
        }
    }
}

/// A frozen sound stands, in every way to play.
#[test]
fn frozen_it_holds_as_long_as_the_key() {
    for mode in 0..MODES.len() {
        let mut s = made(
            &sine(440.0),
            &[],
            &[(MODE, place(mode, 5)), (START, 0.3), (FREEZE, 1.0)],
        );
        s.note_on(60, 1.0, 0.5);
        run(&mut s, 192_000);
        assert!(rms(&run(&mut s, 9_600)) > 0.1, "{mode}");
        s.note_off(60);
        run(&mut s, 96_000);
        assert_eq!(peak(&run(&mut s, 960)), 0.0, "{mode}");
    }
}

#[test]
fn a_loop_goes_on_without_a_click() {
    let of = sine(440.0);
    for (kind, reverse) in [(0.5, 0.0), (1.0, 0.0), (1.0, 1.0)] {
        let set = [
            (LOOP, kind),
            (LOOP_START, 0.31),
            (END, 0.52),
            (REVERSE, reverse),
        ];
        let mut s = made(&of, &[], &set);
        s.note_on(60, 1.0, 0.5);
        let out = run(&mut s, 192_000);
        assert!(rms(&out[180_000..]) > 0.2, "{kind} {reverse}");
        // A sine of a half moves by 0.029 a frame at most; turning around it may bend, not jump.
        assert!(step(&out) < 0.06, "{kind} {reverse}: {}", step(&out));
    }
}

#[test]
fn it_ends_with_its_key_or_rings_on() {
    for (rings, wants) in [(0.0, false), (1.0, true)] {
        let mut s = made(&sine(440.0), &[], &[(ON_RELEASE, rings)]);
        s.note_on(60, 1.0, 0.5);
        run(&mut s, 4_800);
        s.note_off(60);
        run(&mut s, 24_000);
        assert_eq!(peak(&run(&mut s, 480)) > 0.1, wants);
        // Past the end of the sound nothing is left either way.
        run(&mut s, 96_000);
        assert!(!s.voices.iter().any(Voice::sounds));
    }
}

#[test]
fn to_beat_it_lasts_as_many_beats_as_it_says() {
    // Two seconds that are to be two beats, at 120: one second.
    let mut s = made(&sine(440.0), &[], &[(TO_BEAT, 1.0), (BEATS, place(2, 9))]);
    s.note_on(60, 1.0, 0.5);
    let out = run(&mut s, 60_000);
    assert!((hz(&out[1_000..40_000]) - 880.0).abs() < 1.0);
    assert!(peak(&out[48_200..]) < 1e-6);
}

#[test]
fn the_keys_play_the_slices() {
    let starts = [0, 24_000, 48_000, 72_000];
    // Each quarter its own pitch.
    let of = sound(96_000, |t| {
        0.5 * (std::f32::consts::TAU * 220.0 * (1.0 + (t * 2.0).floor()) * t).sin()
    });
    let mut s = made(&of, &starts, &[(SLICE, 1.0)]);
    for (key, want) in [(60, 220.0), (62, 660.0)] {
        s.note_on(key, 1.0, 0.5);
        let out = run(&mut s, 30_000);
        assert!((hz(&out[500..22_000]) - want).abs() < 2.0, "{key}");
        assert!(peak(&out[24_100..]) < 1e-6);
    }
    s.note_on(64, 1.0, 0.5);
    assert_eq!(peak(&run(&mut s, 480)), 0.0, "there is no fifth slice");
}

#[test]
fn a_slice_has_effects_of_its_own() {
    let starts = [0, 48_000];
    let heard = |of: &Arc<SampleData>, fx: SliceFx| {
        let mut s = made(of, &starts, &[(SLICE, 1.0)]).with_slices(&[], &[fx]);
        s.note_on(60, 1.0, 0.5);
        run(&mut s, 60_000)
    };
    let plain = SliceFx::default();
    let high = sine(6_000.0);
    let dark = heard(
        &high,
        SliceFx {
            filter: -0.6,
            ..plain
        },
    );
    assert!(rms(&dark[2_000..40_000]) < 0.05 * rms(&high.left));
    let low = sine(60.0);
    let thin = heard(
        &low,
        SliceFx {
            filter: 0.6,
            ..plain
        },
    );
    assert!(rms(&thin[2_000..40_000]) < 0.1 * rms(&low.left));
    assert_eq!(
        peak(&heard(
            &low,
            SliceFx {
                chance: 0.0,
                ..plain
            }
        )),
        0.0
    );
    let bent = heard(
        &sine(440.0),
        SliceFx {
            bend: 12.0,
            ..plain
        },
    );
    assert!(hz(&bent[1_000..4_000]) < 480.0 && hz(&bent[20_000..24_000]) > 600.0);
    // A hit at its beginning alone, rolled four times.
    let one = sound(96_000, |t| if t < 0.02 { (t * 3_000.0).sin() } else { 0.0 });
    let rolled = heard(&one, SliceFx { roll: 4, ..plain });
    for k in 0..4 {
        assert!(peak(&rolled[k * 12_000..k * 12_000 + 1_000]) > 0.5, "{k}");
        assert!(
            peak(&rolled[k * 12_000 + 2_000..(k + 1) * 12_000 - 10]) < 1e-3,
            "{k}"
        );
    }
    assert!(peak(&rolled[48_100..]) < 1e-6);
}

#[test]
fn legato_glides_and_mono_begins_again() {
    let of = sine(440.0);
    let mut s = made(&of, &[], &[(PLAY, 1.0), (GLIDE, 0.0)]);
    s.note_on(60, 1.0, 0.5);
    run(&mut s, 9_600);
    s.note_on(72, 1.0, 0.5);
    let out = run(&mut s, 9_600);
    assert!((hz(&out) - 880.0).abs() < 4.0);
    assert_eq!(s.voices.iter().filter(|v| v.sounds()).count(), 1);
    s.note_off(72);
    let out = run(&mut s, 9_600);
    assert!((hz(&out) - 440.0).abs() < 4.0, "back to the key still held");
    let mut s = made(&of, &[], &[(PLAY, 0.5)]);
    s.note_on(60, 1.0, 0.5);
    run(&mut s, 9_600);
    s.note_on(67, 1.0, 0.5);
    run(&mut s, 4_800);
    assert_eq!(s.voices.iter().filter(|v| v.sounds()).count(), 1);
}

/// Every knob at both ends, in every way to play: nothing runs away, and the shapes and filters all sound.
#[test]
fn nothing_runs_away() {
    let of = beats();
    for mode in 0..MODES.len() {
        for character in [0.0, 0.5, 1.0] {
            for kind in 0..FILTERS.len() {
                let mut s = made(&of, &[], &[(MODE, place(mode, 5)), (CHARACTER, character)]);
                for i in SPEED..=G_REVERSE {
                    s.set_parameter(i, if (i + kind) % 2 == 0 { 1.0 } else { 0.0 });
                }
                s.set_parameter(SHAPER, place(kind % 4, 4));
                s.set_parameter(FILTER, place(kind, FILTERS.len()));
                for i in [S_DRIVE, RESO, F_DRIVE, F_ENV, PUNCH, DRIFT, S_CRUSH] {
                    s.set_parameter(i, 1.0);
                }
                s.set_parameter(CUTOFF, 0.5);
                s.set_parameter(LOOP, 0.5);
                [24, 60, 96]
                    .into_iter()
                    .for_each(|k| s.note_on(k, 1.0, 0.5));
                let out = run(&mut s, 2_400);
                let top = peak(&out);
                assert!(
                    top.is_finite() && top < 30.0,
                    "{mode} {character} {kind}: {top}"
                );
                assert!(top > 1e-4, "{mode} {character} {kind}");
            }
        }
    }
}

/// Clipped hard, a high tone's folded parts stay far under it.
#[test]
fn the_shaper_folds_little_back() {
    let mut s = made(
        &sine(5_000.0),
        &[],
        &[(SHAPER, place(1, 4)), (S_DRIVE, 0.5)],
    );
    s.note_on(60, 1.0, 0.5);
    let out = run(&mut s, 48_000);
    let at = |hz: f32| {
        let (mut a, mut b) = (0.0_f64, 0.0_f64);
        for (n, x) in out[4_800..43_200].iter().enumerate() {
            let w = f64::from(std::f32::consts::TAU * hz) * n as f64 / f64::from(RATE);
            a += f64::from(*x) * w.cos();
            b += f64::from(*x) * w.sin();
        }
        a.hypot(b)
    };
    // The seventh harmonic, 35 kHz, would come back at 13 kHz.
    let db = 20.0 * (at(13_000.0) / at(5_000.0)).log10();
    assert!(db < -30.0, "{db}");
}

#[test]
fn a_key_too_many_takes_the_oldest_without_a_click() {
    let mut s = made(&sine(100.0), &[], &[(LOOP, 0.5)]);
    for k in 0..20 {
        s.note_on(50 + k, 0.2, 0.5);
        let out = run(&mut s, 1_000);
        assert!(step(&out) < 0.1, "{k} {}", step(&out));
    }
    assert_eq!(s.voices.iter().filter(|v| v.sounds()).count(), VOICES);
}

fn mode(k: usize) -> (usize, f32) {
    (MODE, place(k, MODES.len()))
}

/// SPECTRAL at the sound's own speed and pitch gives it back as it is, in each of its sizes.
#[test]
fn the_partials_together_are_the_sound() {
    for kind in 0..3 {
        for of in [beats(), sine(440.0)] {
            let mut s = made(
                &of,
                &[],
                &[mode(SPECTRAL), (CHARACTER, place(kind, 3)), (X_SCAN, 0.75)],
            );
            s.note_on(60, 1.0, 0.5);
            let out = run(&mut s, 80_000);
            let off: Vec<f32> = (out.iter().zip(&*of.left).skip(200))
                .map(|(a, b)| a - b)
                .collect();
            assert!(peak(&off) < 0.01, "{kind}: {}", peak(&off));
        }
    }
}

/// Half as fast, or an octave up, it is as loud and as even as before, and only what was asked for has changed.
#[test]
fn the_partials_go_their_own_way() {
    let of = sine(440.0);
    for (key, speed, want) in [(60, 0.25, 440.0), (72, 0.5, 880.0), (53, 0.5, 293.66)] {
        for kind in 0..3 {
            let set = [
                mode(SPECTRAL),
                (CHARACTER, place(kind, 3)),
                // Half and all of its own speed.
                (X_SCAN, 0.5 + 0.5 * speed),
            ];
            let mut s = made(&of, &[], &set);
            s.note_on(key, 1.0, 0.5);
            let out = run(&mut s, 80_000);
            let middle = &out[8_000..76_000];
            let got: Vec<f32> = middle.chunks(8_000).map(hz).collect();
            assert!(
                (hz(middle) - want).abs() < 0.01 * want,
                "{key} {speed} {kind}: {got:?}"
            );
            let loud = rms(middle) / rms(&of.left);
            assert!((0.8..1.2).contains(&loud), "{key} {speed} {kind}: {loud}");
            let least = middle.chunks(480).map(rms).fold(f32::MAX, f32::min);
            assert!(least > 0.8 * rms(middle), "{key} {speed} {kind}: {least}");
        }
    }
}

/// A tone beside the note is pulled to it by TO NOTE.
#[test]
fn to_note_pulls_a_tone_into_tune() {
    // 253 Hz, a good half tone under the key's 261.63.
    let of = sine(253.0);
    let heard = |to: f32| {
        let mut s = made(&of, &[], &[mode(SPECTRAL), (X_NOTE, to), (X_SCAN, 0.75)]);
        s.note_on(60, 1.0, 0.5);
        hz(&run(&mut s, 80_000)[8_000..76_000])
    };
    assert!((heard(0.0) - 253.0).abs() < 1.0, "{}", heard(0.0));
    assert!((heard(1.0) - 261.63).abs() < 1.0, "{}", heard(1.0));
}

/// The colour of a voice stays when its pitch moves: a hill at 1 kHz is there an octave up, too.
#[test]
fn the_colour_stays_where_it_is() {
    let of = sound(96_000, |t| {
        let part = |h: f32| {
            let f = 130.81 * h;
            let hill = (-((f - 1_000.0) / 350.0).powi(2)).exp();
            hill * (std::f32::consts::TAU * f * t).sin()
        };
        0.2 * (1..24).map(|h| part(h as f32)).sum::<f32>()
    });
    let middle = |formant: f32| {
        let mut s = made(&of, &[], &[mode(SPECTRAL), (X_FORMANT, formant)]);
        s.note_on(72, 1.0, 0.5);
        let out = run(&mut s, 60_000);
        // Where its weight is, by a transform.
        let (mut re, mut im) = (vec![0.0_f64; 16_384], vec![0.0_f64; 16_384]);
        for (k, v) in re.iter_mut().enumerate() {
            let turn = std::f64::consts::TAU * k as f64 / 16_384.0;
            *v = f64::from(out[20_000 + k]) * (0.5 - 0.5 * turn.cos());
        }
        crate::slicer::fft(&mut re, &mut im);
        let power = |k: usize| re[k] * re[k] + im[k] * im[k];
        let sum: f64 = (1..8_192).map(power).sum();
        let at: f64 = (1..8_192).map(|k| k as f64 * power(k)).sum();
        at / sum * 48_000.0 / 16_384.0
    };
    assert!((800.0..1_300.0).contains(&middle(0.5)), "{}", middle(0.5));
    assert!(middle(1.0) > 1.5 * middle(0.5), "{}", middle(1.0));
}

/// Turns are in tune on every key, whatever the pitch of the sound was, last as long as the key, and do not click.
#[test]
fn turns_are_in_tune_and_have_no_end() {
    for of in [sine(317.0), sine(97.0)] {
        for (key, want) in [(60, 261.63), (72, 523.25), (45, 110.0)] {
            let mut s = made(&of, &[], &[mode(CYCLES), (C_WIDTH, 0.0)]);
            s.note_on(key, 1.0, 0.5);
            // Longer than the sound.
            let out = run(&mut s, 160_000);
            let late = &out[120_000..];
            assert!((hz(late) - want).abs() < 0.5, "{key}: {}", hz(late));
            assert!(rms(late) > 0.15 && peak(late) < 1.0, "{}", rms(late));
            let most = std::f32::consts::TAU * want / RATE * peak(&out);
            assert!(step(&out[400..]) < 1.3 * most, "{key}: {}", step(&out));
        }
    }
}

/// Every character with everything open stays clean and in bounds.
#[test]
fn the_new_ways_stay_in_bounds() {
    let of = beats();
    for way in [CYCLES, SPECTRAL] {
        for kind in 0..3 {
            for v in [0.0, 0.5, 1.0] {
                let set = [
                    mode(way),
                    (CHARACTER, place(kind, 3)),
                    (C_POSITION, v),
                    (C_SPEED, v),
                    (C_WIDTH, v),
                    (C_WARP, v),
                    (C_EVEN, v),
                    (X_SPEED, v),
                    (X_FORMANT, v),
                    (X_BEND, v),
                    (X_BLUR, v),
                    (X_NOTE, v),
                    (LOOP, 0.5 + 0.5 * v),
                    (LOOP_START, 0.3),
                ];
                let mut s = made(&of, &[], &set);
                for key in [36, 60, 88] {
                    s.note_on(key, 1.0, 0.5);
                }
                let out = run(&mut s, 48_000);
                assert!(out.iter().all(|x| x.is_finite()));
                assert!(peak(&out) < 6.0, "{way} {kind} {v}: {}", peak(&out));
                s.all_notes_off();
                let rest = run(&mut s, 48_000);
                assert!(peak(&rest[40_000..]) < 1e-3, "{way} {kind} {v}");
            }
        }
    }
}

/// Two sounds side by side: each plays its own keys, both where they fade over, and by how hard a key is struck.
#[test]
fn zones_share_the_keys() {
    let (low, high) = (sine(200.0), sine(1_000.0));
    let own = Zone {
        keys: [0, 59],
        ..Default::default()
    };
    let more = Zone {
        keys: [60, 127],
        root: 72,
        ..Default::default()
    };
    let heard = |key: u8, own: Zone, more: Zone, hit: f32| {
        let mut s = Sampler::new(RATE, Some(&low), &[]).with_zones(own, &[(more, high.clone())]);
        s.set_parameter(ROOT, 48.0 / 127.0);
        s.note_on(key, hit, 0.5);
        run(&mut s, 24_000)[2_000..].to_vec()
    };
    assert!((hz(&heard(48, own, more, 1.0)) - 200.0).abs() < 1.0);
    assert!((hz(&heard(72, own, more, 1.0)) - 1_000.0).abs() < 2.0);
    assert!((hz(&heard(84, own, more, 1.0)) - 2_000.0).abs() < 4.0);
    // Struck softly the second one does not answer.
    let hard = Zone {
        hits: [100, 127],
        ..more
    };
    assert_eq!(peak(&heard(72, own, hard, 0.5)), 0.0);
    assert!(peak(&heard(72, own, hard, 1.0)) > 0.1);
    let fades = Zone { fade: 6, ..own };
    let alone = rms(&heard(62, own, more, 1.0));
    assert!(rms(&heard(62, fades, more, 1.0)) > 1.2 * alone);
}

#[test]
fn zones_take_turns() {
    let (a, b) = (sine(200.0), sine(1_000.0));
    let turn = |turn: u8| Zone {
        turn,
        ..Default::default()
    };
    let mut s = Sampler::new(RATE, Some(&a), &[]).with_zones(turn(1), &[(turn(2), b)]);
    let mut heard = || {
        s.note_on(60, 1.0, 0.5);
        let out = hz(&run(&mut s, 12_000)[2_000..]);
        s.note_off(60);
        run(&mut s, 48_000);
        out
    };
    let all = [heard(), heard(), heard()];
    assert!(
        all[0] < 300.0 && all[1] > 900.0 && all[2] < 300.0,
        "{all:?}"
    );
}

/// How much of the time each way to play takes with a full chord: `cargo test --release -- --ignored how_long`.
#[test]
#[ignore = "a measurement"]
fn how_long_each_way_takes() {
    let of = beats();
    {
        for (way, name) in MODES.iter().enumerate() {
            for kind in 0..3 {
                let set = [mode(way), (CHARACTER, place(kind, 3)), (LOOP, 0.5)];
                let mut s = made(&of, &[], &set);
                (0..8).for_each(|k| s.note_on(50 + 3 * k, 1.0, 0.5));
                let now = std::time::Instant::now();
                run(&mut s, 96_000);
                let share = now.elapsed().as_secs_f32() / 2.0;
                // And the longest time 4 ms take when all of them begin.
                let mut s = made(&of, &[], &set);
                (0..8).for_each(|k| s.note_on(50 + 3 * k, 1.0, 0.5));
                let mut most = 0.0_f32;
                for _ in 0..20 {
                    let now = std::time::Instant::now();
                    run(&mut s, 192);
                    most = most.max(now.elapsed().as_secs_f32() / 0.004);
                }
                println!(
                    "{} {kind}: {:.2} %, at most {:.1} %",
                    name,
                    100.0 * share,
                    100.0 * most
                );
            }
        }
    }
    for _ in 0..2 {
        let of = beats();
        let now = std::time::Instant::now();
        turns(&of, 2);
        println!("turns {:?}", now.elapsed());
    }
}

/// A sound with pitch, noise and hits: something of everything the pages FORM work on.
fn rich() -> Arc<SampleData> {
    let mut rng = 7_u32;
    let mut noise = move || 2.0 * voice::random(&mut rng) - 1.0;
    let own: Vec<f32> = (0..48_000).map(|_| 0.05 * noise()).collect();
    sound(48_000, move |t| {
        let into = (t * 4.0).fract() / 4.0;
        let saw = 2.0 * (t * 220.0).fract() - 1.0;
        0.35 * saw * (-into * 6.0).exp() + own[(t * RATE) as usize % 48_000]
    })
}

/// Every knob of every page FORM is heard at its half already and more at its end, and none gets loud or breaks.
#[test]
fn every_knob_of_the_form_pages_is_heard_and_none_breaks() {
    let of = rich();
    let pages: [(usize, &[usize]); 4] = [
        (
            REPITCH,
            &[R_FOLD, R_CRUSH, R_RING, R_GATE, R_SMEAR, R_PUNCH],
        ),
        (CYCLES, &[C_WARP2, C_FM, C_FOLD, C_UNISON]),
        (
            SPECTRAL,
            &[
                X_SHIFT, X_GATE, X_SCATTER, X_ROBOT, X_STRETCH, X_MIRROR, X_KEEP,
            ],
        ),
        (
            GRAINS,
            &[
                G_SIZE_RND, G_REVERSE, G_BURST, G_ECHO, G_STEREO, G_POSITION, G_SPEED, G_EDGE,
                G_TIMING, G_COLOR, G_SPREAD, G_PITCH, G_SIZE,
            ],
        ),
    ];
    let heard = |mode: usize, set: &[(usize, f32)]| {
        let mut all = vec![(MODE, place(mode, 5)), (LOOP, 0.5), (G_NOTES, 0.2)];
        all.extend([(G_SCAN, 0.75), (C_SCAN, 0.625), (X_SCAN, 0.75)]);
        all.extend(set);
        let mut s = made(&of, &[], &all);
        s.note_on(57, 1.0, 0.5);
        run(&mut s, 48_000)
    };
    let mut wrong = Vec::new();
    for (mode, knobs) in pages {
        let plain = heard(mode, &[]);
        for &knob in knobs {
            let mut most = 0.0_f32;
            for v in [0.75, 1.0] {
                let out = heard(mode, &[(knob, v)]);
                let (loud, own) = (rms(&out), rms(&plain));
                let off: Vec<f32> = out.iter().zip(&plain).map(|(a, b)| a - b).collect();
                let off = rms(&off) / own;
                most = most.max(off);
                let whole = out.iter().all(|x| x.is_finite()) && peak(&out) < 2.5;
                if !whole || !(0.08..3.0).contains(&(loud / own)) || off < 0.12 {
                    let at = (peak(&out), loud / own, off);
                    wrong.push(format!("{knob} at {v}: {at:?}"));
                }
            }
            if most < 0.2 {
                wrong.push(format!("{knob} is hardly heard: {most}"));
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// With SCAN at rest the grains stand where POSITION is, and follow it through the sound.
#[test]
fn position_scrubs_through_the_sound_in_grains() {
    // A tone that rises over the sound.
    let of = sound(96_000, |t| {
        0.5 * (std::f32::consts::TAU * (300.0 * t + 150.0 * t * t)).sin()
    });
    let set = [
        (MODE, place(GRAINS, 5)),
        (G_SPREAD, 0.0),
        (G_SIZE, 0.6),
        (DENSITY, 0.7),
    ];
    let mut s = made(&of, &[], &set);
    s.note_on(60, 1.0, 0.5);
    let grains = |s: &Sampler| Playing::read(s.analysis(), 0).grains;
    run(&mut s, 24_000);
    assert!(grains(&s).iter().all(|g| g[0] < 0.06), "{:?}", grains(&s));
    s.set_parameter(G_POSITION, 0.8);
    run(&mut s, 24_000);
    let now = grains(&s);
    assert!(!now.is_empty());
    assert!(now.iter().all(|g| (0.79..0.87).contains(&g[0])), "{now:?}");
}

/// The bars tell what SPECTRAL puts out: the tone's own band stands, and it moves with SHIFT.
#[test]
fn the_bars_show_what_comes_out() {
    let of = sine(1_000.0);
    let highest = |shift: f32| {
        let mut s = made(&of, &[], &[(MODE, place(SPECTRAL, 5)), (X_SHIFT, shift)]);
        s.note_on(60, 1.0, 0.5);
        run(&mut s, 24_000);
        let bars = Playing::read(s.analysis(), 0).bars;
        assert_eq!(bars.len(), LIVE_BARS);
        let k = (0..bars.len()).max_by(|&a, &b| bars[a].total_cmp(&bars[b]));
        let k = k.unwrap() as f32 + 0.5;
        assert!(
            (0.2..1.2).contains(&bars[k as usize]),
            "{}",
            bars[k as usize]
        );
        BARS_HZ[0] * (BARS_HZ[1] / BARS_HZ[0]).powf(k / LIVE_BARS as f32)
    };
    let own = highest(0.5);
    assert!((own / 1_000.0).log2().abs() < 0.1, "{own}");
    let moved = highest(1.0);
    assert!((moved / 4_000.0).log2().abs() < 0.1, "{moved}");
}

/// ROBOT sings the note that is played, whatever the sound is made of.
#[test]
fn robot_sings_the_note() {
    let of = sound(96_000, |t| {
        let own = (t * 91_733.3).sin() * 43_758.547;
        0.4 * (2.0 * (own - own.floor()) - 1.0)
    });
    let mut s = made(
        &of,
        &[],
        &[(MODE, place(SPECTRAL, 5)), (X_ROBOT, 1.0), (LOOP, 0.5)],
    );
    s.note_on(60, 1.0, 0.5);
    let out = &run(&mut s, 48_000)[16_000..];
    // The root is a middle C, so the sound's own pitch counts as 261.6 Hz: it comes again after that long.
    let after = (RATE / 261.63).round() as usize;
    let alike = |by: usize| -> f32 {
        out.iter().zip(&out[by..]).map(|(a, b)| a * b).sum::<f32>()
            / out.iter().map(|a| a * a).sum::<f32>()
    };
    assert!(alike(after) > 0.6, "{}", alike(after));
    assert!(alike(after / 2) < 0.4, "{}", alike(after / 2));
}

/// ROBOT comes first: under it every other knob of SPECTRAL's page FORM still changes the sound a lot.
#[test]
fn robot_leaves_the_others_their_say() {
    let of = rich();
    let heard = |set: &[(usize, f32)]| {
        let mut all = vec![
            (MODE, place(SPECTRAL, 5)),
            (LOOP, 0.5),
            (X_ROBOT, 1.0),
            (X_SCAN, 0.75),
        ];
        all.extend(set);
        let mut s = made(&of, &[], &all);
        s.note_on(57, 1.0, 0.5);
        run(&mut s, 48_000)
    };
    let plain = heard(&[]);
    for (name, knob, v) in [
        ("thin", X_GATE, 0.6),
        ("scramble", X_SCATTER, 0.6),
        ("flip", X_MIRROR, 0.6),
        ("shift", X_SHIFT, 0.7),
    ] {
        let out = heard(&[(knob, v)]);
        let off: Vec<f32> = out.iter().zip(&plain).map(|(a, b)| a - b).collect();
        let off = rms(&off) / rms(&plain);
        assert!(off > 0.4, "{name}: {off}");
        assert!(peak(&out) < 2.5, "{name}: {}", peak(&out));
    }
}

/// How much of `x` lies in the top of the band, where a step or a corner puts what a soft sound has not: its third
/// difference, the loudest one of each millisecond.
fn sharp(x: &[f32]) -> Vec<f32> {
    let d: Vec<f32> = x
        .windows(4)
        .map(|w| (w[3] - 3.0 * w[2] + 3.0 * w[1] - w[0]).abs())
        .collect();
    d.chunks(48).map(peak).collect()
}

/// Every knob of each way to play is turned to and fro under a held chord of a soft sound, and nothing clicks.
#[test]
fn a_knob_turned_under_a_held_chord_does_not_click() {
    // Soft: whatever is sharp in what comes out was made by the turning. A sound of its own pitch, which it changes.
    let of = sound(96_000, |t| {
        let a = std::f32::consts::TAU * 110.0 * t;
        0.4 * (a.sin() + 0.4 * (1.0 - t / 2.0) * (2.0 * a).sin())
    });
    let of = &of;
    let cases: [(&str, usize, &[usize]); 3] = [
        (
            "cycles",
            CYCLES,
            &[
                C_POSITION, C_SCAN, C_WIDTH, C_WARP, C_EVEN, C_WARP2, C_FM, C_FOLD, C_UNISON,
                C_DETUNE, C_STEREO,
            ],
        ),
        (
            "grains",
            GRAINS,
            &[
                G_POSITION, G_SCAN, G_SIZE, DENSITY, G_SPREAD, G_PITCH, G_TIMING, G_COLOR,
                G_REVERSE, G_BURST, G_STEREO,
            ],
        ),
        (
            "spectral",
            SPECTRAL,
            &[
                X_POSITION, X_SCAN, X_FORMANT, X_BEND, X_BLUR, X_NOTE, X_SHIFT, X_GATE, X_SCATTER,
                X_ROBOT, X_STRETCH, X_MIRROR,
            ],
        ),
    ];
    let mut wrong = Vec::new();
    for (name, way, knobs) in cases {
        for &knob in knobs {
            // Held at each of its places, and turned between them.
            let play = |turns: bool, v: f32| {
                let set = [mode(way), (LOOP, 0.5), (G_SIZE, 0.7), (DENSITY, 0.6)];
                let mut s = made(of, &[], &set);
                s.set_parameter(X_SCAN, 0.75);
                // In the middle: a step where the loop closes is the sound's own.
                s.set_parameter(X_POSITION, 0.5);
                s.set_parameter(knob, v);
                [48, 55, 60]
                    .iter()
                    .for_each(|&key| s.note_on(key, 0.8, 0.5));
                run(&mut s, 9_600);
                let mut out = Vec::new();
                for k in 0..40 {
                    if turns {
                        s.set_parameter(knob, [0.0, 0.35, 1.0, 0.6][k % 4]);
                    }
                    out.extend(run(&mut s, 480));
                }
                out
            };
            let still = [0.0, 0.35, 0.6, 1.0]
                .map(|v| sharp(&play(false, v)).into_iter().fold(0.0, f32::max));
            let still = still.into_iter().fold(0.004, f32::max);
            let moved = play(true, 0.5);
            let most = sharp(&moved).into_iter().fold(0.0, f32::max);
            if most > 2.0 * still || peak(&moved) > 2.5 {
                wrong.push(format!(
                    "{name} {knob}: {most:.3}, still {still:.3}, {}",
                    peak(&moved)
                ));
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// A grain never reads beyond the sound: a chord over a loud end stays as soft as the sound is.
#[test]
fn grains_end_before_the_sound_does() {
    // As loud at its end as anywhere.
    let of = sound(20_000, |t| 0.5 * (std::f32::consts::TAU * 200.0 * t).sin());
    for position in [0.0, 0.5, 1.0] {
        let set = [
            mode(GRAINS),
            (LOOP, 0.5),
            (G_SPREAD, 1.0),
            (G_SIZE, 0.8),
            (G_POSITION, position),
        ];
        let mut s = made(&of, &[], &set);
        [60, 64, 67, 72]
            .iter()
            .for_each(|&key| s.note_on(key, 1.0, 0.5));
        let out = run(&mut s, 48_000);
        let most = sharp(&out).into_iter().fold(0.0, f32::max);
        assert!(rms(&out) > 0.05 && most < 0.01, "{position}: {most}");
    }
}

/// However large and dense they are, soft grains are about as loud as each other, of a tone and of noise.
#[test]
fn grains_keep_their_level() {
    let mut rng = 7_u32;
    let own: Vec<f32> = (0..96_000)
        .map(|_| 0.5 * (2.0 * voice::random(&mut rng) - 1.0))
        .collect();
    let noise = sound(96_000, move |t| own[((t * RATE) as usize).min(95_999)]);
    for (name, of) in [("tone", sine(220.0)), ("noise", noise)] {
        let plain = rms(&of.left);
        let mut all = Vec::new();
        for size in [0.3, 0.6, 0.9] {
            for density in [0.4, 0.7, 1.0] {
                let set = [
                    mode(GRAINS),
                    (LOOP, 0.5),
                    (G_SIZE, size),
                    (DENSITY, density),
                ];
                let mut s = made(&of, &[], &set);
                s.note_on(60, 1.0, 0.5);
                let out = run(&mut s, 60_000);
                all.push((size, density, rms(&out[12_000..]) / plain));
            }
        }
        println!("> {name} {all:.2?}");
        // The shortest, one behind the other with holes between, may be quieter.
        assert!(
            all.iter().all(|a| (0.35..1.8).contains(&a.2)),
            "{name} {all:.2?}"
        );
    }
}

/// SCAN goes forwards, stands and goes back, in GRAINS and in CYCLES, from where POSITION is.
#[test]
fn scan_goes_both_ways_from_position() {
    let of = sine(220.0);
    for (way, scan, position) in [
        (GRAINS, G_SCAN, G_POSITION),
        (CYCLES, C_SCAN, C_POSITION),
        (SPECTRAL, X_SCAN, X_POSITION),
    ] {
        let head = |v: f32, frames: usize| {
            let mut s = made(&of, &[], &[mode(way), (scan, v), (position, 0.5)]);
            s.note_on(60, 1.0, 0.5);
            run(&mut s, frames);
            Playing::read(s.analysis(), 0).heads[0].0
        };
        assert!(
            (head(0.5, 24_000) - 0.5).abs() < 0.01,
            "{way}: {}",
            head(0.5, 24_000)
        );
        assert!(
            (head(0.75, 24_000) - 0.75).abs() < 0.01,
            "{way}: {}",
            head(0.75, 24_000)
        );
        assert!(
            (head(0.25, 24_000) - 0.25).abs() < 0.01,
            "{way}: {}",
            head(0.25, 24_000)
        );
    }
    // From the very beginning backwards is from the end.
    let mut s = made(&of, &[], &[mode(GRAINS), (G_SCAN, 0.25)]);
    s.note_on(60, 1.0, 0.5);
    run(&mut s, 24_000);
    let at = Playing::read(s.analysis(), 0).heads[0].0;
    assert!((at - 0.75).abs() < 0.01, "{at}");
}

/// What is set for a slice is heard under the key that holds it, at once and without a click.
#[test]
fn a_slice_is_set_under_its_key() {
    let of = sine(220.0);
    let mut s = made(&of, &[0, 48_000], &[(SLICE, 1.0)]);
    s.note_on(60, 1.0, 0.5);
    let before = run(&mut s, 4_800);
    s.set_setting(LIVE_SLICE, 0.25);
    let after = run(&mut s, 4_800);
    let share = rms(&after[2_400..]) / rms(&before[2_400..]);
    assert!((0.2..0.3).contains(&share), "{share}");
    let most = sharp(&after).into_iter().fold(0.0, f32::max);
    assert!(most < 0.005, "{most} {}", peak(&sharp(&before)));
    // An octave up, and backwards.
    s.set_setting(LIVE_SLICE + 8, 12.0);
    let up = run(&mut s, 9_600);
    assert!(
        (hz(&up[2_400..]) - 440.0).abs() < 4.0,
        "{}",
        hz(&up[2_400..])
    );
    s.set_setting(LIVE_SLICE + 6, 1.0);
    let was = Playing::read(s.analysis(), 0).heads[0].0;
    run(&mut s, 4_800);
    assert!(Playing::read(s.analysis(), 0).heads[0].0 < was);
    // Muted it is still.
    s.set_setting(LIVE_SLICE + 12, 0.0);
    let gone = run(&mut s, 9_600);
    assert!(peak(&gone[4_800..]) < 1e-3);
}

/// PUNCH makes what is struck stand out of what rings on.
#[test]
fn punch_brings_the_hits_out() {
    let of = beats();
    let share = |v: f32| {
        let mut s = made(&of, &[], &[(R_PUNCH, v)]);
        s.note_on(60, 1.0, 0.5);
        let out = run(&mut s, 48_000);
        assert!(peak(&out) < 1.5);
        peak(&out[12_000..13_000]) / rms(&out[14_400..18_000])
    };
    let [none, half, all] = [0.0, 0.5, 1.0].map(share);
    assert!(half > 1.7 * none && all > 3.0 * none, "{none} {half} {all}");
}

/// REPEAT shares the slice's time evenly, however high the slice is played and with the head standing too.
#[test]
fn repeats_keep_the_time_of_their_slice() {
    // A click, and later a softer one.
    let of = sound(96_000, |t| match t {
        t if t < 0.01 => 0.8 * (t * 5_000.0).sin(),
        t if (0.4..0.41).contains(&t) => 0.3 * (t * 5_000.0).sin(),
        _ => 0.0,
    });
    let heard = |semitones: f32, set: &[(usize, f32)]| {
        let mut all = vec![(SLICE, 1.0)];
        all.extend_from_slice(set);
        let slice = SliceSettings {
            pitch: semitones,
            ..SliceSettings::default()
        };
        let twice = SliceFx {
            roll: 2,
            ..SliceFx::default()
        };
        let mut s = made(&of, &[0, 48_000], &all).with_slices(&[slice], &[twice]);
        s.note_on(60, 1.0, 0.5);
        run(&mut s, 60_000)
    };
    for semitones in [0.0, 12.0, -12.0] {
        let out = heard(semitones, &[]);
        for at in [0, 24_000] {
            assert!(peak(&out[at..at + 900]) > 0.5, "{semitones} at {at}");
        }
        assert!(peak(&out[2_500..9_000]) < 0.01, "{semitones}");
        assert!(peak(&out[48_100..]) < 1e-6, "{semitones}");
    }
    // An octave up the second click has room in both.
    let up = heard(12.0, &[]);
    assert!(peak(&up[9_400..10_400]) > 0.15 && peak(&up[33_400..34_400]) > 0.15);
    // Where the head stands, the slice still ends in time.
    for way in [CYCLES, SPECTRAL, GRAINS] {
        let out = heard(0.0, &[mode(way)]);
        assert!(
            peak(&out[56_000..]) < 1e-3,
            "{way}: {}",
            peak(&out[56_000..])
        );
    }
}

/// As many repeats as are set, also of a short tap, in every way to play and however slow its head creeps on.
#[test]
fn a_tap_plays_every_repeat() {
    let beats = |roll: u8, set: &[(usize, f32)]| {
        let mut all = vec![(SLICE, 1.0)];
        all.extend_from_slice(set);
        let fx = SliceFx {
            roll,
            ..SliceFx::default()
        };
        let mut s =
            made(&sine(440.0), &[0, 48_000], &all).with_slices(&[SliceSettings::default()], &[fx]);
        s.note_on(60, 1.0, 0.5);
        let mut out = run(&mut s, 4_800);
        s.note_off(60);
        out.extend(run(&mut s, 60_000));
        // How often it comes up from nothing.
        let loud: Vec<bool> = out.chunks(8).map(|c| peak(c) > 0.02).collect();
        let starts = loud.windows(2).filter(|w| !w[0] && w[1]).count() + usize::from(loud[0]);
        assert!(peak(&out[50_000..]) < 1e-3, "{roll} {set:?} ends in time");
        starts
    };
    for roll in [2, 3, 4, 8] {
        assert_eq!(beats(roll, &[]), usize::from(roll), "x{roll}");
        for scan in [0.5, 0.52, 0.7] {
            let set = [mode(SPECTRAL), (X_SCAN, scan)];
            assert_eq!(beats(roll, &set), usize::from(roll), "x{roll} at {scan}");
        }
    }
}

/// Standing where it begins, SPECTRAL holds the tone that is there, in tune.
#[test]
fn a_standing_spectral_is_in_tune() {
    for (key, want) in [(60, 440.0), (72, 880.0), (53, 293.66)] {
        for kind in 0..3 {
            for position in [0.0, 0.5, 1.0] {
                let mut s = made(
                    &sine(440.0),
                    &[],
                    &[
                        mode(SPECTRAL),
                        (CHARACTER, place(kind, 3)),
                        (X_POSITION, position),
                    ],
                );
                s.note_on(key, 1.0, 0.5);
                let out = run(&mut s, 80_000);
                let got = hz(&out[8_000..76_000]);
                assert!(
                    (got - want).abs() < 0.01 * want,
                    "{key} {kind} {position}: {got}"
                );
                assert!(rms(&out[60_000..]) > 0.1, "{key} {kind} {position}");
            }
        }
    }
}

/// A module saved before a SCAN was there goes on as it did.
#[test]
fn an_old_module_keeps_its_speed() {
    let mut p = DEFAULTS;
    assert_eq!(
        [cycles_speed(&p), grains_speed(&p), spectral_speed(&p)],
        [0.0; 3]
    );
    upgrade(&mut p, G_SCAN + 1);
    assert_eq!(
        [cycles_speed(&p), grains_speed(&p), spectral_speed(&p)],
        [0.0, 0.0, 1.0]
    );
    upgrade(&mut p, C_SCAN);
    assert_eq!(
        [cycles_speed(&p), grains_speed(&p), spectral_speed(&p)],
        [0.5, 1.0, 1.0]
    );
}

/// Both sides of what `s` plays.
fn both(s: &mut Sampler, frames: usize) -> [Vec<f32>; 2] {
    let context = ProcessContext {
        sample_rate: RATE,
        tempo_bpm: 120.0,
        start_beat: 0.0,
        playing: true,
    };
    let mut out = [vec![0.0; frames], vec![0.0; frames]];
    let [l, r] = &mut out;
    for (l, r) in l.chunks_mut(480).zip(r.chunks_mut(480)) {
        s.process(l, r, context);
    }
    out
}

/// How much `x` is as it was `lag` frames before.
fn again(x: &[f32], lag: usize) -> f32 {
    let (a, b) = (&x[lag..], &x[..x.len() - lag]);
    let both: f32 = a.iter().zip(b).map(|(a, b)| a * b).sum();
    let own = |x: &[f32]| x.iter().map(|v| v * v).sum::<f32>().sqrt();
    both / (own(a) * own(b)).max(1e-9)
}

/// Noise that never says the same twice, with a slow swell.
fn texture() -> Arc<SampleData> {
    let mut rng = 0x7654_3211_u32;
    let mut low = [0.0_f32; 2];
    let mut side = |k: usize| {
        (0..144_000)
            .map(|n| {
                let x = 2.0 * voice::random(&mut rng) - 1.0;
                low[k] += (x - low[k]) * 0.2;
                let slow = 1.0 + 0.8 * (n as f32 * 9.0 / RATE + k as f32).sin();
                0.5 * low[k] * slow
            })
            .collect()
    };
    Arc::new(SampleData {
        sample_rate: 48_000,
        left: side(0),
        right: Some(side(1)),
        ..Default::default()
    })
}

const CLOUDY: (usize, f32) = (MODE, 1.0);

/// KEY: the grains themselves are the tone, whatever they are made of, and FORMANT moves its colour and not its pitch.
#[test]
fn grains_by_the_key_are_its_tone() {
    for formant in [0.2, 0.5, 0.8] {
        for key in [36_u8, 48, 60, 69, 84] {
            let set = [
                CLOUDY,
                (G_PACK, place(BY_KEY, 3)),
                (G_SIZE, 0.2),
                (G_SPREAD, 0.0),
                (G_POSITION, 0.3),
                (G_FORMANT, formant),
                (G_STEREO, 0.0),
            ];
            let mut s = made(&texture(), &[], &set);
            s.note_on(key, 1.0, 0.5);
            let out = run(&mut s, 24_000);
            let lag = RATE / (440.0 * ((f32::from(key) - 69.0) / 12.0).exp2());
            // Four turns on, to a whole frame.
            let sure = again(&out[8_000..], (4.0 * lag).round() as usize);
            assert!(sure > 0.85, "{key} {formant}: {sure}");
        }
    }
}

/// NO GAPS: whatever SIZE says there is no hole, and it is about as loud as the sound.
#[test]
fn grains_leave_no_gaps() {
    for of in [sine(220.0), texture()] {
        for size in [0.0, 0.3, 0.6, 1.0] {
            let set = [
                CLOUDY,
                (G_SIZE, size),
                (G_SPREAD, 0.0),
                (G_POSITION, 0.2),
                (G_SCAN, 0.6),
            ];
            let mut s = made(&of, &[], &set);
            s.note_on(60, 1.0, 0.5);
            let out = run(&mut s, 60_000);
            let loud = rms(&out[24_000..]);
            let least = out[24_000..].chunks(960).map(rms).fold(f32::MAX, f32::min);
            assert!(least > 0.2 * loud, "{size}: {least} {loud}");
            let beside = loud / rms(&of.left);
            assert!((0.5..1.6).contains(&beside), "{size}: {beside}");
        }
    }
}

/// FORMANT of grains that are read at the key's pitch keeps the tone.
#[test]
fn a_formant_leaves_the_tone() {
    let rich = rich();
    for formant in [0.25, 0.75] {
        let set = [
            CLOUDY,
            (G_SPREAD, 0.0),
            (G_POSITION, 0.2),
            (G_SCAN, 0.6),
            (G_STEREO, 0.0),
            (G_FORMANT, formant),
        ];
        let heard = |set: &[(usize, f32)]| {
            let mut s = made(&rich, &[], set);
            s.note_on(60, 1.0, 0.5);
            run(&mut s, 30_000).split_off(10_000)
        };
        let (own, moved) = (heard(&set[..5]), heard(&set));
        let lag = (100..900)
            .max_by(|&a, &b| again(&own, a).total_cmp(&again(&own, b)))
            .unwrap();
        assert!(
            again(&moved, lag) > 0.6,
            "{formant}: {}",
            again(&moved, lag)
        );
        let loud = rms(&moved) / rms(&own);
        assert!((0.4..2.0).contains(&loud), "{formant}: {loud}");
    }
}

/// SONG: the grains jump to notes of the song's scale and to no other.
#[test]
fn grains_keep_to_the_scale() {
    // C major, and the sound played on E.
    let major = [0, 2, 4, 5, 7, 9, 11];
    let mut s = made(
        &sine(261.63),
        &[],
        &[CLOUDY, (G_PITCH, 1.0), (G_NOTES, 1.0), (G_PACK, 0.0)],
    );
    let mask: u16 = major.iter().map(|k| 1 << k).sum();
    s.set_setting(LIVE_SCALE, f32::from(mask));
    s.note_on(64, 1.0, 0.5);
    let mut heard = std::collections::BTreeSet::new();
    for _ in 0..200 {
        run(&mut s, 480);
        for g in Playing::read(s.analysis(), 0).grains {
            heard.insert(g[2].round() as i32);
        }
    }
    assert!(heard.len() > 10, "{heard:?}");
    let own = |off: &i32| major.contains(&(64 + off).rem_euclid(12));
    assert!(heard.iter().all(own), "{heard:?}");
}

/// HITS: each grain begins where the sound is struck.
#[test]
fn grains_begin_at_the_hits() {
    let of = beats();
    let set = [
        CLOUDY,
        (G_HITS, 1.0),
        (G_SPREAD, 1.0),
        (G_PACK, 0.0),
        (G_SIZE, 0.4),
    ];
    let mut s = made(&of, &[], &set);
    let hits = s.source.as_ref().unwrap().hits.clone();
    s.note_on(60, 1.0, 0.5);
    let mut many = 0;
    for _ in 0..200 {
        run(&mut s, 32);
        for v in &s.voices {
            v.each_grain_from(|from| {
                let near = hits.iter().map(|&h| (h as f64 - from).abs());
                let near = near.fold(f64::MAX, f64::min);
                assert!(near < 3.0, "{from}");
                many += 1;
            });
        }
    }
    assert!(many > 20);
}

/// All of the new knobs at once and at their ends: nothing runs away, nothing is silent.
#[test]
fn the_clouds_stay_in_bounds() {
    for (k, of) in [texture(), beats(), sine(300.0)].iter().enumerate() {
        for by in 0..24_u32 {
            let bit = |n: u32| f32::from(u8::from(by >> n & 1 == 1));
            let set = [
                CLOUDY,
                (G_PACK, place(by as usize % 3, 3)),
                (G_GLIDE, bit(0)),
                (G_EVEN, bit(1)),
                (G_SWARM, bit(2)),
                (G_FEEDBACK, bit(3)),
                (G_COLOR, bit(4)),
                (G_FORMANT, bit(1)),
                (G_REVERSE, 0.5 * bit(2)),
                (G_SIZE, 0.2 + 0.5 * bit(3)),
                (G_SCAN, 0.7),
            ];
            let mut s = made(of, &[], &set);
            for key in [48, 60, 67] {
                s.note_on(key, 1.0, 0.5);
            }
            let out = run(&mut s, 24_000);
            assert!(out.iter().all(|v| v.is_finite()));
            assert!(peak(&out) < 6.0, "{k} {by}: {}", peak(&out));
            assert!(rms(&out) > 0.003, "{k} {by}: {}", rms(&out));
            s.all_notes_off();
            let late = run(&mut s, 960_000);
            assert!(rms(&late[900_000..]) < 1e-3, "{k} {by}");
        }
    }
}

/// SPECTRAL standing: with LIFE it is as loud as the sound is around there, and moves in itself.
#[test]
fn a_standing_spectral_lives() {
    let of = texture();
    let heard = |life: f32| {
        let set = [
            (MODE, place(SPECTRAL, 5)),
            (X_POSITION, 0.45),
            (X_LIFE, life),
        ];
        let mut s = made(&of, &[], &set);
        s.note_on(60, 1.0, 0.5);
        run(&mut s, 192_000).split_off(48_000)
    };
    let lives = heard(1.0);
    let own = rms(&of.left);
    assert!(
        (0.6..1.5).contains(&(rms(&lives) / own)),
        "{}",
        rms(&lives) / own
    );
    // How far its loudness goes up and down.
    let moves = |x: &[f32]| {
        let all: Vec<f32> = x.chunks(4_800).map(rms).collect();
        let mean = all.iter().sum::<f32>() / all.len() as f32;
        (all.iter().map(|v| (v - mean).powi(2)).sum::<f32>() / all.len() as f32).sqrt() / mean
    };
    assert!(moves(&lives) > 1.3 * moves(&heard(0.0)));
}

/// SPACE: what sounded rings on once the note is over, comes back, and in the end is gone.
#[test]
fn space_rings_and_comes_back() {
    let of = texture();
    let heard = |set: &[(usize, f32)]| {
        let mode = [(MODE, place(SPECTRAL, 5)), (X_SCAN, 0.75), (RELEASE, 0.0)];
        let mut s = made(&of, &[], &[&mode[..], set].concat());
        s.note_on(60, 1.0, 0.5);
        run(&mut s, 24_000);
        s.note_off(60);
        run(&mut s, 960_000)
    };
    let own = rms(&of.left);
    assert!(peak(&heard(&[])[4_000..]) < 1e-4);
    let long = heard(&[(X_RELEASE, 0.7)]);
    assert!(rms(&long[12_000..24_000]) > 0.05 * own);
    assert!(rms(&long[900_000..]) < 1e-3 * own);
    let late = heard(&[(X_DELAY, 1.0)]);
    assert!(rms(&late[4_000..16_000]) > 0.05 * own);
    let back = heard(&[(X_DELAY, 1.0), (X_FEEDBACK, 1.0), (X_RELEASE, 1.0)]);
    assert!(peak(&back) < 3.0 && rms(&back[900_000..]) < 0.02 * own);
    // For the low ones alone the highs are gone at once.
    let low = heard(&[(X_RELEASE, 0.7), (X_TILT, 0.0)]);
    let sharp = |x: &[f32]| rms(&sharp(x)) / rms(x);
    assert!(sharp(&low[24_000..36_000]) < 0.7 * sharp(&long[24_000..36_000]));
}

/// CYCLES of a sound in stereo is in stereo, and in tune on both sides; of one that is not, both sides are the same.
#[test]
fn turns_have_two_sides() {
    let set = [(MODE, place(CYCLES, 5)), (C_POSITION, 0.4), (C_WIDTH, 0.0)];
    let mut wide = made(&texture(), &[], &set);
    wide.note_on(57, 1.0, 0.5);
    let [l, r] = both(&mut wide, 24_000);
    let lag = (4.0 * RATE / 220.0).round() as usize;
    for x in [&l, &r] {
        assert!(again(&x[4_000..], lag) > 0.95);
    }
    let alike: f32 =
        l.iter().zip(&r).map(|(a, b)| a * b).sum::<f32>() / (rms(&l) * rms(&r) * l.len() as f32);
    assert!(alike < 0.95, "{alike}");
    let mut same = made(&sine(220.0), &[], &set);
    same.note_on(57, 1.0, 0.5);
    let [l, r] = both(&mut same, 24_000);
    assert!(l.iter().zip(&r).all(|(a, b)| (a - b).abs() < 1e-6));
}

/// The stages bend, and with their bends in the middle they are as they always were.
#[test]
fn the_envelope_bends() {
    let of = sound(192_000, |_| 0.5);
    let level = |set: &[(usize, f32)], at: usize| {
        let mode = [(ATTACK, 0.6), (DECAY, 0.6), (SUSTAIN, 0.0)];
        let mut s = made(&of, &[], &[&mode[..], set].concat());
        s.note_on(60, 1.0, 0.5);
        2.0 * run(&mut s, at + 480)[at]
    };
    let attack = (envelope_seconds(0.6) * RATE) as usize;
    assert!((level(&[], attack / 2) - 0.5).abs() < 0.01);
    assert!(level(&[(BENDS[0], 0.9)], attack / 2) < 0.3);
    assert!(level(&[(BENDS[0], 0.1)], attack / 2) > 0.7);
    let down = attack + attack / 5;
    assert!((level(&[], down) - (-0.92_f32).exp()).abs() < 0.02);
    assert!(level(&[(BENDS[1], 0.1)], down) < 0.3);
    assert!(level(&[(BENDS[1], 0.9)], down) > 0.6);
}

/// What an old song had it still has: its notes are the same ones, its grains as many, its SPECTRAL stands still.
#[test]
fn an_old_module_keeps_its_grains() {
    for (k, word) in GRAIN_NOTES[..6].iter().enumerate() {
        let mut p = DEFAULTS;
        p[G_NOTES] = place(k, 6);
        upgrade(&mut p, 109);
        assert_eq!(GRAIN_NOTES[item(p[G_NOTES], 7)], *word);
        assert_eq!((item(p[G_PACK], 3), p[X_LIFE]), (FREE, 0.0));
    }
    let mut new = DEFAULTS;
    upgrade(&mut new, PARAMS);
    assert_eq!(new, DEFAULTS);
}

/// Writes how the new ways sound: `SAMPLER_OUT=<folder> SAMPLER_IN=<f32 stereo at 48 kHz> cargo test … -- --ignored`.
#[test]
#[ignore = "for the ear and for measuring"]
fn write_the_new_ways() {
    let var = |name: &str| std::env::var(name).unwrap();
    let raw = std::fs::read(var("SAMPLER_IN")).unwrap();
    let all: Vec<f32> = (raw.chunks_exact(4))
        .map(|b| f32::from_le_bytes(b.try_into().unwrap()))
        .collect();
    let side = |c: usize| all.chunks_exact(2).map(|v| v[c]).collect();
    let of = Arc::new(SampleData {
        sample_rate: 48_000,
        left: side(0),
        right: Some(side(1)),
        ..Default::default()
    });
    let g = |set: &[(usize, f32)]| [&[CLOUDY, (G_POSITION, 0.3)], set].concat();
    let x = |set: &[(usize, f32)]| [&[(MODE, place(SPECTRAL, 5)), (X_POSITION, 0.3)], set].concat();
    let ways: Vec<(&str, Vec<(usize, f32)>)> = vec![
        ("repitch", vec![]),
        ("g_free", g(&[(G_PACK, 0.0)])),
        ("g_nogaps", g(&[])),
        ("g_nogaps_scan", g(&[(G_SCAN, 0.6), (G_SPREAD, 0.0)])),
        ("g_key", g(&[(G_PACK, 1.0), (G_SIZE, 0.2), (G_SPREAD, 0.0)])),
        ("g_formant", g(&[(G_FORMANT, 0.75)])),
        ("g_filter", g(&[(G_COLOR, 0.8), (G_SCAN, 0.6)])),
        ("g_even", g(&[(G_EVEN, 1.0), (G_SCAN, 0.75)])),
        ("g_swarm", g(&[(G_SWARM, 1.0)])),
        ("g_feedback", g(&[(G_FEEDBACK, 1.0), (G_SIZE, 0.4)])),
        ("g_glide", g(&[(G_GLIDE, 0.9), (G_SPREAD, 0.3)])),
        ("c_stand", vec![(MODE, 0.25), (C_POSITION, 0.3)]),
        ("x_old", x(&[(X_LIFE, 0.0)])),
        ("x_new", x(&[])),
        ("x_life", x(&[(X_LIFE, 1.0)])),
        (
            "x_space",
            x(&[
                (X_SCAN, 0.75),
                (X_RELEASE, 0.6),
                (X_DELAY, 0.5),
                (X_FEEDBACK, 0.5),
            ]),
        ),
    ];
    for (name, set) in ways {
        let mut s = made(&of, &[], &set);
        s.note_on(60, 1.0, 0.5);
        let begin = std::time::Instant::now();
        let mut out = both(&mut s, 192_000);
        let took = begin.elapsed().as_secs_f64() / 4.0;
        s.note_off(60);
        let tail = both(&mut s, 96_000);
        out[0].extend(&tail[0]);
        out[1].extend(&tail[1]);
        let [l, r] = &out;
        let bytes: Vec<u8> = (l.iter().zip(r))
            .flat_map(|(l, r)| [l.to_le_bytes(), r.to_le_bytes()].concat())
            .collect();
        std::fs::write(format!("{}/{name}.st", var("SAMPLER_OUT")), bytes).unwrap();
        println!("{name}: {:.2} % of the time", 100.0 * took);
    }
}
