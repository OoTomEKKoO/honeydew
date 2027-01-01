//! Renders listening examples with Distortion One itself: copy it to `crates/audio/examples/`, then
//! `cargo run -p honeydew-audio --example verzerrer -- <folder with .st> <jobs.txt> <out> <frames per step>`. A job is a
//! line `out src notes param=value …`; `a~b` sweeps, `-` plays no notes.
use honeydew_audio::*;
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let (dir, list, out) = (&a[1], &a[2], &a[3]);
    for job in std::fs::read_to_string(list).unwrap().lines() {
        let w: Vec<&str> = job.split_whitespace().collect();
        let raw = std::fs::read(format!("{dir}/{}.st", w[1])).unwrap();
        let x: Vec<f32> = raw.chunks_exact(4).map(|b| f32::from_le_bytes(b.try_into().unwrap())).collect();
        let mut fx = AudioEffect::new(1020, 48_000.0).unwrap();
        let mut sweep = None;
        for s in &w[3..] {
            let (i, v) = s.split_once('=').unwrap();
            match v.split_once('~') {
                Some((a, b)) => sweep = Some((i.parse::<usize>().unwrap(), a.parse::<f32>().unwrap(), b.parse::<f32>().unwrap())),
                None => { let _ = fx.set_parameter(i.parse().unwrap(), v.parse().unwrap()); }
            }
        }
        let notes: Vec<u32> = w[2].split(',').filter_map(|n| n.parse().ok()).collect();
        let step: usize = a[4].parse().unwrap();
        let ctx = ProcessContext { sample_rate: 48_000.0, tempo_bpm: 120.0, start_beat: 0.0, playing: true };
        let mut made: Vec<u8> = Vec::new();
        for (k, block) in x.chunks(2 * step).enumerate() {
            if !notes.is_empty() {
                fx.filter_notes(0, 0);
                fx.filter_notes(1u128 << notes[k % notes.len()], k as u32 + 1);
            }
            let mut l: Vec<f32> = block.iter().step_by(2).copied().collect();
            let mut r: Vec<f32> = block.iter().skip(1).step_by(2).copied().collect();
            for (j, (l, r)) in l.chunks_mut(64).zip(r.chunks_mut(64)).enumerate() {
                if let Some((i, a, b)) = sweep {
                    let at = (k as f32 + j as f32 * 64.0 / step as f32) / 16.0;
                    let _ = fx.set_parameter(i, a + (b - a) * (0.5 - 0.5 * (std::f32::consts::TAU * at).cos()));
                }
                fx.process(l, r, ctx).unwrap();
            }
            for (l, r) in l.iter().zip(&r) { made.extend(l.to_le_bytes()); made.extend(r.to_le_bytes()); }
        }
        std::fs::write(format!("{out}/{}.st", w[0]), made).unwrap();
    }
}
