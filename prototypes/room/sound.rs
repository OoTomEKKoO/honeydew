// Sound sketches of Room One beside the old Trance Delay: `rustc -O sound.rs -o sound && ./sound out/`. No app code: the
// old one is its arithmetic copied from `TranceDelayState`, the new one a first core to listen to.
use std::f32::consts::{PI, TAU};
const SR: f32 = 44_100.0;
const BPM: f32 = 120.0;
type St = Vec<[f32; 2]>;
fn beats(b: f32) -> usize { (b * 60.0 / BPM * SR).round() as usize }
fn hz(note: f32) -> f32 { 440.0 * 2f32.powf((note - 69.0) / 12.0) }
struct Rng(u32);
impl Rng { fn next(&mut self) -> f32 { self.0 ^= self.0 << 13; self.0 ^= self.0 >> 17; self.0 ^= self.0 << 5; self.0 as f32 / u32::MAX as f32 } }

/// One pole.
#[derive(Clone, Copy, Default)] struct Pole(f32);
impl Pole {
    fn low(&mut self, x: f32, f: f32) -> f32 { let a = 1.0 - (-TAU * f / SR).exp(); self.0 += a * (x - self.0); self.0 }
    fn high(&mut self, x: f32, f: f32) -> f32 { x - self.low(x, f) }
}
/// State variable low pass.
#[derive(Clone, Copy, Default)] struct Svf(f32, f32);
impl Svf { fn low(&mut self, x: f32, f: f32, q: f32) -> f32 {
    let g = (PI * (f / SR).min(0.45)).tan(); let k = 1.0 / q; let a = 1.0 / (1.0 + g * (g + k));
    let v3 = x - self.1; let v1 = a * self.0 + g * a * v3; let v2 = self.1 + g * v1;
    self.0 = 2.0 * v1 - self.0; self.1 = 2.0 * v2 - self.1; v2 } }

// ---- what is played ----
fn pluck(out: &mut St, at: f32, note: f32, len: f32, vol: f32, pan: f32) {
    let n0 = beats(at); let mut f = Svf::default(); let mut ph = [0.1f32, 0.43, 0.77];
    for i in 0..(1.6 * SR) as usize {
        if n0 + i >= out.len() { break }
        let t = i as f32 / SR; let mut x = 0.0;
        for (k, p) in ph.iter_mut().enumerate() {
            let d = hz(note) * (1.0 + 0.0035 * (k as f32 - 1.0)) / SR; *p = (*p + d) % 1.0;
            let blep = |p: f32| if p < d { let q = p / d; q + q - q * q - 1.0 } else if p > 1.0 - d { let q = (p - 1.0) / d; q * q + q + q + 1.0 } else { 0.0 };
            x += 2.0 * *p - 1.0 - blep(*p);
        }
        let hold = len * 60.0 / BPM;
        let env = (t / 0.002).min(1.0) * (-t * 5.0).exp() * if t > hold { (-(t - hold) * 30.0).exp() } else { 1.0 };
        let y = f.low(x * 0.25, 500.0 + 5200.0 * (-t * 11.0).exp(), 1.1) * env * vol * 2.2;
        out[n0 + i][0] += y * (1.0 - pan).min(1.0); out[n0 + i][1] += y * (1.0 + pan).min(1.0);
    }
}
fn drum(out: &mut St, at: f32, kind: u8, vol: f32) {
    let n0 = beats(at); let mut r = Rng(77 + (at * 100.0) as u32); let (mut p, mut a, mut b) = (0.0f32, Pole::default(), Pole::default());
    for i in 0..(0.5 * SR) as usize {
        if n0 + i >= out.len() { break }
        let t = i as f32 / SR; let n = 2.0 * r.next() - 1.0;
        let y = match kind {
            0 => { p += (48.0 + 150.0 * (-t * 38.0).exp()) / SR; (TAU * p).sin() * (-t * 9.0).exp() * 0.9 }
            1 => { p += 190.0 / SR; let n = b.high(n, 1400.0); 0.45 * (TAU * p).sin() * (-t * 26.0).exp() + 0.4 * n * (-t * 19.0).exp() }
            _ => { let n = b.high(n, 7000.0); 0.4 * a.low(n, 13_000.0) * (-t * 55.0).exp() }
        } * vol;
        out[n0 + i][0] += y; out[n0 + i][1] += y;
    }
}
fn silence(b: f32) -> St { vec![[0.0; 2]; beats(b)] }
/// A bar of a motif, then a bar to hear what it leaves.
fn motif(len: f32) -> St { let mut o = silence(len); for bar in [0.0, 8.0] { if bar + 4.0 > len { break }
    for (at, n) in [(0.0, 64.0), (0.5, 67.0), (1.5, 71.0), (2.5, 69.0)] { pluck(&mut o, bar + at, n, 0.35, 0.55, 0.0) } } o }
fn chord(len: f32) -> St { let mut o = silence(len); for (at, ns) in [(0.0, [52.0, 59.0, 64.0, 67.0]), (8.0, [48.0, 55.0, 64.0, 71.0])] { for (k, n) in ns.iter().enumerate() { pluck(&mut o, at + 0.01 * k as f32, *n, 1.0, 0.32, 0.3 * (k as f32 - 1.5)) } } o }
/// A line that hardly stops: what ducking is for.
fn busy(len: f32) -> St { let mut o = silence(len); let ns = [64.0, 64.0, 67.0, 64.0, 71.0, 69.0, 67.0, 64.0];
    for bar in 0..2 { for k in 0..12 { pluck(&mut o, 8.0 * bar as f32 + 0.5 * k as f32, ns[(k + 3 * bar) % 8], 0.3, 0.55, 0.0) } } o }
fn beat(len: f32) -> St { let mut o = silence(len); for bar in 0..(len / 4.0) as usize - 1 { let b = 4.0 * bar as f32;
    for (at, k, v) in [(0.0, 0, 0.7), (1.0, 1, 0.75), (1.75, 0, 0.5), (2.5, 0, 0.65), (3.0, 1, 0.75)] { drum(&mut o, b + at, k, v) }
    for h in 0..8 { drum(&mut o, b + 0.5 * h as f32, 2, if h % 2 == 0 { 0.35 } else { 0.55 }) } } o }

// ---- the old one, as in crates/audio/src/lib.rs ----
fn old(dry: &St, time: f32, fdbk: f32, drive: f32, duck: f32, pong: bool) -> St {
    let n = beats(time); let (mut l, mut r) = (vec![0.0f32; n], vec![0.0f32; n]); let (mut i, mut env, fb) = (0, 0.0f32, fdbk * 0.99);
    let sat = |x: f32| if drive <= 0.0 { x } else { let p = 1.0 + 7.0 * drive; (x * p).tanh() / p.tanh().max(0.5) };
    dry.iter().map(|&[a, b]| {
        let lev = (a.abs() + b.abs()).min(2.0); env += (lev - env) * if lev > env { 0.01 } else { 0.0003 };
        let (dl, dr) = (l[i], r[i]);
        if pong { l[i] = (b + sat(dr)) * fb; r[i] = (a + sat(dl)) * fb } else { l[i] = (a + sat(dl)) * fb; r[i] = (b + sat(dr)) * fb }
        i = (i + 1) % n;
        let e = if duck > 0.0 { 1.0 - duck * (env * 3.0).min(1.0) } else { 1.0 };
        [a + e * dl, b + e * dr]
    }).collect()
}

// ---- the new one ----
struct Line { b: Vec<f32>, w: usize }
impl Line {
    fn new(n: usize) -> Self { Self { b: vec![0.0; n.next_power_of_two()], w: 0 } }
    fn push(&mut self, x: f32) { let m = self.b.len() - 1; self.b[self.w & m] = x; self.w += 1 }
    /// What was pushed `age` samples ago (1: the last one).
    fn at(&self, age: f32) -> f32 { let m = self.b.len() - 1; let a = age.max(1.0); let (k, t) = (a.floor() as usize, a.fract());
        let g = |j: usize| self.b[self.w.wrapping_sub(j) & m]; let (p, q, r, s) = (g(k.max(2) - 1), g(k), g(k + 1), g(k + 2));
        let (c1, c2, c3) = (0.5 * (r - p), p - 2.5 * q + 2.0 * r - 0.5 * s, 0.5 * (s - p) + 1.5 * (q - r)); ((c3 * t + c2) * t + c1) * t + q }
}
/// A shift by reading in two overlapping windows.
struct Shift { line: Line, p: f32 }
impl Shift { fn new() -> Self { Self { line: Line::new(16_384), p: 0.0 } }
    fn go(&mut self, x: f32, st: f32) -> f32 { self.line.push(x); let long = 0.085 * SR; let rate = 2f32.powf(st / 12.0);
        self.p = (self.p + (1.0 - rate) / long).rem_euclid(1.0);
        [0.0, 0.5].iter().map(|o| { let q = (self.p + o) % 1.0; self.line.at(2.0 + q * long) * (PI * q).sin().powi(2) }).sum() } }

/// Sixteen lines that feed each other, after four diffusers a side; slowly moving, with their highs falling faster.
struct Room { pre: [Line; 2], ap: Vec<Line>, lines: Vec<Line>, len: Vec<f32>, damp: [Pole; 16], cut: [Pole; 16], ph: f32, lo: [Pole; 2] }
struct Hall { secs: f32, size: f32, bright: f32, motion: f32, pre: f32 }
impl Room {
    fn new(size: f32) -> Self {
        let base = [1009.0, 1153.0, 1327.0, 1483.0, 1657.0, 1831.0, 2011.0, 2203.0, 2399.0, 2617.0, 2843.0, 3067.0, 3301.0, 3547.0, 3821.0, 4099.0];
        Self { pre: [Line::new(16_384), Line::new(16_384)], ap: (0..8).map(|_| Line::new(4096)).collect(), lines: (0..16).map(|_| Line::new(16_384)).collect(),
            len: base.iter().map(|b| b * size).collect(), damp: Default::default(), cut: Default::default(), ph: 0.0, lo: Default::default() }
    }
    fn go(&mut self, x: [f32; 2], h: &Hall, freeze: bool) -> [f32; 2] {
        let ap = [[142.0, 379.0, 107.0, 277.0], [151.0, 397.0, 113.0, 293.0]]; let mut inp = [0.0; 2];
        for s in 0..2 {
            self.pre[s].push(x[s]); let mut v = self.pre[s].at(1.0 + h.pre * SR); v = self.lo[s].high(v, 160.0);
            for k in 0..4 { let line = &mut self.ap[4 * s + k]; let d = line.at(ap[s][k] * (0.7 + 0.5 * h.size)); let y = v - 0.65 * d; line.push(y); v = d + 0.65 * y }
            inp[s] = v;
        }
        self.ph = (self.ph + 1.0 / SR) % 1000.0; let mut o = [0.0f32; 16];
        for k in 0..16 {
            let wob = 1.0 + 9.0 * h.motion * (1.0 + (TAU * self.ph * (0.31 + 0.057 * k as f32) + k as f32 * 1.9).sin());
            let v = self.lines[k].at(self.len[k] + wob);
            o[k] = if freeze { v } else { let g = 10f32.powf(-3.0 * self.len[k] / SR / h.secs); let v = self.cut[k].high(self.damp[k].low(v, 1800.0 + 11_000.0 * h.bright), 70.0); v * g };
        }
        let mut m = o; let mut step = 1; while step < 16 { for a in 0..16 { if a & step == 0 { let (p, q) = (m[a], m[a | step]); m[a] = p + q; m[a | step] = p - q } } step *= 2 }
        for k in 0..16 { let feed = if freeze { 0.0 } else { inp[k % 2] * if k % 4 < 2 { 1.0 } else { -1.0 } }; self.lines[k].push(0.25 * m[k] + feed) }
        let mut y = [0.0; 2]; for k in 0..16 { y[k % 2] += o[k] * if (k / 2) % 2 == 0 { 1.0 } else { -1.0 } }
        // As loud whatever its length.
        let even = 0.30 / h.secs.max(0.3).sqrt(); [y[0] * even, y[1] * even]
    }
}
#[derive(Clone, Copy, PartialEq)] enum Fx { None, Tube(f32), Pitch(f32), Reverse, Glitch }
struct Set { time: f32, back: f32, echo: f32, pong: bool, fx: Fx, low: f32, high: f32, room: f32, hall: Hall, duck: f32, wobble: f32, freeze: Option<f32> }
fn set() -> Set { Set { time: 0.75, back: 0.6, echo: 0.75, pong: false, fx: Fx::None, low: 170.0, high: 7500.0, room: 0.0, hall: Hall { secs: 1.6, size: 1.0, bright: 0.45, motion: 0.4, pre: 0.02 }, duck: 0.0, wobble: 0.0, freeze: None } }
fn new(dry: &St, s: &Set) -> St {
    let t = beats(s.time); let mut line = [Line::new(4 * t + 64), Line::new(4 * t + 64)];
    let mut shift = [Shift::new(), Shift::new()]; let mut room = Room::new(s.hall.size); let mut dice = Rng(0x5eed_1234);
    let (mut hp, mut lp, mut dc) = ([Pole::default(); 2], [Svf::default(); 2], [Pole::default(); 2]); let (mut pre, mut post) = ([1e-4f32; 2], [1e-4f32; 2]);
    let (mut env, mut peak, mut gain) = (0.0f32, 1e-3f32, 1.0f32); let mut roll = (0u32, 1.0f32); let mut held = [0.0f32; 2]; let mut ph = 0.0f32;
    dry.iter().enumerate().map(|(n, &x)| {
        let p = n % t; let part = p as f32 / t as f32; ph += 1.0 / SR;
        // A new echo: DICE throws whether, and what, it gets.
        if p == 0 && s.fx == Fx::Glitch { let v = dice.next(); roll = ((v * 5.0) as u32, dice.next()) }
        let wob = if s.wobble > 0.0 { s.wobble * SR * (0.0016 * (TAU * 0.55 * ph).sin() + 0.00025 * (TAU * 6.3 * ph).sin()) } else { 0.0 };
        let mut clean = [0.0; 2]; let mut out = [0.0; 2];
        for c in 0..2 {
            let y = line[c].at(t as f32 + wob); clean[c] = y;
            out[c] = match s.fx {
                Fx::Reverse => { let q = 1 + 2 * p; let fade = (part * 20.0).min(1.0) * ((1.0 - part) * 60.0).min(1.0); line[c].at(q as f32) * fade }
                Fx::Glitch => match roll.0 {
                    // Over and over, each time shorter.
                    0 | 1 => { let edges = if roll.1 < 0.5 { [0.0, 0.25, 0.5, 0.75, 1.0, 9.0] } else { [0.0, 0.375, 0.625, 0.8125, 0.90625, 1.0] };
                        let k = edges.iter().rposition(|e| part >= *e).unwrap().min(4); let (a, b) = (edges[k], edges[k + 1].min(1.0)); let q = (part - a) / (b - a).max(1e-3);
                        let ms = (part - a) * t as f32; line[c].at(t as f32 + a * t as f32) * (ms / 60.0).min(1.0) * ((0.8 - q) * 30.0).clamp(0.0, 1.0) }
                    2 => { if n % 9 == 0 { let l = 3.0 * pre[c].sqrt() + 1e-4; held[c] = (y / l * 6.0).round() / 6.0 * l } held[c] }
                    3 => { let q = 1 + 2 * p; line[c].at(q as f32) * (part * 20.0).min(1.0) * ((1.0 - part) * 60.0).min(1.0) }
                    _ => y },
                _ => y,
            };
        }
        if s.fx == Fx::Glitch { let q = (p as f32 / 25.0).min((t - p) as f32 / 90.0).min(1.0); out[0] *= q; out[1] *= q }
        // Round again: filtered, through the effect, and never louder than it came.
        let mut round = [0.0; 2];
        for c in 0..2 {
            let was = clean[c]; let mut v = hp[c].high(was, s.low); v = lp[c].low(v, s.high, 0.6);
            v = match s.fx { Fx::Tube(d) => { let k = 1.0 + 9.0 * d; let y = (k * v + 0.25 * d).tanh(); dc[c].high(y, 12.0) } Fx::Pitch(st) => shift[c].go(v, st), _ => v };
            pre[c] += 0.0012 * (was * was - pre[c]); post[c] += 0.0012 * (v * v - post[c]);
            if matches!(s.fx, Fx::Tube(_)) { v *= (pre[c] / post[c].max(1e-9)).sqrt().min(1.0) }
            if let Fx::Tube(_) = s.fx { out[c] = v.max(-1.2).min(1.2) }
            round[c] = v * s.back;
        }
        let into = if s.freeze.is_some_and(|b| n > beats(b)) { [0.0; 2] } else { x };
        if s.pong { let mono = 0.5 * (into[0] + into[1]) * 1.2; line[0].push(mono + round[1]); line[1].push(round[0]) } else { line[0].push(into[0] + round[0]); line[1].push(into[1] + round[1]) }
        // DUCK: by how far the sound stands out of its own loudness, not by its level.
        let lev = 0.5 * (x[0] * x[0] + x[1] * x[1]); env += (lev - env) * if lev > env { 0.02 } else { 0.0006 };
        peak = (peak * (1.0 - 0.3 / SR)).max(env); let over = ((10.0 * (env / peak).max(1e-6).log10() + 22.0) / 14.0).clamp(0.0, 1.0);
        let want = 10f32.powf(-s.duck * over / 20.0); gain += (want - gain) * if want < gain { 0.004 } else { 0.00025 };
        let e = [out[0] * s.echo, out[1] * s.echo];
        let w = if s.room > 0.0 { room.go([into[0] * 0.8 + 0.7 * e[0], into[1] * 0.8 + 0.7 * e[1]], &s.hall, s.freeze.is_some_and(|b| n > beats(b))) } else { [0.0; 2] };
        [x[0] + gain * (e[0] + s.room * w[0]), x[1] + gain * (e[1] + s.room * w[1])]
    }).collect()
}

fn save(dir: &str, name: &str, x: &St) {
    let peak = x.iter().flatten().fold(0.0f32, |a, v| a.max(v.abs())); let g = 0.89 / peak.max(0.89); let end = x.len();
    let mut b = Vec::new(); let size = (end * 4) as u32;
    b.extend(b"RIFF"); b.extend((36 + size).to_le_bytes()); b.extend(b"WAVEfmt "); b.extend(16u32.to_le_bytes()); b.extend([1, 0, 2, 0]); b.extend(44_100u32.to_le_bytes()); b.extend(176_400u32.to_le_bytes()); b.extend([4, 0, 16, 0]); b.extend(b"data"); b.extend(size.to_le_bytes());
    for (i, f) in x.iter().enumerate() { let fade = ((end - i) as f32 / 8000.0).min(1.0); for v in f { b.extend((((v * g * fade).clamp(-1.0, 1.0) * 32_000.0) as i16).to_le_bytes()) } }
    std::fs::write(format!("{dir}/{name}.wav"), b).unwrap();
    let rms = |a: f32, z: f32| { let r = &x[beats(a).min(end)..beats(z).min(end)]; 10.0 * (r.iter().flatten().map(|v| v * v).sum::<f32>() / (2 * r.len()).max(1) as f32).max(1e-12).log10() };
    println!("{name:<16} peak {peak:.2}  4-6 {:.1}  6-8 {:.1}  14-16 {:.1} dB", rms(4.0, 6.0), rms(6.0, 8.0), rms(14.0, 16.0));
}
fn main() {
    let dir = std::env::args().nth(1).unwrap(); let d = dir.as_str(); let (m, c, b, r) = (motif(18.0), chord(18.0), busy(18.0), beat(18.0));
    save(d, "1_klar_alt", &old(&m, 0.75, 0.6, 0.0, 0.0, false)); save(d, "1_klar_neu", &new(&m, &Set { room: 0.0, ..set() }));
    save(d, "2_pong_alt", &old(&m, 0.75, 0.6, 0.0, 0.0, true)); save(d, "2_pong_neu", &new(&m, &Set { pong: true, back: 0.72, ..set() }));
    save(d, "3_drive_alt", &old(&m, 0.75, 0.6, 0.3, 0.0, false)); save(d, "3_drive_neu", &new(&m, &Set { fx: Fx::Tube(0.6), back: 0.7, wobble: 0.6, ..set() }));
    save(d, "4_duck_alt", &old(&b, 0.75, 0.6, 0.0, 0.9, false)); save(d, "4_duck_neu", &new(&b, &Set { duck: 9.0, room: 0.5, ..set() }));
    save(d, "5_plate_ohne", &m); save(d, "5_plate_neu", &new(&m, &Set { echo: 0.0, back: 0.0, room: 0.9, hall: Hall { secs: 1.7, size: 0.75, bright: 0.75, motion: 0.4, pre: 0.012 }, ..set() }));
    save(d, "6_hall_ohne", &c); save(d, "6_hall_neu", &new(&c, &Set { time: 1.0, back: 0.35, echo: 0.3, pong: true, room: 1.1, hall: Hall { secs: 4.2, size: 1.45, bright: 0.4, motion: 0.6, pre: 0.045 }, ..set() }));
    save(d, "7_leiter_neu", &new(&m, &Set { fx: Fx::Pitch(12.0), back: 0.7, pong: true, room: 0.6, high: 9000.0, hall: Hall { secs: 3.0, size: 1.2, bright: 0.55, motion: 0.5, pre: 0.03 }, ..set() }));
    save(d, "8_bloom_neu", &new(&m, &Set { time: 1.0, fx: Fx::Reverse, back: 0.6, echo: 0.9, room: 0.6, hall: Hall { secs: 2.6, size: 1.2, bright: 0.45, motion: 0.5, pre: 0.0 }, ..set() }));
    save(d, "9_glitch_ohne", &r); save(d, "9_glitch_neu", &new(&r, &Set { time: 0.5, fx: Fx::Glitch, back: 0.45, echo: 0.8, low: 260.0, high: 9000.0, duck: 5.0, ..set() }));
    save(d, "10_wolke_neu", &new(&c, &Set { time: 1.0, back: 0.5, echo: 0.4, pong: true, room: 1.2, freeze: Some(3.0), hall: Hall { secs: 6.0, size: 1.6, bright: 0.45, motion: 0.8, pre: 0.02 }, ..set() }));
}
