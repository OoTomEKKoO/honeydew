//! What an audio clip's editor does to its sample without touching the file: warp markers, and slices that can be
//! moved, repeated, reversed, pitched, faded and muted. [`ClipEdit`] is the plan, kept with the clip; [`Render`] plays it
//! into a buffer in order, off the audio thread ([`crate::drums::Stretching`] streams it as it streams a plain stretch).
//!
//! Positions are shares (0 … 1): `src` of the source, `dst` of the stretched whole. So a tempo change, which only
//! changes the whole's length, leaves the plan as it is, and an edit never changes that length.
//!
//! - **Warp.** The markers ([`Pin`]) pin a place of the source to a place in time; between two of them the time runs
//!   straight. The ends are pinned to each other.
//! - **Modes.** [`WarpMode::Tones`] stretches in long grains, one run over all markers. [`WarpMode::Beats`] starts afresh
//!   on every hit and plays its attack untouched, stretching only what rings after it. [`WarpMode::Repitch`] plays
//!   faster or slower as a tape does.
//! - **Slices** play in their list's order, each as long as it is between its warped ends, so the whole keeps its length.
//!   A slice repeated n times plays an n-th of it n times: the one at [`Slice::part`], from its start unless it is slid
//!   along. Backwards too, so that the attack stays in, at the end of each.
//! - Pieces join over a short crossfade that ends where the new one starts, so an attack is never faded.

use std::sync::Arc;

use crate::sample::SampleData;

mod figure;
pub use figure::Shape;
use figure::Voice;

/// How the sample is stretched between the markers.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum WarpMode {
    #[default]
    Tones,
    Beats,
    Repitch,
}

impl WarpMode {
    pub const ALL: [Self; 3] = [Self::Beats, Self::Tones, Self::Repitch];

    pub fn name(self) -> &'static str {
        match self {
            Self::Tones => "TONES",
            Self::Beats => "BEATS",
            Self::Repitch => "REPITCH",
        }
    }

    /// Its byte in a file.
    pub fn byte(self) -> u8 {
        match self {
            Self::Tones => 0,
            Self::Beats => 1,
            Self::Repitch => 2,
        }
    }

    pub fn from_byte(byte: u8) -> Self {
        match byte {
            1 => Self::Beats,
            2 => Self::Repitch,
            _ => Self::Tones,
        }
    }
}

/// A warp marker: the source's place `src` sounds at `dst`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pin {
    pub src: f64,
    pub dst: f64,
    /// Set or moved by hand: `TIGHTEN` and `SWING` leave it alone.
    pub hand: bool,
}

/// A slice: the source from `start` to `end` and what is done to it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Slice {
    pub start: f64,
    pub end: f64,
    /// A factor, 1 as it is.
    pub gain: f32,
    /// Semitones.
    pub pitch: f32,
    /// How often its start plays in its time, 1 once.
    pub repeat: u8,
    /// Where the part that repeats lies, 0 at the slice's start … 1 at its end, whichever way it plays.
    pub part: f32,
    /// How much of it rings, 1 all.
    pub decay: f32,
    /// How long it fades in at its start and out at its end, in milliseconds. [`SLICE_FADE`] is no more than the join of
    /// two pieces, which a cut always has: nothing clicks, and the attack stays.
    pub fade: [f32; 2],
    pub reverse: bool,
    pub mute: bool,
    /// What it is made into, beyond all that ([`figure`]).
    pub shape: Shape,
}

/// The fades a slice has as it is cut, and the longest one, in milliseconds.
pub const SLICE_FADE: f32 = 2.0;
pub const MAX_SLICE_FADE: f32 = 500.0;

impl Slice {
    pub fn new(start: f64, end: f64) -> Self {
        Self {
            start,
            end,
            gain: 1.0,
            pitch: 0.0,
            repeat: 1,
            part: 0.0,
            decay: 1.0,
            fade: [SLICE_FADE; 2],
            reverse: false,
            mute: false,
            shape: Shape::Plain,
        }
    }

    /// Nothing is done to it.
    pub fn is_plain(&self) -> bool {
        *self == Self::new(self.start, self.end)
    }
}

/// The most repeats of a slice.
pub const MAX_REPEAT: u8 = 16;
/// The most markers, slices and hits a plan holds (a file may name any number).
pub const MAX_ITEMS: usize = 1024;
/// The least share between two markers or slice ends.
pub const MIN_GAP: f64 = 1e-4;
/// A part between two markers plays at most this many times slower or faster than the whole does.
pub const MAX_BEND: f64 = 8.0;

/// The plan of a clip's edit (module docs).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ClipEdit {
    pub mode: WarpMode,
    /// The hits found in the source, ascending: where [`WarpMode::Beats`] starts afresh and what `TIGHTEN` moves.
    pub hits: Vec<f64>,
    /// Ascending in both `src` and `dst`, strictly inside 0 … 1.
    pub pins: Vec<Pin>,
    /// How far `TIGHTEN` pulls the hits to the grid, 0 … 1, and `SWING` the off steps, 0 … 1.
    pub tighten: f32,
    pub swing: f32,
    /// In playing order; empty: not sliced. Cut, they are the whole source once; a take of `FLIP` may play a part of it twice
    /// in the place of another, as long as that one was.
    pub slices: Vec<Slice>,
}

/// A stretch of the edited clip that plays the source straight: for drawing it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Span {
    pub out: (f64, f64),
    /// From the first to the last: descending in a reversed slice.
    pub src: (f64, f64),
    /// The level at its start and end (gain, decay and mute).
    pub level: (f32, f32),
    /// How loud it rings on between them: its gain, the shares of its slice's time it runs over, and the decay.
    ringing: (f32, (f32, f32), f32),
    /// The slice it is of (its place in the list); 0 without slices.
    pub slice: usize,
}

impl Span {
    /// The level at the share `k` of the way.
    pub fn level_at(&self, k: f32) -> f32 {
        let (gain, (a, b), decay) = self.ringing;
        gain * ring(a + (b - a) * k, decay)
    }
}

impl ClipEdit {
    /// Whether it leaves the sound of a sample as it is, one that is stretched or pitched otherwise (`stretched`) or not.
    pub fn is_plain(&self, stretched: bool) -> bool {
        (self.mode == WarpMode::Tones || !stretched)
            && self.pins.iter().all(|p| (p.src - p.dst).abs() < 1e-9)
            && self.slices.iter().all(Slice::is_plain)
            && self.slices.windows(2).all(|w| w[0].end == w[1].start)
    }

    /// Makes a plan from anywhere (a file) hold its invariants: finite, in order, in range. Slices that are no parts of
    /// the source, or nowhere near as long as it all together, go.
    pub fn mend(&mut self) {
        let inside = |x: f64| x > 0.0 && x < 1.0;
        self.hits.retain(|&h| (0.0..1.0).contains(&h));
        self.hits.sort_by(f64::total_cmp);
        self.hits.dedup();
        self.hits.truncate(MAX_ITEMS);
        self.pins.retain(|p| inside(p.src) && inside(p.dst));
        self.pins.sort_by(|a, b| a.src.total_cmp(&b.src));
        self.pins.truncate(MAX_ITEMS);
        let mut last = Pin {
            src: 0.0,
            dst: 0.0,
            hand: false,
        };
        self.pins.retain(|p| {
            let keep = p.src - last.src >= MIN_GAP && p.dst - last.dst >= MIN_GAP;
            if keep {
                last = *p;
            }
            keep
        });
        let unit = |v: f32, or: f32| if v.is_finite() { v.clamp(0.0, 1.0) } else { or };
        (self.tighten, self.swing) = (unit(self.tighten, 0.0), unit(self.swing, 0.0));
        for s in &mut self.slices {
            s.gain = if s.gain.is_finite() {
                s.gain.clamp(0.0, 4.0)
            } else {
                1.0
            };
            s.pitch = if s.pitch.is_finite() {
                s.pitch.clamp(-24.0, 24.0)
            } else {
                0.0
            };
            s.repeat = s.repeat.clamp(1, MAX_REPEAT);
            s.decay = unit(s.decay, 1.0).max(0.01);
            s.part = unit(s.part, 0.0);
            s.fade = s.fade.map(|ms| match ms.is_finite() {
                true => ms.clamp(SLICE_FADE, MAX_SLICE_FADE),
                false => SLICE_FADE,
            });
        }
        let parts = (self.slices.iter()).all(|s| s.start >= 0.0 && s.end <= 1.0 && s.end > s.start);
        // Markers moved since a part was copied leave them a little longer or shorter: that is evened out ([`Self::places`]).
        if !parts || !(0.5..=2.0).contains(&self.total()) || self.slices.len() > MAX_ITEMS {
            self.slices.clear();
        }
    }

    /// The markers with the pinned ends.
    fn knots(&self) -> impl Iterator<Item = (f64, f64)> + '_ {
        let pins = self.pins.iter().map(|p| (p.src, p.dst));
        std::iter::once((0.0, 0.0))
            .chain(pins)
            .chain(std::iter::once((1.0, 1.0)))
    }

    /// Where the source's place `src` sounds, slices aside.
    pub fn warped(&self, src: f64) -> f64 {
        through(self.knots(), src)
    }

    /// The source's place that sounds at `dst`, slices aside.
    pub fn unwarped(&self, dst: f64) -> f64 {
        through(self.knots().map(|(s, d)| (d, s)), dst)
    }

    /// The slices, or the whole as one.
    fn whole_or_slices(&self) -> Vec<Slice> {
        match self.slices.is_empty() {
            true => vec![Slice::new(0.0, 1.0)],
            false => self.slices.clone(),
        }
    }

    /// How long all slices are together, as they lie in the warped source: 1, but where one is a copy and a marker moved.
    fn total(&self) -> f64 {
        (self.slices.iter())
            .map(|s| self.warped(s.end) - self.warped(s.start))
            .sum()
    }

    /// Where each slice plays: (start, end) in the list's order; the last ends at 1.
    pub fn places(&self) -> Vec<(f64, f64)> {
        let mut at = 0.0;
        let total = if self.slices.is_empty() {
            1.0
        } else {
            self.total()
        };
        let even = match (total - 1.0).abs() > 1e-9 && total > 0.0 {
            true => 1.0 / total,
            false => 1.0,
        };
        let mut places: Vec<(f64, f64)> = (self.whole_or_slices().iter())
            .map(|s| {
                let from = at;
                at += (self.warped(s.end) - self.warped(s.start)) * even;
                (from, at)
            })
            .collect();
        if let Some(last) = places.last_mut() {
            last.1 = 1.0;
        }
        places
    }

    /// The edited clip as straight parts of the source, in time order.
    pub fn spans(&self) -> Vec<Span> {
        let mut spans = Vec::new();
        let slices = self.whole_or_slices();
        let places = self.places();
        let figures = figure::figures(&slices, &places);
        for (index, (s, &place)) in slices.iter().zip(&places).enumerate() {
            if let Some(figure) = &figures[index] {
                for v in &figure.voices {
                    v.draw(self, s, index, &mut spans);
                }
                continue;
            }
            for run in self.runs(s, place) {
                // The markers inside, as times of the run.
                let mut cuts: Vec<f64> = vec![0.0, run.len];
                for (_, d) in self.knots() {
                    let t = (d - run.from) * run.dir;
                    if t > 1e-12 && t < run.len - 1e-12 {
                        cuts.push(t);
                    }
                }
                cuts.sort_by(f64::total_cmp);
                let level = |t: f64| {
                    if s.mute {
                        return 0.0;
                    }
                    s.gain * ring((t / run.len) as f32, s.decay)
                };
                for w in cuts.windows(2) {
                    let src = |t: f64| self.unwarped(run.from + run.dir * t);
                    spans.push(Span {
                        out: (run.at + w[0], run.at + w[1]),
                        src: (src(w[0]), src(w[1])),
                        level: (level(w[0]), level(w[1])),
                        ringing: (
                            if s.mute { 0.0 } else { s.gain },
                            ((w[0] / run.len) as f32, (w[1] / run.len) as f32),
                            s.decay,
                        ),
                        slice: index,
                    });
                }
            }
        }
        spans
    }

    /// The playings of `s` in its `place`: one, or its repeats, each as long as the others.
    fn runs(&self, s: &Slice, place: (f64, f64)) -> impl Iterator<Item = Run> + use<> {
        let n = s.repeat.max(1);
        let len = (place.1 - place.0) / f64::from(n);
        // The room the repeated part can be slid in.
        let slid = (place.1 - place.0 - len) * f64::from(s.part);
        let (from, dir) = match s.reverse {
            true if n > 1 => (self.warped(s.start) + slid + len, -1.0),
            true => (self.warped(s.end), -1.0),
            false => (self.warped(s.start) + slid, 1.0),
        };
        (0..n).map(move |k| Run {
            at: place.0 + len * f64::from(k),
            from,
            dir,
            len,
        })
    }

    /// Its bits, for a cache key: equal only for plans that sound the same.
    pub fn bits(&self) -> Vec<u64> {
        let mut bits = vec![self.mode.byte().into(), self.pins.len() as u64];
        bits.extend((self.pins.iter()).flat_map(|p| [p.src.to_bits(), p.dst.to_bits()]));
        for s in &self.slices {
            bits.extend([
                s.start.to_bits(),
                s.end.to_bits(),
                u64::from(s.gain.to_bits()) << 32 | u64::from(s.pitch.to_bits()),
                u64::from(s.decay.to_bits()) << 32
                    | u64::from(s.shape.byte()) << 16
                    | u64::from(s.repeat) << 2
                    | u64::from(s.reverse) << 1
                    | u64::from(s.mute),
                u64::from(s.fade[0].to_bits()) << 32 | u64::from(s.fade[1].to_bits()),
                if s.repeat > 1 {
                    s.part.to_bits().into()
                } else {
                    0
                },
            ]);
        }
        if self.mode == WarpMode::Beats {
            bits.extend(self.hits.iter().map(|h| h.to_bits()));
        }
        bits
    }
}

/// `x` through the straight lines between `knots`, ascending from the first's x to the last's.
fn through(knots: impl Iterator<Item = (f64, f64)>, x: f64) -> f64 {
    let mut last = (0.0, 0.0);
    for k in knots {
        if x <= k.0 && k.0 > last.0 {
            return last.1 + (k.1 - last.1) * (x - last.0) / (k.0 - last.0);
        }
        last = k;
    }
    last.1
}

/// How loud a slice still is at the share `t` of its time with the `decay` share ringing. Up to a half it falls from the
/// start on; over that it first stands at its full level, the longer the nearer to all of it: the last steps of the knob
/// only take the very end away.
fn ring(t: f32, decay: f32) -> f32 {
    if decay >= 1.0 {
        return 1.0;
    }
    let end = decay.max(0.01);
    let stands = end * (2.0 * end - 1.0).max(0.0);
    (1.0 - (t - stands).max(0.0) / (end - stands))
        .max(0.0)
        .powf(1.5)
}

/// How loud a slice's fades of `fade` leave its place `t` of `len` (all in one unit): both fit into it, the longer one
/// giving way with the shorter.
pub fn faded(t: f64, len: f64, fade: [f64; 2]) -> f32 {
    let both = fade[0] + fade[1];
    let k = if both > len { len / both } else { 1.0 };
    let side = |t: f64, fade: f64| match fade > 0.0 {
        true => (std::f64::consts::FRAC_PI_2 * (t / (fade * k)).clamp(0.0, 1.0)).sin(),
        false => 1.0,
    };
    (side(t, fade[0]) * side(len - t, fade[1])) as f32
}

/// One playing of a slice: it starts at `at` in the clip and plays the warped source from `from` on, forwards or
/// backwards (`dir`), for `len`. All shares.
struct Run {
    at: f64,
    from: f64,
    dir: f64,
    len: f64,
}

/// The crossfade into a piece, in frames: it ends where the piece starts.
const JOIN: usize = 96;
/// The hop of the grains: short for [`WarpMode::Beats`], long for [`WarpMode::Tones`] and pitched slices.
const HOP_BEATS: usize = 512;
const HOP_TONES: usize = 1024;
/// A hit's attack, which [`WarpMode::Beats`] plays untouched, in seconds: at most half of its part.
const ATTACK: f64 = 0.06;

/// A piece of the render: it plays from frame `out` on, `len` frames, along `map` (its own frames to source frames from
/// `base` on, in the direction `dir`), read at the rate `rate` (the pitch).
struct Piece {
    out: usize,
    len: usize,
    base: f64,
    dir: f64,
    map: Vec<(f64, f64)>,
    rate: f64,
    hop: usize,
    gain: f32,
    decay: f32,
    /// Its slice's fades, in frames; 0 where the join alone does.
    fade: [f64; 2],
    /// Where in its run it starts and how long that is, in frames: a slice rings over its whole run.
    run: (f64, f64),
}

impl Piece {
    /// The source frames from `base` that the piece's frame `t` plays; before its start, as it goes on.
    fn target(&self, t: f64) -> f64 {
        if t < 0.0 {
            return t * self.rate;
        }
        through(self.map.iter().copied(), t)
    }
}

/// The piece being rendered: its next own frame (negative in its crossfade in), and where its last grain goes on, in
/// frames at the piece's pitch.
struct Head {
    piece: usize,
    t: isize,
    next: Option<isize>,
}

/// A [`ClipEdit`] of a sample, rendered in order ([`Self::upto`]). Off the audio thread: it allocates.
pub struct Render {
    source: [Arc<[f32]>; 2],
    stereo: bool,
    frames: usize,
    pieces: Vec<Piece>,
    /// What the shaped slices play, on top.
    voices: Vec<Sounding>,
    head: Head,
    /// Frames from `done` on, still summing.
    sum: [Vec<f32>; 2],
    done: usize,
}

impl Render {
    /// `edit` of `sample` at `frames` frames in all, everything `semitones` higher.
    pub fn new(sample: &SampleData, edit: &ClipEdit, frames: usize, semitones: f64) -> Self {
        let left = sample.left.clone();
        let right = sample.right.clone().unwrap_or_else(|| left.clone());
        Self {
            source: [left, right],
            stereo: sample.right.is_some(),
            frames,
            pieces: pieces(sample, edit, frames, semitones),
            voices: sounding(sample, edit, frames, semitones),
            head: Head {
                piece: 0,
                t: 0,
                next: None,
            },
            sum: [Vec::new(), Vec::new()],
            done: 0,
        }
    }

    /// The next frames, up to frame `upto` of the whole at least, and the right channel of a stereo sample.
    pub fn upto(&mut self, upto: usize) -> (Vec<f32>, Option<Vec<f32>>) {
        let upto = upto.min(self.frames);
        while self.head.piece < self.pieces.len() && self.settled() < upto {
            self.grain();
        }
        let n = match self.head.piece < self.pieces.len() {
            true => self.settled().saturating_sub(self.done),
            false => self.frames - self.done,
        };
        for v in &self.voices {
            for c in 0..if self.stereo { 2 } else { 1 } {
                v.add(&self.source[c], self.done, n, &mut self.sum[c]);
            }
        }
        self.done += n;
        let [left, right] = &mut self.sum;
        let take = |sum: &mut Vec<f32>| {
            sum.resize(sum.len().max(n), 0.0);
            sum.drain(..n).collect::<Vec<f32>>()
        };
        let (left, right) = (take(left), take(right));
        (left, self.stereo.then_some(right))
    }

    /// The crossfade between piece `k` − 1 and piece `k`.
    fn join(&self, k: usize) -> usize {
        match (
            k.checked_sub(1).map(|p| &self.pieces[p]),
            self.pieces.get(k),
        ) {
            (Some(a), Some(b)) => JOIN.min(a.len / 2).min(b.len / 2),
            _ => 0,
        }
    }

    /// The frames nothing is added to any more.
    fn settled(&self) -> usize {
        let Some(p) = self.pieces.get(self.head.piece) else {
            return self.frames;
        };
        let end = p.out + p.len - self.join(self.head.piece + 1);
        p.out
            .saturating_add_signed(self.head.t)
            .min(end)
            .max(self.done)
    }

    /// The next hop of the current piece, added to the sum: a grain that lines up with how the last one goes on, faded
    /// in over it.
    fn grain(&mut self) {
        let k = self.head.piece;
        let p = &self.pieces[k];
        let (fade_in, fade_out) = (self.join(k) as isize, self.join(k + 1) as isize);
        let t0 = self.head.t;
        let len = p.len as isize;
        let n = (p.hop as isize).min(len - t0);
        // Nothing plays past the piece's own source, where the next hit is: the last grains start early enough.
        let travel = p.map.last().map_or(0.0, |k| k.1) / p.rate;
        let last = ((travel - n as f64).round() as isize).max(0);
        let target = ((p.target(t0 as f64) / p.rate).round() as isize).min(last);
        let read = |c: usize, i: isize| {
            if i as f64 > travel {
                return 0.0;
            }
            sample_at(&self.source[c], p.base + p.dir * i as f64 * p.rate)
        };
        let stereo = self.stereo;
        let (from, start) = match self.head.next {
            None => (target, target),
            // A run on is no splice: small drifts wait until they matter.
            Some(on) if on <= last && (target - on).unsigned_abs() <= p.hop / 16 => (on, on),
            Some(on) => {
                let mono = |i: isize| match stereo {
                    true => read(0, i) + read(1, i),
                    false => read(0, i),
                };
                (on, line_up(&mono, on, target, p.hop).min(last))
            }
        };
        for c in 0..if stereo { 2 } else { 1 } {
            let sum = &mut self.sum[c];
            for i in 0..n {
                let t = t0 + i;
                let mut v = read(c, start + i);
                if start != from {
                    let x = (std::f32::consts::FRAC_PI_2 * i as f32 / p.hop as f32).sin();
                    v = v * x * x + read(c, from + i) * (1.0 - x * x);
                }
                let rung = (p.run.0 + t.max(0) as f64) / p.run.1.max(1.0);
                let mut level = p.gain * ring(rung as f32, p.decay);
                if p.fade != [0.0; 2] {
                    level *= faded(p.run.0 + t.max(0) as f64, p.run.1, p.fade);
                }
                if t < 0 {
                    // Backwards, what comes before the start is the next hit: silence instead.
                    level *= match p.dir > 0.0 {
                        true => (t + fade_in) as f32 / fade_in as f32,
                        false => 0.0,
                    };
                } else if p.dir < 0.0 {
                    level *= (t as f32 / JOIN as f32).min(1.0);
                }
                if t >= len - fade_out {
                    level *= (len - t) as f32 / fade_out as f32;
                }
                let Ok(at) = usize::try_from(p.out as isize + t - self.done as isize) else {
                    continue;
                };
                if sum.len() <= at {
                    sum.resize(at + 1, 0.0);
                }
                sum[at] += v * level;
            }
        }
        self.head.t += n;
        self.head.next = Some(start + p.hop as isize);
        if self.head.t >= len {
            self.head = Head {
                piece: k + 1,
                t: -(self.join(k + 1) as isize),
                next: None,
            };
        }
    }
}

/// The grain start near `target` that best goes on from `on`, by normalised correlation: every fourth start on every
/// fourth frame, then the starts around the best.
fn line_up(read: &dyn Fn(isize) -> f32, on: isize, target: isize, hop: usize) -> isize {
    let seek = hop as isize / 4;
    let natural: Vec<f32> = (0..hop as isize).map(|i| read(on + i)).collect();
    let first = target - seek - 4;
    let around: Vec<f32> = (first..target + seek + 4 + hop as isize)
        .map(read)
        .collect();
    let score = |start: isize, step: usize| {
        let at = (start - first) as usize;
        let (mut dot, mut energy) = (0.0f32, 1e-9f32);
        for i in (0..hop).step_by(step) {
            let v = around[at + i];
            dot += v * natural[i];
            energy += v * v;
        }
        dot / energy.sqrt()
    };
    let best = |starts: &mut dyn Iterator<Item = isize>, step: usize| {
        starts
            .map(|s| (s, score(s, step)))
            .fold((target, f32::MIN), |a, b| if b.1 > a.1 { b } else { a })
            .0
    };
    let coarse = best(&mut (-seek..=seek).step_by(4).map(|d| target + d), 4);
    best(&mut (coarse - 3..=coarse + 3), 2)
}

/// Frame `x` of `data`, between its frames by a cubic; silence outside.
fn sample_at(data: &[f32], x: f64) -> f32 {
    let i = x.floor();
    let f = (x - i) as f32;
    let at = |k: isize| {
        usize::try_from(i as isize + k)
            .ok()
            .and_then(|k| data.get(k))
            .copied()
            .unwrap_or(0.0)
    };
    if f == 0.0 {
        return at(0);
    }
    let (a, b, c, d) = (at(-1), at(0), at(1), at(2));
    b + 0.5 * f * (c - a + f * (2.0 * a - 5.0 * b + 4.0 * c - d + f * (3.0 * (b - c) + d - a)))
}

/// The pieces of `edit`'s render of `sample` over `frames` frames.
fn pieces(sample: &SampleData, edit: &ClipEdit, frames: usize, semitones: f64) -> Vec<Piece> {
    let source = sample.frames() as f64;
    if frames == 0 || source == 0.0 {
        return Vec::new();
    }
    let whole = frames as f64;
    let mut pieces: Vec<Piece> = Vec::new();
    let slices = edit.whole_or_slices();
    let places = edit.places();
    let figures = figure::figures(&slices, &places);
    for ((s, &place), figure) in slices.iter().zip(&places).zip(&figures) {
        let pitch = ((semitones + f64::from(s.pitch)) / 12.0).exp2();
        for run in edit.runs(s, place) {
            // The run's times where a new piece starts, and the markers inside.
            let time = |dst: f64| (dst - run.from) * run.dir;
            let inside = |t: &f64| *t * whole > 1.0 && (run.len - *t) * whole > 1.0;
            let knots: Vec<f64> = edit.knots().map(|k| time(k.1)).filter(inside).collect();
            let mut cuts: Vec<f64> = match edit.mode {
                WarpMode::Tones => Vec::new(),
                WarpMode::Repitch => knots.clone(),
                // Backwards a hit has no attack to keep.
                WarpMode::Beats if s.reverse => Vec::new(),
                WarpMode::Beats => (edit.hits.iter())
                    .map(|&h| time(edit.warped(h)))
                    .filter(inside)
                    .collect(),
            };
            cuts.extend([0.0, run.len]);
            cuts.sort_by(f64::total_cmp);
            let frame = |t: f64| (((run.at + t) * whole).round() as usize).min(frames);
            let src = |t: f64| edit.unwarped(run.from + run.dir * t) * source;
            for w in cuts.windows(2) {
                let (out, end) = (frame(w[0]), frame(w[1]));
                if end <= out {
                    continue;
                }
                // Backwards, the first frame played is the one before the end.
                let base = src(w[0]).round();
                let local = |t: f64| ((t - w[0]) * whole, (src(t) - base) * run.dir);
                let mut map = vec![(0.0, 0.0)];
                let (len, travel) = local(w[1]);
                if edit.mode == WarpMode::Beats && !s.reverse {
                    let attack = (ATTACK * f64::from(sample.sample_rate))
                        .min(len / 2.0)
                        .min(travel / 2.0)
                        .max(0.0);
                    // What rings after the attack runs straight to the next hit, over any marker.
                    map.push((attack, attack));
                } else {
                    map.extend(
                        (knots.iter())
                            .filter(|&&t| t > w[0] && t < w[1])
                            .map(|&t| local(t)),
                    );
                }
                map.push((len.max(1.0), travel.max(0.0)));
                let rate = match edit.mode {
                    WarpMode::Repitch => pitch * (travel / len).clamp(1.0 / 64.0, 64.0),
                    _ => pitch,
                };
                pieces.push(Piece {
                    out,
                    len: end - out,
                    base: if s.reverse { base - 1.0 } else { base },
                    dir: run.dir,
                    map,
                    rate,
                    hop: match edit.mode {
                        WarpMode::Beats => HOP_BEATS,
                        _ => HOP_TONES,
                    },
                    gain: if s.mute || figure.is_some() {
                        0.0
                    } else {
                        s.gain
                    },
                    decay: s.decay,
                    fade: s.fade.map(|ms| match ms > SLICE_FADE {
                        true => f64::from(ms) / 1000.0 * f64::from(sample.sample_rate),
                        false => 0.0,
                    }),
                    run: (w[0] * whole, run.len * whole),
                });
            }
        }
    }
    pieces
}

/// A voice of a shaped slice as it is rendered: a tape read at the sample's own pitch, whatever the clip is stretched to.
struct Sounding {
    voice: Voice,
    /// Where it starts in the whole and how long it is, in frames.
    at: f64,
    len: f64,
    /// Source frames a frame, before its curve.
    rate: f64,
    /// Its source, in frames: nothing outside is read.
    source: (f64, f64),
    gain: f32,
    decay: f32,
    fade: [f64; 2],
    /// The slice's place, in frames, over which it rings and fades.
    place: (f64, f64),
}

impl Sounding {
    /// Adds its part of the `n` frames from `done` on to `sum`.
    fn add(&self, source: &[f32], done: usize, n: usize, sum: &mut Vec<f32>) {
        let from = (self.at.ceil().max(0.0) as usize).max(done);
        let to = ((self.at + self.len).ceil().max(0.0) as usize).min(done + n);
        if from >= to {
            return;
        }
        if sum.len() < to - done {
            sum.resize(to - done, 0.0);
        }
        let (lo, hi) = self.source;
        let join = (JOIN as f64).min(0.5 * self.len);
        for (k, out) in sum[from - done..to - done].iter_mut().enumerate() {
            let t = (from + k) as f64 - self.at;
            let way = self.voice.curve.travel(t / self.len) * self.len * self.rate;
            let whole = self.len * self.rate;
            let x = match self.voice.way {
                figure::Way::On => lo + way,
                figure::Way::Back => hi - 1.0 - way,
                figure::Way::Into => lo + whole - 1.0 - way,
            };
            if x < lo || x > hi - 1.0 {
                continue;
            }
            // The source's end may come before the voice's: no click there either.
            let edge = match self.voice.way {
                figure::Way::On => hi - 1.0 - x,
                _ => x - lo,
            };
            // A start that is an attack keeps it but for the first instant.
            let mut level = (t / 24.0).min(1.0) * ((self.len - t) / join).min(1.0);
            level *= (edge / join).min(1.0);
            let rung = (from + k) as f64 - self.place.0;
            level *= f64::from(self.voice.gain(t / self.len) * self.gain)
                * f64::from(ring((rung / self.place.1) as f32, self.decay));
            if self.fade != [0.0; 2] {
                level *= f64::from(faded(rung, self.place.1, self.fade));
            }
            *out += sample_at(source, x) * level as f32;
        }
    }
}

/// The voices of the shaped slices of `edit`.
fn sounding(sample: &SampleData, edit: &ClipEdit, frames: usize, semitones: f64) -> Vec<Sounding> {
    let (source, whole) = (sample.frames() as f64, frames as f64);
    let slices = edit.whole_or_slices();
    let places = edit.places();
    let mut all = Vec::new();
    for (s, figure) in slices.iter().zip(figure::figures(&slices, &places)) {
        let Some(figure) = figure.filter(|_| !s.mute) else {
            continue;
        };
        let pitch = ((semitones + f64::from(s.pitch)) / 12.0).exp2();
        let ms = f64::from(sample.sample_rate) / 1000.0;
        for voice in figure.voices {
            let own = &slices[voice.slice];
            let place = places[voice.slice];
            let stretch = (own.end - own.start) * source / ((place.1 - place.0) * whole).max(1.0);
            let rate = match edit.mode {
                WarpMode::Repitch => pitch * stretch.clamp(1.0 / 64.0, 64.0),
                _ => pitch,
            };
            all.push(Sounding {
                at: voice.at * whole,
                len: (voice.len * whole).max(1.0),
                rate: rate * voice.rate,
                source: (own.start * source, own.end * source),
                gain: s.gain,
                decay: s.decay,
                fade: (s.fade).map(|f| {
                    if f > SLICE_FADE {
                        f64::from(f) * ms
                    } else {
                        0.0
                    }
                }),
                place: (
                    figure.place.0 * whole,
                    (figure.place.1 - figure.place.0) * whole,
                ),
                voice,
            });
        }
    }
    all
}

#[cfg(test)]
mod tests {
    use super::*;

    const RATE: u32 = 44_100;

    fn sample(left: Vec<f32>) -> SampleData {
        SampleData {
            sample_rate: RATE,
            left: left.into(),
            right: None,
            ..SampleData::default()
        }
    }

    /// Hits (a click and a ringing tone) at `at` (frames) in `n` frames.
    fn hits(n: usize, at: &[usize]) -> SampleData {
        let mut left = vec![0.0f32; n];
        for &a in at {
            for i in 0..6000.min(n - a) {
                let t = i as f32 / RATE as f32;
                left[a + i] += (t * 220.0 * std::f32::consts::TAU).cos() * (-t * 30.0).exp();
            }
        }
        sample(left)
    }

    fn render(s: &SampleData, edit: &ClipEdit, frames: usize) -> Vec<f32> {
        let mut r = Render::new(s, edit, frames, 0.0);
        let mut out = Vec::new();
        while out.len() < frames {
            let (l, _) = r.upto(out.len() + 1000);
            assert!(!l.is_empty(), "stuck at {}", out.len());
            out.extend(l);
        }
        assert_eq!(out.len(), frames);
        assert!(out.iter().all(|v| v.is_finite()));
        out
    }

    fn slices(ends: &[f64]) -> Vec<Slice> {
        ends.windows(2).map(|w| Slice::new(w[0], w[1])).collect()
    }

    #[test]
    fn a_plain_plan_renders_the_source_in_every_mode() {
        let s = hits(40_000, &[0, 10_000, 25_000]);
        for mode in WarpMode::ALL {
            let edit = ClipEdit {
                mode,
                hits: vec![0.0, 0.25, 0.625],
                slices: slices(&[0.0, 0.25, 0.625, 1.0]),
                ..ClipEdit::default()
            };
            assert!(edit.is_plain(false));
            for (i, (a, b)) in render(&s, &edit, 40_000).iter().zip(&*s.left).enumerate() {
                assert!((a - b).abs() < 1e-4, "{mode:?} frame {i}: {a} for {b}");
            }
        }
    }

    #[test]
    fn a_marker_moves_its_hit_to_its_time() {
        let s = hits(40_000, &[0, 10_000, 25_000]);
        let edit = ClipEdit {
            mode: WarpMode::Beats,
            hits: vec![0.0, 0.25, 0.625],
            pins: vec![Pin {
                src: 0.25,
                dst: 0.3,
                hand: true,
            }],
            ..ClipEdit::default()
        };
        assert_eq!(edit.warped(0.25), 0.3);
        assert!((edit.unwarped(edit.warped(0.8)) - 0.8).abs() < 1e-12);
        let out = render(&s, &edit, 40_000);
        // The attack as it is, at its new time, and next to nothing just before it.
        for i in 0..1000 {
            assert!((out[12_000 + i] - s.left[10_000 + i]).abs() < 1e-4, "{i}");
        }
        assert!(out[11_000..11_900].iter().all(|v| v.abs() < 0.05));
    }

    #[test]
    fn slices_move_repeat_reverse_and_mute() {
        let s = hits(40_000, &[0, 10_000, 20_000, 30_000]);
        let mut edit = ClipEdit {
            slices: slices(&[0.0, 0.25, 0.5, 0.75, 1.0]),
            ..ClipEdit::default()
        };
        edit.slices.swap(0, 3);
        edit.slices[1].mute = true;
        edit.slices[2].repeat = 4;
        edit.slices[3].reverse = true;
        assert!(!edit.is_plain(false));
        let out = render(&s, &edit, 40_000);
        assert!((out[0] - 1.0).abs() < 1e-3);
        assert!(out[10_200..19_800].iter().all(|v| *v == 0.0));
        for k in 0..4 {
            assert!((out[20_000 + 2500 * k] - 1.0).abs() < 0.02, "repeat {k}");
        }
        // Backwards: its loud attack ends the clip.
        let peak = |r: std::ops::Range<usize>| out[r].iter().fold(0.0f32, |p, v| p.max(v.abs()));
        assert!(peak(39_000..40_000) > 0.8 && peak(31_000..33_000) < 0.1);
        // Drawn as it plays.
        let spans = edit.spans();
        assert_eq!(spans.len(), 7);
        assert_eq!(spans[0].src, (0.75, 1.0));
        assert_eq!(spans[1].level, (0.0, 0.0));
        assert_eq!(spans[6].src, (0.25, 0.0));
        assert_eq!(spans.last().unwrap().out.1, 1.0);
    }

    #[test]
    fn the_last_steps_of_the_decay_only_take_the_end_away() {
        for t in 0..=100 {
            let t = t as f32 / 100.0;
            // Never louder with less of it, and no jump between two steps of the knob.
            for step in 1..100 {
                let (a, b) = (step as f32 / 100.0, (step + 1) as f32 / 100.0);
                assert!(ring(t, a) <= ring(t, b) + 1e-6, "{t} {a}");
            }
        }
        assert_eq!(ring(0.8, 0.96), 1.0);
        assert!(ring(0.5, 0.75) > 0.5 && ring(0.76, 0.75) == 0.0);
        assert_eq!(ring(0.25, 0.5), 0.5f32.powf(1.5));
    }

    #[test]
    fn a_repeat_keeps_the_attack_backwards_and_its_part_can_be_slid() {
        let runs = |reverse: bool, part: f32| {
            let mut s = Slice::new(0.0, 0.5);
            (s.repeat, s.reverse, s.part) = (4, reverse, part);
            let edit = ClipEdit {
                slices: vec![s, Slice::new(0.5, 1.0)],
                ..ClipEdit::default()
            };
            let spans = edit.spans();
            assert_eq!(spans.len(), 5);
            assert!(spans[..4].iter().all(|r| r.src == spans[0].src));
            spans[0].src
        };
        assert_eq!(runs(false, 0.0), (0.0, 0.125));
        // The slice's start, where it is struck, sounds last in each.
        assert_eq!(runs(true, 0.0), (0.125, 0.0));
        assert_eq!(runs(false, 1.0), (0.375, 0.5));
        assert_eq!(runs(true, 1.0), (0.5, 0.375));
        assert_eq!(runs(true, 0.5), (0.3125, 0.1875));
    }

    #[test]
    fn a_slice_fades_in_and_out_over_its_own_time() {
        let s = sample(vec![0.5; 48_000]);
        let mut edit = ClipEdit {
            slices: slices(&[0.0, 0.5, 1.0]),
            ..ClipEdit::default()
        };
        let plain = render(&s, &edit, 48_000);
        edit.slices[1].fade = [100.0, 50.0];
        let out = render(&s, &edit, 48_000);
        let rate = s.sample_rate as usize;
        assert_eq!(out[..20_000], plain[..20_000], "the other slice stays");
        let ms = |ms: usize| 24_000 + ms * rate / 1000;
        assert!(out[ms(1)].abs() < 0.03, "{}", out[ms(1)]);
        assert!((out[ms(50)] / 0.5 - 0.707).abs() < 0.03, "{}", out[ms(50)]);
        assert!((out[ms(200)] - 0.5).abs() < 0.01);
        assert!(out[47_990].abs() < 0.02);
        // Two fades longer than the slice share it.
        assert_eq!(faded(0.5, 1.0, [2.0, 2.0]), faded(0.5, 1.0, [0.5, 0.5]));
    }

    #[test]
    fn a_stretch_keeps_the_pitch_and_repitch_does_not() {
        let tone = |hz: f32| {
            let turn = std::f32::consts::TAU * hz / RATE as f32;
            sample((0..44_100).map(|i| (i as f32 * turn).sin()).collect())
        };
        let crossings = |out: &[f32]| out.windows(2).filter(|w| w[0] < 0.0 && w[1] >= 0.0).count();
        let of = |mode| {
            let edit = ClipEdit {
                mode,
                ..ClipEdit::default()
            };
            crossings(&render(&tone(200.0), &edit, 88_200))
        };
        assert!((395..=405).contains(&of(WarpMode::Tones)));
        assert!((198..=202).contains(&of(WarpMode::Repitch)));
    }

    #[test]
    fn a_broken_plan_is_mended() {
        let pin = |src, dst| Pin {
            src,
            dst,
            hand: false,
        };
        let mut edit = ClipEdit {
            hits: vec![f64::NAN, 0.5, 0.2, 2.0],
            pins: vec![
                pin(0.5, 0.4),
                pin(0.2, 0.6),
                pin(f64::NAN, 0.1),
                pin(0.3, 0.2),
            ],
            tighten: f32::NAN,
            slices: slices(&[0.0, 0.1, 0.15]),
            ..ClipEdit::default()
        };
        edit.mend();
        assert_eq!(edit.hits, [0.2, 0.5]);
        assert_eq!(edit.pins, [pin(0.2, 0.6)]);
        assert_eq!((edit.tighten, edit.slices.len()), (0.0, 0));
        // Out of the source, and back to front.
        for bad in [[-0.1, 0.5, 1.0], [0.0, 0.5, 1.1], [0.0, 1.0, 0.5]] {
            edit.slices = slices(&bad);
            edit.mend();
            assert!(edit.slices.is_empty(), "{bad:?}");
        }
        // A take with a copy a little shorter than what it took the place of stays, and lasts as long as the sound.
        edit.slices = slices(&[0.0, 0.5, 0.9]);
        edit.mend();
        assert_eq!(edit.slices.len(), 2);
        assert!((edit.places()[1].1 - 1.0).abs() < 1e-9);
    }
}
