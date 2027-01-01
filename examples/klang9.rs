//! The listening page for Sting: today's engine against a draft of a new one, on the same patterns.
//! `cargo run --profile test --example klang9 -- <folder>`; the folder gets stereo f32 at 48 kHz for `tools/fork/klang/seite.py`.
//! Nothing here is part of the app: the draft is what would be built if the owner likes it.
use honeydew_audio::distortion as d1;
use honeydew_audio::halfband::HalfBand;
use honeydew_audio::instrument::Instrument;
use honeydew_audio::sting::{self as s, Sting};
use honeydew_audio::sting_line as sl;
use honeydew_audio::wavetable::FrameTable;
use honeydew_audio::{ProcessContext, fm_tables};
use std::f32::consts::{PI, TAU};
use std::sync::{Arc, OnceLock};

const FS: f32 = 48_000.0;
/// The draft's voice runs at twice the rate, so that what its filter bends does not fold back.
const HI: f32 = 2.0 * FS;

/// One step of a line: semitones over D2 (`None` a rest), how strong its accent is, a slide into the next, a tie, and how
/// many hits.
#[derive(Clone, Copy)]
struct Step {
    note: Option<u8>,
    accent: f32,
    slide: bool,
    tie: bool,
    hits: u8,
}

/// A line in letters: a number is the note, `-` a rest, `!` an accent (`'` a light one), `~` a slide, `=` a tie, `xN` hits.
fn line(text: &str) -> Vec<Step> {
    text.split_whitespace()
        .map(|w| {
            let digits: String = w.chars().take_while(char::is_ascii_digit).collect();
            Step {
                note: digits.parse().ok(),
                accent: if w.contains('!') {
                    1.0
                } else if w.contains('\'') {
                    0.5
                } else {
                    0.0
                },
                slide: w.contains('~'),
                tie: w.contains('='),
                hits: w
                    .split_once('x')
                    .map_or(1, |(_, n)| n[..1].parse().unwrap()),
            }
        })
        .collect()
}

/// How a line is played: the tempo and how many times.
#[derive(Clone, Copy)]
struct Play {
    bpm: f32,
    times: usize,
    oct: i32,
    gate: f32,
}

impl Play {
    fn frames(&self, steps: usize) -> usize {
        (self.step() * (steps * self.times) as f64) as usize
    }
    /// A sixteenth, in frames.
    fn step(&self) -> f64 {
        f64::from(FS) * 15.0 / f64::from(self.bpm)
    }
}

/// Changes the draft's sound for the place in the piece.
type Turn<'a> = &'a dyn Fn(f32, &mut Sound);
type Move<'a> = Option<&'a dyn Fn(f32) -> Vec<(usize, f32)>>;

/// Today: the app's own Sting. `moves` sets params again every 256 frames for the place (0 … 1) in the piece.
fn today(steps: &[Step], play: Play, set: &[(usize, f32)], moves: Move) -> Vec<f32> {
    let mut sting = Sting::new(FS);
    let scale = (0..s::SCALES.len())
        .find(|&i| s::SCALES[i] == "Chromatic")
        .expect("a chromatic scale");
    let scale = scale as f32 / (s::SCALES.len() - 1) as f32;
    sting.set_parameter(s::SCALE, scale);
    sting.set_parameter(s::LENGTH, s::length_value(steps.len()));
    sting.set_parameter(s::GATE, play.gate);
    let mut ties = 0u16;
    for (i, x) in steps.iter().enumerate() {
        let step = match x.note {
            Some(degree) => s::Step {
                degree,
                accent: x.accent > 0.0,
                slide: x.slide,
                rest: false,
            },
            None => s::Step::REST,
        };
        ties |= u16::from(x.tie) << i;
        sting.set_parameter(s::PATTERN0 + i, s::encode(step));
    }
    sting.set_parameter(s::TIE0, s::tie_value(ties));
    for &(i, v) in set {
        sting.set_parameter(i, v);
    }
    let n = play.frames(steps.len());
    let (mut l, mut r) = (vec![0.0; n], vec![0.0; n]);
    sting.note_on((48 + 12 * play.oct) as u8, 1.0, 0.5);
    let mut at = 0;
    while at < n {
        let end = (at + 256).min(n);
        if let Some(f) = moves {
            for (i, v) in f(at as f32 / n as f32) {
                sting.set_parameter(i, v);
            }
        }
        let context = ProcessContext {
            sample_rate: FS,
            tempo_bpm: play.bpm,
            start_beat: at as f64 / play.step() / 4.0,
            playing: true,
        };
        sting.process(&mut l[at..end], &mut r[at..end], context);
        at = end;
    }
    l.iter().zip(&r).flat_map(|(a, b)| [*a, *b]).collect()
}

/// The draft's sound. RESO and DECAY follow today's laws, CUTOFF and ENV reach further.
#[derive(Clone)]
struct Sound {
    /// The table (`None`: the acid pulse and saw) and the place in it; `wave_env` is what the envelope adds.
    table: Option<usize>,
    wave: f32,
    wave_env: f32,
    pw: f32,
    cutoff: f32,
    reso: f32,
    env: f32,
    decay: f32,
    attack: f32,
    accent: f32,
    slide: f32,
    sub: f32,
    thick: f32,
    /// The low end left in (0 the 303's thin output).
    body: f32,
    /// How hard the filter itself is driven.
    warm: f32,
    /// 0 round, 1 snappy.
    bite: f32,
    drive: Option<(usize, f32, f32)>,
    drive_mix: f32,
    fx: Vec<Fx>,
    /// What the notes strike: its kind, how long it rings (s), how much of it.
    body_kind: Option<(Struck, f32, f32)>,
    /// How the hits of a roll follow each other.
    roll: Roll,
    /// One of today's own waves, made into a clean table (over `table`).
    old: Option<u8>,
    /// The way back from behind the loudness into the filter: semitones over the note, how much, how dark.
    ring: (f32, f32, f32),
    /// How late each step is (in steps) and how hard it is played.
    groove: [(f32, f32); 16],
    /// Filter One's filter in the ladder's place: its type, character, SHAPE and OPTION.
    filter: Option<(usize, usize, f32, f32)>,
    /// What the sound becomes on an accent; an accent of half strength is half way there.
    sting: Option<Box<Sound>>,
}

impl Sound {
    /// Towards `to` by `t`: every knob, not the lists.
    fn towards(&self, to: &Sound, t: f32) -> Sound {
        let m = |a: f32, b: f32| a + (b - a) * t;
        let mut s = self.clone();
        s.wave = m(self.wave, to.wave);
        s.wave_env = m(self.wave_env, to.wave_env);
        s.pw = m(self.pw, to.pw);
        s.cutoff = m(self.cutoff, to.cutoff);
        s.reso = m(self.reso, to.reso);
        s.env = m(self.env, to.env);
        s.decay = m(self.decay, to.decay);
        s.accent = m(self.accent, to.accent);
        s.sub = m(self.sub, to.sub);
        s.thick = m(self.thick, to.thick);
        s.warm = m(self.warm, to.warm);
        s.bite = m(self.bite, to.bite);
        s.ring = (
            m(self.ring.0, to.ring.0),
            m(self.ring.1, to.ring.1),
            m(self.ring.2, to.ring.2),
        );
        if let (Some(a), Some(b)) = (self.drive, to.drive) {
            s.drive = Some((a.0, m(a.1, b.1), m(a.2, b.2)));
        }
        s
    }
}

#[derive(Clone, Copy)]
enum Fx {
    /// A comb tuned to the note: how many semitones over it, feedback, mix.
    Tuned(f32, f32, f32),
    /// A phaser of so many stages: cycles a beat, feedback, mix.
    Phase(usize, f32, f32, f32),
    /// Two vowels the accent moves between, and the mix.
    Mouth(f32, f32, f32),
    /// The ring at a multiple of the note, mix.
    Ring(f32, f32),
    /// Every partial moved by so many Hz, apart left and right.
    Shift(f32, f32),
    /// The ensemble: depth, mix. The low end stays in the middle.
    Ensemble(f32, f32),
    /// The highs turned apart left and right; one ear alone keeps the sound.
    Wide(f32),
    /// An echo only accents are thrown into: steps, feedback, mix.
    Throw(f32, f32, f32),
}

impl Default for Sound {
    fn default() -> Self {
        Self {
            table: None,
            wave: 1.0,
            wave_env: 0.0,
            pw: 0.0,
            cutoff: 0.35,
            reso: 0.8,
            env: 0.5,
            decay: 0.45,
            attack: 0.0,
            accent: 0.7,
            slide: 0.5,
            sub: 0.0,
            thick: 0.0,
            body: 1.0,
            warm: 0.6,
            bite: 0.3,
            drive: None,
            drive_mix: 1.0,
            fx: vec![],
            body_kind: None,
            roll: Roll::First,
            old: None,
            ring: (0.0, 0.0, 0.0),
            groove: [(0.0, 1.0); 16],
            filter: None,
            sting: None,
        }
    }
}

/// How a roll goes: as in the first round, every hit struck anew, rising, falling.
#[derive(Clone, Copy, PartialEq)]
enum Roll {
    First,
    Even,
    Rising,
    Falling,
}

/// What stands behind the filter and is struck by every note.
#[derive(Clone, Copy, PartialEq)]
enum Struck {
    Steel,
    Nylon,
    Sitar,
    Plate,
    Bell,
    Wood,
}

/// One struck string or bar: two strings a hair apart, or eight partials.
struct Tone {
    lines: [Comb; 2],
    modes: [[f32; 2]; 8],
    hz: f32,
    /// The strike that is still going into it.
    burst: f32,
    hard: f32,
    soft: Pole,
    left: f32,
}

/// Four of them in turn, so that one note rings on into the next.
struct Body {
    tones: Vec<Tone>,
    now: usize,
    noise: u32,
}

impl Body {
    fn new() -> Self {
        let tone = |_| Tone {
            lines: [Comb::new(0.06), Comb::new(0.06)],
            modes: [[0.0; 2]; 8],
            hz: 0.0,
            burst: 0.0,
            hard: 0.0,
            soft: Pole::default(),
            left: 0.0,
        };
        Self {
            tones: (0..4).map(tone).collect(),
            now: 0,
            noise: 77,
        }
    }

    fn strike(&mut self, hz: f32, hard: f32) {
        self.now = (self.now + 1) % self.tones.len();
        let tone = &mut self.tones[self.now];
        (tone.hz, tone.burst, tone.hard, tone.left) = (hz, 1.0, hard, 1.0);
    }

    /// `hz` is where the line is now: the newest goes with its slides.
    fn run(&mut self, kind: Struck, ring: f32, x: f32, hz: f32) -> [f32; 2] {
        let mut out = [0.0; 2];
        let now = self.now;
        self.noise = self
            .noise
            .wrapping_mul(1_664_525)
            .wrapping_add(1_013_904_223);
        let white = (self.noise >> 8) as f32 / 8_388_608.0 - 1.0;
        for (k, tone) in self.tones.iter_mut().enumerate() {
            if tone.hz == 0.0 {
                continue;
            }
            if k == now {
                tone.hz = hz;
            }
            let hz = tone.hz;
            // A strike is about a cycle long: the line's own sound and a scratch, the harder the brighter.
            tone.burst *= (-hz.max(90.0) / FS * 1.6).exp();
            let edge = 1200.0 + 7000.0 * tone.hard * tone.hard;
            let hit = tone.burst * (0.35 + 0.65 * tone.hard);
            let into = tone.soft.low((2.2 * x + 0.35 * white) * hit, edge, FS);
            // And a little of the line all along, so that it goes on speaking.
            let into = into + if k == now { 0.012 * x } else { 0.0 };
            let modes: Option<&[(f32, f32, f32)]> = match kind {
                Struck::Plate => Some(&[
                    (1.0, 1.0, 1.0),
                    (1.58, 0.8, 0.9),
                    (2.24, 0.7, 0.8),
                    (2.92, 0.7, 0.7),
                    (4.16, 0.6, 0.5),
                    (5.43, 0.5, 0.4),
                    (6.79, 0.4, 0.3),
                    (8.21, 0.35, 0.25),
                ]),
                Struck::Bell => Some(&[
                    (0.5, 0.5, 1.6),
                    (1.0, 1.0, 1.0),
                    (1.19, 0.7, 0.9),
                    (1.5, 0.5, 0.7),
                    (2.0, 0.9, 0.6),
                    (2.74, 0.4, 0.45),
                    (4.07, 0.35, 0.3),
                    (5.4, 0.2, 0.2),
                ]),
                Struck::Wood => Some(&[(1.0, 1.0, 0.35), (3.93, 0.6, 0.14), (9.2, 0.4, 0.07)]),
                _ => None,
            };
            if let Some(modes) = modes {
                for (n, &(times, much, long)) in modes.iter().enumerate() {
                    let f = 2.0 * hz * times;
                    if f > 15_000.0 {
                        continue;
                    }
                    let keep = 0.001_f32.powf(1.0 / (ring * long * FS));
                    let (sin, cos) = (TAU * f / FS).sin_cos();
                    let [a, b] = tone.modes[n];
                    tone.modes[n] = [
                        flat(keep * (a * cos - b * sin) + into * much),
                        flat(keep * (a * sin + b * cos)),
                    ];
                    let side = if n % 2 == 0 { 0.25 } else { -0.25 };
                    let much = match kind {
                        Struck::Bell => 0.006,
                        Struck::Plate => 0.009,
                        _ => 0.02,
                    };
                    out[0] += much * tone.modes[n][1] * (1.0 + side);
                    out[1] += much * tone.modes[n][1] * (1.0 - side);
                }
                continue;
            }
            for (c, line) in tone.lines.iter_mut().enumerate() {
                let f = 2.0 * hz * (1.0 + [0.0007, -0.0008][c]);
                let (reach, long): (f32, f32) = match kind {
                    Struck::Steel => (9500.0, 1.0),
                    Struck::Nylon => (3000.0, 0.6),
                    _ => (11_000.0, 1.3),
                };
                let g = (PI * reach / FS).tan();
                // The loop's own low pass is late by so much.
                let late = 1.0 / (2.0 * g);
                let want = (FS / f - late).clamp(3.0, 2700.0);
                line.now += (want - line.now) * if line.now == 0.0 { 1.0 } else { 0.01 };
                let echo = line.read(line.now);
                let mut echo = line.damp.low(echo, reach, FS);
                if kind == Struck::Sitar {
                    // The string lies on its bridge and buzzes as it swings.
                    echo -= 0.22 * (echo.max(0.0) * 6.0).tanh() * echo.abs().min(0.4);
                }
                let keep = 0.001_f32.powf(1.0 / (ring * long * f));
                // Plucked at a fifth of its length.
                let bridge = line.read(line.now * 0.8);
                line.put(flat(into + keep * echo));
                let y = echo
                    + if kind == Struck::Sitar {
                        0.35 * (echo - bridge)
                    } else {
                        0.0
                    };
                out[c] += 0.42 * y;
                out[1 - c] += 0.24 * y;
            }
        }
        out
    }
}

/// Nothing so small that it costs time.
fn flat(x: f32) -> f32 {
    if x.abs() < 1e-15 { 0.0 } else { x }
}

fn saw() -> &'static Arc<FrameTable> {
    static SAW: OnceLock<Arc<FrameTable>> = OnceLock::new();
    SAW.get_or_init(|| {
        let cycle = (0..2048)
            .map(|i| 1.0 - 2.0 * (i as f32 + 0.5) / 2048.0)
            .collect();
        Arc::new(FrameTable::from_cycles(&[cycle]).unwrap())
    })
}

/// One of today's waves as a clean table: 33 places, each without what folds back, and as loud as the next.
fn own(bank: u8) -> Arc<FrameTable> {
    let cycles: Vec<Vec<f32>> = (0..=32)
        .map(|k| {
            let w = k as f32 / 32.0;
            let wave =
                |i| honeydew_audio::transistor_bass::wave_picture(bank, w, 0.0, i as f32 / 2048.0);
            (0..2048).map(wave).collect()
        })
        .collect();
    Arc::new(FrameTable::from_cycles(&cycles).unwrap())
}

/// What evens a table's loudness out: the gain at 33 places, by its partials up to the 24th, the lows counted less.
fn even(table: &FrameTable) -> Vec<f32> {
    (0..=32)
        .map(|k| {
            let pair = table.pair(0, k as f32 / 32.0);
            let x: Vec<f32> = (0..512).map(|i| pair.read(i << 23)).collect();
            let mut sum = 0.0;
            for h in 1..=24 {
                let (mut a, mut b) = (0.0, 0.0);
                for (i, v) in x.iter().enumerate() {
                    let t = TAU * (h * i) as f32 / 512.0;
                    a += v * t.cos();
                    b += v * t.sin();
                }
                let much = (a * a + b * b) / (256.0 * 256.0);
                sum += much * (0.5 + 0.12 * h as f32).min(1.4);
            }
            (0.55 / sum.sqrt().max(0.05)).clamp(0.4, 2.5)
        })
        .collect()
}

#[derive(Clone, Copy, Default)]
struct Pole {
    z: f32,
}
impl Pole {
    fn low(&mut self, x: f32, hz: f32, fs: f32) -> f32 {
        let g = (PI * (hz / fs).min(0.49)).tan();
        let v = (x - self.z) * g / (1.0 + g);
        let y = v + self.z;
        self.z = y + v;
        y
    }
    fn high(&mut self, x: f32, hz: f32, fs: f32) -> f32 {
        x - self.low(x, hz, fs)
    }
}

/// The 303's ladder as today, but its input gives way softly, a little more on one side, as diodes do.
#[derive(Clone, Copy, Default)]
struct Ladder {
    y: [f32; 4],
    hp: Pole,
}
impl Ladder {
    fn run(&mut self, input: f32, fc: f32, r: f32, warm: f32, low: f32) -> f32 {
        let x = f64::from(fc) * std::f64::consts::FRAC_1_SQRT_2 / f64::from(HI);
        let b = (0.000_455_223_46 + 6.192_218_9 * x) / (1.0 + 12.358_354 * x + 4.415_634_5 * x * x);
        let k = (((((x + 7198.6997) * x - 5837.7917) * x - 476.47308) * x + 614.95611) * x
            + 213.87126)
            * x
            + 16.998792;
        let r64 = f64::from(r);
        let g = (((k / 17.0 - 1.0) * r64 + 1.0) * (1.0 + r64)) as f32;
        let (b, k) = (b as f32, k as f32);
        let back = self.hp.high(k * r * self.y[3], low, HI);
        let room = 4.0 - 3.0 * warm;
        let u = input - back;
        let bent = |v: f32| room * (v / room).tanh();
        let lean = 0.12 * warm;
        let y0 = bent(u + lean) - bent(lean);
        let [y1, y2, y3, y4] = &mut self.y;
        *y1 += 2.0 * b * (y0 - *y1 + *y2);
        *y2 += b * (*y1 - 2.0 * *y2 + *y3);
        *y3 += b * (*y2 - 2.0 * *y3 + *y4);
        *y4 += b * (*y3 - 2.0 * *y4);
        2.0 * g * *y4
    }
}

struct Comb {
    line: Vec<f32>,
    at: usize,
    now: f32,
    damp: Pole,
}
impl Comb {
    fn new(seconds: f32) -> Self {
        Self {
            line: vec![0.0; (seconds * FS) as usize + 8],
            at: 0,
            now: 0.0,
            damp: Pole::default(),
        }
    }
    fn read(&self, back: f32) -> f32 {
        let n = self.line.len();
        let whole = back.floor();
        let f = back - whole;
        let v =
            |k: i64| self.line[(self.at as i64 - whole as i64 - k).rem_euclid(n as i64) as usize];
        // Four points, so that a moving or tuned delay does not dull the highs.
        let (a, b, c, d) = (v(-1), v(0), v(1), v(2));
        let c1 = 0.5 * (c - a);
        let c2 = a - 2.5 * b + 2.0 * c - 0.5 * d;
        let c3 = 0.5 * (d - a) + 1.5 * (b - c);
        ((c3 * f + c2) * f + c1) * f + b
    }
    fn put(&mut self, x: f32) {
        self.line[self.at] = x;
        self.at = (self.at + 1) % self.line.len();
    }
}

#[derive(Clone, Copy, Default)]
struct Band {
    a: f32,
    b: f32,
}
impl Band {
    fn run(&mut self, x: f32, hz: f32, q: f32) -> f32 {
        let g = (PI * hz / FS).tan();
        let k = 1.0 / q;
        let v = (self.a + g * (x - self.b)) / (1.0 + g * (g + k));
        let low = self.b + g * v;
        self.a = 2.0 * v - self.a;
        self.b = 2.0 * low - self.b;
        k * v
    }
}

/// What an effect keeps.
struct Kept {
    combs: [Comb; 4],
    passes: [[f32; 8]; 2],
    last: [f32; 2],
    poles: [Pole; 8],
    bands: [[Band; 3]; 2],
    turn: f32,
    hilbert: [[[f32; 4]; 8]; 2],
    held: [f32; 2],
    open: f32,
}
impl Kept {
    fn new() -> Self {
        Self {
            combs: std::array::from_fn(|k| Comb::new(if k < 2 { 0.06 } else { 1.2 })),
            passes: [[0.0; 8]; 2],
            last: [0.0; 2],
            poles: [Pole::default(); 8],
            bands: [[Band::default(); 3]; 2],
            turn: 0.0,
            hilbert: [[[0.0; 4]; 8]; 2],
            held: [0.0; 2],
            open: 0.0,
        }
    }
    /// The sound and itself a quarter turn on.
    fn quarter(&mut self, ch: usize, x: f32) -> (f32, f32) {
        const A: [f32; 4] = [0.692_387_8, 0.936_065_4, 0.988_229_5, 0.998_748_8];
        const B: [f32; 4] = [0.402_192_1, 0.856_171_1, 0.972_291, 0.995_288_5];
        let mut run = |from: usize, x: f32, set: [f32; 4]| {
            let mut v = x;
            for (k, a) in set.into_iter().enumerate() {
                let m = &mut self.hilbert[ch][from + k];
                let y = a * a * (v + m[3]) - m[1];
                *m = [v, m[0], y, m[2]];
                v = y;
            }
            v
        };
        let i = run(0, x, A);
        let q = run(4, self.held[ch], B);
        self.held[ch] = x;
        (i, q)
    }

    /// `accent` falls from 1 at an accent; `hit`: an accented note is on now.
    fn run(&mut self, fx: Fx, x: [f32; 2], hz: f32, accent: f32, hit: bool, step: f32) -> [f32; 2] {
        match fx {
            Fx::Tuned(over, back, mix) => {
                // Two for each ear, a hair apart, tuned to the note played.
                std::array::from_fn(|c| {
                    let want = FS / (hz * ((over + [0.04, -0.04][c]) / 12.0).exp2());
                    let comb = &mut self.combs[c];
                    if comb.now == 0.0 {
                        comb.now = want;
                    }
                    comb.now += (want.clamp(2.0, 2700.0) - comb.now) * 0.003;
                    let echo = comb.read(comb.now);
                    let echo = comb.damp.low(echo, 6500.0, FS);
                    let y = x[c] + back * echo;
                    comb.put((y * 0.5).tanh() * 2.0);
                    let much = (mix + 0.25 * accent).min(1.0);
                    x[c] + (y * (1.0 - back * back).sqrt() - x[c]) * much
                })
            }
            Fx::Phase(stages, rate, back, mix) => {
                self.turn = (self.turn + rate / (4.0 * step)).fract();
                std::array::from_fn(|c| {
                    let sweep = (TAU * (self.turn + 0.18 * c as f32)).sin();
                    let centre = 700.0 * (1.5 * sweep + 0.8 * accent).exp2();
                    let t = (PI * centre / FS).tan();
                    let a = (t - 1.0) / (t + 1.0);
                    let mut y = x[c] + back * self.last[c];
                    for z in self.passes[c].iter_mut().take(stages) {
                        let v = a * y + *z;
                        *z = y - a * v;
                        y = v;
                    }
                    self.last[c] = y.tanh();
                    // What it takes away it gives back in level.
                    x[c] + mix * (0.5 * (x[c] + y) * (1.0 + 0.3 * back) - x[c])
                })
            }
            Fx::Mouth(from, to, mix) => {
                const VOWELS: [[f32; 3]; 5] = [
                    [300.0, 700.0, 2400.0],
                    [450.0, 900.0, 2700.0],
                    [750.0, 1250.0, 2800.0],
                    [500.0, 1850.0, 2600.0],
                    [300.0, 2250.0, 3000.0],
                ];
                let at = 4.0 * (from + (to - from) * accent);
                let k = (at as usize).min(3);
                let f = at - k as f32;
                std::array::from_fn(|c| {
                    let mut y = 0.0;
                    for (n, band) in self.bands[c].iter_mut().enumerate() {
                        let hz = VOWELS[k][n] * (VOWELS[k + 1][n] / VOWELS[k][n]).powf(f);
                        y += [3.0, 2.8, 1.6][n] * band.run(x[c], hz, [4.0, 6.0, 7.0][n]);
                    }
                    // The bass goes round the mouth.
                    let low = self.poles[c].low(x[c], 140.0, FS);
                    x[c] + mix * (low + y - x[c])
                })
            }
            Fx::Ring(times, mix) => {
                self.turn = (self.turn + times * hz / FS).fract();
                let much = mix * (0.4 + 0.6 * accent);
                let turn = (TAU * self.turn).sin();
                x.map(|v| v + much * (1.4 * v * turn - 0.5 * v))
            }
            Fx::Shift(by, mix) => {
                self.turn = (self.turn + by * (1.0 + accent) / FS).rem_euclid(1.0);
                let (sin, cos) = (TAU * self.turn).sin_cos();
                std::array::from_fn(|c| {
                    let low = self.poles[c].low(x[c], 130.0, FS);
                    let (i, q) = self.quarter(c, x[c] - low);
                    let y = if c == 0 {
                        i * cos - q * sin
                    } else {
                        i * cos + q * sin
                    };
                    x[c] + mix * (low + y - x[c])
                })
            }
            Fx::Ensemble(depth, mix) => {
                self.turn += 1.0 / FS;
                let t = self.turn;
                std::array::from_fn(|c| {
                    let low = self.poles[c].low(x[c], 160.0, FS);
                    let high = x[c] - low;
                    let side = [0.0, 0.5][c];
                    let slow =
                        (TAU * (0.55 * t + side)).sin() + 0.35 * (TAU * (3.1 * t + side)).sin();
                    let comb = &mut self.combs[c];
                    comb.put(high);
                    let one = comb.read((7.0 + 2.6 * depth * slow) * FS / 1000.0);
                    let two = comb.read((11.0 - 2.2 * depth * slow) * FS / 1000.0);
                    let wet = 0.75 * high + 0.62 * (one - 0.6 * two);
                    x[c] + mix * (low + wet - x[c])
                })
            }
            Fx::Wide(much) => std::array::from_fn(|c| {
                // An all-pass that turns the highs, the other way round in the other ear.
                let mid = 0.5 * (x[0] + x[1]);
                if c == 0 {
                    let mut y = mid;
                    for (k, z) in self.passes[0].iter_mut().take(6).enumerate() {
                        let hz = [260.0, 480.0, 900.0, 1700.0, 3300.0, 6500.0][k];
                        let t = (PI * hz / FS).tan();
                        let a = (t - 1.0) / (t + 1.0);
                        let v = a * y + *z;
                        *z = y - a * v;
                        y = v;
                    }
                    self.last[0] = self.poles[2].high(y, 250.0, FS);
                }
                x[c] + [1.0, -1.0][c] * 0.7 * much * self.last[0]
            }),
            Fx::Throw(steps, back, mix) => {
                let want = f32::from(u8::from(hit));
                self.open += (want - self.open) * 0.002;
                let echo: [f32; 2] =
                    std::array::from_fn(|c| self.combs[2 + c].read((steps * step).min(57_000.0)));
                let mid = 0.5 * (x[0] + x[1]) * self.open;
                // From one ear to the other, darker each time.
                let one = self.poles[4].low(mid + back * echo[1], 3200.0, FS);
                let one = self.poles[5].high(one, 220.0, FS);
                let two = self.poles[6].low(back.max(0.6) * echo[0], 3200.0, FS);
                self.combs[2].put(one.tanh());
                self.combs[3].put(two);
                [x[0] + mix * echo[0], x[1] + mix * echo[1]]
            }
        }
    }
}

/// Seconds to 10 % → what is left after a frame at `HI`.
fn fall(seconds: f32) -> f32 {
    0.1_f32.powf(1.0 / (HI * seconds))
}

/// The draft. `moves` changes the sound for the place in the piece, every frame of the low rate.
fn draft(steps: &[Step], play: Play, sound: &Sound, moves: Option<Turn>) -> Vec<f32> {
    let mut sound = sound.clone();
    let calm = sound.clone();
    let mut heat = 0.0f32;
    let mut hot = 0.0f32;
    let mut rings = [Comb::new(0.12), Comb::new(0.12)];
    let mut back = [0.0f32; 2];
    let n = play.frames(steps.len());
    let step = play.step();
    let table = sound.table.map(fm_tables::table);
    let table = sound.old.map(own).or(table);
    let levels = table.as_ref().map(|t| even(t));
    let acid = saw();
    let mut out = Vec::with_capacity(2 * n);
    let mut phases = [0u32, 0x3000_0000, 0x9500_0000];
    let mut sub_phase = 0u32;
    let mut ladders = [Ladder::default(); 2];
    let mut before = [Pole::default(); 2];
    let mut after = [Pole::default(); 2];
    let mut down = [HalfBand::new(); 2];
    let (mut pitch, mut target, mut sliding) = (0.0f32, 0.0f32, false);
    let (mut meg, mut veg, mut vca, mut charge, mut slow) =
        (0.0f32, 0.0f32, 0.0f32, 0.0f32, 0.0f32);
    let mut accent = 0.0f32;
    let mut accent_now = 0.0f32;
    let mut flash = 0.0f32;
    let mut smooth: Option<[f32; 4]> = None;
    let mut open = false;
    let dials = |(kind, much, shape): (usize, f32, f32)| {
        let mut p = d1::DEFAULTS;
        p[d1::ON_A] = 1.0;
        p[d1::ON_B] = 0.0;
        p[d1::TYPE_A] = kind as f32 / (d1::TYPES.len() - 1) as f32;
        p[d1::DRIVE] = much;
        p[d1::SHAPE] = shape;
        p[d1::MIX] = calm.drive_mix;
        p
    };
    let mut drive = sound.drive.map(|d| d1::DistortionState::new(&dials(d), FS));
    let mut house = sound.filter.map(|(kind, character, shape, option)| {
        use honeydew_audio::filter as o;
        let mut p = o::DEFAULTS;
        o::set_kind(&mut p, kind);
        p[o::CHARACTER] = character as f32 / (o::CHARACTERS.len() - 1) as f32;
        (p[o::SHAPE], p[o::OPTION]) = (shape, option);
        (o::FilterState::new(&p, FS), p)
    });
    let mut kept: Vec<Kept> = sound.fx.iter().map(|_| Kept::new()).collect();
    let mut body = Body::new();
    let mut hits_before = 0;
    let mut at_step = usize::MAX;
    let mut hold_before = false;
    for f in 0..n {
        let place = f as f64 / step;
        let starts = |k: usize| k as f64 + f64::from(sound.groove[k % 16].0);
        let mut k = place as usize;
        if place < starts(k) && k > 0 {
            k -= 1;
        } else if place >= starts(k + 1) {
            k += 1;
        }
        let inside = ((place - starts(k)) / (starts(k + 1) - starts(k))) as f32;
        let now = steps[k % steps.len()];
        if let Some(m) = moves {
            m(f as f32 / n as f32, &mut sound);
        }
        if let Some(to) = &calm.sting {
            heat += (hot - heat) * (1.0 - fall(if sliding { 0.08 } else { 0.006 })) * 2.0;
            if f % 16 == 0 {
                sound = calm.towards(to, heat);
                if let (Some(d), Some(now)) = (&mut drive, sound.drive) {
                    d.refresh(&dials(now), FS);
                }
            }
        }
        if k != at_step {
            at_step = k;
            if now.note.is_some() {
                hot = now.accent;
            }
            match now.note {
                None => open = false,
                Some(note) => {
                    let key = 38.0 + 12.0 * play.oct as f32 + f32::from(note);
                    sliding = hold_before;
                    target = key;
                    if pitch == 0.0 {
                        pitch = key;
                    }
                    if !hold_before {
                        let hard = sound.groove[k % 16].1;
                        meg = 0.55 + 0.45 * hard;
                        veg = hard;
                        accent = now.accent;
                        hits_before = 0;
                        let hz = 440.0 * ((key - 81.0) / 12.0).exp2();
                        body.strike(hz, 0.45 + 0.55 * accent);
                        if accent > 0.0 {
                            flash = accent;
                        }
                    }
                    open = true;
                }
            }
            hold_before = now.note.is_some() && (now.slide || now.tie);
        }
        // The gate; a step of several hits opens it again and again, each hit softer to louder.
        let gate = 0.02 + 0.96 * play.gate;
        if now.note.is_some() && !hold_before {
            let hits = f32::from(now.hits);
            let part = (inside * hits).fract();
            let on = part
                < if now.hits > 1 && sound.roll != Roll::First {
                    0.62
                } else {
                    gate
                };
            let hit = (inside * hits) as u8;
            if sound.roll != Roll::First && hit != hits_before && now.hits > 1 {
                hits_before = hit;
                let way = f32::from(hit) / (hits - 1.0);
                // Every hit is a whole one, of its own strength.
                let strong = match sound.roll {
                    Roll::Rising => 0.45 + 0.55 * way,
                    Roll::Falling => 1.0 - 0.6 * way,
                    _ => 0.85,
                };
                (meg, veg) = (strong, strong);
                body.strike(440.0 * ((target - 81.0) / 12.0).exp2(), 0.3 + 0.5 * strong);
            }
            if on && !open && now.hits > 1 && sound.roll == Roll::First {
                veg = 0.7 + 0.3 * inside;
                meg = meg.max(0.75);
            }
            open = on;
        }
        // Knobs glide.
        let want = [sound.cutoff, sound.reso, sound.wave, sound.env];
        let knobs = smooth.get_or_insert(want);
        for (a, b) in knobs.iter_mut().zip(want) {
            *a += (b - *a) * 0.004;
        }
        let [cutoff, reso, wave, env] = *knobs;
        let mut y = [0.0f32; 2];
        let mut set = (0.0f32, 0.0f32);
        for half in 0..2 {
            let glide = if sliding {
                0.005 * 100f32.powf(sound.slide)
            } else {
                0.0008
            };
            pitch += (target - pitch) * (1.0 - fall(glide));
            let hz = 440.0 * ((pitch - 81.0) / 12.0).exp2();
            // The envelope: an accent makes it shorter, by its strength.
            let time = 0.03 * 72f32.powf(sound.decay);
            meg *= fall(time * (1.0 - 0.6 * accent * sound.accent));
            veg *= fall(1.4);
            let form = if sound.attack > 0.0 {
                slow += (meg - slow) / (1.0 + 0.2 * sound.attack * sound.attack * HI);
                slow
            } else {
                slow = meg;
                meg
            };
            // Bite: a steeper start of the fall.
            let form = form + sound.bite * (form * form - form);
            // The accent charges up: one after another rises higher, as in the 303.
            let much = accent * sound.accent;
            let fill = meg * much;
            charge += if fill > charge {
                (1.5 * fill - charge) * (1.0 - fall(0.35))
            } else {
                -charge * (1.0 - fall(0.55))
            };
            accent_now += (much - accent_now) * (1.0 - fall(0.004));
            // Two voices for the ears, if it is thick.
            let place = (wave + sound.wave_env * form).clamp(0.0, 1.0);
            let one = |phase: &mut u32, hz: f32| {
                let level = FrameTable::level_for(hz, HI);
                let v = match (&table, &levels) {
                    (Some(t), Some(l)) => {
                        let x = 32.0 * place;
                        let i = (x as usize).min(31);
                        let g = l[i] + (l[i + 1] - l[i]) * (x - i as f32);
                        1.25 * g * t.pair(level, place).read(*phase)
                    }
                    _ => {
                        let pair = acid.pair(level, 0.0);
                        let s = pair.read(*phase);
                        let width = (0.5 + 0.45 * sound.pw).clamp(0.02, 0.98);
                        let shifted = phase.wrapping_add((width * 4_294_967_000.0) as u32);
                        let pulse = 0.85 * (s - pair.read(shifted));
                        pulse + (s - pulse) * place
                    }
                };
                *phase = phase.wrapping_add((hz / HI * 4_294_967_296.0) as u32);
                v
            };
            let mid = one(&mut phases[0], hz);
            let x = if sound.thick > 0.0 {
                let cents = 0.004 + 0.016 * sound.thick;
                let up = one(&mut phases[1], hz * cents.exp2());
                let low = one(&mut phases[2], hz * (-cents).exp2());
                let t = 0.8 * sound.thick;
                let level = 1.0 / (1.0 + t * t).sqrt();
                [(mid + t * up) * level, (mid + t * low) * level]
            } else {
                [mid; 2]
            };
            sub_phase = sub_phase.wrapping_add((0.5 * hz / HI * 4_294_967_296.0) as u32);
            let sub = (TAU * (sub_phase as f32 / 4_294_967_296.0)).sin();
            let sub = 0.9 * (1.6 * sub).tanh() * sound.sub;
            // CUTOFF goes from 30 Hz to 6 kHz, the envelope opens it by up to five and a half octaves on top, an
            // accent by up to one and a half more; it follows the key by a third.
            let octaves =
                5.5 * env * form + 0.8 * fill + charge * (1.0 + 0.9 * reso) + (pitch - 50.0) / 36.0;
            let fc = 30.0 * 200.0_f32.powf(cutoff.powf(1.5)) * octaves.exp2();
            let fc = fc.clamp(20.0, 19_000.0);
            let r = (reso + 0.08 * accent_now).min(1.0) * 0.97;
            set = (fc, r);
            // The gate rises in a millisecond and falls in six, a curve without a corner.
            let level = if open {
                veg * (0.7 + (0.5 + 0.25 * sound.bite) * accent_now)
            } else {
                0.0
            };
            vca += (level - vca) * (1.0 - fall(if level > vca { 0.0025 } else { 0.012 }));
            for c in 0..2 {
                if c == 1 && sound.thick == 0.0 {
                    y[1] = y[0];
                    continue;
                }
                let input = before[c].high(x[c], 25.0, HI);
                let (over, much, dark) = sound.ring;
                let input = if much > 0.0 {
                    // What the ladder is late by goes off the way, so that it rings in tune.
                    let at = hz * (over / 12.0).exp2();
                    let late = 4.0 * (at / fc).atan() / TAU * HI / at;
                    let want = (HI / at - late).clamp(4.0, 11_000.0);
                    let line = &mut rings[c];
                    line.now += (want - line.now) * if line.now == 0.0 { 1.0 } else { 0.002 };
                    let echo = line.read(line.now);
                    let echo = line.damp.low(echo, 12_000.0 * (0.05f32).powf(dark), HI);
                    // Asymmetric, and never louder than the oscillator lets it be.
                    let echo = -((5.0 * echo + 0.3).tanh() - 0.2913);
                    back[c] = echo;
                    input * (1.0 - 0.25 * much) + 3.2 * much * echo
                } else {
                    back[c] = 0.0;
                    input
                };
                let low = 160.0 * (30.0 / 160.0_f32).powf(sound.body);
                if house.is_some() {
                    y[c] = if half == 0 {
                        x[c]
                    } else {
                        down[c].down(y[c], x[c])
                    };
                    continue;
                }
                let v = ladders[c].run(
                    input * (1.0 + 0.5 * accent_now * sound.warm),
                    fc,
                    r,
                    sound.warm,
                    low,
                );
                let loud = 1.0 / (1.0 + 2.0 * r);
                rings[c].put(v * loud * vca.min(1.0));
                let v = after[c].high(v, 205.0 * (28.0 / 205.0_f32).powf(sound.body), HI);
                let v = vca * (v / (1.0 + 2.0 * sound.ring.1) + sub) * 0.25;
                if half == 0 {
                    y[c] = v;
                } else {
                    y[c] = down[c].down(y[c], v);
                }
            }
            if half == 1 && sound.thick == 0.0 {
                y[1] = y[0];
            }
        }
        if let Some((o, p)) = &mut house {
            use honeydew_audio::filter as o1;
            if f % 8 == 0 {
                p[o1::CUTOFF] = (set.0 / 20.0).ln() / 1000f32.ln();
                p[o1::RESO] = 0.75 * set.1;
                o.refresh(&p[..], FS);
            }
            let (l, r) = o.process_frame(0.5 * y[0], 0.5 * y[1]);
            y = [l * vca * 0.5, r * vca * 0.5];
        }
        if let Some((kind, ring, much)) = sound.body_kind {
            let hz = 440.0 * ((pitch - 81.0) / 12.0).exp2();
            let struck = body.run(kind, ring, 0.5 * (y[0] + y[1]), hz);
            for (y, s) in y.iter_mut().zip(struck) {
                *y = (1.0 - 0.75 * much) * *y + much * s;
            }
        }
        if let Some(d) = &mut drive {
            // An accent goes into it harder.
            let push = 1.0 + 0.5 * accent_now;
            let (l, r) = d.process_frame(y[0] * push, y[1] * push);
            y = [l, r];
        }
        flash *= (-1.0 / (FS * 0.09)).exp();
        let hz = 440.0 * ((pitch - 81.0) / 12.0).exp2();
        for (kept, fx) in kept.iter_mut().zip(&sound.fx) {
            y = kept.run(*fx, y, hz, flash, open && accent > 0.0, step as f32);
        }
        out.extend(y);
    }
    out
}

/// The voice of the app, played as the draft is.
fn built(steps: &[Step], play: Play, sound: &honeydew_audio::sting_voice::Sound) -> Vec<f32> {
    let mut voice = honeydew_audio::sting_voice::Voice::new(FS);
    voice.set(sound, &Default::default());
    let (n, step) = (play.frames(steps.len()), play.step());
    let (mut l, mut r) = (vec![0.0; n], vec![0.0; n]);
    let start = std::time::Instant::now();
    let mut held = false;
    for k in 0..steps.len() * play.times {
        let now = steps[k % steps.len()];
        let at = |x: f64| ((x * step).ceil() as usize).min(n);
        let mut mid = at(k as f64);
        if let Some(note) = now.note {
            let key = 38.0 + 12.0 * play.oct as f32 + f32::from(note);
            voice.note(key, now.accent, 1.0, held);
            held = now.slide || now.tie;
            if !held {
                mid = at(k as f64 + 0.02 + 0.96 * f64::from(play.gate));
                let from = at(k as f64);
                voice.process(&mut l[from..mid], &mut r[from..mid], step as f32);
                voice.close();
            }
        } else {
            voice.close();
            held = false;
        }
        let end = at(k as f64 + 1.0);
        voice.process(&mut l[mid..end], &mut r[mid..end], step as f32);
    }
    let took = start.elapsed().as_secs_f32();
    println!("{:.2} % of a core", 100.0 * took * FS / n as f32);
    l.iter().zip(&r).flat_map(|(a, b)| [*a, *b]).collect()
}

/// A note's key, its accent, how hard it is struck, and whether it is slid into.
type Strike = (f32, f32, f32, bool);

/// What the app's Sting would play: sixteen steps through FLIP and a groove, in minor over D, with the built voice.
fn played(
    patterns: &[sl::Pattern],
    bars: usize,
    bpm: f32,
    sound: &honeydew_audio::sting_voice::Sound,
    groove: &dyn Fn(i64) -> sl::Feel,
) -> Vec<f32> {
    const MINOR: [u8; 7] = [0, 2, 3, 5, 7, 8, 10];
    let mut voice = honeydew_audio::sting_voice::Voice::new(FS);
    voice.set(sound, &Default::default());
    let play = Play {
        bpm,
        times: bars,
        oct: 1,
        gate: 0.5,
    };
    let (n, step) = (play.frames(16), play.step());
    let (mut l, mut r) = (vec![0.0; n], vec![0.0; n]);
    // What happens when: a strike, a hit of a roll, or the end of a note.
    let mut events: Vec<(usize, Option<Strike>, bool)> = vec![];
    let mut held = false;
    for k in 0..(16 * bars) as i64 {
        let s = patterns[k as usize / 16 % patterns.len()][k as usize % 16];
        let f = groove(k);
        let from = k as f64 + f64::from(f.late);
        let at = |x: f64| ((x * step).max(0.0) as usize).min(n);
        if !s.on {
            if held {
                events.push((at(from), None, false));
            }
            held = false;
            continue;
        }
        let key =
            50.0 + 12.0 * f32::from(s.degree / 7) + f32::from(MINOR[usize::from(s.degree % 7)]);
        let accent = (s.strength() + f.accent).min(1.0);
        events.push((at(from), Some((key, accent, f.hard, held)), false));
        held = s.slide || s.tie;
        if !held {
            let long = (0.5 * f64::from(f.long)).clamp(0.08, 0.95) / f64::from(s.hits);
            for h in 0..s.hits {
                let x = from + f64::from(h) / f64::from(s.hits);
                if h > 0 {
                    events.push((at(x), Some((key, accent, 0.85 * f.hard, false)), true));
                }
                events.push((at(x + long), None, false));
            }
        }
    }
    events.sort_by_key(|e| e.0);
    let mut now = 0;
    for (at, what, again) in events {
        voice.process(&mut l[now..at], &mut r[now..at], step as f32);
        now = at;
        match what {
            Some((_, _, hard, _)) if again => voice.again(hard),
            Some((key, accent, hard, slid)) => voice.note(key, accent, hard, slid),
            None => voice.close(),
        }
    }
    voice.process(&mut l[now..], &mut r[now..], step as f32);
    let mut x: Vec<f32> = l.iter().zip(&r).flat_map(|(a, b)| [*a, *b]).collect();
    let rms = (x.iter().map(|v| v * v).sum::<f32>() / x.len() as f32)
        .sqrt()
        .max(1e-6);
    x.iter_mut().for_each(|v| *v *= 0.13 / rms);
    beat(&mut x, play);
    x
}

/// A plain kick on every beat and a hat between, to hear a line in its place.
fn beat(x: &mut [f32], play: Play) {
    let four = play.step() * 4.0;
    let mut noise = 1u32;
    let mut last = 0.0;
    for (i, f) in x.chunks_mut(2).enumerate() {
        let t = (i as f64 % four) as f32 / FS;
        let phase = 48.0 * t + 6.0 * (1.0 - (-t * 38.0).exp());
        let kick = (TAU * phase).sin() * (-t * 9.0).exp() * (1.0 - (-t * 2500.0).exp());
        noise = noise.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        let white = (noise >> 8) as f32 / 8_388_608.0 - 1.0;
        let hiss = white - last;
        last = white;
        let u = ((i as f64 + four / 2.0) % four) as f32 / FS;
        let hat = hiss * 0.05 * (-u * 45.0).exp();
        for v in f {
            *v = 1.1 * *v + 0.55 * (1.5 * kick).tanh() + hat;
        }
    }
}

include!("klang9/pieces.rs");
