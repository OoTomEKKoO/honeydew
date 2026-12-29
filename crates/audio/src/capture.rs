//! What was just heard: the last two minutes of the mix and of the channels that sounded first ([`LONG`]), half a minute of the
//! others, so that something good comes back without a
//! recording (owner, 28.12.). The audio thread writes into rings the app made ([`CaptureBank::seat`]) and neither waits
//! nor allocates; the app reads them while the writing is held ([`CaptureBank::hold`]). Silence is not written: after a
//! moment of it the rings stand still, so a pause never pushes out what was played before it.

use std::sync::OnceLock;
use std::sync::atomic::{AtomicBool, AtomicI32, AtomicU32, AtomicU64, Ordering::Relaxed};

/// The frames of a ring: 2 min at 48 kHz (owner, 29.12.).
pub const FRAMES: usize = 5_760_000;
/// The frames a channel that comes after the first [`LONG`] uses of its ring: 30 s. Only what is written takes memory.
pub const SHORT: usize = FRAMES / 4;
/// How many channels have a whole ring: 23 MB each.
const LONG: u32 = 8;
/// A mark of where the transport stood every so many frames.
const MARK: usize = 64;
const MARKS: usize = FRAMES / MARK;
/// The mix and up to 32 channels.
pub const SOURCES: usize = 33;
/// The mix's id beside the channels'.
pub const MIX: i32 = i32::MIN;
const FREE: i32 = i32::MIN + 1;
/// Under this it is silence (-66 dB): a hiss or the end of an echo does not push out what was played.
const SILENCE: f32 = 5e-4;
/// What a stored sample is scaled by: 6 dB of room over full scale.
const SCALE: f32 = 32_767.0 / 2.0;

// A mark: whether there is one, whether something begins there, whether the transport rolled, and its tick / 256.
const THERE: u64 = 1 << 63;
const BEGINS: u64 = 1 << 62;
const ROLLED: u64 = 1 << 61;
const TICK: u64 = ROLLED - 1;

/// The rings.
pub struct CaptureBank {
    rings: [OnceLock<Box<[AtomicU32]>>; SOURCES],
    ids: [AtomicI32; SOURCES],
    /// The frames each ring goes round in; 0 until it sounds.
    round: [AtomicU32; SOURCES],
    /// How many channels have a whole ring.
    long: AtomicU32,
    marks: Box<[AtomicU64]>,
    /// Frames written since the start.
    written: AtomicU64,
    rate: AtomicU32,
    held: AtomicBool,
    /// Frames of silence in a row.
    quiet: AtomicU32,
    /// The next mark begins something.
    begins: AtomicBool,
    rolled: AtomicBool,
}

/// A stretch without a pause in it, in frames since the start.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Stretch {
    pub from: u64,
    pub to: u64,
    /// The song played.
    pub rolled: bool,
}

/// A part to take out: its frames, and the song tick it begins at where the song played.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Part {
    pub from: u64,
    pub to: u64,
    pub tick: Option<u64>,
}

impl Default for CaptureBank {
    fn default() -> Self {
        Self {
            rings: std::array::from_fn(|_| OnceLock::new()),
            ids: std::array::from_fn(|k| AtomicI32::new(if k == 0 { MIX } else { FREE })),
            round: std::array::from_fn(|k| AtomicU32::new(if k == 0 { FRAMES as u32 } else { 0 })),
            long: AtomicU32::new(0),
            marks: (0..MARKS).map(|_| AtomicU64::new(0)).collect(),
            written: AtomicU64::new(0),
            rate: AtomicU32::new(0),
            held: AtomicBool::new(false),
            quiet: AtomicU32::new(0),
            begins: AtomicBool::new(true),
            rolled: AtomicBool::new(false),
        }
    }
}

/// A ring of zeros, which takes memory only as far as it is written.
fn ring() -> Box<[AtomicU32]> {
    let zeros = Box::into_raw(vec![0_u32; FRAMES].into_boxed_slice());
    // SAFETY: an `AtomicU32` has the size, the alignment and the bit patterns of a `u32`, and the box is owned here alone.
    unsafe { Box::from_raw(zeros as *mut [AtomicU32]) }
}

impl CaptureBank {
    /// The app's: the place of channel `id` ([`MIX`]: the mix), its ring made ready; `None` once all are taken.
    pub fn seat(&self, id: i32) -> Option<usize> {
        let k = (self.ids.iter())
            .position(|i| i.load(Relaxed) == id)
            .or_else(|| self.ids.iter().position(|i| i.load(Relaxed) == FREE))?;
        self.ids[k].store(id, Relaxed);
        self.rings[k].get_or_init(ring);
        Some(k)
    }

    /// The app's: the output runs at `rate`. Another one than before begins anew.
    pub fn at_rate(&self, rate: u32) {
        if self.rate.swap(rate, Relaxed) != rate {
            self.clear();
        }
    }

    /// Forgets everything; the channels keep their places.
    pub fn clear(&self) {
        for mark in &self.marks {
            mark.store(0, Relaxed);
        }
        self.begins.store(true, Relaxed);
    }

    /// Nothing is written while it is `on`: what is looked at stays.
    pub fn hold(&self, on: bool) {
        self.held.store(on, Relaxed);
        if on {
            self.begins.store(true, Relaxed);
        }
    }

    pub fn rate(&self) -> u32 {
        self.rate.load(Relaxed)
    }

    /// The audio thread's: `frames` come, the mix `peak` loud, with the transport at `tick` going `step` ticks a frame
    /// (`rolling`: it moves). Where they go; `None`: they are not kept.
    pub fn begin(
        &self,
        frames: usize,
        (tick, step, rolling): (f64, f64, bool),
        peak: f32,
    ) -> Option<u64> {
        if self.held.load(Relaxed) {
            return None;
        }
        let quiet = match peak > SILENCE {
            true => 0,
            false => (self.quiet.load(Relaxed)).saturating_add(frames as u32),
        };
        self.quiet.store(quiet, Relaxed);
        if quiet > 2 * self.rate().max(8_000) {
            self.begins.store(true, Relaxed);
            return None;
        }
        if self.rolled.swap(rolling, Relaxed) != rolling {
            self.begins.store(true, Relaxed);
        }
        let from = self.written.load(Relaxed);
        let first = from.next_multiple_of(MARK as u64);
        for at in (first..from + frames as u64).step_by(MARK) {
            let tick = ((tick + (at - from) as f64 * step).max(0.0) * 256.0) as u64 & TICK;
            let begins = match self.begins.swap(false, Relaxed) {
                true => BEGINS,
                false => 0,
            };
            let rolled = if rolling { ROLLED } else { 0 };
            let mark = THERE | begins | rolled | tick;
            self.marks[at as usize / MARK % MARKS].store(mark, Relaxed);
        }
        Some(from)
    }

    /// The audio thread's: what the source in place `seat` sounded like from frame `at` on.
    pub fn write(&self, seat: usize, at: u64, left: &[f32], right: &[f32]) {
        let Some(ring) = self.rings.get(seat).and_then(OnceLock::get) else {
            return;
        };
        let mut round = self.round[seat].load(Relaxed) as usize;
        let pack = |v: f32| (v * SCALE).clamp(-32_768.0, 32_767.0) as i16 as u16;
        for (k, (l, r)) in left.iter().zip(right).enumerate() {
            let v = u32::from(pack(*l)) << 16 | u32::from(pack(*r));
            if round == 0 {
                if v == 0 {
                    continue;
                }
                // Its first sound: the whole ring for the first channels, a part of it for the others.
                round = match self.long.fetch_add(1, Relaxed) < LONG {
                    true => FRAMES,
                    false => SHORT,
                };
                self.round[seat].store(round as u32, Relaxed);
            }
            let cell = &ring[(at as usize + k) % round];
            // A ring nothing sounded in stays untouched, and so takes no memory.
            if v != 0 || cell.load(Relaxed) != 0 {
                cell.store(v, Relaxed);
            }
        }
    }

    /// The audio thread's: the frames of [`Self::begin`] are written.
    pub fn end(&self, frames: usize) {
        self.written.fetch_add(frames as u64, Relaxed);
    }

    /// The marks there are, oldest first, with their frames.
    fn marks(&self) -> impl Iterator<Item = (u64, u64)> {
        let end = self.written.load(Relaxed);
        // The oldest block may be half overwritten: a little less than the whole ring.
        let from = end.saturating_sub((FRAMES - 16 * MARK) as u64);
        (from.next_multiple_of(MARK as u64)..end)
            .step_by(MARK)
            .map(|at| (at, self.marks[at as usize / MARK % MARKS].load(Relaxed)))
            .filter(|m| m.1 & THERE != 0)
    }

    /// The app's: what is there, oldest first, parted by its pauses; none under a quarter second.
    pub fn stretches(&self) -> Vec<Stretch> {
        let mut all: Vec<Stretch> = Vec::new();
        for (at, mark) in self.marks() {
            match all.last_mut() {
                Some(s) if mark & BEGINS == 0 && at == s.to => s.to = at + MARK as u64,
                _ => all.push(Stretch {
                    from: at,
                    to: at + MARK as u64,
                    rolled: mark & ROLLED != 0,
                }),
            }
        }
        let least = u64::from(self.rate() / 4);
        all.retain(|s| s.to - s.from >= least);
        all
    }

    /// The app's: the last `bars` bars of `s` (`None`: all of it), each `bar` ticks long and `step` ticks a frame; from
    /// bar line to bar line where the song played.
    pub fn part(&self, s: Stretch, bars: Option<u32>, (bar, step): (u64, f64)) -> Part {
        let Some(bars) = bars.filter(|_| step > 0.0) else {
            let tick = self.tick(s.from).filter(|_| s.rolled);
            return Part {
                from: s.from,
                to: s.to,
                tick,
            };
        };
        let long = (f64::from(bars) * bar as f64 / step).round() as u64;
        let back = |to: u64| to.saturating_sub(long).max(s.from);
        if !s.rolled {
            let (from, to) = (back(s.to), s.to);
            return Part {
                from,
                to,
                tick: None,
            };
        }
        let lines = self.bar_lines(s, (bar, step));
        // The last bar line, or the end where not one whole bar came before it.
        let to = (lines.last().copied())
            .filter(|&l| l - s.from >= long.min((bar as f64 / step) as u64))
            .unwrap_or(s.to);
        let from = back(to);
        Part {
            from,
            to,
            tick: self.tick(from),
        }
    }

    /// The app's: from `from` to `to`, frames within `s`, with the song tick it begins at where the song played.
    pub fn cut(&self, s: Stretch, from: u64, to: u64) -> Part {
        let tick = self.tick(from).filter(|_| s.rolled);
        Part { from, to, tick }
    }

    /// The app's: where a part of `s` can begin and end, in order: at its ends and at every bar between them. A bar is
    /// `bar` ticks long, `step` ticks a frame; with the song standing they count back from the end.
    pub fn cuts(&self, s: Stretch, (bar, step): (u64, f64)) -> Vec<u64> {
        let long = ((bar as f64 / step.max(1e-9)) as u64).max(MARK as u64);
        let inner = match s.rolled {
            true => self.bar_lines(s, (bar, step)),
            false => (1..=(s.to - s.from) / long)
                .rev()
                .map(|k| s.to - k * long)
                .collect(),
        };
        let mut all = vec![s.from];
        // A sliver before the first bar is no part of its own.
        let least = long / 16;
        all.extend(
            inner
                .into_iter()
                .filter(|l| *l > s.from + least && *l + least < s.to),
        );
        all.push(s.to);
        all
    }

    /// Where the bars of `s` begin, a loop's wrap among them.
    fn bar_lines(&self, s: Stretch, (bar, step): (u64, f64)) -> Vec<u64> {
        let mut lines: Vec<u64> = Vec::new();
        let mut last = None;
        for (at, mark) in self.marks().filter(|m| (s.from..s.to).contains(&m.0)) {
            let tick = (mark & TICK) as f64 / 256.0;
            let index = (tick / bar as f64) as u64;
            let into = (tick - (index * bar) as f64) / step;
            let crossed = last.is_some_and(|(was, t)| was != index || tick < t);
            if crossed || (last.is_none() && into < 2.0 * MARK as f64) {
                lines.push((at as f64 - into).round().max(s.from as f64) as u64);
            }
            last = Some((index, tick));
        }
        // A loop whose end is a bar passes that bar and wraps at the same place: one line, not two.
        lines.dedup_by(|b, a| b.abs_diff(*a) < 4 * MARK as u64);
        lines
    }

    /// The song tick at `frame`, to the nearest one.
    fn tick(&self, frame: u64) -> Option<u64> {
        let at = (frame / MARK as u64) as usize % MARKS;
        let mark = |k: usize| Some(self.marks[k % MARKS].load(Relaxed)).filter(|m| m & THERE != 0);
        let (a, b) = (mark(at)?, mark(at + 1));
        let a = (a & TICK) as f64 / 256.0;
        // Between two marks, unless a wrap lies there: then what comes after it.
        let k = (frame % MARK as u64) as f64 / MARK as f64;
        let tick = match b.map(|b| (b & TICK) as f64 / 256.0) {
            Some(b) if b < a && k > 0.0 => b,
            Some(b) if b >= a => a + k * (b - a),
            _ => a,
        };
        Some(tick.round() as u64)
    }

    /// What channel `id` sounded like at a frame, both sides packed: silence where its ring no longer has it.
    fn heard(&self, id: i32) -> Option<impl Fn(u64) -> u32> {
        let k = self.ids.iter().position(|i| i.load(Relaxed) == id)?;
        let ring = self.rings[k].get()?;
        let round = Some(self.round[k].load(Relaxed) as usize).filter(|r| *r > 0)?;
        let written = self.written.load(Relaxed);
        let first = written.saturating_sub((round - 16 * MARK) as u64);
        Some(move |at: u64| match at >= first {
            true => ring[at as usize % round].load(Relaxed),
            false => 0,
        })
    }

    /// The app's: the ring of channel `id` over `part`, left and right; silence where it has none.
    pub fn read(&self, id: i32, part: Part) -> [Vec<f32>; 2] {
        let n = (part.to - part.from) as usize;
        let Some(heard) = self.heard(id) else {
            return [vec![0.0; n], vec![0.0; n]];
        };
        let (mut left, mut right) = (Vec::with_capacity(n), Vec::with_capacity(n));
        for at in part.from..part.to {
            let v = heard(at);
            left.push(f32::from((v >> 16) as u16 as i16) / SCALE);
            right.push(f32::from(v as u16 as i16) / SCALE);
        }
        [left, right]
    }

    /// The app's: the wave of channel `id` over `part` in `n` steps, the lowest and the highest of each, its two sides as
    /// one.
    pub fn wave(&self, id: i32, part: Part, n: usize) -> Vec<(f32, f32)> {
        let Some(heard) = self.heard(id) else {
            return vec![(0.0, 0.0); n];
        };
        let long = part.to - part.from;
        (0..n as u64)
            .map(|k| {
                let (a, b) = (k * long / n as u64, (k + 1) * long / n as u64);
                let every = ((b - a) / 256).max(1) as usize;
                (a..b)
                    .step_by(every)
                    .fold((0.0_f32, 0.0_f32), |(low, high), at| {
                        let v = heard(part.from + at);
                        let sum = i32::from((v >> 16) as u16 as i16) + i32::from(v as u16 as i16);
                        let v = sum as f32 / (2.0 * SCALE);
                        (low.min(v), high.max(v))
                    })
            })
            .collect()
    }

    /// The app's: how loud channel `id` was over `part`, in `n` steps, looked at here and there.
    pub fn peaks(&self, id: i32, part: Part, n: usize) -> Vec<f32> {
        let Some(heard) = self.heard(id) else {
            return vec![0.0; n];
        };
        let long = part.to - part.from;
        (0..n as u64)
            .map(|k| {
                let (a, b) = (k * long / n as u64, (k + 1) * long / n as u64);
                let every = ((b - a) / 96).max(1) as usize;
                (a..b).step_by(every).fold(0.0, |p: f32, at| {
                    let v = heard(part.from + at);
                    let (l, r) = ((v >> 16) as u16 as i16, v as u16 as i16);
                    p.max(f32::from(l.unsigned_abs().max(r.unsigned_abs())) / SCALE)
                })
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const STEP: f64 = 128.0 * 120.0 / 60.0 / 48_000.0;
    const BAR: u64 = 512;

    /// Plays `frames` of `level` at `tick`, in blocks; the tick after them.
    fn play(bank: &CaptureBank, frames: usize, mut tick: f64, rolling: bool, level: f32) -> f64 {
        for _ in 0..frames / 480 {
            let block = [level; 480];
            if let Some(at) = bank.begin(480, (tick, STEP, rolling), level) {
                bank.write(0, at, &block, &block);
                bank.end(480);
            }
            tick += 480.0 * STEP;
            if tick >= 1024.0 {
                tick -= 1024.0;
            }
        }
        tick
    }

    fn bank() -> CaptureBank {
        let bank = CaptureBank::default();
        bank.at_rate(48_000);
        assert_eq!(bank.seat(MIX), Some(0));
        bank
    }

    #[test]
    fn silence_is_not_kept_and_parts_what_was_played() {
        let bank = bank();
        play(&bank, 96_000, 0.0, true, 0.5);
        play(&bank, 48_000 * 60, 0.0, false, 0.0);
        play(&bank, 96_000, 0.0, false, 0.25);
        let s = bank.stretches();
        assert_eq!(s.iter().filter(|s| s.rolled).count(), 1);
        assert!(s.len() >= 2, "{s:?}");
        assert!(
            bank.written.load(Relaxed) < 48_000 * 8,
            "a minute of nothing"
        );
        let first = bank.read(MIX, bank.part(s[0], None, (BAR, STEP)));
        assert!((first[0][100] - 0.5).abs() < 1e-3);
    }

    /// Two bars at 120 are 4 s; the loop is two bars long.
    #[test]
    fn a_part_runs_from_bar_line_to_bar_line_over_the_loops_wrap() {
        let bank = bank();
        // Nine and a half seconds from the third beat on.
        play(&bank, 456_000, 256.0, true, 0.5);
        let s = *bank.stretches().last().unwrap();
        for (bars, tick) in [(1, 0), (2, 512), (4, 512)] {
            let part = bank.part(s, Some(bars), (BAR, STEP));
            // The last line is 9 s in: tick 512 of the loop's second round.
            assert!(part.to.abs_diff(432_000) < 8, "{part:?}");
            let long = (u64::from(bars) * 96_000).min(432_000);
            assert!((part.to - part.from).abs_diff(long) < 8, "{part:?}");
            assert!(part.tick.unwrap().abs_diff(tick) < 2 || part.tick.unwrap().abs_diff(1024) < 2);
        }
    }

    /// A part can begin and end at every bar, and at the ends of what was played.
    #[test]
    fn the_cuts_are_the_bars() {
        let bank = bank();
        play(&bank, 456_000, 256.0, true, 0.5);
        let s = *bank.stretches().last().unwrap();
        let cuts = bank.cuts(s, (BAR, STEP));
        let want = [0, 48_000, 144_000, 240_000, 336_000, 432_000, 456_000];
        assert_eq!(cuts.len(), want.len(), "{cuts:?}");
        for (cut, want) in cuts.iter().zip(want) {
            assert!(cut.abs_diff(want) <= 64, "{cuts:?}");
        }
        let part = bank.cut(s, cuts[1], cuts[2]);
        assert!(part.tick.unwrap().abs_diff(512) < 2, "{part:?}");
        // With the song standing they count back from the end.
        let still = Stretch { rolled: false, ..s };
        let cuts = bank.cuts(still, (BAR, STEP));
        assert_eq!(cuts[cuts.len() - 2], s.to - 96_000);
        assert_eq!(bank.cut(still, cuts[0], s.to).tick, None);
        assert!(bank.wave(MIX, part, 8).iter().all(|w| w.1 > 0.49));
    }

    #[test]
    fn what_is_looked_at_stays_and_the_oldest_goes_first() {
        let bank = bank();
        play(&bank, FRAMES + 48_000 * 3, 0.0, true, 0.5);
        let s = bank.stretches();
        assert_eq!(s.len(), 1);
        assert!(s[0].to - s[0].from <= FRAMES as u64);
        bank.hold(true);
        let was = bank.written.load(Relaxed);
        play(&bank, 48_000, 0.0, true, 0.1);
        assert_eq!(bank.written.load(Relaxed), was);
        bank.hold(false);
        play(&bank, 48_000, 0.0, true, 0.1);
        assert_eq!(bank.stretches().len(), 2);
    }

    /// The first eight channels to sound are kept for two minutes, a ninth for half a minute; one that is silent takes no place.
    #[test]
    fn the_first_channels_to_sound_are_kept_the_longest() {
        let bank = bank();
        let seats: Vec<usize> = (0..10).map(|id| bank.seat(id).unwrap()).collect();
        let (loud, none) = ([0.5; 480], [0.0; 480]);
        for _ in 0..60 * 100 {
            let at = bank.begin(480, (0.0, STEP, false), 0.5).unwrap();
            bank.write(0, at, &loud, &loud);
            for (id, &seat) in seats.iter().enumerate() {
                let of = if id == 3 { &none } else { &loud };
                bank.write(seat, at, of, of);
            }
            bank.end(480);
        }
        let all = Part {
            from: 0,
            to: 48_000 * 60,
            tick: None,
        };
        let begins = |id| bank.peaks(id, all, 4).iter().position(|&p| p > 0.4);
        assert_eq!(begins(MIX), Some(0));
        assert_eq!((begins(0), begins(8), begins(3)), (Some(0), Some(0), None));
        assert_eq!(begins(9), Some(2));
        assert_eq!(bank.read(9, all)[0][48_000 * 20], 0.0);
        assert!((bank.read(9, all)[0][48_000 * 40] - 0.5).abs() < 1e-3);
    }

    #[test]
    fn every_channel_has_a_place_until_none_is_left() {
        let bank = bank();
        assert_eq!(bank.seat(5), Some(1));
        assert_eq!(bank.seat(9), Some(2));
        assert_eq!(bank.seat(5), Some(1));
        assert_eq!(
            bank.peaks(
                77,
                Part {
                    from: 0,
                    to: 64,
                    tick: None
                },
                4
            ),
            [0.0; 4]
        );
    }
}
