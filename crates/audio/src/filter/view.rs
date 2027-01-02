//! What the FILTER's window shows of the sound: how loud it is over the pitches as it comes in and as it goes out.
//!
//! Only while a window says it is looking ([`look`]): a filter nobody sees listens to nothing.

use std::f32::consts::TAU;
use std::sync::atomic::{AtomicU32, Ordering::Relaxed};

/// The bands from 20 Hz to 20 kHz, fifty to an octave.
pub const BANDS: usize = 504;
/// The octaves the cut-off is moved by, then per band what comes in and goes out, both in one number, then where the
/// envelope is.
pub(crate) const LEN: usize = 2 + BANDS;
pub(crate) const PLACE: usize = 1 + BANDS;

/// Below this a band shows nothing (dB, a full wave is 0). So low that what a window lifts with TILT comes up from under
/// its floor and does not jump in from nothing (owner, 2.1.).
pub const QUIET: f32 = -120.0;
/// A level's steps, 12 bits of the 24 a number holds.
const STEPS: f32 = 4095.0;
const LOUDEST: f32 = 30.0;

const SIZE: usize = 4096;
const HOP: usize = 1024;
/// Of how many hops the small windows get one.
const SELDOM: usize = 4;
/// How fast a band falls (dB a second).
const FALL: f32 = 60.0;

/// Whether somebody looks at a window, for what works nothing out while nobody does.
pub(crate) struct Look {
    looks: u32,
    left: usize,
    since: usize,
    long: usize,
}

impl Look {
    pub(crate) fn new(sample_rate: f32) -> Self {
        Self {
            looks: LOOKS.load(Relaxed),
            left: 0,
            since: HOP,
            long: (0.5 * sample_rate) as usize,
        }
    }

    /// A frame went by.
    pub(crate) fn frame(&mut self) -> bool {
        self.since += 1;
        if self.since >= HOP {
            self.since = 0;
            let looks = LOOKS.load(Relaxed);
            if looks != self.looks {
                (self.looks, self.left) = (looks, self.long);
            }
        }
        self.left = self.left.saturating_sub(1);
        self.left > 0
    }
}

/// Goes up with every look.
static LOOKS: AtomicU32 = AtomicU32::new(0);

/// The same for small windows that show many tracks at once ([`look_from_afar`]).
static AFAR: AtomicU32 = AtomicU32::new(0);

/// Small windows over many tracks are open in this frame: those that [show them](Ear::also_afar) listen, but only now and
/// then, so that a mixer full of them costs little.
pub fn look_from_afar() {
    AFAR.fetch_add(1, Relaxed);
}

/// A window is open in this frame.
pub fn look() {
    LOOKS.fetch_add(1, Relaxed);
}

/// The pitch of band `i`'s middle in Hz.
pub fn band_hz(i: f32) -> f32 {
    20.0 * 1000.0_f32.powf((i + 0.5) / BANDS as f32)
}

pub(crate) struct Ear {
    sample_rate: f32,
    ring: Vec<[f32; 2]>,
    at: usize,
    since: usize,
    /// The last look seen, and the frames it is still good for.
    looks: u32,
    awake: usize,
    /// The same of the small windows, for an ear that hears for them; and the hops it lets pass for those.
    afar: Option<(u32, usize)>,
    passed: usize,
    work: Vec<[f32; 2]>,
    window: Vec<f32>,
    turns: Vec<[f32; 2]>,
    levels: Vec<[f32; 2]>,
    /// How fast a band falls, dB a second.
    pub(crate) fall: f32,
}

impl Ear {
    pub(crate) fn new(sample_rate: f32) -> Self {
        Self {
            sample_rate,
            ring: vec![[0.0; 2]; SIZE],
            at: 0,
            since: 0,
            looks: LOOKS.load(Relaxed),
            awake: 0,
            afar: None,
            passed: 0,
            work: vec![[0.0; 2]; SIZE],
            // Hann, scaled so that a full wave is 1.
            window: (0..SIZE)
                .map(|i| (1.0 - (TAU * i as f32 / SIZE as f32).cos()) * 2.0 / SIZE as f32)
                .collect(),
            turns: (0..SIZE / 2)
                .map(|i| (TAU * i as f32 / SIZE as f32).sin_cos())
                .map(|(s, c)| [c, -s])
                .collect(),
            levels: vec![[QUIET; 2]; BANDS],
            fall: FALL,
        }
    }

    /// It hears for the small windows too.
    pub(crate) fn also_afar(mut self) -> Self {
        self.afar = Some((AFAR.load(Relaxed), 0));
        self
    }

    /// Whether the effect's own window is looked at.
    pub(crate) fn awake(&self) -> bool {
        self.awake > 0
    }

    pub(crate) fn reset(&mut self) {
        self.ring.fill([0.0; 2]);
        self.levels.fill([QUIET; 2]);
    }

    pub(crate) fn frame(&mut self, slab: &mut [f32], input: (f32, f32), output: (f32, f32)) {
        self.since += 1;
        if self.since >= HOP {
            self.since = 0;
            let looks = LOOKS.load(Relaxed);
            if looks != self.looks {
                (self.looks, self.awake) = (looks, (0.5 * self.sample_rate) as usize);
            }
            if let Some((seen, left)) = &mut self.afar {
                let looks = AFAR.load(Relaxed);
                if looks != *seen {
                    (*seen, *left) = (looks, (0.5 * self.sample_rate) as usize);
                }
            }
            let afar = self.afar.map_or(0, |a| a.1);
            if self.awake > 0 || afar > 0 {
                self.passed += 1;
                if self.awake > 0 || self.passed >= SELDOM {
                    let hops = std::mem::take(&mut self.passed);
                    self.listen(slab, hops);
                }
                self.awake = self.awake.saturating_sub(HOP);
                let afar = afar.saturating_sub(HOP);
                if let Some(a) = &mut self.afar {
                    a.1 = afar;
                }
                if self.awake == 0 && afar == 0 {
                    self.reset();
                    slab[1..PLACE].fill(0.0);
                }
            }
        }
        if self.awake > 0 || self.afar.is_some_and(|a| a.1 > 0) {
            self.ring[self.at] = [0.5 * (input.0 + input.1), 0.5 * (output.0 + output.1)];
            self.at = (self.at + 1) % SIZE;
        }
    }

    /// `hops`: how many went by since the last time.
    fn listen(&mut self, slab: &mut [f32], hops: usize) {
        let bits = SIZE.trailing_zeros();
        let mut heard = 0.0_f32;
        for i in 0..SIZE {
            let [a, b] = self.ring[(self.at + i) % SIZE];
            heard = heard.max(a.abs()).max(b.abs());
            let w = self.window[i];
            self.work[i.reverse_bits() >> (usize::BITS - bits)] = [a * w, b * w];
        }
        let fall = self.fall * (hops * HOP) as f32 / self.sample_rate;
        if heard < 1e-5 {
            for level in self.levels.as_flattened_mut() {
                *level = (*level - fall).max(QUIET);
            }
        } else {
            self.transform();
            let step = self.sample_rate / SIZE as f32;
            let mut last = band_hz(-1.0) / step;
            for (i, shown) in self.levels.iter_mut().enumerate() {
                let here = band_hz(i as f32) / step;
                // The loudest of the bins a band covers; where it covers less than one, what lies between two.
                let (lo, hi) = (0.5 * (last + here), here + 0.5 * (here - last));
                last = here;
                let mut now = [QUIET; 2];
                let mut hear = |at: [f32; 2]| now = [now[0].max(at[0]), now[1].max(at[1])];
                let (a, b) = (here as usize, here.fract());
                let (x, y) = (bin(&self.work, a), bin(&self.work, a + 1));
                hear([x[0] + (y[0] - x[0]) * b, x[1] + (y[1] - x[1]) * b]);
                for k in lo.ceil() as usize..=(hi as usize).min(SIZE / 2 - 1) {
                    hear(bin(&self.work, k));
                }
                for (shown, now) in shown.iter_mut().zip(now) {
                    *shown = now.max(*shown - fall);
                }
            }
        }
        for (out, [a, b]) in slab[1..PLACE].iter_mut().zip(&self.levels) {
            let step = |v: f32| {
                ((v - QUIET) / (LOUDEST - QUIET) * STEPS)
                    .round()
                    .clamp(0.0, STEPS)
            };
            *out = step(*a) * (STEPS + 1.0) + step(*b);
        }
    }

    fn transform(&mut self) {
        let mut half = 1;
        while half < SIZE {
            let stride = SIZE / 2 / half;
            for block in self.work.chunks_exact_mut(2 * half) {
                let (low, high) = block.split_at_mut(half);
                for (k, (a, b)) in low.iter_mut().zip(high).enumerate() {
                    let [c, s] = self.turns[k * stride];
                    let t = [b[0] * c - b[1] * s, b[0] * s + b[1] * c];
                    *b = [a[0] - t[0], a[1] - t[1]];
                    *a = [a[0] + t[0], a[1] + t[1]];
                }
            }
            half *= 2;
        }
    }
}

/// The two signals' levels in bin `k` in dB: they went in as one complex signal, and come apart by its mirror image.
fn bin(work: &[[f32; 2]], k: usize) -> [f32; 2] {
    let k = k.clamp(1, SIZE / 2 - 1);
    let ([a, b], [c, d]) = (work[k], work[SIZE - k]);
    let one = (a + c).powi(2) + (b - d).powi(2);
    let two = (b + d).powi(2) + (a - c).powi(2);
    [one, two].map(|v| 10.0 * (0.25 * v).max(1e-12).log10())
}

/// A window's picture of the sound.
pub struct Heard {
    /// How many octaves the cut-off is moved by.
    pub octaves: f32,
    /// Where the envelope is ([`crate::wavetable_osc::envelope_place`]).
    pub place: Option<f32>,
    /// Per band what comes in and goes out, dB.
    pub levels: Vec<[f32; 2]>,
}

/// Reads a module's published numbers; `None` for another module's.
pub fn heard(slab: &[f32]) -> Option<Heard> {
    (slab.len() == LEN).then(|| {
        let db = |v: f32| QUIET + v / STEPS * (LOUDEST - QUIET);
        let split = |v: &f32| [db((v / (STEPS + 1.0)).floor()), db(v % (STEPS + 1.0))];
        Heard {
            octaves: slab[0],
            place: Some(slab[PLACE]).filter(|p| *p > 0.0),
            levels: slab[1..PLACE].iter().map(split).collect(),
        }
    })
}
