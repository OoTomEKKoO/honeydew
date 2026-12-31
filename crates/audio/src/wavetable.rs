//! Wavetables for the GM Synth's oscillators (Honeydew's own): a table is a row of single-cycle frames, and a position
//! between 0 and 1 morphs from the first frame to the last, as in Serum or Vital.
//!
//! - **Band limits.** Every frame is stored in [`LEVELS`] versions, each with half the harmonics of the one before
//!   (1024, 512, … 1), made once on the app thread by an FFT. A voice reads the finest version whose top harmonic stays
//!   below Nyquist at its pitch ([`FrameTable::level_for`]), so a high note never aliases and a low one keeps its
//!   brightness.
//! - **Reading.** Linear between the 2048 points of a frame and linear between two frames by the position: a morph is
//!   a smooth blend, never a step ([`FramePair::read`]). The reads allocate nothing.
//! - **Loudness.** Frames are scaled to one RMS ([`FRAME_RMS`]), so a morph from a sine to a saw does not jump in
//!   level; a frame that is silent stays silent.
//! - **Sources.** [`FrameTable::from_cycles`] takes any cycles of any length (a WAV cut into frames, a factory
//!   recipe), resamples each to [`FRAME_LEN`] and builds the versions. The 29 classic shapes keep their own tables
//!   (`gm_waveshapes`) and are not read through here.

use std::f64::consts::TAU;

/// Points per frame.
pub const FRAME_LEN: usize = 2048;
/// The most frames a table holds (a longer source is cut).
pub const MAX_FRAMES: usize = 256;
/// Band-limited versions per frame: the version `k` holds harmonics 1..=(1024 >> k).
pub const LEVELS: usize = 11;
/// The RMS every frame is scaled to (between the engine's sine and its square).
pub const FRAME_RMS: f32 = 0.6;
/// The most a quiet frame is amplified by the loudness law.
const MAX_GAIN: f64 = 16.0;
/// One frame version's stored length: the points and one more, a copy of the first, so a read needs no wrap.
const STRIDE: usize = FRAME_LEN + 1;
/// The phase bits above the frame index, and the fraction below it.
const INDEX_SHIFT: u32 = 32 - FRAME_LEN.trailing_zeros();
const FRACTION: f32 = 1.0 / (1_u64 << INDEX_SHIFT) as f32;

/// The binary logarithm of `x` ≥ 1, straight between the powers of two: never further off than 0.09, without a jump, and
/// much quicker. For fading from one band-limited version to the next.
#[inline]
pub fn near_log2(x: f32) -> f32 {
    let bits = x.to_bits();
    (bits >> 23) as f32 - 128.0 + f32::from_bits(bits & 0x007f_ffff | 0x3f80_0000)
}

/// The groups of overtones BOOST weighs against each other, by the version that holds all up to a group's last: 1–2, 3–8,
/// 9–32, 33–128, and the rest.
pub const GROUPS: usize = 5;
const GROUP_LEVELS: [usize; GROUPS - 1] = [9, 7, 5, 3];
/// How loud each group is to be against the whole frame, in dB, and how much of the way there it goes.
const GROUP_DB: [f32; GROUPS] = [-8.0, -6.0, -6.0, -7.0, -10.0];
const GROUP_WAY: f32 = 0.85;
/// The most a group is raised, and from where on down it counts as not there, in dB.
const MOST_UP: f32 = 30.0;
const NOT_THERE: f32 = -66.0;

/// What BOOST makes of a frame: the gain of each group, and for each band-limited version what brings it back to the
/// loudness it had.
#[derive(Clone, Copy)]
struct Lift {
    gains: [f32; GROUPS],
    hold: [f32; LEVELS],
}

impl Lift {
    /// Of a frame whose overtones have the powers `power` (from the first on).
    fn of(power: &[f64]) -> Self {
        let mut groups = [0.0_f64; GROUPS];
        let group = |h: usize| {
            (GROUP_LEVELS.iter())
                .position(|&l| h <= (FRAME_LEN / 2) >> l)
                .unwrap_or(GROUPS - 1)
        };
        for (k, p) in power.iter().enumerate() {
            groups[group(k + 1)] += p;
        }
        let all = groups.iter().sum::<f64>().max(1e-30);
        let gains: [f32; GROUPS] = std::array::from_fn(|k| {
            let db = (10.0 * (groups[k] / all).max(1e-12).log10()) as f32;
            // What is all but silent stays so.
            let there = ((db - NOT_THERE) / 12.0).clamp(0.0, 1.0);
            let to = (GROUP_WAY * (GROUP_DB[k] - db)).min(MOST_UP) * there;
            10.0_f32.powf(to / 20.0)
        });
        let hold = std::array::from_fn(|level| {
            let (mut was, mut is) = (1e-30, 1e-30);
            for (k, p) in power.iter().take((FRAME_LEN / 2) >> level).enumerate() {
                was += p;
                is += p * f64::from(gains[group(k + 1)]).powi(2);
            }
            (was / is).sqrt() as f32
        });
        Self { gains, hold }
    }
}

/// A frame pair in the versions its groups end at, each group with a gain of its own.
#[derive(Clone, Copy)]
pub struct Lifted<'a> {
    lows: [FramePair<'a>; GROUPS - 1],
    gains: [f32; GROUPS],
}

impl Lifted<'_> {
    /// The sample at `phase`, whose plain value is `full`.
    pub fn read(&self, full: f32, phase: u32) -> f32 {
        let (mut below, mut out) = (0.0, 0.0);
        for (low, gain) in self.lows.iter().zip(&self.gains) {
            let up_to = low.read(phase);
            out += gain * (up_to - below);
            below = up_to;
        }
        out + self.gains[GROUPS - 1] * (full - below)
    }
}

/// A wavetable: its frames in all their band-limited versions.
pub struct FrameTable {
    frames: usize,
    /// `frames × LEVELS × STRIDE` points, frame major.
    data: Box<[f32]>,
    lifts: Box<[Lift]>,
    /// Every frame's partials, 1 to [`TOP`], as they sound: `[re, im]` of the sum of `re·cos + im·sin`.
    partials: Box<[[f32; 2]]>,
}

/// The highest partial of a frame.
const TOP: usize = FRAME_LEN / 2;

/// Two neighbouring frames of one band-limited version, and how far the position has moved from the first to the
/// second: the pair a voice reads for a whole control block.
#[derive(Clone, Copy)]
pub struct FramePair<'a> {
    a: &'a [f32],
    b: &'a [f32],
    mix: f32,
    /// The first frame's number, and how many places there are between the table's ends.
    first: usize,
    last: usize,
}

impl FramePair<'_> {
    /// How far between its two frames it stands.
    pub fn mix(&self) -> f32 {
        self.mix
    }

    /// Where `position` lies between its two frames, from 0 to 1; `None` when it lies between others.
    pub fn place_of(&self, position: f32) -> Option<f32> {
        let x = position.clamp(0.0, 1.0) * self.last as f32 - self.first as f32;
        (0.0..=1.0).contains(&x).then_some(x)
    }

    /// As [`Self::read`], but `mix` of the way from its first frame to its second.
    pub fn at(&self, phase: u32, mix: f32) -> f32 {
        let i = (phase >> INDEX_SHIFT) as usize;
        let frac = (phase & ((1 << INDEX_SHIFT) - 1)) as f32 * FRACTION;
        let lerp = |t: &[f32]| t[i] + (t[i + 1] - t[i]) * frac;
        let a = lerp(self.a);
        a + (lerp(self.b) - a) * mix
    }

    /// One sample at the 32-bit `phase` (a full turn is 2³²), linear between points and between the frames.
    pub fn read(&self, phase: u32) -> f32 {
        let i = (phase >> INDEX_SHIFT) as usize;
        let frac = (phase & ((1 << INDEX_SHIFT) - 1)) as f32 * FRACTION;
        let lerp = |t: &[f32]| t[i] + (t[i + 1] - t[i]) * frac;
        let a = lerp(self.a);
        if self.mix == 0.0 {
            a
        } else {
            a + (lerp(self.b) - a) * self.mix
        }
    }
}

impl FrameTable {
    /// A table of `cycles` (the first [`MAX_FRAMES`]), each resampled to [`FRAME_LEN`] points. `None` for no cycle, or
    /// for a cycle shorter than two points or with a value that is not a number.
    pub fn from_cycles(cycles: &[Vec<f32>]) -> Option<Self> {
        let cycles = &cycles[..cycles.len().min(MAX_FRAMES)];
        if cycles.is_empty()
            || cycles
                .iter()
                .any(|c| c.len() < 2 || c.iter().any(|v| !v.is_finite()))
        {
            return None;
        }
        let mut data = vec![0.0_f32; cycles.len() * LEVELS * STRIDE].into_boxed_slice();
        let mut lifts = Vec::with_capacity(cycles.len());
        let mut partials = Vec::with_capacity(cycles.len() * TOP);
        for (n, cycle) in cycles.iter().enumerate() {
            let frame = resample(cycle);
            let (re, im) = spectrum(&frame);
            let gain = loudness_gain(&re, &im);
            let power: Vec<f64> = (1..re.len())
                .map(|k| re[k] * re[k] + im[k] * im[k])
                .collect();
            lifts.push(Lift::of(&power));
            let scale = 2.0 * gain / FRAME_LEN as f64;
            partials.extend((1..=TOP).map(|k| [(re[k] * scale) as f32, (-im[k] * scale) as f32]));
            for level in 0..LEVELS {
                let table = band_limited(&re, &im, (FRAME_LEN / 2) >> level, gain);
                let at = (n * LEVELS + level) * STRIDE;
                data[at..at + FRAME_LEN].copy_from_slice(&table);
                data[at + FRAME_LEN] = table[0];
            }
        }
        Some(Self {
            frames: cycles.len(),
            data,
            lifts: lifts.into_boxed_slice(),
            partials: partials.into_boxed_slice(),
        })
    }

    /// How many frames the table has (at least 1).
    pub fn frames(&self) -> usize {
        self.frames
    }

    /// The band-limited version a voice at `freq` Hz reads at `sample_rate`: the finest whose top harmonic is at most
    /// Nyquist (harmonic h·f < sr/2), at least the last (the fundamental alone). A broken input reads the last.
    pub fn level_for(freq: f32, sample_rate: f32) -> usize {
        let (f, sr) = (f64::from(freq).abs(), f64::from(sample_rate));
        if !f.is_finite() || !sr.is_finite() || sr <= 0.0 || f <= 0.0 {
            return if f == 0.0 && sr > 0.0 { 0 } else { LEVELS - 1 };
        }
        let allowed = (sr / (2.0 * f)).floor();
        (0..LEVELS)
            .find(|&k| ((FRAME_LEN / 2) >> k) as f64 <= allowed)
            .unwrap_or(LEVELS - 1)
    }

    fn frame(&self, frame: usize, level: usize) -> &[f32] {
        let at = (frame.min(self.frames - 1) * LEVELS + level.min(LEVELS - 1)) * STRIDE;
        &self.data[at..at + STRIDE]
    }

    /// The pair of frames at `position` (0…1, clamped; a position that is not a number is 0) in `level`.
    pub fn pair(&self, level: usize, position: f32) -> FramePair<'_> {
        self.pair_at(level, self.spot(position))
    }

    /// Where `position` stands: its first frame, and how far it is to the next.
    pub fn spot(&self, position: f32) -> (usize, f32) {
        let p = if position.is_finite() {
            position.clamp(0.0, 1.0)
        } else {
            0.0
        };
        let x = p * (self.frames - 1) as f32;
        let first = (x.floor() as usize).min(self.frames - 1);
        (first, x - first as f32)
    }

    /// [`Self::pair`] at a [`Self::spot`].
    #[inline]
    pub fn pair_at(&self, level: usize, (first, mix): (usize, f32)) -> FramePair<'_> {
        FramePair {
            a: self.frame(first, level),
            b: self.frame(first + 1, level),
            mix,
            first,
            last: self.frames - 1,
        }
    }

    /// The gains of BOOST at a [`Self::spot`] for a voice that reads the version `level`: at each of `amounts` once.
    pub fn lift(
        &self,
        level: usize,
        (first, mix): (usize, f32),
        amounts: [f32; 2],
    ) -> [f32; GROUPS] {
        let next = (first + 1).min(self.frames - 1);
        let (a, b, level) = (&self.lifts[first], &self.lifts[next], level.min(LEVELS - 1));
        std::array::from_fn(|k| {
            let [a, b] = [a, b].map(|l| l.gains[k] * l.hold[level]);
            let gain = a + (b - a) * mix;
            (amounts.iter()).fold(1.0, |g, amount| g * (1.0 + (gain - 1.0) * amount))
        })
    }

    /// What reads the groups of overtones at a [`Self::spot`] for a voice of the version `level`, each with its gain.
    pub fn lifted(&self, level: usize, spot: (usize, f32), gains: [f32; GROUPS]) -> Lifted<'_> {
        Lifted {
            lows: GROUP_LEVELS.map(|l| self.pair_at(l.max(level), spot)),
            gains,
        }
    }

    /// Frame `frame`'s full-bandwidth shape as `points` values over one cycle, for the pictures (the fine version, read
    /// at evenly spaced phases).
    pub fn outline(&self, frame: usize, points: usize) -> Vec<f32> {
        self.outline_boosted(frame, points, [0.0; 2])
    }

    /// [`Self::outline`] with BOOST at `amounts`.
    pub fn outline_boosted(&self, frame: usize, points: usize, amounts: [f32; 2]) -> Vec<f32> {
        let spot = (frame.min(self.frames - 1), 0.0);
        let gains = self.lift(0, spot, amounts);
        let lifted = self.lifted(0, spot, gains);
        let table = self.frame(frame, 0);
        (0..points)
            .map(|i| {
                let phase = (i as u64 * (1 << 32) / points.max(1) as u64) as u32;
                let (j, frac) = (
                    (phase >> INDEX_SHIFT) as usize,
                    (phase & ((1 << INDEX_SHIFT) - 1)) as f32 * FRACTION,
                );
                let full = table[j] + (table[j + 1] - table[j]) * frac;
                match amounts == [0.0; 2] {
                    true => full,
                    false => lifted.read(full, phase),
                }
            })
            .collect()
    }
}

/// The kinds of [`Bent`]: the partials pulled apart, moved up, smeared into one another.
pub const PULL: usize = 1;
pub const SHIFT: usize = 2;
pub const SMEAR: usize = 3;

/// A table whose partials are bent before it is read: two frames, of which one is written anew while the voices read the
/// other, and then they go over. Everything it needs is there from the start.
pub struct Bent {
    table: FrameTable,
    /// What stands in each of the two frames.
    holds: [State; 2],
    /// The frame it goes to, and how far it is.
    to: usize,
    mix: f32,
    room: Vec<[f32; 2]>,
    other: Vec<[f32; 2]>,
    power: Vec<f64>,
    turns: Vec<[f32; 2]>,
}

/// What a frame of a [`Bent`] was made of: its table, the position, and the two bends.
type State = (usize, f32, [(usize, f32); 2]);
const NOTHING: State = (0, -1.0, [(0, 0.0); 2]);

/// The way from one frame of a [`Bent`] to the other within a block.
#[derive(Clone, Copy)]
pub struct Way {
    from: f32,
    step: f32,
}

impl Way {
    #[inline]
    pub fn at(self, i: usize) -> f32 {
        (self.from + self.step * i as f32).clamp(0.0, 1.0)
    }
}

/// The fewest frames a [`Bent`] takes from one of its frames to the other.
const BENT_WAY: usize = 512;

impl Bent {
    /// App thread.
    pub fn new() -> Self {
        let lift = Lift {
            gains: [1.0; GROUPS],
            hold: [1.0; LEVELS],
        };
        Self {
            table: FrameTable {
                frames: 2,
                data: vec![0.0; 2 * LEVELS * STRIDE].into_boxed_slice(),
                lifts: vec![lift; 2].into_boxed_slice(),
                partials: Box::default(),
            },
            holds: [NOTHING; 2],
            to: 0,
            mix: 0.0,
            room: vec![[0.0; 2]; FRAME_LEN],
            other: vec![[0.0; 2]; FRAME_LEN],
            power: vec![0.0; TOP],
            turns: (0..FRAME_LEN / 2)
                .map(|k| {
                    let (s, c) = (TAU * k as f64 / FRAME_LEN as f64).sin_cos();
                    [c as f32, s as f32]
                })
                .collect(),
        }
    }

    /// The table to read, between its first frame and its second.
    pub fn table(&self) -> &FrameTable {
        &self.table
    }

    /// The next block of `frames`: what `source` is at `position` under `bends`. `quiet`: nothing sounds, so it is there
    /// at once.
    pub fn follow(
        &mut self,
        source: &FrameTable,
        position: f32,
        bends: [(usize, f32); 2],
        frames: usize,
        quiet: bool,
    ) -> Way {
        let wanted: State = (std::ptr::from_ref(source) as usize, position, bends);
        let goal = self.to as f32;
        if quiet {
            self.mix = goal;
            if self.holds[self.to] != wanted {
                self.write(self.to, source, wanted, LEVELS);
            }
        } else if self.mix == goal && self.holds[self.to] != wanted {
            self.to = 1 - self.to;
            self.write(self.to, source, wanted, LEVELS);
        }
        let step = 1.0 / frames.max(BENT_WAY) as f32;
        let way = Way {
            from: self.mix,
            step: if self.to == 1 { step } else { -step },
        };
        self.mix = way.at(frames);
        // The sum of the steps may stop a hair short of the end.
        if (self.mix - self.to as f32).abs() < 0.5 * step {
            self.mix = self.to as f32;
        }
        way
    }

    /// One cycle of `source` at `position` under `bends`, for the pictures (app thread).
    pub fn cycle(source: &FrameTable, position: f32, bends: [(usize, f32); 2]) -> Self {
        let mut bent = Self::new();
        bent.write(0, source, (0, position, bends), 1);
        bent.holds[1] = NOTHING;
        bent
    }

    /// Frame `frame` anew, its first `levels` versions.
    fn write(&mut self, frame: usize, source: &FrameTable, state: State, levels: usize) {
        self.holds[frame] = state;
        let table = &mut self.table;
        let (first, mix) = source.spot(state.1);
        let next = (first + 1).min(source.frames - 1);
        let of = |f: usize| &source.partials[f * TOP..(f + 1) * TOP];
        let mut top = 0;
        for (k, (a, b)) in of(first).iter().zip(of(next)).enumerate() {
            let v = [0, 1].map(|c| a[c] + (b[c] - a[c]) * mix);
            self.room[k] = v;
            if v[0].abs() + v[1].abs() > 1e-6 {
                top = k + 1;
            }
        }
        for (kind, much) in state.2 {
            if kind > 0 && much > 0.0 {
                bend_partials(
                    &mut self.room[..TOP],
                    &mut self.other[..TOP],
                    &mut top,
                    kind,
                    much,
                );
            }
        }
        // As loud as every frame is.
        let mut all = 0.0;
        for (p, v) in self.power.iter_mut().zip(&self.room) {
            *p = f64::from(v[0] * v[0] + v[1] * v[1]);
            all += 0.5 * *p;
        }
        let rms = all.sqrt();
        let gain = match rms < 1e-6 {
            true => 0.0,
            false => (f64::from(FRAME_RMS) / rms) as f32,
        };
        table.lifts[frame] = Lift::of(&self.power);
        // The real part of one turn-back is one version, its imaginary part the next.
        for level in (0..levels).step_by(2) {
            self.other.fill([0.0; 2]);
            for k in 1..=TOP >> level {
                let [a, b] = self.room[k - 1].map(|v| 0.5 * gain * v);
                // `a·cos + b·sin` of the first, and the same times i of the second.
                let (mut on, mut back) = ([a, -b], [a, b]);
                if k <= TOP >> (level + 1) {
                    on = [on[0] + b, on[1] + a];
                    back = [back[0] - b, back[1] + a];
                }
                if k == TOP {
                    self.other[k] = [2.0 * a, 0.0];
                } else {
                    self.other[k] = on;
                    self.other[FRAME_LEN - k] = back;
                }
            }
            turn_back(&mut self.other, &self.turns);
            for part in 0..2 {
                if level + part >= LEVELS {
                    break;
                }
                let at = (frame * LEVELS + level + part) * STRIDE;
                let out = &mut table.data[at..at + STRIDE];
                for (o, v) in out.iter_mut().zip(&self.other) {
                    *o = v[part];
                }
                out[FRAME_LEN] = out[0];
            }
        }
    }
}

impl Default for Bent {
    fn default() -> Self {
        Self::new()
    }
}

/// Bends the partials in `all` (the last one that sounds is the `top`th) by `kind`, `much` of the way; `other` is room.
fn bend_partials(
    all: &mut [[f32; 2]],
    other: &mut [[f32; 2]],
    top: &mut usize,
    kind: usize,
    much: f32,
) {
    let loud = |v: [f32; 2]| v[0].hypot(v[1]);
    let first = loud(all[0]);
    if kind == SMEAR {
        // Every partial as loud as chance has it, and then as its neighbours: tufts of partials.
        let reach = 3.0 * (0.5 + 2.0 * much);
        let near = (reach as usize).min(8);
        let mut weights = [0.0_f32; 9];
        for (d, w) in weights.iter_mut().enumerate().take(near + 1) {
            *w = (-0.5 * (d as f32 * 3.0 / reach).powi(2)).exp();
        }
        let sum = weights[0] + 2.0 * weights[1..].iter().sum::<f32>();
        let mut seed = 0x9E37_79B9_u32;
        for (o, v) in other.iter_mut().zip(all.iter()) {
            // Two throws added make few that are far off.
            let mut throw = || {
                seed ^= seed << 13;
                seed ^= seed >> 17;
                seed ^= seed << 5;
                seed as f32 / u32::MAX as f32 - 0.5
            };
            let chance = 5.5 * much * (throw() + throw());
            *o = [loud(*v) * chance.exp(), 0.0];
        }
        let end = (*top + near).min(all.len());
        let mix = (6.0 * much).min(1.0);
        for k in 0..end {
            let level: f32 = (k.saturating_sub(near)..=(k + near).min(all.len() - 1))
                .map(|j| other[j][0] * weights[j.abs_diff(k)])
                .sum::<f32>()
                / sum;
            let was = loud(all[k]);
            let to = was + (level - was) * mix;
            all[k] = match was > 1e-6 {
                true => all[k].map(|v| v * to / was),
                false => [0.0, to],
            };
        }
        *top = end;
    } else {
        other.fill([0.0; 2]);
        for (k, v) in all.iter().enumerate().take(*top) {
            let h = (k + 1) as f32;
            let to = match (kind, k) {
                (_, 0) => h,
                (PULL, _) => h.powf(1.0 + 0.55 * much),
                _ => h + 22.0 * much,
            };
            let (at, part) = (to as usize, to.fract());
            if at < other.len() {
                for c in 0..2 {
                    other[at - 1][c] += v[c] * (1.0 - part);
                    other[at][c] += v[c] * part;
                }
            }
        }
        all.copy_from_slice(other);
        *top = all.len();
    }
    // The key's own partial is always there, so a chord stays a chord.
    let own = loud(all[0]);
    let least = 0.4 * first;
    if own < least {
        all[0] = match own > 1e-6 {
            true => all[0].map(|v| v * least / own),
            false => [0.0, least],
        };
    }
}

/// The inverse of the Fourier transform of `all`, [`FRAME_LEN`] long, without a scale; `turns`: the first half of the turns.
fn turn_back(all: &mut [[f32; 2]], turns: &[[f32; 2]]) {
    let n = all.len();
    let bits = n.trailing_zeros();
    for i in 0..n {
        let j = i.reverse_bits() >> (usize::BITS - bits);
        if i < j {
            all.swap(i, j);
        }
    }
    let mut half = 1;
    while half < n {
        let stride = n / (2 * half);
        for block in all.chunks_exact_mut(2 * half) {
            let (a, b) = block.split_at_mut(half);
            for (k, (a, b)) in a.iter_mut().zip(b).enumerate() {
                let [c, s] = turns[k * stride];
                let t = [b[0] * c - b[1] * s, b[0] * s + b[1] * c];
                *b = [a[0] - t[0], a[1] - t[1]];
                *a = [a[0] + t[0], a[1] + t[1]];
            }
        }
        half *= 2;
    }
}

/// The frame lengths a file is tried in, longest first ([`cycles_from_samples`]).
pub const FRAME_LENGTHS: [usize; 4] = [2048, 1024, 512, 256];
/// The longest file read as one single cycle when its length fits no frame length.
const SINGLE_CYCLE_MAX: usize = 4096;

/// The share of a file a frame length may leave over (the rest is dropped) and still count as the file's frame length.
const AUTO_REST_MAX: f64 = 0.03;

/// The frame length a file of `len` points is cut by: the longest of [`FRAME_LENGTHS`] that divides it (Serum and Vital
/// tables are 2048 a frame); else the longest that makes at least two frames and leaves at most [`AUTO_REST_MAX`] of the
/// file over (an export with a few points of padding or a recording that does not end on a frame); else a short file
/// (at most [`SINGLE_CYCLE_MAX`] points) is one single cycle; else the length that leaves the least over, the longer on a tie.
fn auto_frame_len(len: usize) -> usize {
    let usable = |n: usize| len >= n;
    if let Some(n) = FRAME_LENGTHS
        .into_iter()
        .find(|&n| usable(n) && len.is_multiple_of(n))
    {
        return n;
    }
    let rest = |n: usize| (len % n) as f64 / len as f64;
    if let Some(n) = FRAME_LENGTHS
        .into_iter()
        .find(|&n| len >= 2 * n && rest(n) <= AUTO_REST_MAX)
    {
        return n;
    }
    if len <= SINGLE_CYCLE_MAX {
        return len;
    }
    FRAME_LENGTHS
        .into_iter()
        .filter(|&n| usable(n))
        .min_by(|&a, &b| rest(a).total_cmp(&rest(b)))
        .unwrap_or(FRAME_LEN)
}

/// The cycles of a wavetable file's `samples` (a mono mix), as frames of `frame_len` points, or of the length the file's
/// size suggests (`None`: see [`auto_frame_len`]). `None` for a file shorter than two points or with a value that is not a number.
pub fn cycles_from_samples(samples: &[f32], frame_len: Option<usize>) -> Option<Vec<Vec<f32>>> {
    if samples.len() < 2 || samples.iter().any(|v| !v.is_finite()) {
        return None;
    }
    let len = match frame_len {
        Some(n) => n.clamp(2, samples.len()),
        None => auto_frame_len(samples.len()),
    };
    let frames: Vec<Vec<f32>> = samples
        .chunks_exact(len)
        .take(MAX_FRAMES)
        .map(<[f32]>::to_vec)
        .collect();
    (!frames.is_empty()).then_some(frames)
}

/// `cycles` as 16-bit values, one frame after another (the song keeps a file's table this way): full scale is ±1, a value
/// past it is clipped.
pub fn quantize(cycles: &[Vec<f32>]) -> Vec<i16> {
    cycles
        .iter()
        .flatten()
        .map(|&v| (v.clamp(-1.0, 1.0) * f32::from(i16::MAX)).round() as i16)
        .collect()
}

/// [`quantize`]'s data as cycles of `frame_len` points (a rest shorter than a frame is dropped).
pub fn dequantize(data: &[i16], frame_len: usize) -> Vec<Vec<f32>> {
    data.chunks_exact(frame_len.max(2))
        .take(MAX_FRAMES)
        .map(|c| {
            c.iter()
                .map(|&v| f32::from(v) / f32::from(i16::MAX))
                .collect()
        })
        .collect()
}

/// `cycle` as [`FRAME_LEN`] points: the cycle read at evenly spaced phases, linear and wrapping. DC is not removed
/// here (the spectrum drops it).
fn resample(cycle: &[f32]) -> Vec<f64> {
    let n = cycle.len();
    (0..FRAME_LEN)
        .map(|i| {
            let x = i as f64 * n as f64 / FRAME_LEN as f64;
            let (j, frac) = (x.floor() as usize, x.fract());
            let (a, b) = (f64::from(cycle[j % n]), f64::from(cycle[(j + 1) % n]));
            a + (b - a) * frac
        })
        .collect()
}

/// The spectrum of a frame: `(re, im)` of bins 0..=1024, with the DC bin dropped.
fn spectrum(frame: &[f64]) -> (Vec<f64>, Vec<f64>) {
    let mut re = frame.to_vec();
    let mut im = vec![0.0; FRAME_LEN];
    fft(&mut re, &mut im, false);
    re.truncate(FRAME_LEN / 2 + 1);
    im.truncate(FRAME_LEN / 2 + 1);
    re[0] = 0.0;
    im[0] = 0.0;
    (re, im)
}

/// The gain that scales a frame to [`FRAME_RMS`] (Parseval on the kept bins), at most [`MAX_GAIN`]; 0 for silence.
fn loudness_gain(re: &[f64], im: &[f64]) -> f64 {
    // The frame is Σ over bins 1..=1024 of a cosine of amplitude 2|X|/N, whose power is half its square.
    let n = FRAME_LEN as f64;
    let power: f64 = (1..re.len())
        .map(|k| {
            let amp = 2.0 * (re[k] * re[k] + im[k] * im[k]).sqrt() / n;
            0.5 * amp * amp
        })
        .sum();
    let rms = power.sqrt();
    if rms < 1e-9 {
        0.0
    } else {
        (f64::from(FRAME_RMS) / rms).min(MAX_GAIN)
    }
}

/// The frame with only harmonics 1..=`top`, times `gain`, as [`FRAME_LEN`] points.
fn band_limited(re: &[f64], im: &[f64], top: usize, gain: f64) -> Vec<f32> {
    let mut r = vec![0.0; FRAME_LEN];
    let mut i = vec![0.0; FRAME_LEN];
    for k in 1..=top.min(FRAME_LEN / 2) {
        // The mirrored half makes the inverse transform real.
        r[k] = re[k];
        i[k] = im[k];
        if k < FRAME_LEN / 2 {
            r[FRAME_LEN - k] = re[k];
            i[FRAME_LEN - k] = -im[k];
        }
    }
    fft(&mut r, &mut i, true);
    let scale = gain / FRAME_LEN as f64;
    r.iter().map(|&v| (v * scale) as f32).collect()
}

/// An in-place radix-2 FFT of `re` + i·`im` (a power of two long); `inverse` without the 1/N scale.
pub(crate) fn fft(re: &mut [f64], im: &mut [f64], inverse: bool) {
    let n = re.len();
    debug_assert!(n.is_power_of_two() && im.len() == n);
    let mut j = 0;
    for i in 1..n {
        let mut bit = n >> 1;
        while j & bit != 0 {
            j ^= bit;
            bit >>= 1;
        }
        j ^= bit;
        if i < j {
            re.swap(i, j);
            im.swap(i, j);
        }
    }
    let sign = if inverse { 1.0 } else { -1.0 };
    let mut len = 2;
    while len <= n {
        let step = sign * TAU / len as f64;
        let (wr, wi) = (step.cos(), step.sin());
        for start in (0..n).step_by(len) {
            let (mut cr, mut ci) = (1.0, 0.0);
            for k in 0..len / 2 {
                let (a, b) = (start + k, start + k + len / 2);
                let (tr, ti) = (re[b] * cr - im[b] * ci, re[b] * ci + im[b] * cr);
                re[b] = re[a] - tr;
                im[b] = im[a] - ti;
                re[a] += tr;
                im[a] += ti;
                (cr, ci) = (cr * wr - ci * wi, cr * wi + ci * wr);
            }
        }
        len <<= 1;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sine(len: usize) -> Vec<f32> {
        (0..len)
            .map(|i| (TAU * i as f64 / len as f64).sin() as f32)
            .collect()
    }

    fn saw(len: usize) -> Vec<f32> {
        (0..len)
            .map(|i| 2.0 * i as f32 / len as f32 - 1.0)
            .collect()
    }

    fn rms(v: &[f32]) -> f32 {
        (v.iter().map(|x| x * x).sum::<f32>() / v.len() as f32).sqrt()
    }

    /// The magnitudes of harmonics 1.. of a stored frame version.
    fn harmonics(table: &FrameTable, frame: usize, level: usize) -> Vec<f64> {
        let mut re: Vec<f64> = table.frame(frame, level)[..FRAME_LEN]
            .iter()
            .map(|&v| f64::from(v))
            .collect();
        let mut im = vec![0.0; FRAME_LEN];
        fft(&mut re, &mut im, false);
        (1..=FRAME_LEN / 2)
            .map(|k| 2.0 * (re[k] * re[k] + im[k] * im[k]).sqrt() / FRAME_LEN as f64)
            .collect()
    }

    #[test]
    fn a_sine_frame_survives_every_band_limit_and_every_frame_has_the_same_rms() {
        let table = FrameTable::from_cycles(&[sine(600), saw(2048)]).unwrap();
        assert_eq!(table.frames(), 2);
        for frame in 0..2 {
            let fine = table.outline(frame, 2048);
            assert!(
                (rms(&fine) - FRAME_RMS).abs() < 0.01,
                "frame {frame}: {}",
                rms(&fine)
            );
        }
        // The sine has one harmonic, so even the version with only the fundamental is the same wave.
        let first = table.frame(0, 0)[..FRAME_LEN].to_vec();
        let last = table.frame(0, LEVELS - 1)[..FRAME_LEN].to_vec();
        let worst = first
            .iter()
            .zip(&last)
            .map(|(a, b)| (a - b).abs())
            .fold(0.0, f32::max);
        assert!(worst < 1e-4, "{worst}");
    }

    /// Bent partials: nothing at 0, a wave of the same loudness with the key's own partial at all amounts, and every version
    /// in its limits.
    #[test]
    fn bent_partials_start_as_none_and_keep_loudness_and_key() {
        let table = FrameTable::from_cycles(&[sine(600), saw(2048)]).unwrap();
        for kind in [PULL, SHIFT, SMEAR] {
            for much in [0.0, 0.3, 1.0] {
                let mut bent = Bent::new();
                bent.follow(&table, 1.0, [(kind, much), (0, 0.0)], 64, true);
                let of = |level: usize| bent.table().frame(bent.to, level)[..FRAME_LEN].to_vec();
                let wave = of(0);
                assert!(
                    (rms(&wave) - FRAME_RMS).abs() < 0.01,
                    "{kind} {much}: {}",
                    rms(&wave)
                );
                let plain = &table.frame(1, 0)[..FRAME_LEN];
                let off: Vec<f32> = wave.iter().zip(plain).map(|(a, b)| a - b).collect();
                assert_eq!(
                    rms(&off) < 1e-3,
                    much == 0.0,
                    "{kind} {much}: {}",
                    rms(&off)
                );
                let h = harmonics(bent.table(), bent.to, 0);
                let loudest = h.iter().copied().fold(0.0, f64::max);
                assert!(h[0] > 0.3 * loudest, "{kind} {much}");
                for level in [1, 4, 7] {
                    let h = harmonics(bent.table(), bent.to, level);
                    let limit = (FRAME_LEN / 2) >> level;
                    assert!(
                        h[limit..].iter().all(|v| *v < 1e-4),
                        "{kind} {much} {level}"
                    );
                    let full = harmonics(bent.table(), bent.to, 0);
                    assert!((h[limit / 2] - full[limit / 2]).abs() < 1e-3);
                }
            }
        }
    }

    /// It goes from one place to the next without a step.
    #[test]
    fn a_bent_table_goes_over_smoothly() {
        let table = FrameTable::from_cycles(&[sine(600), saw(2048)]).unwrap();
        let mut bent = Bent::new();
        let mut last = None;
        for k in 0..40 {
            let bends = [(PULL, k as f32 / 40.0), (0, 0.0)];
            let way = bent.follow(&table, 0.5, bends, 256, k == 0);
            for i in 0..256 {
                let v = bent.table().pair_at(3, (0, way.at(i))).read(1 << 30);
                if let Some(last) = last {
                    assert!(f32::abs(v - last) < 0.02, "{k} {i}: {last} {v}");
                }
                last = Some(v);
            }
        }
    }

    #[test]
    fn each_version_holds_no_harmonic_above_its_limit() {
        let table = FrameTable::from_cycles(&[saw(2048)]).unwrap();
        for level in 0..LEVELS {
            let limit = (FRAME_LEN / 2) >> level;
            let h = harmonics(&table, 0, level);
            let above = h[limit..].iter().cloned().fold(0.0, f64::max);
            let below = h[..limit].iter().cloned().fold(0.0, f64::max);
            assert!(
                above < 1e-4 * below.max(1e-3),
                "level {level}: {above} above {limit}"
            );
        }
        // And a saw keeps its harmonics 1/h below the limit: the fundamental is the loudest.
        let h = harmonics(&table, 0, LEVELS - 1);
        assert!(h[0] > 0.5 && h[1..].iter().all(|v| *v < 1e-4));
    }

    #[test]
    fn the_level_follows_the_pitch_and_never_lets_a_harmonic_pass_nyquist() {
        let sr = 48_000.0;
        let mut last = 0;
        for f in [20.0, 50.0, 110.0, 440.0, 1000.0, 3000.0, 8000.0, 20_000.0] {
            let level = FrameTable::level_for(f, sr);
            assert!(level >= last, "coarser with pitch: {f}");
            last = level;
            let top = ((FRAME_LEN / 2) >> level) as f32;
            assert!(
                top * f <= sr / 2.0 + f || level == LEVELS - 1,
                "{f} Hz level {level}"
            );
        }
        assert_eq!(
            FrameTable::level_for(20.0, sr),
            0,
            "a low note keeps all its harmonics"
        );
        assert_eq!(FrameTable::level_for(f32::NAN, sr), LEVELS - 1);
        assert_eq!(FrameTable::level_for(440.0, 0.0), LEVELS - 1);
    }

    #[test]
    fn the_position_blends_neighbouring_frames_smoothly() {
        let table = FrameTable::from_cycles(&[sine(2048), saw(2048), sine(2048)]).unwrap();
        let phase = 0x3000_0000_u32;
        let at = |p: f32| table.pair(0, p).read(phase);
        // On a frame the table reads that frame; halfway it is the mean of the two neighbours.
        let (a, b) = (at(0.0), at(0.5));
        assert!((at(0.25) - 0.5 * (a + b)).abs() < 1e-5);
        assert!((at(1.0) - a).abs() < 1e-5, "the last frame is a sine again");
        // A sweep of the position moves the sample in small steps (no jumps).
        let sweep: Vec<f32> = (0..=200).map(|i| at(i as f32 / 200.0)).collect();
        let jump = sweep
            .windows(2)
            .map(|w| (w[1] - w[0]).abs())
            .fold(0.0, f32::max);
        assert!(jump < 0.05, "{jump}");
        // A broken position is the first frame.
        assert_eq!(at(f32::NAN), a);
        assert_eq!(at(-3.0), a);
    }

    #[test]
    fn reading_interpolates_between_points_and_wraps_without_a_click() {
        let table = FrameTable::from_cycles(&[sine(2048)]).unwrap();
        let pair = table.pair(0, 0.0);
        // A phase ramp over a whole cycle gives a smooth sine: no step above the largest slope of the wave.
        let samples: Vec<f32> = (0..4096u64)
            .map(|i| pair.read((i * (1 << 32) / 4096) as u32))
            .collect();
        let step = samples
            .windows(2)
            .map(|w| (w[1] - w[0]).abs())
            .fold(0.0, f32::max);
        assert!(step < FRAME_RMS * 1.5 * 0.0031 * 2.0, "{step}");
        // The seam: the last phase before the turn and the first after it are neighbours.
        assert!((pair.read(u32::MAX) - pair.read(0)).abs() < 1e-3);
    }

    #[test]
    fn a_files_frames_follow_its_length_or_its_given_frame_size() {
        let wave = |n: usize| {
            (0..n)
                .map(|i| (i as f32 / n as f32).sin())
                .collect::<Vec<f32>>()
        };
        // 4 × 2048: four frames of 2048, as Serum tables are.
        let four = cycles_from_samples(&wave(4 * 2048), None).unwrap();
        assert_eq!((four.len(), four[0].len()), (4, 2048));
        // 3 × 1024 divides by 1024 only: three frames of 1024. 512 alone: one frame of 512.
        assert_eq!(cycles_from_samples(&wave(3 * 1024), None).unwrap().len(), 3);
        let one = cycles_from_samples(&wave(512), None).unwrap();
        assert_eq!((one.len(), one[0].len()), (1, 512));
        // A length that fits no frame size is one single cycle when short, and cut into 2048s when long.
        let odd = cycles_from_samples(&wave(1000), None).unwrap();
        assert_eq!((odd.len(), odd[0].len()), (1, 1000));
        // A long one is cut by the frame length that leaves the least over: 10 000 = 19 × 512 + 272 (2.7 %).
        let long = cycles_from_samples(&wave(10_000), None).unwrap();
        assert_eq!((long.len(), long[0].len()), (19, 512));
        // A file a few points past whole frames (padding) keeps its frame length: 8 × 2048 + 30.
        let padded = cycles_from_samples(&wave(8 * 2048 + 30), None).unwrap();
        assert_eq!((padded.len(), padded[0].len()), (8, 2048));
        // A long file leaves at most 3 % over by the longest frame length that does: 100 000 = 48 × 2048 + 1696 (1.7 %).
        let rough = cycles_from_samples(&wave(100_000), None).unwrap();
        assert_eq!((rough.len(), rough[0].len()), (48, 2048));
        // One that suits none (5000 = 4 × 1024 + 904, 18 %) leaves the least over: 256 × 19 + 136.
        let none = cycles_from_samples(&wave(5000), None).unwrap();
        assert_eq!(none[0].len(), 256);
        // A given size cuts the file by it (the rest dropped), and never past the file.
        assert_eq!(
            cycles_from_samples(&wave(2500), Some(500)).unwrap().len(),
            5
        );
        assert_eq!(
            cycles_from_samples(&wave(100), Some(4096)).unwrap().len(),
            1
        );
        // Too many frames are cut at the table's limit; bad files make none.
        assert_eq!(
            cycles_from_samples(&wave(300 * 256), Some(256))
                .unwrap()
                .len(),
            MAX_FRAMES
        );
        assert!(cycles_from_samples(&[0.5], None).is_none());
        assert!(cycles_from_samples(&[0.0, f32::NAN, 0.1], None).is_none());
        assert!(cycles_from_samples(&[], None).is_none());
        // Whatever comes out builds into a table.
        assert!(
            FrameTable::from_cycles(&four).is_some() && FrameTable::from_cycles(&odd).is_some()
        );
    }

    #[test]
    fn quantizing_keeps_a_table_to_16_bits_and_clips_past_full_scale() {
        let cycles = vec![vec![0.0, 0.5, -0.5, 1.0], vec![2.0, -3.0, 0.25, -1.0]];
        let data = quantize(&cycles);
        assert_eq!(data.len(), 8);
        let back = dequantize(&data, 4);
        assert_eq!(back.len(), 2);
        let worst = cycles
            .iter()
            .flatten()
            .zip(back.iter().flatten())
            .map(|(a, b)| (a.clamp(-1.0, 1.0) - b).abs())
            .fold(0.0, f32::max);
        assert!(worst < 1e-4, "{worst}");
        // A rest shorter than a frame is dropped.
        assert_eq!(dequantize(&data[..7], 4).len(), 1);
        assert!(dequantize(&[], 4).is_empty());
    }

    #[test]
    fn bad_sources_make_no_table_and_extra_frames_are_cut() {
        assert!(FrameTable::from_cycles(&[]).is_none());
        assert!(FrameTable::from_cycles(&[vec![1.0]]).is_none());
        assert!(FrameTable::from_cycles(&[vec![0.0, f32::NAN, 0.5]]).is_none());
        let many: Vec<Vec<f32>> = (0..MAX_FRAMES + 40).map(|_| sine(64)).collect();
        assert_eq!(FrameTable::from_cycles(&many).unwrap().frames(), MAX_FRAMES);
        // A silent frame stays silent and finite.
        let table = FrameTable::from_cycles(&[vec![0.0; 128]]).unwrap();
        assert!(table.outline(0, 64).iter().all(|v| *v == 0.0));
    }
}
