//! The draft of the new limiter against today's, each driven until both are as loud, for the listening page:
//! `maximizer <in.st> <out.st> <style|heute> <LUFS> <body> <low> <release>`, stereo f32 at 48 kHz. Two passes, so that a
//! loop goes round. Prints the drive it took, the true peak, the crest and what it held.
mod core;
use core::{Maximizer, Sound, Style};
use honeydew_audio::{AudioEffect, ProcessContext};

const FS: f32 = 48_000.0;

/// Loudness after BS.1770, without its gates: the sounds here have no long silence.
fn lufs(x: &[[f32; 2]]) -> f32 {
    let f = [
        [
            1.535_124_9,
            -2.691_696_2,
            1.198_392_9,
            -1.690_659_3,
            0.732_480_8,
        ],
        [1.0, -2.0, 1.0, -1.990_047_5, 0.990_072_25f64],
    ];
    let mut z = [[[0.0f64; 2]; 2]; 2];
    let mut sum = 0.0;
    for frame in x {
        for c in 0..2 {
            let mut v = f64::from(frame[c]);
            for (b, z) in f.iter().zip(&mut z[c]) {
                let y = b[0] * v + z[0];
                *z = [b[1] * v - b[3] * y + z[1], b[2] * v - b[4] * y];
                v = y;
            }
            sum += v * v;
        }
    }
    (-0.691 + 10.0 * (sum / x.len() as f64).log10()) as f32
}

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let num = |k: usize| a[k].parse::<f32>().expect("a number");
    let bytes = std::fs::read(&a[0]).expect("the sound");
    let dry: Vec<[f32; 2]> = (bytes.chunks_exact(8))
        .map(|b| [0, 4].map(|k| f32::from_le_bytes(b[k..k + 4].try_into().unwrap())))
        .collect();
    let (target, body, low, release) = (num(3), num(4), num(5), num(6));
    let n = dry.len();
    let run = |drive: f32| -> (Vec<[f32; 2]>, [f32; 2]) {
        let twice = dry.iter().chain(&dry).copied();
        if a[2] == "heute" {
            let mut fx = AudioEffect::new(28, FS).expect("the limiter");
            for (k, v) in [
                (1, drive / 48.0 + 0.5),
                (2, 0.5),
                (3, release),
                (4, 1.0 - 0.3 / 24.0),
            ] {
                fx.set_parameter(k, v).expect("a param");
            }
            let (mut l, mut r): (Vec<f32>, Vec<f32>) = twice.map(|[l, r]| (l, r)).unzip();
            let context = ProcessContext {
                sample_rate: FS,
                tempo_bpm: 120.0,
                start_beat: 0.0,
                playing: true,
            };
            fx.process(&mut l, &mut r, context).expect("a block");
            let out = l.into_iter().zip(r).skip(n).map(|(l, r)| [l, r]).collect();
            return (out, [0.0; 2]);
        }
        let style = match a[2].as_str() {
            "clean" => Style::Clean,
            "punch" => Style::Punch,
            "warm" => Style::Warm,
            _ => Style::Hard,
        };
        let sound = Sound {
            loud: drive,
            body,
            low,
            release,
            ceiling: -0.3,
            style,
        };
        let mut fx = Maximizer::new(FS, sound);
        let mut most = [0.0f32; 2];
        let out: Vec<[f32; 2]> = twice
            .map(|[l, r]| {
                let (l, r) = fx.frame(l, r);
                most = [most[0].max(fx.work.held), most[1].max(fx.work.clipped)];
                [l, r]
            })
            .collect();
        (out[n..].to_vec(), most)
    };
    let (mut lo, mut hi) = (-12.0, 24.0);
    // 100 and more: that much drive, whatever it gives.
    if target >= 100.0 {
        (lo, hi) = (target - 100.0, target - 100.0);
    }
    for _ in 0..if lo < hi { 12 } else { 0 } {
        let mid = 0.5 * (lo + hi);
        if lufs(&run(mid).0) < target {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    let began = std::time::Instant::now();
    let (out, most) = run(hi);
    let cost = began.elapsed().as_secs_f32() / (2.0 * n as f32 / FS) * 100.0;
    let peak = out.iter().flatten().fold(0.0f32, |m, v| m.max(v.abs()));
    println!(
        "{:22} {:6} in {:6.1} out {:5.1} LUFS  drive {hi:5.1} peak {:5.2} dB  held {:4.1} clipped {:4.1}  cpu {cost:.2}%",
        a[0].rsplit('/').next().unwrap(),
        a[2],
        lufs(&dry),
        lufs(&out),
        20.0 * peak.log10(),
        most[0],
        most[1],
    );
    let bytes: Vec<u8> = out.iter().flatten().flat_map(|v| v.to_le_bytes()).collect();
    std::fs::write(&a[1], bytes).expect("written");
}
