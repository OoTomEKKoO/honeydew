//! What the new modules and the old effects cost: copy to crates/audio/examples/ and run
//! `cargo run --release -p honeydew-audio --example cost`; share of one core, best of three.
use honeydew_audio::*;
use instrument::Instrument;
fn ctx(beat: f64) -> ProcessContext {
    ProcessContext {
        sample_rate: 48000.0,
        tempo_bpm: 144.0,
        start_beat: beat,
        playing: true,
    }
}
const B: usize = 96;
const N: usize = 8 * 48000 / B;
fn input() -> Vec<[f32; 2]> {
    let mut s = sting::Sting::new(48000.0);
    s.note_on(48, 1.0, 0.0);
    let mut o = vec![];
    for k in 0..N {
        let (mut l, mut r) = ([0.0; B], [0.0; B]);
        s.process(
            &mut l,
            &mut r,
            ctx(k as f64 * B as f64 * 144.0 / 60.0 / 48000.0),
        );
        o.extend((0..B).map(|i| [l[i], r[i]]));
    }
    o
}
fn time(mut f: impl FnMut() -> f32) -> f32 {
    let mut best = 9.0f32;
    for _ in 0..3 {
        let t = std::time::Instant::now();
        let s = f();
        let e = t.elapsed().as_secs_f32();
        if s.is_nan() {
            println!("nan")
        };
        best = best.min(e)
    }
    best * 100.0 / 8.0
}
fn fx(name: &str, id: u16, set: &[(usize, f32)], x: &[[f32; 2]], wide: bool) {
    let mut e = AudioEffect::new(id, 48000.0).unwrap();
    for &(i, v) in set {
        e.set_parameter(i, v).unwrap();
    }
    let t = time(|| {
        let mut sum = 0.0;
        for (k, c) in x.chunks(B).enumerate() {
            let mut l: Vec<f32> = c.iter().map(|v| v[0]).collect();
            let mut r: Vec<f32> = c.iter().map(|v| v[1]).collect();
            if wide {
                for i in 0..B {
                    r[i] *= 0.9 + 1e-3 * (i as f32);
                }
            } else {
                r.copy_from_slice(&l)
            }
            e.process(
                &mut l,
                &mut r,
                ctx(k as f64 * B as f64 * 144.0 / 60.0 / 48000.0),
            )
            .unwrap();
            sum += l[3] + r[5];
        }
        sum
    });
    println!("{name:<34}{t:6.2} %");
}
fn main() {
    let x = input();
    let t = time(|| {
        let mut s = sting::Sting::new(48000.0);
        for p in std::env::args().skip(1) {
            let (a, b) = p.split_once('=').unwrap();
            s.set_parameter(a.parse().unwrap(), b.parse().unwrap());
        }
        s.note_on(48, 1.0, 0.0);
        let mut sum = 0.0;
        for k in 0..N {
            let (mut l, mut r) = ([0.0; B], [0.0; B]);
            s.process(
                &mut l,
                &mut r,
                ctx(k as f64 * B as f64 * 144.0 / 60.0 / 48000.0),
            );
            sum += l[7] + r[9];
        }
        sum
    });
    println!("{:<34}{t:6.2} %", "Sting");
    use distortion as d;
    for (k, n) in d::TYPES.iter().enumerate().take(12) {
        fx(
            &format!("Distortion One {n} mono"),
            d::DISTORTION,
            &[
                (d::TYPE_A, (k as f32 + 0.5) / d::TYPES.len() as f32),
                (d::BLEND, 0.0),
                (d::DRIVE, 0.4),
            ],
            &x,
            false,
        );
    }
    fx("Distortion One Werk mono", d::DISTORTION, &[], &x, false);
    fx("Distortion One Werk stereo", d::DISTORTION, &[], &x, true);
    fx(
        "Distortion One A+B stereo",
        d::DISTORTION,
        &[(d::BLEND, 0.5), (d::ON_B, 1.0)],
        &x,
        true,
    );
    fx(
        "  dazu FEEDBACK",
        d::DISTORTION,
        &[(d::BLEND, 0.5), (d::ON_B, 1.0), (d::FEEDBACK, 0.5)],
        &x,
        true,
    );
    fx("EQ One Werk", eq_one::EQ_ONE, &[], &x, true);
    fx("Filter One Werk mono", filter::FILTER, &[], &x, false);
    fx("Filter One Werk stereo", filter::FILTER, &[], &x, true);
    for id in 1..60u16 {
        if let Ok(i) = std::panic::catch_unwind(|| AudioEffect::new(id, 48000.0).is_ok()) {
            if i {
                fx(&format!("alt {id}"), id, &[], &x, true);
            }
        }
    }
    fx("OTT", ott::OTT, &[], &x, true);
    fx("Room One", room_one::ROOM_ONE, &[], &x, true);
}
