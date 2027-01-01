//! A draft of the new limiter: loud without pumping. Nothing of the app uses it yet.
//!
//! The sound is driven, its quiet parts are lifted (BODY), then three stages keep it under the ceiling, each with the
//! work it does best: a limiter that looks ahead and lets go in two speeds, lows and the rest apart (LOW), down to a
//! few dB over the ceiling; a soft clipper, four times oversampled, for the short peaks left; and a last limiter on
//! the peaks between the samples. The style says how the first two share it.
use honeydew_audio::halfband::{HalfBand, down_all, up_all};

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Style {
    /// Only the limiter: as it was, and louder.
    Clean,
    /// The strikes go on through to the clipper: drums stay hard.
    Punch,
    /// A round curve under everything: thick and smooth.
    Warm,
    /// Nearly all by the clipper: as loud as it gets.
    Hard,
}

#[derive(Clone, Copy)]
pub struct Sound {
    /// dB of drive.
    pub loud: f32,
    /// 0..1: how much the quiet parts come up.
    pub body: f32,
    /// 0..1: how far the lows are held by themselves.
    pub low: f32,
    /// 0..1: how slowly it lets go.
    pub release: f32,
    /// dB.
    pub ceiling: f32,
    pub style: Style,
}

/// How a style shares it out: dB over the ceiling the first limiter leaves, how soon the strikes are held (ms), where
/// the clipper's curve begins (of the ceiling).
fn share(style: Style) -> (f32, f32, f32) {
    match style {
        Style::Clean => (-0.35, 0.0, 0.97),
        Style::Punch => (1.5, 6.0, 0.72),
        Style::Warm => (2.5, 2.0, 0.35),
        Style::Hard => (6.0, 0.0, 0.85),
    }
}

fn gain(db: f32) -> f32 {
    10f32.powf(db * 0.05)
}

fn db(x: f32) -> f32 {
    20.0 * x.max(1e-9).log10()
}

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
}

struct Delay {
    ring: Vec<[f32; 2]>,
    at: usize,
}

impl Delay {
    fn new(n: usize) -> Self {
        Self {
            ring: vec![[0.0; 2]; n.max(1)],
            at: 0,
        }
    }
    fn push(&mut self, x: [f32; 2]) -> [f32; 2] {
        let out = std::mem::replace(&mut self.ring[self.at], x);
        self.at = (self.at + 1) % self.ring.len();
        out
    }
}

/// How far a peak is held down, in dB: at once over its look ahead, and let go in two speeds: what was short fast, what
/// stays loud slowly, so that the level neither dips after a strike nor trembles within a low tone.
struct Hold {
    largest: Largest,
    means: [Mean; 2],
    fast: f32,
    slow: f32,
    fall: [f32; 2],
    rise: f32,
    strike: f32,
    held: f32,
}

impl Hold {
    /// `stay`: so many frames it holds before it lets go, half a turn of a low tone: nothing trembles within it.
    fn new(fs: f32, ahead: usize, stay: usize, release: f32, strike_ms: f32, scale: f32) -> Self {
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
            strike: if strike_ms > 0.0 {
                1.0 - pole(strike_ms)
            } else {
                1.0
            },
            held: 0.0,
        }
    }
    /// `over`: how far the sound is over the limit now, in dB. The result belongs to the sound `ahead` frames ago.
    fn push(&mut self, over: f32) -> f32 {
        let top = self.largest.push(over.max(0.0));
        self.slow = if top > self.slow {
            self.slow + (0.75 * top - self.slow).max(0.0) * self.rise
        } else {
            self.slow * self.fall[1]
        };
        self.fast = top.max(self.fast * self.fall[0]);
        let to = self.fast.max(self.slow);
        // A strike slips through before the limiter has it: the clipper takes what is over.
        self.held += (to - self.held) * if to > self.held { self.strike } else { 1.0 };
        let once = self.means[0].push(self.held);
        self.means[1].push(once)
    }
}

/// A Linkwitz-Riley crossover of the fourth order, one channel.
#[derive(Default, Clone, Copy)]
struct Split {
    z: [[f32; 2]; 4],
}

impl Split {
    fn run(&mut self, x: f32, g: f32) -> (f32, f32) {
        let k = std::f32::consts::SQRT_2;
        let a = 1.0 / (1.0 + g * (g + k));
        let svf = |x: f32, z: &mut [f32; 2]| {
            let v3 = x - z[1];
            let v1 = a * (z[0] + g * v3);
            let v2 = z[1] + g * v1;
            *z = [2.0 * v1 - z[0], 2.0 * v2 - z[1]];
            (v2, x - k * v1 - v2)
        };
        let (l, h) = svf(x, &mut self.z[0]);
        let low = svf(l, &mut self.z[1]).0;
        let high = svf(h, &mut self.z[2]).1;
        (low, high)
    }
}

/// What it did this frame, in dB, for the picture.
#[derive(Default, Clone, Copy)]
pub struct Work {
    pub held: f32,
    pub clipped: f32,
}

pub struct Maximizer {
    s: Sound,
    fs: f32,
    drive: f32,
    top: f32,
    knee: f32,
    limit: f32,
    split: [Split; 2],
    g: f32,
    holds: [Hold; 2],
    delay: [Delay; 2],
    up: [[HalfBand; 2]; 2],
    down: [[HalfBand; 2]; 2],
    peek: [[HalfBand; 2]; 2],
    last: Hold,
    late: Delay,
    level: [f32; 2],
    lift: f32,
    pub work: Work,
}

impl Maximizer {
    pub fn new(fs: f32, s: Sound) -> Self {
        let (over, strike, knee) = share(s.style);
        let ahead = (0.004 * fs) as usize;
        let short = (0.0012 * fs) as usize;
        let hold =
            |scale, stay: f32| Hold::new(fs, ahead, (stay * fs) as usize, s.release, strike, scale);
        Self {
            s,
            fs,
            drive: gain(s.loud),
            top: gain(s.ceiling),
            knee,
            limit: over,
            split: Default::default(),
            g: (std::f32::consts::PI * 130.0 / fs).tan(),
            holds: [hold(1.6, 0.011), hold(1.0, 0.002)],
            delay: [Delay::new(ahead), Delay::new(ahead)],
            up: std::array::from_fn(|_| [HalfBand::new(), HalfBand::new()]),
            down: std::array::from_fn(|_| [HalfBand::new(), HalfBand::new()]),
            peek: std::array::from_fn(|_| [HalfBand::new(), HalfBand::new()]),
            last: Hold::new(fs, short, 0, 0.0, 0.0, 1.0),
            // The peaks between the samples are known as late as the half bands are.
            late: Delay::new(short + LATE),
            level: [0.0; 2],
            lift: 0.0,
            work: Work::default(),
        }
    }

    /// Straight up to the knee, then round up to the ceiling, which is 1 here.
    fn curve(&self, x: f32) -> f32 {
        let (a, k) = (x.abs(), self.knee);
        if a <= k {
            return x;
        }
        let t = (a - k) / (1.0 - k);
        (k + (1.0 - k) * t.tanh()).copysign(x)
    }

    pub fn frame(&mut self, l: f32, r: f32) -> (f32, f32) {
        // From here on the ceiling is 1.
        let d = self.drive / self.top;
        let mut x = [l * d, r * d];
        if self.s.body > 0.0 {
            // What is quieter than it has just been comes up towards it, a room, a tail, a groove between the strikes;
            // silence stays silent.
            let p = (x[0] * x[0] + x[1] * x[1]) * 0.5;
            let pole = |ms: f32| 1.0 - (-1000.0 / (ms * self.fs)).exp();
            self.level[0] += (p - self.level[0]) * pole(if p > self.level[0] { 3.0 } else { 25.0 });
            let now = self.level[0];
            self.level[1] +=
                (now - self.level[1]) * pole(if now > self.level[1] { 15.0 } else { 1500.0 });
            let ratio = 10.0 * ((self.level[1] + 1e-9) / (now + 1e-9)).log10();
            let want =
                (0.75 * (ratio - 1.0)).clamp(0.0, 12.0) * ((48.0 - ratio) / 12.0).clamp(0.0, 1.0);
            self.lift += (want - self.lift) * pole(if want < self.lift { 2.0 } else { 20.0 });
            let g = gain(self.lift * self.s.body);
            x = x.map(|v| v * g);
        }
        let mut parts = [[0.0; 2]; 2];
        for c in 0..2 {
            let (low, high) = self.split[c].run(x[c], self.g);
            (parts[0][c], parts[1][c]) = (low, high);
        }
        // Apart, each has nearly all the room for itself; what both are together over it the stages after take.
        let peak = |p: [f32; 2]| p[0].abs().max(p[1].abs());
        let whole = db(peak([parts[0][0] + parts[1][0], parts[0][1] + parts[1][1]])) - self.limit;
        let k = self.s.low;
        let mut out = [0.0; 2];
        let mut most = 0.0f32;
        for (b, room) in [(0, 1.5), (1, 1.0)] {
            let own = db(peak(parts[b])) + room - self.limit;
            let held = self.holds[b].push(whole + (own.min(whole) - whole) * k);
            let g = gain(-held);
            most = most.max(held);
            let late = self.delay[b].push(parts[b]);
            out = [out[0] + late[0] * g, out[1] + late[1] * g];
        }
        // The clipper, four times as fast.
        let (mut before, mut after) = (0.0f32, 0.0f32);
        for (c, v) in out.iter_mut().enumerate() {
            let mut fast = [0.0; 4];
            fast[0] = *v;
            up_all(&mut self.up[c], &mut fast);
            for x in &mut fast {
                before = before.max(x.abs());
                *x = self.curve(*x);
                after = after.max(x.abs());
            }
            *v = down_all(&mut self.down[c], &mut fast);
        }
        // The last one sees the peaks between the samples.
        let mut top = peak(out);
        for (c, &v) in out.iter().enumerate() {
            let mut fast = [0.0; 4];
            fast[0] = v;
            up_all(&mut self.peek[c], &mut fast);
            top = fast.iter().fold(top, |t, v| t.max(v.abs()));
        }
        let held = self.last.push(db(top) + 0.05);
        let g = gain(-held) * self.top;
        let late = self.late.push(out);
        self.work = Work {
            held: most + held,
            clipped: db(before.max(1e-6)) - db(after.max(1e-6)),
        };
        (late[0] * g, late[1] * g)
    }
}

/// Half of what the two half bands are late, in frames, roughly: the last limiter's look ahead is longer.
const LATE: usize = 8;
