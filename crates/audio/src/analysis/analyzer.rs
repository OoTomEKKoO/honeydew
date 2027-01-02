//! What the Analyzer's window shows ([`crate::analyzer`]): of its five pages only the one in sight is worked out, and only
//! while somebody looks; the loudness alone goes on, which costs next to nothing, so that LEVEL knows what has been.
//!
//! - SPECTRUM and STEREO are the ear of the other windows ([`crate::filter::view`]): the track and the one it is held
//!   against, or its middle and its sides.
//! - PHASE and SCOPE are written along the song's beats, each turn over the one before, so that the picture stands still:
//!   [`COLUMNS`] of them over the span that is seen. Stopped, time goes on as if it played.
//! - LEVEL: an entry each 0.1 s of the loudness of 0.4 s and of 3 s (BS.1770), the highest point, also between the samples,
//!   the average and the peak.

use super::Detector;
use crate::analyzer as a;
use crate::biquad::flush;
use crate::filter::view::{Ear, Look};
use crate::{ProcessContext, filter::view};

/// The columns of PHASE and SCOPE.
pub const COLUMNS: usize = 1024;
/// The columns SCOPE keeps of the span: as many as it shows at its largest ZOOM.
const FINE: usize = 16 * COLUMNS;
/// The strips PHASE adds its energies up in.
pub const STRIPS: usize = 256;
/// The entries LEVEL keeps, and how long each is, s.
pub const ENTRIES: usize = 600;
pub const ENTRY: f32 = 0.1;
/// After so many seconds of nothing the picture of a song that stands still rests.
const RESTS: f32 = 5.0;
/// The points of the cloud.
pub const POINTS: usize = 1024;
/// The floor of every dB value: silence, or no data.
pub const FLOOR: f32 = -120.0;

/// The numbers before the page's own.
const HEAD: usize = 16;
const BODY: usize = 4 * COLUMNS;
pub const LEN: usize = HEAD + BODY;

// The head: the page the body is of (from 1), where the writing is, the pitch, and the values of the boxes.
const SEEN: usize = 0;
const AT: usize = 1;
const PITCH: usize = 2;
const WHOLE: usize = 3;
const CLIPS: usize = 4;
const OVER: usize = 5;
const LOW_MONO: usize = 6;
const LOSS: usize = 7;
const LEAN: usize = 8;
const TOP: usize = 9;
const RMS: usize = 10;
const DC: usize = 11;

/// Histogram bins of 0.1 LU from −70 to +10 LUFS.
const HISTOGRAM: usize = 800;

/// A biquad in direct form I, f64.
#[derive(Clone, Copy, Default)]
pub(crate) struct Biquad {
    b: [f64; 3],
    a: [f64; 2],
    x: [f64; 2],
    y: [f64; 2],
}

impl Biquad {
    pub(crate) fn run(&mut self, input: f64) -> f64 {
        let y = self.b[0] * input + self.b[1] * self.x[0] + self.b[2] * self.x[1]
            - self.a[0] * self.y[0]
            - self.a[1] * self.y[1];
        self.x = [input, self.x[0]];
        self.y = [if y.abs() < 1e-30 { 0.0 } else { y }, self.y[0]];
        self.y[0]
    }
}

/// BS.1770's K-weighting at `rate`: the high shelf, then the high pass (the standard coefficients at 48 kHz).
pub(crate) fn k_weighting(rate: f64) -> [Biquad; 2] {
    let (f0, gain, q) = (1681.974450955533, 3.999843853973347, 0.7071752369554196);
    let k = (std::f64::consts::PI * f0 / rate).tan();
    let vh = 10f64.powf(gain / 20.0);
    let vb = vh.powf(0.4996667741545416);
    let a0 = 1.0 + k / q + k * k;
    let shelf = Biquad {
        b: [
            (vh + vb * k / q + k * k) / a0,
            2.0 * (k * k - vh) / a0,
            (vh - vb * k / q + k * k) / a0,
        ],
        a: [2.0 * (k * k - 1.0) / a0, (1.0 - k / q + k * k) / a0],
        ..Biquad::default()
    };
    let (f0, q) = (38.13547087602444, 0.5003270373238773);
    let k = (std::f64::consts::PI * f0 / rate).tan();
    let a0 = 1.0 + k / q + k * k;
    let high_pass = Biquad {
        b: [1.0, -2.0, 1.0],
        a: [2.0 * (k * k - 1.0) / a0, (1.0 - k / q + k * k) / a0],
        ..Biquad::default()
    };
    [shelf, high_pass]
}

/// A loudness histogram: per 0.1 LU bin from −70 LUFS, the count and the summed mean squares.
struct Histogram {
    count: Vec<u32>,
    energy: Vec<f64>,
}

impl Histogram {
    fn new() -> Self {
        Self {
            count: vec![0; HISTOGRAM],
            energy: vec![0.0; HISTOGRAM],
        }
    }

    fn reset(&mut self) {
        self.count.fill(0);
        self.energy.fill(0.0);
    }

    /// Adds a block of mean square `ms` above the absolute gate (−70 LUFS).
    fn add(&mut self, ms: f64) {
        let lufs = lufs(ms);
        if lufs > -70.0 {
            let bin = (((lufs + 70.0) * 10.0) as usize).min(HISTOGRAM - 1);
            self.count[bin] += 1;
            self.energy[bin] += ms;
        }
    }

    /// The first bin at or above `lufs`.
    fn bin(lufs: f64) -> usize {
        (((lufs + 70.0) * 10.0).ceil().max(0.0) as usize).min(HISTOGRAM)
    }

    /// The mean square over the bins from `from` on, and their count.
    fn mean(&self, from: usize) -> Option<f64> {
        let n: u64 = self.count[from..].iter().map(|&c| u64::from(c)).sum();
        (n > 0).then(|| self.energy[from..].iter().sum::<f64>() / n as f64)
    }

    /// Integrated loudness: the mean of the blocks above the relative gate, 10 LU under the gated mean.
    fn integrated(&self) -> Option<f64> {
        let gate = lufs(self.mean(0)?) - 10.0;
        self.mean(Self::bin(gate)).map(lufs)
    }
}

/// LUFS of a K-weighted channel-sum mean square.
pub(crate) fn lufs(ms: f64) -> f64 {
    if ms > 0.0 {
        -0.691 + 10.0 * ms.log10()
    } else {
        f64::NEG_INFINITY
    }
}

/// dB of a level, at the floor for nothing.
fn db(level: f64) -> f32 {
    if level > 0.0 {
        (20.0 * level.log10()).max(f64::from(FLOOR)) as f32
    } else {
        FLOOR
    }
}

/// What PHASE compares is under [`a::UP_TO`]: the same gentle filter for both tracks, so that neither moves.
#[derive(Clone, Copy, Default)]
struct Below {
    z: [f32; 2],
}

impl Below {
    fn run(&mut self, x: f32, g: f32) -> f32 {
        let k = std::f32::consts::SQRT_2;
        let a = 1.0 / (1.0 + g * (g + k));
        let v3 = x - self.z[1];
        let v1 = a * (self.z[0] + g * v3);
        let v2 = self.z[1] + g * v1;
        self.z = [flush(2.0 * v1 - self.z[0]), flush(2.0 * v2 - self.z[1])];
        v2
    }
}

pub(super) struct Analyzer {
    fs: f32,
    page: usize,
    channel: usize,
    gain: f32,
    dc_pole: f32,
    dc: Option<[[f32; 2]; 2]>,
    look: Look,
    // SPECTRUM and STEREO.
    ear: Ear,
    detector: Detector,
    // PHASE and SCOPE: beats a frame, the beat now, the span in beats and the part of it that is shown.
    per_frame: f64,
    beat: f64,
    span: f64,
    part: (f64, f64),
    /// SCOPE's whole span: the lowest and highest of the track, then of the other one.
    fine: Vec<[f32; 4]>,
    column: usize,
    /// Of the column: the lowest and highest of both, or their sums and how many.
    low: [f32; 2],
    high: [f32; 2],
    sums: [f32; 2],
    count: f32,
    strip: usize,
    energies: [f32; 3],
    below: [Below; 2],
    g: f32,
    /// Whether the song plays, and for how many frames there was nothing while it did not.
    playing: bool,
    idle: usize,
    /// The turn so far: peak, squares, sum, frames.
    turn: [f64; 4],
    key: f32,
    // LEVEL.
    entry: usize,
    in_entry: usize,
    peak: f64,
    true_peak: f64,
    squares: f64,
    weigh: [Biquad; 2],
    energy: f64,
    /// The weighted energy of each of the last 30 entries (3 s).
    last_energies: [f64; 30],
    last: [f64; 3],
    whole: Histogram,
    levels: Vec<[f32; a::METERS]>,
    at: usize,
    clips: u32,
    over: f32,
    rest: u32,
    // STEREO's boxes: means over about a second of ll, rr, lr, of all and of the lows.
    means: [f32; 6],
    lows: [Below; 2],
    low_g: f32,
    slow: f32,
    point: usize,
}

impl Analyzer {
    pub(super) fn new(fs: f32) -> Self {
        let g = |hz: f32| (std::f32::consts::PI * (hz / fs).min(0.49)).tan();
        let mut analyzer = Self {
            fs,
            page: 0,
            channel: 2,
            gain: 1.0,
            dc_pole: (-std::f32::consts::TAU * 10.0 / fs).exp(),
            dc: None,
            look: Look::new(fs),
            ear: Ear::new(fs),
            detector: Detector::new(fs),
            per_frame: 0.0,
            beat: 0.0,
            span: 1.0,
            part: (0.0, 1.0),
            fine: vec![[0.0; 4]; FINE],
            column: 0,
            low: [f32::MAX; 2],
            high: [f32::MIN; 2],
            sums: [0.0; 2],
            count: 0.0,
            strip: 0,
            energies: [0.0; 3],
            below: Default::default(),
            g: g(150.0),
            playing: false,
            idle: 0,
            turn: [0.0; 4],
            key: 0.0,
            entry: ((fs * ENTRY).round() as usize).max(1),
            in_entry: 0,
            peak: 0.0,
            true_peak: 0.0,
            squares: 0.0,
            weigh: k_weighting(f64::from(fs)),
            energy: 0.0,
            last_energies: [0.0; 30],
            last: [0.0; 3],
            whole: Histogram::new(),
            levels: vec![[FLOOR; a::METERS]; ENTRIES],
            at: 0,
            clips: 0,
            over: 0.0,
            rest: 0,
            means: [0.0; 6],
            lows: Default::default(),
            low_g: g(150.0),
            slow: 1.0 - (-1.0 / fs).exp(),
            point: 0,
        };
        analyzer.params(&mut [0.0; LEN], &a::DEFAULTS);
        analyzer
    }

    /// Takes the module's params.
    pub(super) fn params(&mut self, slab: &mut [f32], params: &[f32]) {
        let v = |k: usize| params.get(k).copied().unwrap_or(a::DEFAULTS[k]);
        let page = a::item(v(a::PAGE), a::PAGES.len());
        self.channel = a::item(v(a::CHANNEL), 3);
        self.gain = a::gain(v(a::GAIN));
        if (v(a::DC_BLOCK) >= 0.5) != self.dc.is_some() {
            self.dc = self.dc.is_none().then_some([[0.0; 2]; 2]);
        }
        self.ear.fall = a::fall(v(a::SPEED));
        let hz = a::up_to_hz(v(a::UP_TO)).min(0.45 * self.fs);
        self.g = (std::f32::consts::PI * hz / self.fs).tan();
        let span = f64::from(a::beats(params, page));
        let zoom = f64::from(a::zoom(v(a::ZOOM)));
        let part = match page {
            a::SCOPE => (f64::from(v(a::PLACE)) * (1.0 - 1.0 / zoom), zoom),
            _ => (0.0, 1.0),
        };
        if (page, span) != (self.page, self.span) || slab[SEEN] == 0.0 {
            (self.page, self.span, self.part) = (page, span, part);
            self.clean(slab);
        } else if part != self.part {
            self.move_part(slab, part);
        }
    }

    /// The first of the fine columns SCOPE's column `k` has.
    fn fine_of(&self, k: usize) -> usize {
        let way = self.part.0 + k as f64 / COLUMNS as f64 / self.part.1;
        // A hair over, so that whole ones stay whole.
        ((way * FINE as f64 + 1e-6) as usize).min(FINE)
    }

    /// SCOPE's column `k` of the picture, from the fine ones it has.
    fn show_column(&self, slab: &mut [f32], k: usize) {
        let from = self.fine_of(k).min(FINE - 1);
        let to = self.fine_of(k + 1).clamp(from + 1, FINE);
        let first = self.fine[from];
        let all = self.fine[from + 1..to].iter().fold(first, |m, v| {
            [
                m[0].min(v[0]),
                m[1].max(v[1]),
                m[2].min(v[2]),
                m[3].max(v[3]),
            ]
        });
        for (c, v) in all.into_iter().enumerate() {
            slab[HEAD + c * COLUMNS + k] = v;
        }
    }

    /// Shows another part of the span, which is known as finely as it is ever shown: a ZOOM while it plays waits for
    /// nothing.
    fn move_part(&mut self, slab: &mut [f32], part: (f64, f64)) {
        self.part = part;
        (0..COLUMNS).for_each(|k| self.show_column(slab, k));
    }

    /// An empty page.
    fn clean(&mut self, slab: &mut [f32]) {
        slab[SEEN] = (self.page + 1) as f32;
        slab[HEAD..].fill(0.0);
        slab[AT] = 0.0;
        if self.page == a::SCOPE {
            self.fine.fill([0.0; 4]);
        }
        self.ear.reset();
        self.begin_column();
        (self.column, self.strip) = (usize::MAX, usize::MAX);
        self.energies = [0.0; 3];
        self.turn = [0.0; 4];
        if self.page == a::LEVEL {
            self.show_levels(slab);
        }
    }

    fn begin_column(&mut self) {
        (self.low, self.high) = ([f32::MAX; 2], [f32::MIN; 2]);
        (self.sums, self.count) = ([0.0; 2], 0.0);
    }

    /// Back to rest: nothing heard.
    pub(super) fn reset(&mut self, slab: &mut [f32]) {
        slab.fill(0.0);
        self.detector.reset();
        self.dc = self.dc.map(|_| [[0.0; 2]; 2]);
        (self.below, self.lows) = Default::default();
        self.means = [0.0; 6];
        self.reset_levels(slab);
        self.clean(slab);
    }

    /// LEVEL begins anew.
    pub(super) fn reset_levels(&mut self, slab: &mut [f32]) {
        self.levels.fill([FLOOR; a::METERS]);
        (self.at, self.in_entry, self.clips, self.over) = (0, 0, 0, 0.0);
        (self.peak, self.true_peak, self.squares, self.energy) = (0.0, 0.0, 0.0, 0.0);
        self.last_energies = [0.0; 30];
        self.last = [0.0; 3];
        self.weigh = k_weighting(f64::from(self.fs));
        self.whole.reset();
        (slab[WHOLE], slab[CLIPS], slab[OVER]) = (FLOOR, 0.0, 0.0);
        if self.page == a::LEVEL {
            self.show_levels(slab);
        }
    }

    fn show_levels(&self, slab: &mut [f32]) {
        for (k, entry) in self.levels.iter().enumerate() {
            slab[HEAD + a::METERS * k..][..a::METERS].copy_from_slice(entry);
        }
        slab[AT] = self.at as f32;
    }

    /// A block begins: where it is in the song.
    pub(super) fn begin(&mut self, context: &ProcessContext) {
        self.per_frame = f64::from(context.tempo_bpm) / 60.0 / f64::from(self.fs);
        self.playing = context.playing;
        if context.playing {
            self.beat = context.start_beat;
        }
    }

    /// The other track's frame, before its own.
    pub(super) fn keyed(&mut self, (l, r): (f32, f32)) {
        self.key = 0.5 * (l + r);
    }

    /// Input after the DC blocker (while on) and the gain.
    fn condition(&mut self, channel: usize, x: f32) -> f32 {
        let x = match &mut self.dc {
            Some(dc) => {
                let [last_in, last_out] = &mut dc[channel];
                let y = flush(x - *last_in + self.dc_pole * *last_out);
                (*last_in, *last_out) = (x, y);
                y
            }
            None => x,
        };
        x * self.gain
    }

    pub(super) fn frame(&mut self, slab: &mut [f32], (l, r): (f32, f32)) {
        let key = std::mem::take(&mut self.key);
        // A song that stands still is soon silent: the picture then stays as it is, and nothing asks for another.
        match !self.playing && l.abs().max(r.abs()).max(key.abs()) < 1e-6 {
            true => self.idle = self.idle.saturating_add(1),
            false => self.idle = 0,
        }
        if self.idle as f32 > RESTS * self.fs {
            return;
        }
        let (l, r) = (self.condition(0, l), self.condition(1, r));
        let own = match self.channel {
            0 => l,
            1 => r,
            _ => 0.5 * (l + r),
        };
        let beat = self.beat;
        self.beat += self.per_frame;
        self.level(slab, own);
        if !self.look.frame() {
            return;
        }
        match self.page {
            a::SPECTRUM => {
                let body = &mut slab[HEAD..HEAD + view::LEN];
                self.ear.frame(body, (own, own), (key, key));
                if let Some(hz) = self.detector.frame(own) {
                    slab[PITCH] = hz;
                }
            }
            a::STEREO => {
                let (mid, side) = (0.5 * (l + r), 0.5 * (l - r));
                let body = &mut slab[HEAD..HEAD + view::LEN];
                self.ear.frame(body, (mid, mid), (side, side));
                self.stereo(slab, l, r);
            }
            a::PHASE | a::SCOPE => self.along(slab, [own, key], beat),
            _ => {}
        }
    }

    fn stereo(&mut self, slab: &mut [f32], l: f32, r: f32) {
        let [a, b] = [(0, l), (1, r)].map(|(c, x)| self.lows[c].run(x, self.low_g));
        let now = [l * l, r * r, l * r, a * a, b * b, a * b];
        for (mean, now) in self.means.iter_mut().zip(now) {
            *mean = flush(*mean + (now - *mean) * self.slow);
        }
        // Every fourth frame is a point: 85 ms of them at 48 kHz.
        self.point = (self.point + 1) % (4 * POINTS);
        if !self.point.is_multiple_of(4) {
            return;
        }
        let k = self.point / 4;
        let at = HEAD + view::LEN + 2 * k;
        (slab[at], slab[at + 1]) = (l, r);
        slab[AT] = k as f32;
        if k.is_multiple_of(64) {
            let [ll, rr, lr, a, b, ab] = self.means;
            let db = |x: f32| 10.0 * x.max(1e-12).log10();
            let sound = ll + rr > 1e-8;
            slab[LOW_MONO] = if a + b > 1e-9 {
                ab / (a * b).sqrt().max(1e-12)
            } else {
                f32::NAN
            };
            slab[LOSS] = if sound {
                db(0.5 * (ll + rr) + lr) - db(ll + rr)
            } else {
                f32::NAN
            };
            slab[LEAN] = if sound { db(ll) - db(rr) } else { f32::NAN };
        }
    }

    /// PHASE and SCOPE: `x` are the track and the other one.
    fn along(&mut self, slab: &mut [f32], x: [f32; 2], beat: f64) {
        let phase = self.page == a::PHASE;
        let x = match phase {
            true => [(0, x[0]), (1, x[1])].map(|(k, x)| self.below[k].run(x, self.g)),
            false => x,
        };
        let way = (beat / self.span).rem_euclid(1.0);
        slab[AT] = way as f32;
        let t = f64::from(x[0]);
        if phase {
            let strip = ((way * STRIPS as f64) as usize).min(STRIPS - 1);
            if strip != self.strip {
                if self.strip < STRIPS {
                    slab[HEAD + 2 * COLUMNS + 3 * self.strip..][..3]
                        .copy_from_slice(&self.energies);
                }
                (self.strip, self.energies) = (strip, [0.0; 3]);
            }
            let now = [x[0] * x[0], x[1] * x[1], x[0] * x[1]];
            self.energies.iter_mut().zip(now).for_each(|(e, n)| *e += n);
        } else {
            // A turn is over where the way begins again.
            if way < self.turn[3] && self.turn[3] > 0.0 {
                let [top, squares, sum, _] = self.turn;
                let n = (self.span / self.per_frame.max(1e-12)).max(1.0);
                slab[TOP] = top as f32;
                slab[RMS] = (squares / n).sqrt() as f32;
                slab[DC] = (sum / n) as f32;
                self.turn = [0.0; 4];
            }
            let [top, squares, sum, _] = self.turn;
            self.turn = [top.max(t.abs()), squares + t * t, sum + t, way];
        }
        let columns = if phase { COLUMNS } else { FINE };
        let column = ((way * columns as f64) as usize).min(columns - 1);
        if column != self.column {
            if self.count > 0.0 && self.column < columns {
                if phase {
                    let at = HEAD + self.column;
                    slab[at] = self.sums[0] / self.count;
                    slab[at + COLUMNS] = self.sums[1] / self.count;
                } else {
                    let ([a, c], [b, d]) = (self.low, self.high);
                    self.fine[self.column] = [a, b, c, d];
                }
                // A short span has fewer samples than columns: each fills those up to the next.
                let (from, to) = (self.column + 1, column);
                if to > from && to - from < 64 {
                    self.fill(slab, from, to, x, phase);
                }
                if !phase {
                    self.show_written(slab, self.column, column);
                }
            }
            self.column = column;
            self.begin_column();
        }
        for (c, x) in x.into_iter().enumerate() {
            self.low[c] = self.low[c].min(x);
            self.high[c] = self.high[c].max(x);
            self.sums[c] += x;
        }
        self.count += 1.0;
    }

    /// Shows what SCOPE wrote from the fine column `from` on, once the writing at `now` has left the column that has it.
    fn show_written(&self, slab: &mut [f32], from: usize, now: usize) {
        let place = |fine: usize| {
            let way = fine as f64 / FINE as f64;
            ((way - self.part.0) * self.part.1 * COLUMNS as f64).floor()
        };
        let (one, two) = (place(from), place(now));
        // Round again, or a jump: only the column it was in.
        let end = if two >= one { two } else { one + 1.0 };
        if end <= one {
            return;
        }
        let within = |v: f64| v.clamp(0.0, COLUMNS as f64) as usize;
        for k in within(one - 1.0)..within(end.min(one + 65.0)) {
            self.show_column(slab, k);
        }
    }

    /// The columns `from` to `to` between the last sample and `x`, on a straight line.
    fn fill(&mut self, slab: &mut [f32], from: usize, to: usize, x: [f32; 2], phase: bool) {
        for c in 0..2 {
            let last = self.sums[c] / self.count;
            for k in from..to {
                let v = last + (x[c] - last) * (k + 1 - from) as f32 / (to + 1 - from) as f32;
                match phase {
                    true => slab[HEAD + k + c * COLUMNS] = v,
                    false => self.fine[k][2 * c..2 * c + 2].fill(v),
                }
            }
        }
    }

    fn level(&mut self, slab: &mut [f32], own: f32) {
        let x = f64::from(own);
        let [a0, b, c] = self.last;
        let mut top = x.abs();
        // Only where it is loud can something between the samples be over.
        if b.abs().max(c.abs()) > 0.25 {
            for t in [0.25, 0.5, 0.75] {
                // Catmull-Rom between b and c, with a0 and x around.
                let v = 0.5
                    * (2.0 * b
                        + (c - a0) * t
                        + (2.0 * a0 - 5.0 * b + 4.0 * c - x) * t * t
                        + (3.0 * b - a0 - 3.0 * c + x) * t * t * t);
                top = top.max(v.abs());
            }
        }
        self.last = [b, c, x];
        self.peak = self.peak.max(x.abs());
        self.true_peak = self.true_peak.max(top);
        self.squares += x * x;
        if top > 1.0 {
            if self.rest == 0 {
                self.clips += 1;
            }
            // What follows within 50 ms is the same one.
            self.rest = (0.05 * self.fs) as u32;
            self.over = self.over.max(db(top));
            (slab[CLIPS], slab[OVER]) = (self.clips as f32, self.over);
        }
        self.rest = self.rest.saturating_sub(1);
        // The source as both channels of the sum.
        let [shelf, high_pass] = &mut self.weigh;
        let weighted = high_pass.run(shelf.run(x));
        self.energy += 2.0 * weighted * weighted;
        self.in_entry += 1;
        if self.in_entry < self.entry {
            return;
        }
        let n = self.entry as f64;
        self.last_energies.rotate_left(1);
        self.last_energies[29] = self.energy / n;
        let mean = |k: usize| self.last_energies[30 - k..].iter().sum::<f64>() / k as f64;
        let short = mean(4);
        self.whole.add(short);
        let floor = |v: f64| v.max(f64::from(FLOOR)) as f32;
        let entry = [
            floor(lufs(short)),
            floor(lufs(mean(30))),
            db(self.true_peak),
            db((self.squares / n).sqrt()),
            db(self.peak),
        ];
        self.levels[self.at] = entry;
        if self.page == a::LEVEL {
            slab[HEAD + a::METERS * self.at..][..a::METERS].copy_from_slice(&entry);
        }
        self.at = (self.at + 1) % ENTRIES;
        if self.page == a::LEVEL {
            slab[AT] = self.at as f32;
        }
        slab[WHOLE] = self.whole.integrated().map_or(FLOOR, |v| v as f32);
        (self.in_entry, self.peak, self.true_peak) = (0, 0.0, 0.0);
        (self.squares, self.energy) = (0.0, 0.0);
    }
}

/// What the window reads of it.
#[derive(Clone, Copy)]
pub struct Seen<'a>(&'a [f32]);

pub fn seen(slab: &[f32]) -> Option<Seen<'_>> {
    (slab.len() == LEN && slab[SEEN] > 0.0).then_some(Seen(slab))
}

impl<'a> Seen<'a> {
    /// The page its numbers are of.
    pub fn page(&self) -> usize {
        self.0[SEEN] as usize - 1
    }

    fn body(&self) -> &'a [f32] {
        &self.0[HEAD..]
    }

    /// SPECTRUM: the track and the other one; STEREO: the middle and the sides.
    pub fn levels(&self) -> Option<Vec<[f32; 2]>> {
        view::heard(&self.body()[..view::LEN]).map(|h| h.levels)
    }

    /// Hz, where there is one clear pitch.
    pub fn pitch(&self) -> Option<f32> {
        Some(self.0[PITCH]).filter(|hz| *hz > 0.0)
    }

    /// PHASE and SCOPE: how far through the span it is, 0..1.
    pub fn way(&self) -> f32 {
        self.0[AT]
    }

    /// PHASE: the two waves.
    pub fn waves(&self) -> [&'a [f32]; 2] {
        [0, 1].map(|c| &self.body()[c * COLUMNS..][..COLUMNS])
    }

    /// PHASE: the energy of the one, of the other, and of both together less those, by halves, in strip `k`.
    pub fn strip(&self, k: usize) -> [f32; 3] {
        let at = 2 * COLUMNS + 3 * k;
        std::array::from_fn(|i| self.body()[at + i])
    }

    /// SCOPE: the lowest and the highest of the track (0) or the other one (1).
    pub fn reach(&self, c: usize) -> [&'a [f32]; 2] {
        [0, 1].map(|k| &self.body()[(2 * c + k) * COLUMNS..][..COLUMNS])
    }

    /// SCOPE: peak, average and offset of the last whole turn.
    pub fn turn(&self) -> [f32; 3] {
        [self.0[TOP], self.0[RMS], self.0[DC]]
    }

    /// LEVEL: the entry `back` entries ago.
    pub fn entry(&self, back: usize) -> [f32; a::METERS] {
        let k = (self.0[AT] as usize + 2 * ENTRIES - 1 - back) % ENTRIES;
        std::array::from_fn(|i| self.body()[a::METERS * k + i])
    }

    /// The loudness of all that was heard, LUFS.
    pub fn whole(&self) -> f32 {
        self.0[WHOLE]
    }

    /// How often it was over 0 dB, and by how much at most.
    pub fn clips(&self) -> (u32, f32) {
        (self.0[CLIPS] as u32, self.0[OVER])
    }

    /// STEREO: how mono the lows are (-1..1), what is lost in mono and how far it leans to the left, both dB.
    pub fn sides(&self) -> [Option<f32>; 3] {
        [LOW_MONO, LOSS, LEAN].map(|k| Some(self.0[k]).filter(|v| v.is_finite()))
    }

    /// STEREO: the last points, left and right, the oldest first.
    pub fn points(&self) -> impl Iterator<Item = [f32; 2]> + 'a {
        let (body, at) = (&self.0[HEAD + view::LEN..], self.0[AT] as usize);
        (1..=POINTS).map(move |k| {
            let k = (at + k) % POINTS;
            [body[2 * k], body[2 * k + 1]]
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::AudioEffect;
    use std::f32::consts::TAU;

    /// The highest bands show what is there: a wave at 15 kHz at its level, ever so quiet, and nothing beside it.
    #[test]
    fn the_highest_bands_say_what_is_there() {
        for level in [-20.0_f32, -60.0, -95.0] {
            let x = |t: f32| 10f32.powf(0.05 * level) * (TAU * (t * 15_000.0).fract()).sin();
            let slab = hear(&[(a::PAGE, 0.0)], 1.0, |t| [x(t); 2], |_| 0.0);
            let levels = seen(&slab).unwrap().levels().unwrap();
            let band = |hz: f32| ((hz / 20.0).log10() / 3.0 * view::BANDS as f32) as usize;
            let top = levels[band(14_900.0)..=band(15_100.0)].iter();
            let top = top.fold(view::QUIET, |m, l| m.max(l[0]));
            assert!((top - level).abs() < 1.5, "{level}: {top}");
            let last = levels[band(18_000.0)..].iter();
            let last = last.fold(view::QUIET, |m, l| m.max(l[0]));
            assert!(last < level - 70.0 || last < -110.0, "{level}: {last}");
        }
    }

    const FS: f32 = 48_000.0;

    /// An Analyzer on `page` that hears `own` and `key` from the song's first beat on, at 120.
    fn hear(
        set: &[(usize, f32)],
        seconds: f32,
        own: impl Fn(f32) -> [f32; 2],
        key: impl Fn(f32) -> f32,
    ) -> Vec<f32> {
        let mut effect = AudioEffect::new(a::ANALYZER, FS).unwrap();
        set.iter()
            .for_each(|&(k, v)| effect.set_parameter(k, v).unwrap());
        let frames = (seconds * FS) as usize;
        for from in (0..frames).step_by(480) {
            view::look();
            let at = |k: usize| (from + k) as f32 / FS;
            let (mut l, mut r): (Vec<f32>, Vec<f32>) =
                (0..480).map(|k| own(at(k))).map(|[l, r]| (l, r)).unzip();
            let keys: Vec<f32> = (0..480).map(|k| key(at(k))).collect();
            let context = ProcessContext {
                sample_rate: FS,
                tempo_bpm: 120.0,
                start_beat: from as f64 / FS as f64 * 2.0,
                playing: true,
            };
            effect
                .process_keyed(&mut l, &mut r, Some((&keys, &keys)), context)
                .unwrap();
        }
        effect.analysis().to_vec()
    }

    fn page(k: usize) -> (usize, f32) {
        (a::PAGE, a::item_value(k, 5))
    }

    fn sine(hz: f32, level: f32) -> impl Fn(f32) -> f32 {
        move |t| level * (TAU * hz * t).sin()
    }

    #[test]
    fn the_spectrum_hears_both_tracks_and_names_the_pitch() {
        let (one, two) = (sine(220.0, 0.5), sine(2000.0, 0.25));
        let slab = hear(&[page(a::SPECTRUM)], 1.0, |t| [one(t); 2], two);
        let seen = seen(&slab).unwrap();
        assert_eq!(seen.page(), a::SPECTRUM);
        let levels = seen.levels().unwrap();
        let top = |c: usize| {
            (0..levels.len())
                .max_by(|&x, &y| levels[x][c].total_cmp(&levels[y][c]))
                .map(|k| (view::band_hz(k as f32), levels[k][c]))
                .unwrap()
        };
        assert!((top(0).0 / 220.0 - 1.0).abs() < 0.03 && (top(0).1 + 6.0).abs() < 1.0);
        assert!((top(1).0 / 2000.0 - 1.0).abs() < 0.03 && (top(1).1 + 12.0).abs() < 1.0);
        assert!((seen.pitch().unwrap() - 220.0).abs() < 1.0);
    }

    #[test]
    fn phase_sees_whether_two_tracks_help_each_other() {
        // 2 Hz beats: 60 Hz turns whole in each.
        let together = |turn: f32| {
            let one = sine(60.0, 0.5);
            let two = move |t: f32| 0.5 * (TAU * (60.0 * t + turn)).sin();
            let slab = hear(&[page(a::PHASE)], 2.0, |t| [one(t); 2], two);
            let seen = seen(&slab).unwrap();
            let all = (0..STRIPS).fold([0.0; 3], |sum: [f32; 3], k| {
                std::array::from_fn(|i| sum[i] + seen.strip(k)[i])
            });
            2.0 * all[2] / (all[0] + all[1])
        };
        assert!(together(0.0) > 0.98);
        assert!(together(0.5) < -0.98);
        assert!(together(0.25).abs() < 0.05);
    }

    /// What PHASE draws is the sound itself: each track's wave at its own height and at its own time, both on one scale,
    /// and SHIFT moves it by just so much (owner, 2.1.: "are the proportions right?").
    #[test]
    fn phase_draws_both_waves_as_they_are() {
        // 1 BEAT at 120 is 500 ms: a column is 0.49 ms.
        let column = 500.0 / COLUMNS as f32;
        // Two hits on the beat, the other half as loud, 20 ms later and turned over.
        let hit = |t: f32| {
            let s = t.rem_euclid(0.5);
            (TAU * 60.0 * s).sin() * (-s * 12.0).exp()
        };
        let waves = |shift: f32| {
            let set = [page(a::PHASE), (a::UP_TO, 1.0), (a::SHIFT, shift)];
            let slab = hear(&set, 2.0, |t| [0.8 * hit(t); 2], |t| -0.4 * hit(t - 0.02));
            seen(&slab).unwrap().waves().map(<[f32]>::to_vec)
        };
        let [own, other] = waves(0.0);
        for k in 10..COLUMNS - 10 {
            let t = (k as f32 + 0.5) * column / 1000.0;
            assert!((own[k] - 0.8 * hit(t)).abs() < 0.03, "{k}: {}", own[k]);
            let is = -0.4 * hit(t - 0.02);
            assert!((other[k] - is).abs() < 0.03, "{k}: {}", other[k]);
        }
        let peak = |w: &[f32]| {
            let at = (0..w.len()).max_by(|a, b| w[*a].abs().total_cmp(&w[*b].abs()));
            at.map(|k| (k as f32 * column, w[k])).unwrap()
        };
        let (one, two) = (peak(&own), peak(&other));
        assert!((two.0 - one.0 - 20.0).abs() < 1.0, "{one:?} {two:?}");
        assert!((two.1 / one.1 + 0.5).abs() < 0.01, "{one:?} {two:?}");
        // SHIFT 50 % is its own number of ms.
        let moved = peak(&waves(0.5)[0]).0 - one.0;
        assert!((moved - a::shift_ms(0.5)).abs() < 1.0, "{moved}");
    }

    #[test]
    fn the_scope_stands_still_on_the_beat() {
        // One strike on each beat, another sound on the other track.
        let strike = |t: f32| if (t * 2.0).fract() < 0.02 { 0.8 } else { 0.0 };
        let slab = hear(
            &[page(a::SCOPE), (a::SPAN, 2.0 / 3.0)],
            2.2,
            |t| [strike(t); 2],
            sine(50.0, 0.3),
        );
        let s = seen(&slab).unwrap();
        let [low, high] = s.reach(0);
        assert!(high[2..18].iter().all(|v| *v > 0.79) && low[2..18].iter().all(|v| *v > 0.79));
        assert!(high[24..].iter().all(|v| *v == 0.0), "only there");
        assert!((s.turn()[0] - 0.8).abs() < 1e-3);
        assert!(s.reach(1)[1].iter().fold(0.0f32, |m, v| m.max(*v)) > 0.29);
        // Zoomed in on the strike: every column has its sample.
        let zoomed = [page(a::SCOPE), (a::SPAN, 0.0), (a::ZOOM, 1.0)];
        let slab = hear(&zoomed, 2.2, |t| [sine(400.0, 0.5)(t); 2], |_| 0.0);
        let [low, high] = seen(&slab).unwrap().reach(0);
        let jump = high
            .windows(2)
            .fold(0.0f32, |m, w| m.max((w[1] - w[0]).abs()));
        assert!(
            jump < 0.03 && high.iter().zip(low).all(|(h, l)| h - l < 0.06),
            "{jump}"
        );
    }

    /// ZOOM and PLACE while it sounds: at once the picture is the one a window that stood there from the start has,
    /// however often it went in and out.
    #[test]
    fn the_scope_is_zoomed_while_it_sounds() {
        let sound = |t: f32| 0.6 * (TAU * 50.0 * t).sin() * (1.0 - (t * 2.0).fract());
        for span in 0..4 {
            let mut effect = AudioEffect::new(a::ANALYZER, FS).unwrap();
            effect
                .set_parameter(page(a::SCOPE).0, page(a::SCOPE).1)
                .unwrap();
            effect
                .set_parameter(a::SPAN, a::item_value(span, 4))
                .unwrap();
            let way: [(f32, f32); 6] = [
                (0.0, 0.0),
                (0.6, 0.3),
                (1.0, 0.9),
                (0.33, 0.5),
                (0.0, 0.0),
                (0.8, 0.1),
            ];
            let beats = f64::from([0.25, 0.5, 1.0, 4.0][span]);
            let mut from = 0;
            for (n, (zoom, place)) in way.into_iter().enumerate() {
                effect.set_parameter(a::ZOOM, zoom).unwrap();
                effect.set_parameter(a::PLACE, place).unwrap();
                // Over two turns at first, then a part of one.
                let frames = if n == 0 { 220_000 } else { 4_800 };
                for _ in 0..frames / 400 {
                    view::look();
                    let x = (0..400).map(|k| sound((from + k) as f32 / FS));
                    let (mut l, mut r): (Vec<f32>, Vec<f32>) = x.map(|v| (v, v)).unzip();
                    let context = ProcessContext {
                        sample_rate: FS,
                        tempo_bpm: 120.0,
                        start_beat: from as f64 / f64::from(FS) * 2.0,
                        playing: true,
                    };
                    effect.process(&mut l, &mut r, context).unwrap();
                    from += 400;
                }
                let s = seen(effect.analysis()).unwrap();
                let [low, high] = s.reach(0);
                let zoom = a::zoom(zoom);
                // The last turn of a quarter or half beat is not the one of the beat's other parts.
                if span < 2 {
                    assert!(high.iter().zip(low).all(|(h, l)| h >= l), "{span} {n}");
                    assert!(
                        high.iter().filter(|v| **v == 0.0).count() < 20,
                        "{span} {n}"
                    );
                    continue;
                }
                for k in 2..COLUMNS - 2 {
                    let at = place * (1.0 - 1.0 / zoom) + (k as f32 + 0.5) / COLUMNS as f32 / zoom;
                    let is = sound(at * beats as f32 / 2.0);
                    // A column of a whole bar is 2 ms wide.
                    let slack = 0.02 + 0.6 * TAU * 50.0 * 2.0 * beats as f32 / 4.0 / 1000.0 / zoom;
                    assert!(
                        low[k] - slack <= is
                            && is <= high[k] + slack
                            && high[k] - low[k] < 3.0 * slack,
                        "span {span}, {n}, column {k}: {is} {} {}",
                        low[k],
                        high[k]
                    );
                }
            }
        }
    }

    #[test]
    fn the_level_goes_on_while_another_page_is_open() {
        let mut effect = AudioEffect::new(a::ANALYZER, FS).unwrap();
        let context = ProcessContext {
            sample_rate: FS,
            tempo_bpm: 120.0,
            start_beat: 0.0,
            playing: true,
        };
        // 4 s at -6 dB, over 0 dB for two moments of them.
        let x: Vec<f32> = (0..4 * 48_000)
            .map(|i| {
                let t = i as f32 / FS;
                let loud = (1.0..1.01).contains(&t) || (2.0..2.01).contains(&t);
                sine(1000.0, if loud { 1.2 } else { 0.5 })(t)
            })
            .collect();
        effect
            .process(&mut x.clone(), &mut x.clone(), context)
            .unwrap();
        effect
            .set_parameter(page(a::LEVEL).0, page(a::LEVEL).1)
            .unwrap();
        let s = seen(effect.analysis()).unwrap();
        let [short, long, highest, average, peak] = s.entry(0);
        assert!(
            (short + 6.0).abs() < 0.5 && (long - short).abs() < 0.5,
            "{short} {long}"
        );
        assert!((peak + 6.02).abs() < 0.05 && highest >= peak - 1e-3 && highest < peak + 0.1);
        assert!((average + 9.03).abs() < 0.05);
        assert!((s.whole() + 6.0).abs() < 0.6);
        let (clips, over) = s.clips();
        assert_eq!(clips, 2);
        assert!((over - 1.58).abs() < 0.1);
        effect.set_screen(a::RESET, 1.0);
        let s = seen(effect.analysis()).unwrap();
        assert_eq!((s.clips().0, s.entry(0)[0]), (0, FLOOR));
    }

    #[test]
    fn stereo_knows_what_mono_loses() {
        let (a1, b1) = (sine(60.0, 0.5), sine(3000.0, 0.3));
        let slab = hear(
            &[page(a::STEREO)],
            4.0,
            |t| [a1(t) + b1(t), a1(t) - b1(t)],
            |_| 0.0,
        );
        let s = seen(&slab).unwrap();
        let [low, loss, lean] = s.sides().map(Option::unwrap);
        assert!(low > 0.98, "{low}");
        // 0.09 of 0.34 is in the sides.
        assert!((loss + 1.33).abs() < 0.2, "{loss}");
        assert!(lean.abs() < 0.2);
        let levels = s.levels().unwrap();
        let at = |hz: f32| ((hz / 20.0).ln() / 1000f32.ln() * view::BANDS as f32) as usize;
        assert!(levels[at(60.0)][0] > levels[at(60.0)][1] + 30.0);
        assert!(levels[at(3000.0)][1] > levels[at(3000.0)][0] + 30.0);
        assert!(s.points().any(|[l, r]| (l - r).abs() > 0.3));
    }

    #[test]
    fn nobody_looks_nothing_is_worked_out() {
        let mut effect = AudioEffect::new(a::ANALYZER, FS).unwrap();
        effect
            .set_parameter(a::PAGE, a::item_value(a::SCOPE, 5))
            .unwrap();
        let before = effect.analysis().to_vec();
        assert!(before[HEAD..].iter().all(|v| *v == 0.0));
        assert_eq!(seen(&before).unwrap().page(), a::SCOPE);
    }
}
