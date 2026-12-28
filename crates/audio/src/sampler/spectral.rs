//! SPECTRAL: the sound taken apart into its partials and put together again, so that its time, its pitch and the colour of
//! its voice go their own ways.
//!
//! - **Time and pitch.** A frame is read at the head with the pitch already in it, and once more one hop earlier. What a
//!   partial turned between the two is what it has to turn between two frames of the output, however slow the head goes:
//!   no phase is ever unwrapped. The bins around a partial turn with it, so it stays one tone.
//! - **At its own speed and pitch the sound comes back as it is**: both readings are then the frames before.
//! - **Hits** are not smeared: the frame at one starts with the phases of the sound itself.
//! - **The voice's colour** stays where it is when the pitch moves; FORMANT moves it alone.
//!
//! A chord does not have all of its frames worked out in the same moment: one voice at a time has its turn
//! ([`Stretch::wants`]), the ones that begin first. A frame that comes late is let in softly.
//!
//! Every buffer is made on the app thread; the audio thread allocates nothing.

use std::f32::consts::{PI, TAU};
use std::sync::OnceLock;

use super::source::Source;

/// The longest frame, and the bins of it with both ends.
const LONGEST: usize = 4096;
const BINS: usize = LONGEST / 2 + 1;
/// The ring the frames are laid over each other in.
const RING: usize = 2 * LONGEST;
/// How long a frame that comes late takes to be there, in frames of the output.
const SOFT: f32 = 192.0;
/// The frame and the hop of each character ([`super::characters`]).
const SIZES: [(usize, usize); 3] = [(2048, 512), (4096, 1024), (4096, 512)];

type Pair = [f32; 2];

fn times(a: Pair, b: Pair) -> Pair {
    [a[0] * b[0] - a[1] * b[1], a[0] * b[1] + a[1] * b[0]]
}

/// `a` against `b`: how far `a` is turned from it.
fn against(a: Pair, b: Pair) -> Pair {
    [a[0] * b[0] + a[1] * b[1], a[1] * b[0] - a[0] * b[1]]
}

fn power(a: Pair) -> f32 {
    a[0] * a[0] + a[1] * a[1]
}

fn turned(by: f32) -> Pair {
    [by.cos(), by.sin()]
}

/// The turns and the order of a transform of one length, and its window.
struct Plan {
    turns: Vec<Pair>,
    order: Vec<u16>,
    window: Vec<f32>,
}

impl Plan {
    fn new(n: usize) -> Self {
        let bits = n.trailing_zeros();
        let angle = |k: usize| -std::f64::consts::TAU * k as f64 / n as f64;
        Self {
            turns: (0..n / 2)
                .map(|k| [angle(k).cos() as f32, angle(k).sin() as f32])
                .collect(),
            order: (0..n)
                .map(|k| (k.reverse_bits() >> (usize::BITS - bits)) as u16)
                .collect(),
            window: (0..n)
                .map(|k| (0.5 - 0.5 * angle(k).cos()) as f32)
                .collect(),
        }
    }

    fn of(n: usize) -> &'static Self {
        static PLANS: [OnceLock<Plan>; 2] = [OnceLock::new(), OnceLock::new()];
        PLANS[usize::from(n == LONGEST)].get_or_init(|| Self::new(n))
    }

    fn run(&self, x: &mut [Pair]) {
        let n = x.len();
        for (k, &to) in self.order.iter().enumerate() {
            if k < usize::from(to) {
                x.swap(k, usize::from(to));
            }
        }
        let mut half = 1;
        while half < n {
            let stride = n / (2 * half);
            for part in x.chunks_exact_mut(2 * half) {
                let (low, high) = part.split_at_mut(half);
                for (k, (a, b)) in low.iter_mut().zip(high).enumerate() {
                    let t = times(*b, self.turns[k * stride]);
                    (*a, *b) = ([a[0] + t[0], a[1] + t[1]], [a[0] - t[0], a[1] - t[1]]);
                }
            }
            half *= 2;
        }
    }
}

/// App thread: makes what the transforms need, so that the audio thread finds it.
pub(super) fn ready() {
    for (n, _) in SIZES {
        Plan::of(n);
    }
}

/// What the voices share while they work a frame out.
pub(super) struct Scratch {
    /// The voice that renders now may work out a frame.
    pub turn: bool,
    /// The frame at the head and the one a hop before it, left and right in one.
    now: Vec<Pair>,
    back: Vec<Pair>,
    /// Left and right of both, bin by bin, and what goes out.
    x: [Vec<Pair>; 2],
    b: [Vec<Pair>; 2],
    y: [Vec<Pair>; 2],
    loud: Vec<f32>,
    ups: Vec<f32>,
    gains: Vec<f32>,
    colour: Vec<f32>,
}

impl Scratch {
    pub fn new() -> Self {
        let bins = || vec![[0.0; 2]; BINS];
        Self {
            turn: false,
            now: vec![[0.0; 2]; LONGEST],
            back: vec![[0.0; 2]; LONGEST],
            x: [bins(), bins()],
            b: [bins(), bins()],
            y: [bins(), bins()],
            loud: vec![0.0; BINS],
            ups: vec![0.0; BINS],
            gains: vec![0.0; BINS],
            colour: vec![0.0; BINS],
        }
    }
}

/// What a frame is made of, as the knobs stand.
pub(super) struct Work<'a> {
    pub source: &'a Source,
    /// ECO, FINE or BEST.
    pub kind: usize,
    /// Frames of the sound a frame of the output reads on, and the head goes, both without their direction.
    pub step: f64,
    pub head: f64,
    pub way: f64,
    /// The pitch against the sound's own, and the note it stands for in Hz.
    pub pitch: f32,
    pub hz: f32,
    pub rate: f32,
    /// How far the voice's colour is moved, as a ratio.
    pub formant: f32,
    /// −1 … 1: the partials closer together or farther apart.
    pub bend: f32,
    pub blur: f32,
    /// How far each partial is pulled to the note's own.
    pub to_note: f32,
}

/// Where the sound may be read: the part that plays, and how it goes on at its ends.
#[derive(Clone, Copy)]
pub(super) struct Part {
    pub lo: f64,
    pub hi: f64,
    /// Where it repeats from, and whether it turns around there.
    pub repeats: Option<(f64, bool)>,
    /// It has been at its end already: what comes before the repeat is its end, no longer its beginning.
    pub wrapped: bool,
}

impl Part {
    /// The place that sounds for `at`; `None` where there is nothing.
    fn place(&self, at: f64) -> Option<f64> {
        let Some((from, turns)) = self.repeats else {
            return (at >= self.lo && at < self.hi).then_some(at);
        };
        let long = self.hi - from;
        let first = if self.wrapped { from } else { self.lo };
        if at >= first && at < self.hi {
            return Some(at);
        }
        if at < first && !self.wrapped {
            return None;
        }
        let into = (at - from).rem_euclid(if turns { 2.0 * long } else { long });
        Some(match into < long {
            true => from + into,
            false => from + 2.0 * long - into,
        })
    }
}

/// One voice's way through the partials.
pub(super) struct Stretch {
    /// The last frame as it went out.
    before: [Vec<Pair>; 2],
    /// How loud each bin stands while BLUR holds it.
    held: Vec<f32>,
    ring: Vec<[f32; 3]>,
    /// The place in the ring, and frames until the next one is due.
    at: usize,
    due: isize,
    /// Frames of the output since the middle of the last frame; none before the first.
    ago: Option<isize>,
    last_head: f64,
}

impl Stretch {
    pub fn new() -> Self {
        let bins = || vec![[0.0; 2]; BINS];
        Self {
            before: [bins(), bins()],
            held: vec![0.0; BINS],
            ring: vec![[0.0; 3]; RING],
            at: 0,
            due: 0,
            ago: None,
            last_head: 0.0,
        }
    }

    pub fn start(&mut self) {
        self.ring.fill([0.0; 3]);
        self.held.fill(0.0);
        (self.at, self.due, self.ago, self.last_head) = (0, 0, None, 0.0);
    }

    /// How urgently the next frame is needed; `None` while there is time.
    pub fn wants(&self) -> Option<isize> {
        match self.ago {
            None => Some(isize::MAX),
            Some(_) => (self.due <= 0).then_some(-self.due),
        }
    }

    /// The next frames of the output, the head standing at `pos` at the first of them. `false` while it waits for its
    /// first turn.
    #[allow(clippy::too_many_arguments)]
    pub fn run(
        &mut self,
        w: &Work,
        part: Part,
        pos: f64,
        scratch: &mut Scratch,
        rng: &mut u32,
        left: &mut [f32],
        right: &mut [f32],
    ) -> bool {
        let (n, hop) = SIZES[w.kind.min(2)];
        if self.due <= 0 && scratch.turn {
            // The first one stands with its middle at the note's beginning; what would be before is not heard.
            let middle = match self.ago {
                None => 0,
                Some(ago) => hop as isize - ago,
            };
            self.frame(w, part, pos, middle, (n, hop), scratch, rng);
            self.ago = Some(-middle);
            // The next one is due a half frame before its middle.
            self.due = middle + hop as isize - n as isize / 2;
        }
        if self.ago.is_none() {
            left.fill(0.0);
            right.fill(0.0);
            return false;
        }
        for (l, r) in left.iter_mut().zip(right.iter_mut()) {
            let cell = &mut self.ring[self.at];
            let sum = cell[2].max(0.02);
            (*l, *r) = (cell[0] / sum, cell[1] / sum);
            *cell = [0.0; 3];
            self.at = (self.at + 1) % RING;
        }
        self.due -= left.len() as isize;
        self.ago = self.ago.map(|ago| ago + left.len() as isize);
        true
    }

    /// Lays the frame whose middle is `middle` frames from now into the ring.
    #[allow(clippy::too_many_arguments)]
    fn frame(
        &mut self,
        w: &Work,
        part: Part,
        pos: f64,
        middle: isize,
        (n, hop): (usize, usize),
        s: &mut Scratch,
        rng: &mut u32,
    ) {
        let plan = Plan::of(n);
        let bins = n / 2 + 1;
        let level = w.source.level(w.step);
        let head = pos + w.way * w.head * middle as f64;
        let read = |to: &mut [Pair], middle: f64| {
            let from = middle - w.way * w.step * (n / 2) as f64;
            for (k, (to, window)) in to.iter_mut().zip(&plan.window).enumerate() {
                let at = part.place(from + w.way * w.step * k as f64);
                let (l, r) = at.map_or((0.0, 0.0), |at| w.source.quick(level, at));
                *to = [l * window, r * window];
            }
        };
        read(&mut s.now[..n], head);
        plan.run(&mut s.now[..n]);
        // A hit the head has come to since the last frame, or the note's own beginning.
        let fresh = self.ago.is_none() || {
            let (a, b) = (self.last_head.min(head), self.last_head.max(head));
            let from = w.source.hits.partition_point(|&h| (h as f64) <= a);
            (w.source.hits.get(from)).is_some_and(|&h| (h as f64) <= b)
                && (w.head - w.step).abs() > 1e-9
        };
        self.last_head = head;
        if !fresh {
            read(&mut s.back[..n], head - w.way * w.step * hop as f64);
            plan.run(&mut s.back[..n]);
        }
        // Left and right were transformed as one: its two halves are taken apart.
        let apart = |z: &[Pair], [l, r]: &mut [Vec<Pair>; 2]| {
            for k in 0..bins {
                let (a, b) = (z[k], z[(n - k) % n]);
                l[k] = [0.5 * (a[0] + b[0]), 0.5 * (a[1] - b[1])];
                r[k] = [0.5 * (a[1] + b[1]), 0.5 * (b[0] - a[0])];
            }
        };
        apart(&s.now, &mut s.x);
        if !fresh {
            apart(&s.back, &mut s.b);
        }
        for k in 0..bins {
            s.loud[k] = power(s.x[0][k]) + power(s.x[1][k]);
        }
        self.recolour(w, s, bins);
        self.smear(w, s, bins, hop);
        for y in &mut s.y {
            y[..bins].fill([0.0; 2]);
        }
        self.turn(w, s, (n, hop), bins, fresh, rng);
        for (before, y) in self.before.iter_mut().zip(&s.y) {
            before[..bins].copy_from_slice(&y[..bins]);
        }
        // And back: left and right as one again.
        let z = &mut s.now[..n];
        for k in 0..bins {
            let (l, r) = (s.y[0][k], s.y[1][k]);
            // The transform runs forwards only: conjugate in, conjugate out.
            z[k] = [l[0] - r[1], -(l[1] + r[0])];
            z[(n - k) % n] = [l[0] + r[1], l[1] - r[0]];
        }
        for k in [0, n / 2] {
            z[k] = [s.y[0][k][0], -s.y[1][k][0]];
        }
        plan.run(z);
        let scale = 1.0 / n as f32;
        let late = self.ago.is_some() && middle < (n / 2) as isize;
        for (k, (z, window)) in z.iter().zip(&plan.window).enumerate() {
            let at = middle + k as isize - (n / 2) as isize;
            if let Ok(at) = usize::try_from(at) {
                let soft = match late {
                    true => super::voice::smooth(at as f32 / SOFT),
                    false => 1.0,
                };
                let cell = &mut self.ring[(self.at + at) % RING];
                cell[0] += z[0] * scale * window * soft;
                cell[1] -= z[1] * scale * window * soft;
                cell[2] += window * window * soft;
            }
        }
    }

    /// Puts the colour of the voice back where the pitch took it from, and on by FORMANT.
    fn recolour(&self, w: &Work, s: &mut Scratch, bins: usize) {
        let moved = w.pitch / w.formant;
        if (moved - 1.0).abs() < 1e-3 {
            return;
        }
        let bin = w.rate / (2 * (bins - 1)) as f32;
        // Wide enough to go over the single partials, and it falls slowly to the sides: a lone tone, too, has a colour
        // around it to be moved into.
        let wide = (0.45 * w.hz).clamp(90.0, 400.0) / bin;
        let stays = (-1.0 / wide).exp();
        let mut run = 0.0;
        for (up, loud) in s.ups[..bins].iter_mut().zip(&s.loud) {
            run = loud + run * stays;
            *up = run;
        }
        run = 0.0;
        for k in (0..bins).rev() {
            s.colour[k] = (s.ups[k] + run).sqrt();
            run = (run + s.loud[k]) * stays;
        }
        let (mut had, mut has) = (0.0_f32, 0.0_f32);
        for k in 0..bins {
            let from = k as f32 * moved;
            let i = (from as usize).min(bins - 1);
            let j = (i + 1).min(bins - 1);
            // What is above the band has no colour of its own.
            let want = match from > (bins - 1) as f32 {
                true => 0.0,
                false => s.colour[i] + (s.colour[j] - s.colour[i]) * from.fract(),
            };
            let gain = (want / s.colour[k].max(1e-6)).min(12.0);
            s.gains[k] = gain;
            had += s.loud[k];
            has += s.loud[k] * gain * gain;
        }
        // Its colour is what moves, not how loud it is.
        let even = (had / has.max(1e-12)).sqrt().clamp(0.1, 8.0);
        for k in 0..bins {
            let gain = s.gains[k] * even;
            for x in &mut s.x {
                x[k] = x[k].map(|v| v * gain);
            }
            s.loud[k] *= gain * gain;
        }
    }

    /// BLUR: a bin that was loud stays so for a while.
    fn smear(&mut self, w: &Work, s: &mut Scratch, bins: usize, hop: usize) {
        if w.blur < 1e-3 {
            for (held, loud) in self.held[..bins].iter_mut().zip(&s.loud) {
                *held = loud.sqrt();
            }
            return;
        }
        let stays = (-(hop as f32) / (4.0 * w.blur * w.blur * w.rate)).exp();
        for k in 0..bins {
            let own = s.loud[k].sqrt();
            let held = own + (self.held[k] - own) * stays;
            self.held[k] = held;
            let gain = (held / own.max(1e-7)).min(1e3);
            for x in &mut s.x {
                x[k] = x[k].map(|v| v * gain);
            }
            s.loud[k] = held * held;
        }
    }

    /// Turns every partial to where it is by now, and moves it if it is to be moved.
    fn turn(
        &self,
        w: &Work,
        s: &mut Scratch,
        (n, hop): (usize, usize),
        bins: usize,
        fresh: bool,
        rng: &mut u32,
    ) {
        let moves = w.bend.abs() > 1e-3 || w.to_note > 1e-3;
        if fresh && !moves {
            for (y, x) in s.y.iter_mut().zip(&s.x) {
                y[..bins].copy_from_slice(&x[..bins]);
            }
            return;
        }
        let (top, bin) = ((bins - 1) as f32, w.rate / n as f32);
        let is_peak = |loud: &[f32], k: usize| {
            let v = loud[k];
            let near = |d: usize| {
                (k < d || loud[k - d] < v || (loud[k - d] == v && d == 1))
                    && loud.get(k + d).is_none_or(|&o| o <= v)
            };
            near(1) && near(2)
        };
        let next_peak =
            |loud: &[f32], from: usize| (from..bins).find(|&k| is_peak(&loud[..bins], k));
        let mut from = 0;
        let mut peak = next_peak(&s.loud, 0).unwrap_or(0);
        loop {
            // Its bins go to the quietest one before the next partial.
            let next = next_peak(&s.loud, peak + 1);
            let to = next.map_or(bins, |next| {
                (peak + 1..=next)
                    .min_by(|&a, &b| s.loud[a].total_cmp(&s.loud[b]))
                    .unwrap_or(next)
            });
            // How far it is to move, in bins and as the exact turn that belongs to it.
            let (mut by, mut more) = (0_isize, 0.0_f32);
            if moves {
                let mut place = peak as f32;
                if !fresh {
                    let [xl, xr] = [0, 1].map(|c| against(s.x[c][peak], s.b[c][peak]));
                    let own = (xl[1] + xr[1]).atan2(xl[0] + xr[0]);
                    let even = TAU * peak as f32 * hop as f32 / n as f32;
                    let off = (own - even + PI).rem_euclid(TAU) - PI;
                    place += off * n as f32 / (TAU * hop as f32);
                }
                let hz = (place * bin).max(1.0);
                let want = super::moved_partial(hz, w.hz, w.bend, w.to_note);
                let off = (want / bin).min(2.0 * top) - place;
                by = off.round() as isize;
                more = TAU * off * hop as f32 / n as f32;
            }
            let landed = peak as isize + by;
            let mut rot = [1.0, 0.0];
            if !fresh && landed >= 0 && (landed as usize) < bins {
                let landed = landed as usize;
                let [l, r] = [0, 1].map(|c| against(self.before[c][landed], s.b[c][peak]));
                let sum = [l[0] + r[0], l[1] + r[1]];
                let long = power(sum).sqrt();
                if long > 1e-12 {
                    rot = sum.map(|v| v / long);
                }
            }
            if more != 0.0 && !fresh {
                rot = times(rot, turned(more));
            }
            if w.blur > 1e-3 {
                let loose = 2.0 * super::voice::random(rng) - 1.0;
                rot = times(rot, turned(loose * 0.9 * w.blur * w.blur));
            }
            for k in from..to {
                let at = k as isize + by;
                if at >= 0 && (at as usize) < bins {
                    for (y, x) in s.y.iter_mut().zip(&s.x) {
                        let v = times(x[k], rot);
                        let y = &mut y[at as usize];
                        *y = [y[0] + v[0], y[1] + v[1]];
                    }
                }
            }
            let Some(next) = next else {
                break;
            };
            (from, peak) = (to, next);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn there_and_back_is_the_same() {
        for (n, _) in SIZES {
            let plan = Plan::of(n);
            let own: Vec<Pair> = (0..n)
                .map(|k| [(k as f32 * 0.37).sin(), (k as f32 * 0.011).cos()])
                .collect();
            let mut x = own.clone();
            plan.run(&mut x);
            x.iter_mut().for_each(|v| v[1] = -v[1]);
            plan.run(&mut x);
            for (a, b) in x.iter().zip(&own) {
                let back = [a[0] / n as f32, -a[1] / n as f32];
                assert!((back[0] - b[0]).abs() < 1e-4 && (back[1] - b[1]).abs() < 1e-4);
            }
        }
    }

    #[test]
    fn a_repeat_goes_on_at_its_ends() {
        let part = |turns, wrapped| Part {
            lo: 10.0,
            hi: 100.0,
            repeats: Some((40.0, turns)),
            wrapped,
        };
        assert_eq!(part(false, false).place(105.0), Some(45.0));
        assert_eq!(part(true, false).place(105.0), Some(95.0));
        assert_eq!(part(false, false).place(30.0), Some(30.0));
        assert_eq!(part(false, false).place(5.0), None);
        assert_eq!(part(false, true).place(30.0), Some(90.0));
        assert_eq!(part(true, true).place(30.0), Some(50.0));
    }
}
