//! What [Limiter One](super) is put together of. Nothing here allocates once it is made.

use crate::biquad::flush;

/// The largest of the last `n` values, a frame at a time.
struct Largest {
    ring: Vec<(u32, f32)>,
    from: usize,
    len: usize,
    n: u32,
    now: u32,
}

impl Largest {
    fn new(n: usize) -> Self {
        Self {
            ring: vec![(0, 0.0); n + 1],
            from: 0,
            len: 0,
            n: n as u32,
            now: 0,
        }
    }
    fn push(&mut self, x: f32) -> f32 {
        let size = self.ring.len();
        while self.len > 0 && self.ring[(self.from + self.len - 1) % size].1 <= x {
            self.len -= 1;
        }
        self.ring[(self.from + self.len) % size] = (self.now, x);
        self.len += 1;
        if self.now.wrapping_sub(self.ring[self.from].0) >= self.n {
            self.from = (self.from + 1) % size;
            self.len -= 1;
        }
        self.now = self.now.wrapping_add(1);
        self.ring[self.from].1
    }
    fn reset(&mut self) {
        (self.from, self.len, self.now) = (0, 0, 0);
    }
}

/// The mean of the last `n` values.
struct Mean {
    ring: Vec<f32>,
    at: usize,
    sum: f64,
}

impl Mean {
    fn new(n: usize) -> Self {
        Self {
            ring: vec![0.0; n.max(1)],
            at: 0,
            sum: 0.0,
        }
    }
    fn push(&mut self, x: f32) -> f32 {
        self.sum += f64::from(x) - f64::from(self.ring[self.at]);
        self.ring[self.at] = x;
        self.at = (self.at + 1) % self.ring.len();
        (self.sum / self.ring.len() as f64) as f32
    }
    fn reset(&mut self) {
        self.ring.fill(0.0);
        (self.at, self.sum) = (0, 0.0);
    }
}

pub(super) struct Delay {
    ring: Vec<[f32; 2]>,
    at: usize,
}

impl Delay {
    pub(super) fn new(n: usize) -> Self {
        Self {
            ring: vec![[0.0; 2]; n.max(1)],
            at: 0,
        }
    }
    pub(super) fn push(&mut self, x: [f32; 2]) -> [f32; 2] {
        let out = std::mem::replace(&mut self.ring[self.at], x);
        self.at = (self.at + 1) % self.ring.len();
        out
    }
    pub(super) fn reset(&mut self) {
        self.ring.fill([0.0; 2]);
    }
    /// How late it makes a sound.
    pub(super) fn len(&self) -> usize {
        self.ring.len()
    }
}

/// How far a peak is held down, in dB: at once over its look ahead, and let go in two speeds: what was short fast, what
/// stays loud slowly, so that the level neither dips after a strike nor trembles within a low tone.
pub(super) struct Hold {
    largest: Largest,
    means: [Mean; 2],
    fast: f32,
    slow: f32,
    fall: [f32; 2],
    rise: f32,
    held: f32,
}

impl Hold {
    /// `stay`: so many frames it holds before it lets go, half a turn of a low tone: nothing trembles within it.
    /// `release`: how slowly it lets go, 0..1.
    pub(super) fn new(fs: f32, ahead: usize, stay: usize, release: f32, scale: f32) -> Self {
        let pole = |ms: f32| (-1000.0 / (ms * fs)).exp();
        let half = ahead / 2;
        Self {
            largest: Largest::new(ahead + stay),
            means: [Mean::new(half), Mean::new(ahead - half)],
            fast: 0.0,
            slow: 0.0,
            fall: [
                pole(scale * 18.0 * 10f32.powf(1.2 * release)),
                pole(scale * 160.0 * 10f32.powf(1.1 * release)),
            ],
            rise: 1.0 - pole(60.0),
            held: 0.0,
        }
    }

    pub(super) fn reset(&mut self) {
        self.largest.reset();
        self.means.iter_mut().for_each(Mean::reset);
        (self.fast, self.slow, self.held) = (0.0, 0.0, 0.0);
    }

    /// `over`: how far the sound is over the limit now, in dB; `strike`: how much of the way down it goes a frame. The
    /// result belongs to the sound `ahead` frames ago.
    pub(super) fn push(&mut self, over: f32, strike: f32) -> f32 {
        let top = self.largest.push(over.max(0.0));
        self.slow = if top > self.slow {
            self.slow + (0.75 * top - self.slow).max(0.0) * self.rise
        } else {
            flush(self.slow * self.fall[1])
        };
        self.fast = flush(top.max(self.fast * self.fall[0]));
        let to = self.fast.max(self.slow);
        // A strike slips through before the limiter has it: the clipper takes what is over.
        self.held += (to - self.held) * if to > self.held { strike } else { 1.0 };
        let once = self.means[0].push(self.held);
        self.means[1].push(once)
    }
}

/// A Linkwitz-Riley crossover of the fourth order, one channel.
#[derive(Default, Clone, Copy)]
pub(super) struct Split {
    z: [[f32; 2]; 4],
}

impl Split {
    pub(super) fn run(&mut self, x: f32, g: f32) -> (f32, f32) {
        let k = std::f32::consts::SQRT_2;
        let a = 1.0 / (1.0 + g * (g + k));
        let svf = |x: f32, z: &mut [f32; 2]| {
            let v3 = x - z[1];
            let v1 = a * (z[0] + g * v3);
            let v2 = z[1] + g * v1;
            *z = [flush(2.0 * v1 - z[0]), flush(2.0 * v2 - z[1])];
            (v2, x - k * v1 - v2)
        };
        let (l, h) = svf(x, &mut self.z[0]);
        let low = svf(l, &mut self.z[1]).0;
        let high = svf(h, &mut self.z[2]).1;
        (low, high)
    }
}
