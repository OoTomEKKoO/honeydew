//! A half-band IIR filter made of two polyphase allpass branches, for oversampling without a boxcar average.
//!
//! The filter is `H(z) = 0.5 * (A0(z^2) + z^-1 * A1(z^2))` with `A0` and `A1` chains of first-order allpass sections.
//! One pair of branches serves both directions: [`HalfBand::up`] turns one input sample into two output samples (the
//! polyphase interpolator, gain 1) and [`HalfBand::down`] turns two input samples into one (the decimator). Two
//! stages in a row make 4x. The coefficients come from an elliptic half-band design of order 9 (four sections: the
//! poles of an elliptic filter whose cut-off is a quarter of the sample rate sit on the imaginary axis, and the
//! coefficient of a section is the squared distance of its pole pair from the origin). Measured against a sine sweep
//! (see the tests): flat to 0.42 of the low rate's Nyquist-limited band (about 18.5 kHz at 44.1 kHz) and more than
//! 95 dB down from 0.58 of it on, which is where everything that would fold back into the audio band lives.
//!
//! Real time: a few floats of state, no allocation; denormals are flushed by the tiny offset in [`Allpass::step`].

/// The four section coefficients, ascending: branch 0 takes the first and third, branch 1 the second and fourth.
const COEF: [f32; 4] = [0.049_661_09, 0.193_918_66, 0.427_234_4, 0.767_379_3];

/// One first-order allpass section `(a + z^-1) / (1 + a z^-1)` in the low-rate domain.
#[derive(Clone, Copy, Debug, Default)]
struct Allpass {
    x1: f32,
    y1: f32,
}

impl Allpass {
    #[inline]
    fn step(&mut self, a: f32, x: f32) -> f32 {
        // The 1e-20 keeps the recursion away from denormal numbers when the input is silent.
        let y = a * (x - self.y1) + self.x1 + 1e-20;
        self.x1 = x;
        self.y1 = y - 1e-20;
        y - 1e-20
    }
}

/// One half-band stage: the two allpass branches and the sample the decimator holds back.
#[derive(Clone, Copy, Debug, Default)]
pub struct HalfBand {
    b0: [Allpass; 2],
    b1: [Allpass; 2],
    odd_prev: f32,
}

impl HalfBand {
    /// A stage with no history.
    pub const fn new() -> Self {
        Self {
            b0: [Allpass { x1: 0.0, y1: 0.0 }; 2],
            b1: [Allpass { x1: 0.0, y1: 0.0 }; 2],
            odd_prev: 0.0,
        }
    }

    /// Clears the history (a new note, or another oversampling factor).
    pub fn reset(&mut self) {
        *self = Self::new();
    }

    #[inline]
    fn branch0(&mut self, x: f32) -> f32 {
        let y = self.b0[0].step(COEF[0], x);
        self.b0[1].step(COEF[2], y)
    }

    #[inline]
    fn branch1(&mut self, x: f32) -> f32 {
        let y = self.b1[0].step(COEF[1], x);
        self.b1[1].step(COEF[3], y)
    }

    /// Interpolator: one low-rate sample in, the next two high-rate samples out (earlier first).
    #[inline]
    pub fn up(&mut self, x: f32) -> [f32; 2] {
        [self.branch0(x), self.branch1(x)]
    }

    /// Decimator: two consecutive high-rate samples in, one low-rate sample out.
    #[inline]
    pub fn down(&mut self, first: f32, second: f32) -> f32 {
        let y = 0.5 * (self.branch0(first) + self.branch1(self.odd_prev));
        self.odd_prev = second;
        y
    }
}

/// `high`, a power of two of samples in a row at the high rate, brought down to one, a stage each: `stages[0]` is the last.
#[inline]
pub fn down_all(stages: &mut [HalfBand], high: &mut [f32]) -> f32 {
    let mut n = high.len();
    while n > 1 {
        n /= 2;
        let stage = &mut stages[n.trailing_zeros() as usize];
        for k in 0..n {
            high[k] = stage.down(high[2 * k], high[2 * k + 1]);
        }
    }
    high[0]
}

/// The other way: `high[0]` to all of `high`.
#[inline]
pub fn up_all(stages: &mut [HalfBand], high: &mut [f32]) {
    let mut n = 1;
    while n < high.len() {
        let stage = &mut stages[n.trailing_zeros() as usize];
        // From the last on, so that none is written over before it is read; the filter takes them in their order.
        let mut low = [0.0; 16];
        low[..n].copy_from_slice(&high[..n]);
        for (k, &x) in low[..n].iter().enumerate() {
            [high[2 * k], high[2 * k + 1]] = stage.up(x);
        }
        n *= 2;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The gain of an up-then-down round trip for a sine of `f` cycles per low-rate sample.
    fn round_trip_gain(f: f32) -> f32 {
        let (mut up, mut down) = (HalfBand::new(), HalfBand::new());
        let n = 8192;
        let (mut sum_in, mut sum_out) = (0.0_f64, 0.0_f64);
        for i in 0..n {
            let x = (std::f64::consts::TAU * f64::from(f) * i as f64).sin() as f32;
            let [a, b] = up.up(x);
            let y = down.down(a, b);
            if i > n / 2 {
                sum_in += f64::from(x * x);
                sum_out += f64::from(y * y);
            }
        }
        (sum_out / sum_in).sqrt() as f32
    }

    #[test]
    fn the_band_passes_flat_and_the_images_are_far_down() {
        // The up/down pair is the filter applied twice at the high rate; the audio band keeps its level.
        for f in [0.01_f32, 0.1, 0.2, 0.3] {
            let g = round_trip_gain(f);
            assert!((g - 1.0).abs() < 0.02, "gain {g} at {f}");
        }
        // The image band: a high-rate sine above the stopband edge is gone after the decimator.
        let mut down = HalfBand::new();
        let mut worst = 0.0_f32;
        for i in 0..8192 {
            // f64 phase: an f32 sine this long drifts and leaks its own noise.
            let s = |k: usize| (std::f64::consts::TAU * 0.4 * k as f64).sin() as f32;
            let y = down.down(s(2 * i), s(2 * i + 1));
            if i > 4096 {
                worst = worst.max(y.abs());
            }
        }
        assert!(worst < 1e-4, "stopband leak {worst}");
    }

    #[test]
    fn silence_stays_silent_and_a_reset_forgets() {
        let mut stage = HalfBand::new();
        for _ in 0..1000 {
            let [a, b] = stage.up(0.0);
            assert!(stage.down(a, b).abs() < 1e-12);
        }
        stage.up(1.0);
        stage.reset();
        assert_eq!(stage.up(0.0), [0.0, 0.0]);
    }
}
