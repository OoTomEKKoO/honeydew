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
use super::{BARS_HZ, LIVE_BARS};

/// The longest frame, and the bins of it with both ends.
pub(super) const LONGEST: usize = 4096;
const BINS: usize = LONGEST / 2 + 1;
/// The ring the frames are laid over each other in.
const RING: usize = 2 * LONGEST;
/// How long a frame that comes late takes to be there, in frames of the output.
const SOFT: f32 = 192.0;
/// The frame and the hop of each character ([`super::characters`]).
const SIZES: [(usize, usize); 3] = [(2048, 512), (4096, 1024), (4096, 512)];

/// A frame may be worked out so long before it is needed: a chord's do not come all at once.
const AHEAD: isize = 448;

/// The hop of the character `kind`.
pub(super) fn hop(kind: usize) -> usize {
    SIZES[kind.min(2)].1
}

pub(super) type Pair = [f32; 2];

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

/// Left and right, or the two halves of complex numbers, each for itself: loops over them work on several at once.
pub(super) type Halves = [Vec<f32>; 2];

/// The turns of a transform of one length, and its window.
pub(super) struct Plan {
    /// For each pass by four, the first three powers of the turn of each of its quarters, their halves apart.
    turns: Vec<[Vec<f32>; 6]>,
    pub window: Vec<f32>,
}

/// One quarter of a pass by four: `stride` numbers from each of four places, turned by `w`, one place after the other.
#[inline]
fn quarter(from: [[&[f32]; 4]; 2], to: [&mut [f32]; 2], w: [f32; 6]) {
    let [[ar, br, cr, dr], [ai, bi, ci, di]] = from;
    let n = ar.len();
    let [re, im] = to;
    let (y0r, re) = re.split_at_mut(n);
    let (y1r, re) = re.split_at_mut(n);
    let (y2r, y3r) = re.split_at_mut(n);
    let (y0i, im) = im.split_at_mut(n);
    let (y1i, im) = im.split_at_mut(n);
    let (y2i, y3i) = im.split_at_mut(n);
    // Of one length for the compiler, too.
    let (br, cr, dr, ai) = (&br[..n], &cr[..n], &dr[..n], &ai[..n]);
    let (bi, ci, di) = (&bi[..n], &ci[..n], &di[..n]);
    let (y3r, y3i) = (&mut y3r[..n], &mut y3i[..n]);
    for k in 0..n {
        let (sr, si) = (ar[k] + cr[k], ai[k] + ci[k]);
        let (tr, ti) = (ar[k] - cr[k], ai[k] - ci[k]);
        let (ur, ui) = (br[k] + dr[k], bi[k] + di[k]);
        // The second difference a quarter turn on.
        let (vr, vi) = (di[k] - bi[k], br[k] - dr[k]);
        (y0r[k], y0i[k]) = (sr + ur, si + ui);
        let (r, i) = (tr - vr, ti - vi);
        (y1r[k], y1i[k]) = (r * w[0] - i * w[1], r * w[1] + i * w[0]);
        let (r, i) = (sr - ur, si - ui);
        (y2r[k], y2i[k]) = (r * w[2] - i * w[3], r * w[3] + i * w[2]);
        let (r, i) = (tr + vr, ti + vi);
        (y3r[k], y3i[k]) = (r * w[4] - i * w[5], r * w[5] + i * w[4]);
    }
}

impl Plan {
    fn new(n: usize) -> Self {
        let turn = |k: usize, n: usize| -std::f64::consts::TAU * k as f64 / n as f64;
        let mut turns = Vec::new();
        let mut left = n;
        while left >= 4 {
            turns.push(std::array::from_fn(|k| {
                let one = |p: usize| match k % 2 {
                    0 => turn((k / 2 + 1) * p, left).cos() as f32,
                    _ => turn((k / 2 + 1) * p, left).sin() as f32,
                };
                (0..left / 4).map(one).collect()
            }));
            left /= 4;
        }
        Self {
            turns,
            window: (0..n)
                .map(|k| (0.5 - 0.5 * turn(k, n).cos()) as f32)
                .collect(),
        }
    }

    pub fn of(n: usize) -> &'static Self {
        static PLANS: [OnceLock<Plan>; 2] = [OnceLock::new(), OnceLock::new()];
        PLANS[usize::from(n == LONGEST)].get_or_init(|| Self::new(n))
    }

    /// Transforms the first numbers of `x` by fours, from one buffer into the other and back, so that nothing is to be
    /// sorted and the inner loops go straight through the memory.
    pub fn run(&self, x: &mut Halves, other: &mut Halves) {
        let n = self.window.len();
        let mut stride = 1;
        for turns in &self.turns {
            let [re, im] = &*x;
            let part = n / 4;
            let [yr, yi] = &mut *other;
            if stride == 1 {
                // The first pass, whose inner loops would be of one: over the turns instead.
                let [w1r, w1i, w2r, w2i, w3r, w3i] = turns.each_ref().map(|w| &w[..part]);
                let (ar, br, cr, dr) = (
                    &re[..part],
                    &re[part..2 * part],
                    &re[2 * part..3 * part],
                    &re[3 * part..n],
                );
                let (ai, bi, ci, di) = (
                    &im[..part],
                    &im[part..2 * part],
                    &im[2 * part..3 * part],
                    &im[3 * part..n],
                );
                let out = yr[..n].chunks_exact_mut(4).zip(yi[..n].chunks_exact_mut(4));
                for (p, (yr, yi)) in out.enumerate() {
                    let (sr, si) = (ar[p] + cr[p], ai[p] + ci[p]);
                    let (tr, ti) = (ar[p] - cr[p], ai[p] - ci[p]);
                    let (ur, ui) = (br[p] + dr[p], bi[p] + di[p]);
                    let (vr, vi) = (di[p] - bi[p], br[p] - dr[p]);
                    (yr[0], yi[0]) = (sr + ur, si + ui);
                    let (r, i) = (tr - vr, ti - vi);
                    (yr[1], yi[1]) = (r * w1r[p] - i * w1i[p], r * w1i[p] + i * w1r[p]);
                    let (r, i) = (sr - ur, si - ui);
                    (yr[2], yi[2]) = (r * w2r[p] - i * w2i[p], r * w2i[p] + i * w2r[p]);
                    let (r, i) = (tr + vr, ti + vi);
                    (yr[3], yi[3]) = (r * w3r[p] - i * w3i[p], r * w3i[p] + i * w3r[p]);
                }
            } else {
                let out = (yr[..n].chunks_exact_mut(4 * stride))
                    .zip(yi[..n].chunks_exact_mut(4 * stride));
                for (p, (yr, yi)) in out.enumerate() {
                    let place = |k: usize| k * part + p * stride;
                    let from =
                        [re, im].map(|x| std::array::from_fn(|k| &x[place(k)..place(k) + stride]));
                    let w = turns.each_ref().map(|w| w[p]);
                    quarter(from, [yr, yi], w);
                }
            }
            std::mem::swap(x, other);
            stride *= 4;
        }
        if stride < n {
            for (x, y) in x.iter().zip(&mut *other) {
                let (a, b) = x[..n].split_at(n / 2);
                let (y0, y1) = y[..n].split_at_mut(n / 2);
                for (((a, b), y0), y1) in a.iter().zip(b).zip(y0).zip(y1) {
                    (*y0, *y1) = (a + b, a - b);
                }
            }
            std::mem::swap(x, other);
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
    pub now: Halves,
    back: Halves,
    /// Where the transforms work.
    pub work: Halves,
    /// Left and right of both, bin by bin, and what goes out.
    x: [Vec<Pair>; 2],
    b: [Vec<Pair>; 2],
    y: [Vec<Pair>; 2],
    loud: Vec<f32>,
    ups: Vec<f32>,
    gains: Vec<f32>,
    colour: Vec<f32>,
    /// What goes out, band by band ([`super::Playing::bars`]).
    pub bars: [f32; LIVE_BARS],
}

impl Scratch {
    pub fn new() -> Self {
        let bins = || vec![[0.0; 2]; BINS];
        let halves = || [vec![0.0; LONGEST], vec![0.0; LONGEST]];
        Self {
            turn: false,
            now: halves(),
            back: halves(),
            work: halves(),
            x: [bins(), bins()],
            b: [bins(), bins()],
            y: [bins(), bins()],
            loud: vec![0.0; BINS],
            ups: vec![0.0; BINS],
            gains: vec![0.0; BINS],
            colour: vec![0.0; BINS],
            bars: [0.0; LIVE_BARS],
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
    /// Everything up or down by so many Hz.
    pub shift: f32,
    /// What is quiet beside the loudest goes: 0 … 1.
    pub gate: f32,
    /// Every partial off its place, its own way.
    pub scatter: f32,
    /// The note's own row of partials with the colour of the sound, in its place.
    pub robot: f32,
    pub mirror: f32,
    /// How much a sound that stands moves as it does around there, 0 … 1.
    pub life: f32,
    /// As in [`super::KEEPS`].
    pub keep: usize,
    /// How loud the voice is, for the picture.
    pub level: f32,
}

impl Work<'_> {
    /// Where the partial at `hz`, the `k`-th bin, is to go.
    fn place(&self, hz: f32, k: usize) -> f32 {
        let mut to = super::moved_partial(hz, self.hz, self.bend, self.to_note);
        if self.mirror > 1e-3 {
            to = super::mirrored(to, self.hz, self.mirror);
        }
        if self.scatter > 1e-3 {
            // Neighbours go together, always to the same side: a sound of its own and no noise.
            let own = ((k / 3) as f32 * 12.9898).sin() * 43_758.547;
            let own = 2.0 * (own - own.floor()) - 1.0;
            to *= (own * self.scatter * self.scatter.sqrt() * 2.0).exp2();
        }
        (to + self.shift).max(1.0)
    }

    fn moves(&self) -> bool {
        self.bend.abs() > 1e-3
            || self.to_note > 1e-3
            || self.mirror > 1e-3
            || self.scatter > 1e-3
            || self.shift.abs() > 0.01
    }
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

/// LIFE: how many places around the head are listened to, how far to either side of it the outermost lie in seconds, and
/// how many bands go through them, each on its own.
const PLACES: usize = 8;
const AROUND: f64 = 0.35;
const BANDS: usize = 64;

/// What a sound that stands lives from: how loud each bin is at the places around the head.
struct Life {
    loud: Vec<f32>,
    /// How many places are there, the one that is heard anew next, and where the head stood.
    many: usize,
    next: usize,
    at: f64,
    /// All of each, and how far the bands have set out: they do once every place is there.
    sums: [f32; PLACES],
    comes: f32,
    /// How loud it is to be, how loud it came out since the last frame, and what makes up for the difference: partials
    /// that turn as they like do not add up as those of the sound.
    want: f32,
    out: [f32; 2],
    even: f32,
    /// Where each band is among the places, and how fast it goes.
    walk: [f32; BANDS + 1],
    pace: [f32; BANDS + 1],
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
    /// Frames of the output for which the note's first frame is enough by itself.
    early: isize,
    /// Where ROBOT's note is in its turn.
    robot: f64,
    life: Life,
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
            early: 0,
            robot: 0.0,
            life: Life {
                loud: vec![0.0; PLACES * BINS],
                many: 0,
                next: 0,
                at: 0.0,
                sums: [0.0; PLACES],
                comes: 0.0,
                want: 0.0,
                out: [0.0; 2],
                even: 1.2,
                walk: [0.0; BANDS + 1],
                pace: [0.0; BANDS + 1],
            },
        }
    }

    pub fn start(&mut self) {
        self.ring.fill([0.0; 3]);
        self.held.fill(0.0);
        (self.at, self.due, self.ago, self.last_head) = (0, 0, None, 0.0);
        (self.life.many, self.life.next, self.life.comes) = (0, 0, 0.0);
        self.life.sums = [0.0; PLACES];
        (self.life.want, self.life.out, self.life.even) = (0.0, [0.0; 2], 1.2);
    }

    /// Frames until the next frame of partials must be there; `None` while it need not be thought of.
    pub fn wants(&self) -> Option<isize> {
        match self.ago {
            None => Some(isize::MIN),
            Some(_) => (self.due <= AHEAD).then_some(self.due.max(self.early)),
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
        if self.wants().is_some() && scratch.turn {
            if self.ago.is_none() {
                self.early = 3 * n as isize / 8;
            }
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
        let mut loud = 0.0;
        for (l, r) in left.iter_mut().zip(right.iter_mut()) {
            let cell = &mut self.ring[self.at];
            let sum = cell[2].max(0.02);
            (*l, *r) = (cell[0] / sum, cell[1] / sum);
            loud += *l * *l + *r * *r;
            *cell = [0.0; 3];
            self.at = (self.at + 1) % RING;
        }
        let out = &mut self.life.out;
        *out = [out[0] + loud, out[1] + left.len() as f32];
        self.due -= left.len() as isize;
        self.early -= left.len() as isize;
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
        // One that stands or creeps would hear half a window of nothing at the very beginning, for long or for good, and
        // take the edge of it for a tone: it hears the first whole window.
        let head = match w.head.abs() <= 0.5 * w.step {
            true => {
                let (half, hop) = (w.step * (n / 2) as f64, w.step * hop as f64);
                let (before, after) = match w.way > 0.0 {
                    true => (half + hop, half),
                    false => (half, half + hop),
                };
                let (first, last) = (part.lo + before, part.hi - 1.0 - after);
                match first <= last {
                    true => head.clamp(first, last),
                    false => head,
                }
            }
            false => head,
        };
        let read = |to: &mut Halves, middle: f64| {
            let step = w.way * w.step;
            let from = middle - step * (n / 2) as f64;
            let [left, right] = to;
            let (left, right) = (&mut left[..n], &mut right[..n]);
            // Most frames lie within the part that plays: read straight on.
            let ends = [from, from + step * n as f64];
            let first = if part.wrapped { part.repeats } else { None };
            let first = first.map_or(part.lo, |(at, _)| at);
            if ends.iter().all(|&at| at >= first && at < part.hi)
                && w.source.straight(level, from, step, left, right)
            {
                for ((l, r), window) in left.iter_mut().zip(right).zip(&plan.window) {
                    (*l, *r) = (*l * window, *r * window);
                }
                return;
            }
            let to = left.iter_mut().zip(right).zip(&plan.window);
            for (k, ((left, right), window)) in to.enumerate() {
                let at = part.place(from + step * k as f64);
                let (l, r) = at.map_or((0.0, 0.0), |at| w.source.quick(level, at));
                (*left, *right) = (l * window, r * window);
            }
        };
        read(&mut s.now, head);
        plan.run(&mut s.now, &mut s.work);
        // A hit the head has come to since the last frame, or the note's own beginning.
        let fresh = self.ago.is_none() || {
            let (a, b) = (self.last_head.min(head), self.last_head.max(head));
            let from = w.source.hits.partition_point(|&h| (h as f64) <= a);
            (w.source.hits.get(from)).is_some_and(|&h| (h as f64) <= b)
                && (w.head - w.step).abs() > 1e-9
        };
        self.last_head = head;
        if !fresh {
            read(&mut s.back, head - w.way * w.step * hop as f64);
            plan.run(&mut s.back, &mut s.work);
        }
        // Left and right were transformed as one: its two halves are taken apart.
        let apart = |[re, im]: &Halves, [l, r]: &mut [Vec<Pair>; 2]| {
            for k in 0..bins {
                let z = |k: usize| [re[k], im[k]];
                let (a, b) = (z(k), z((n - k) % n));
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
        // It lives as far as it stands: at its own speed the sound moves by itself.
        let alive = w.life.powf(0.6) * (1.0 - (w.head / w.step.max(1e-9)).abs() as f32).max(0.0);
        if alive > 1e-3 {
            let far = AROUND * w.source.rate;
            if self.life.many < PLACES || (head - self.life.at).abs() > 1.0 {
                // From the middle outwards, so that it is in tune with what it stands at from the first.
                const ORDER: [usize; PLACES] = [3, 4, 2, 5, 1, 6, 0, 7];
                let k = ORDER[self.life.next % PLACES];
                let off = (k as f64 / (PLACES - 1) as f64 * 2.0 - 1.0) * far;
                let half = w.step * (n / 2) as f64;
                let (first, last) = (part.lo + half, part.hi - 1.0 - half);
                let place = match first <= last {
                    true => (head + off).clamp(first, last),
                    false => head,
                };
                read(&mut s.back, place);
                plan.run(&mut s.back, &mut s.work);
                let [re, im] = &s.back;
                for (j, to) in self.life.loud[k * BINS..][..bins].iter_mut().enumerate() {
                    let z = |k: usize| [re[k], im[k]];
                    let (a, b) = (z(j), z((n - j) % n));
                    // The power of both sides.
                    *to = 0.5 * (power(a) + power(b));
                }
                // Those of another note are none of this one's.
                self.life.sums[k] = self.life.loud[k * BINS..][..bins].iter().sum();
                self.life.many = (self.life.many + 1).min(PLACES);
                self.life.next = (self.life.next + 1) % PLACES;
                if self.life.next == 0 {
                    self.life.at = head;
                }
            }
            self.live(alive, s, bins, rng);
        }
        self.robot = (self.robot + f64::from(w.hz) * hop as f64 / f64::from(w.rate)).fract();
        if w.robot > 1e-3 {
            self.sing(w, s, (n, hop), bins);
        }
        self.choose(w, s, bins);
        self.recolour(w, s, bins);
        self.smear(w, s, bins, hop);
        for y in &mut s.y {
            y[..bins].fill([0.0; 2]);
        }
        self.turn(w, s, (n, hop), bins, fresh, rng);
        let mut even = 1.0;
        if alive > 1e-3 {
            let life = &mut self.life;
            let heard = life.out[0] / life.out[1].max(1.0);
            if life.want > 1e-9 && heard > 1e-9 && self.ago.is_some() {
                let off = (life.want / heard).sqrt().clamp(0.7, 1.4);
                life.even = (life.even * off.powf(0.15)).clamp(0.8, 2.5);
            }
            // Of both halves of the spectrum, through a Hann window.
            let all: f32 = s.loud[..bins].iter().sum();
            let now = 2.0 * all / (0.375 * (n * n) as f32);
            life.want = match life.want > 0.0 {
                true => life.want + 0.3 * (now - life.want),
                false => now,
            };
            life.out = life.out.map(|v| 0.7 * v);
            even = life.even.powf((4.0 * alive).min(1.0));
        }
        for (before, y) in self.before.iter_mut().zip(&s.y) {
            before[..bins].copy_from_slice(&y[..bins]);
        }
        // What goes out, for the picture: the loudest of each band.
        let per_bin = w.rate / n as f32;
        let bands = LIVE_BARS as f32 / (BARS_HZ[1] / BARS_HZ[0]).ln();
        let full = 4.0 * w.level / n as f32;
        for k in 1..bins {
            let band = (k as f32 * per_bin / BARS_HZ[0]).ln() * bands;
            if band >= 0.0 && band < LIVE_BARS as f32 {
                let loud = (power(s.y[0][k]).max(power(s.y[1][k]))).sqrt() * full;
                let bar = &mut s.bars[band as usize];
                *bar = bar.max(loud);
            }
        }
        // And back: left and right as one again.
        let [re, im] = &mut s.now;
        for k in 0..bins {
            let (l, r) = (s.y[0][k], s.y[1][k]);
            // The transform runs forwards only: conjugate in, conjugate out.
            (re[k], im[k]) = (l[0] - r[1], -(l[1] + r[0]));
            let other = (n - k) % n;
            (re[other], im[other]) = (l[0] + r[1], l[1] - r[0]);
        }
        for k in [0, n / 2] {
            (re[k], im[k]) = (s.y[0][k][0], -s.y[1][k][0]);
        }
        plan.run(&mut s.now, &mut s.work);
        let [re, im] = &s.now;
        let scale = even / n as f32;
        let late = self.ago.is_some() && middle < (n / 2) as isize;
        for (k, ((re, im), window)) in re.iter().zip(im).zip(&plan.window).enumerate() {
            let at = middle + k as isize - (n / 2) as isize;
            if let Ok(at) = usize::try_from(at) {
                let soft = match late {
                    true => super::voice::smooth(at as f32 / SOFT),
                    false => 1.0,
                };
                let cell = &mut self.ring[(self.at + at) % RING];
                cell[0] += re * scale * window * soft;
                cell[1] -= im * scale * window * soft;
                cell[2] += window * window * soft;
            }
        }
    }

    /// LIFE: each band goes its own way through how loud the sound is around the head, and all of it is as loud as the
    /// sound is there.
    fn live(&mut self, alive: f32, s: &mut Scratch, bins: usize, rng: &mut u32) {
        let life = &mut self.life;
        let many = life.many.max(1);
        let around: f32 = life.sums.iter().sum();
        if many == PLACES {
            life.comes = (life.comes + 0.1).min(1.0);
        }
        let moves = alive * life.comes;
        let had: f32 = s.loud[..bins].iter().sum();
        let even = (around / many as f32 / had.max(1e-12)).clamp(0.1, 100.0);
        let even = even.powf((4.0 * alive).min(1.0));
        let mut bell = || 1.7 * (super::voice::random(rng) + super::voice::random(rng) - 1.0);
        for (walk, pace) in life.walk.iter_mut().zip(&mut life.pace) {
            if *walk == 0.0 && *pace == 0.0 {
                *walk = 0.5 * PLACES as f32 * (1.0 + 1.1 * bell()).abs();
            }
            // As far a frame as the sound itself goes, or less, and slowly another way.
            *pace = 0.97 * *pace + 0.035 * bell();
            *walk = (*walk + *pace).rem_euclid(2.0 * (PLACES - 1) as f32);
        }
        let at = |k: usize| {
            let walk = life.walk[k];
            ((PLACES - 1) as f32 - (walk - (PLACES - 1) as f32).abs()).max(0.0)
        };
        let wide = (bins - 1) as f32 / BANDS as f32;
        for k in 0..bins {
            let x = k as f32 / wide;
            let band = (x as usize).min(BANDS - 1);
            let place = at(band) + (at(band + 1) - at(band)) * (x - band as f32);
            let first = (place as usize).min(PLACES - 1);
            let (a, b) = (
                life.loud[first * BINS + k].sqrt(),
                life.loud[(first + 1).min(PLACES - 1) * BINS + k].sqrt(),
            );
            let live = a + (b - a) * (place - first as f32);
            let own = (even * s.loud[k]).sqrt();
            let want = own + (live - own) * moves;
            let gain = (want / s.loud[k].sqrt().max(1e-7)).min(30.0);
            for x in &mut s.x {
                x[k] = x[k].map(|v| v * gain);
            }
            s.loud[k] *= gain * gain;
        }
    }

    /// GATE and KEEP: takes out the bins that are not wanted.
    fn choose(&self, w: &Work, s: &mut Scratch, bins: usize) {
        if w.gate > 1e-3 {
            let top = s.loud[..bins].iter().fold(0.0_f32, |a, &b| a.max(b));
            // From 65 dB under the loudest to right at it.
            let least = top * 10.0_f32.powf(-6.5 * (1.0 - w.gate).powf(1.8));
            for k in 0..bins {
                if s.loud[k] < least {
                    s.loud[k] = 0.0;
                    s.x.iter_mut().for_each(|x| x[k] = [0.0; 2]);
                }
            }
        }
        if w.keep == 0 {
            return;
        }
        // A tone stands out of what lies around it; its lobe is two bins to either side.
        const AROUND: usize = 9;
        let mut sum: f32 = s.loud[..AROUND.min(bins)].iter().sum();
        s.gains[..bins].fill(0.0);
        for k in 0..bins {
            if k + AROUND < bins {
                sum += s.loud[k + AROUND];
            }
            if k > AROUND {
                sum -= s.loud[k - AROUND - 1];
            }
            let mean = sum.max(0.0) / (2 * AROUND + 1) as f32;
            if s.loud[k] > 3.2 * mean {
                s.gains[k.saturating_sub(2)..(k + 3).min(bins)].fill(1.0);
            }
        }
        for k in 0..bins {
            let gain = if w.keep == 1 {
                s.gains[k]
            } else {
                1.0 - s.gains[k]
            };
            s.x.iter_mut().for_each(|x| x[k] = x[k].map(|v| v * gain));
            s.loud[k] *= gain;
        }
    }

    /// ROBOT: the note's partials all in step, each as loud as the sound is there, in place of its own. It comes before
    /// all the others, which then work on it as on any sound.
    fn sing(&self, w: &Work, s: &mut Scratch, (n, hop): (usize, usize), bins: usize) {
        let bin = w.rate / n as f32;
        // The colour of the sound: as wide as the note's partials are apart.
        let stays = (-bin / (0.6 * w.hz).max(1.5 * bin)).exp();
        let mut run = 0.0;
        for k in 0..bins {
            run = s.loud[k] + run * stays;
            s.ups[k] = run;
        }
        run = 0.0;
        for k in (0..bins).rev() {
            s.colour[k] = (s.ups[k] + run).sqrt();
            run = (run + s.loud[k]) * stays;
        }
        for x in s.x.iter_mut().chain(&mut s.b) {
            x[..bins]
                .iter_mut()
                .for_each(|v| *v = v.map(|v| v * (1.0 - w.robot)));
        }
        // So many of them are as loud as the whole sound.
        let apart = w.hz / bin;
        let many = ((bins as f32 - 4.0) / apart) as usize;
        let had: f32 = s.loud[..bins].iter().sum();
        let has: f32 = (1..=many)
            .map(|h| s.colour[(h as f32 * apart) as usize].powi(2))
            .sum();
        // A Hann window's lobe holds one and a half of its peak.
        let even =
            w.robot * (had / (1.5 * has).max(1e-12)).sqrt() * std::f32::consts::FRAC_1_SQRT_2;
        for h in 1..=many {
            let at = h as f32 * apart;
            // Now, and one hop before.
            let was = self.robot - f64::from(w.hz) * hop as f64 / f64::from(w.rate);
            let turns = [self.robot, was].map(|at| turned(TAU * ((at * h as f64).fract() as f32)));
            let loud = s.colour[at as usize] * even;
            let first = (at.floor() as usize).saturating_sub(1);
            for k in first..(first + 4).min(bins) {
                let d = k as f32 - at;
                let lobe = match (d.abs() < 1e-3, (d.abs() - 1.0).abs() < 1e-3) {
                    (true, _) => 1.0,
                    (_, true) => 0.5,
                    _ => (PI * d).sin() / (PI * d * (1.0 - d * d)),
                };
                let sign = if k % 2 == 0 {
                    loud * lobe
                } else {
                    -loud * lobe
                };
                for (to, turn) in [&mut s.x, &mut s.b].into_iter().zip(turns) {
                    for x in to {
                        x[k] = [x[k][0] + turn[0] * sign, x[k][1] + turn[1] * sign];
                    }
                }
            }
        }
        for k in 0..bins {
            s.loud[k] = power(s.x[0][k]) + power(s.x[1][k]);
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
        let moves = w.moves();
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
                let want = w.place(hz, peak);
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
            if w.life > 1e-3 && !fresh {
                let loose = 2.0 * super::voice::random(rng) - 1.0;
                let stands = (1.0 - (w.head / w.step.max(1e-9)).abs() as f32).max(0.0);
                rot = times(rot, turned(loose * 0.12 * w.life * stands));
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
            let own: Halves = [
                (0..n).map(|k| (k as f32 * 0.37).sin()).collect(),
                (0..n).map(|k| (k as f32 * 0.011).cos()).collect(),
            ];
            let (mut x, mut work) = (own.clone(), own.clone());
            plan.run(&mut x, &mut work);
            // One of its numbers, worked out by hand.
            let mut third = [0.0_f64; 2];
            for (k, (re, im)) in own[0].iter().zip(&own[1]).enumerate() {
                let (sin, cos) = (std::f64::consts::TAU * (3 * k) as f64 / n as f64).sin_cos();
                let (re, im) = (f64::from(*re), f64::from(*im));
                third[0] += re * cos + im * sin;
                third[1] += im * cos - re * sin;
            }
            for (x, want) in x.iter().zip(third) {
                assert!((f64::from(x[3]) - want).abs() < 0.02, "{} {want}", x[3]);
            }
            x[1].iter_mut().for_each(|v| *v = -*v);
            plan.run(&mut x, &mut work);
            for k in 0..n {
                let back = [x[0][k] / n as f32, -x[1][k] / n as f32];
                assert!((back[0] - own[0][k]).abs() < 1e-4 && (back[1] - own[1][k]).abs() < 1e-4);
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
