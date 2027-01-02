//! Two or three sounds in one audio clip, and a plan of which of them plays when (owner, 2.1.: for questions and answers).
//!
//! Lane A is the clip's own slot, so a song without them is what it was, and an app that does not know them plays A. B and C
//! are slots of their own here, each with its stretch, its slices and its takes. They last as long as A does; what comes
//! out is one sound, put together before it plays ([`honeydew_audio::comp`]).

use honeydew_audio::drums::{DEFAULTS, LEVEL, PAN, SPEED};
use honeydew_audio::sample_edit::speed_ratio;

use super::{SamplerSlot, clip_ops};

/// How many lanes a clip has at most, A with them.
pub const LANES: usize = 3;
/// Their names.
pub const NAMES: [&str; LANES] = ["A", "B", "C"];
/// How many plans there are to compare.
pub const TAKES: usize = 4;
/// The shortest part a plan has, as a share of the clip: what is under it is rounding.
const LEAST: f64 = 1e-6;
/// The most parts a plan has.
pub const MAX_PARTS: usize = 1024;

/// A lane plays up to `end`, a share of the clip, from where the part before it ended.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Part {
    pub end: f64,
    pub lane: usize,
}

/// The pictures on the `COMP` page that lay out a plan at once.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pattern {
    /// The lanes in turn, a quarter of the clip each.
    Trade,
    /// The others where A pauses.
    Answer,
    /// A, and the last one in the last quarter.
    ThreeOne,
    /// A, and the last one in the last eighth.
    FillEnd,
    /// A, and the others in the second half.
    Halves,
}

impl Pattern {
    pub const ALL: [(Self, &'static str); 5] = [
        (Self::Trade, "TRADE"),
        (Self::Answer, "ANSWER"),
        (Self::ThreeOne, "3 + 1"),
        (Self::FillEnd, "FILL END"),
        (Self::Halves, "HALVES"),
    ];

    /// The plan for `lanes` lanes. `pauses`: for each of as many equal cells of the clip, whether A is quiet there
    /// ([`pauses`]).
    pub fn plan(self, lanes: usize, pauses: &[bool]) -> Vec<Part> {
        let last = lanes.clamp(1, LANES) - 1;
        let parts = |list: &[(f64, usize)]| {
            let part = |&(end, lane)| Part { end, lane };
            list.iter().map(part).collect::<Vec<_>>()
        };
        let mut plan = match self {
            Self::Trade => (0..4)
                .map(|k| Part {
                    end: (k + 1) as f64 / 4.0,
                    lane: k % (last + 1),
                })
                .collect(),
            Self::Answer => {
                // Whoever answers next, in turn.
                let mut who = 0;
                let n = pauses.len().max(1) as f64;
                let cell = |(k, &quiet): (usize, &bool)| {
                    let new = quiet && !(k > 0 && pauses[k - 1]);
                    who += usize::from(new);
                    Part {
                        end: (k + 1) as f64 / n,
                        lane: if quiet && last > 0 {
                            1 + (who - 1) % last
                        } else {
                            0
                        },
                    }
                };
                pauses.iter().enumerate().map(cell).collect()
            }
            Self::ThreeOne => parts(&[(0.75, 0), (1.0, last)]),
            Self::FillEnd => parts(&[(0.875, 0), (1.0, last)]),
            Self::Halves if last == 2 => parts(&[(0.5, 0), (0.75, 1), (1.0, 2)]),
            Self::Halves => parts(&[(0.5, 0), (1.0, last)]),
        };
        mend(&mut plan, lanes);
        plan
    }
}

/// Where lane A is quiet, from how loud each cell of the clip is: under an eighth of the loudest, and at least the quietest
/// quarter of them, so that there is an answer to a sound without pauses too.
pub fn pauses(levels: &[f32]) -> Vec<bool> {
    let loudest = levels.iter().copied().fold(0.0, f32::max);
    let mut order = levels.to_vec();
    order.sort_by(f32::total_cmp);
    let least = order.get(levels.len() / 4).copied().unwrap_or(0.0);
    let line = least.max(0.125 * loudest);
    levels.iter().map(|&l| l < line).collect()
}

/// Puts a plan in order: parts that go forward to the end of the clip, of lanes there are, neighbours of one lane as one.
pub fn mend(plan: &mut Vec<Part>, lanes: usize) {
    let mut from = 0.0;
    let mut out: Vec<Part> = Vec::with_capacity(plan.len());
    for part in plan.iter().take(MAX_PARTS) {
        let end = match part.end.is_finite() {
            true => part.end.clamp(0.0, 1.0),
            false => continue,
        };
        if end - from < LEAST {
            continue;
        }
        from = end;
        let lane = if part.lane < lanes { part.lane } else { 0 };
        match out.last_mut() {
            Some(last) if last.lane == lane => last.end = end,
            _ => out.push(Part { end, lane }),
        }
    }
    match out.last_mut() {
        Some(last) => last.end = 1.0,
        None => out.push(Part { end: 1.0, lane: 0 }),
    }
    *plan = out;
}

/// The parts with where each begins.
pub fn spans(plan: &[Part]) -> impl Iterator<Item = (f64, f64, usize)> + '_ {
    let starts = std::iter::once(0.0).chain(plan.iter().map(|p| p.end));
    starts.zip(plan).map(|(from, p)| (from, p.end, p.lane))
}

/// A plan thrown with the dice: runs of one to four eighths of the clip, never the same lane twice in a row.
pub fn dice(lanes: usize, seed: u64) -> Vec<Part> {
    let mut next = clip_ops::numbers(seed);
    let mut pick = |n: usize| ((next() * n as f32) as usize).min(n - 1);
    // A begins more often than not: it asks.
    let mut lane = [0, 0, 0, 1, lanes.saturating_sub(1)][pick(5)].min(lanes - 1);
    let (mut plan, mut at) = (Vec::new(), 0);
    while at < 8 {
        at += [1, 1, 2, 2, 2, 3, 4][pick(7)].min(8 - at);
        plan.push(Part {
            end: at as f64 / 8.0,
            lane,
        });
        if lanes > 1 {
            lane = (lane + 1 + pick(lanes - 1)) % lanes;
        }
    }
    mend(&mut plan, lanes);
    plan
}

/// A plan in one of the four wells.
#[derive(Clone, Debug, PartialEq)]
pub struct Take {
    pub plan: Vec<Part>,
    /// `KEEP`: nothing new comes in its place, and swiping does not change it.
    pub held: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Comp {
    /// B, and C.
    pub lanes: Vec<SamplerSlot>,
    /// The lane the other pages work on.
    pub picked: usize,
    /// Who plays when.
    pub plan: Vec<Part>,
    pub takes: [Option<Take>; TAKES],
    /// The take that plays; `None`: a plan by hand while all four are held.
    pub now: Option<usize>,
    /// Where the next one goes, unless what is there is held.
    pub next: usize,
}

impl Comp {
    /// A clip's second lane, and the first plan.
    pub fn new(lane: SamplerSlot, plan: Vec<Part>) -> Self {
        let mut comp = Self {
            lanes: vec![lane],
            picked: 1,
            plan: Vec::new(),
            takes: Default::default(),
            now: None,
            next: 0,
        };
        comp.give(plan, true);
        comp
    }

    /// How many lanes there are, A with them.
    pub fn count(&self) -> usize {
        self.lanes.len() + 1
    }

    fn free(&self) -> Option<usize> {
        let order = || (0..TAKES).map(|k| (self.next + k) % TAKES);
        let empty = order().find(|&k| self.takes[k].is_none());
        empty.or_else(|| order().find(|&k| self.takes[k].as_ref().is_some_and(|t| !t.held)))
    }

    /// Plays `plan`. It belongs to the take that plays, unless that is held or `fresh` asks for a well of its own. Whether
    /// anything changed.
    pub fn give(&mut self, mut plan: Vec<Part>, fresh: bool) -> bool {
        mend(&mut plan, self.count());
        if plan == self.plan && self.now.is_some() {
            return false;
        }
        let open = (self.now).filter(|&k| self.takes[k].as_ref().is_some_and(|t| !t.held));
        let well = open.filter(|_| !fresh).or_else(|| {
            let k = self.free()?;
            self.next = (k + 1) % TAKES;
            Some(k)
        });
        if let Some(k) = well {
            self.takes[k] = Some(Take {
                plan: plan.clone(),
                held: false,
            });
        }
        self.now = well;
        self.plan = plan;
        true
    }

    /// Lays out `plan` at once: it goes into a well of its own, unless one has it already, which then plays.
    pub fn lay(&mut self, mut plan: Vec<Part>) -> bool {
        mend(&mut plan, self.count());
        let has = |t: &Option<Take>| t.as_ref().is_some_and(|t| t.plan == plan);
        match self.takes.iter().position(has) {
            Some(k) => self.pick(k),
            None => self.give(plan, true),
        }
    }

    /// A throw of the dice into a well of its own, unlike what is in any; none while all are held.
    pub fn throw(&mut self, seed: u64) -> bool {
        if self.free().is_none() {
            return false;
        }
        let known = |plan: &Vec<Part>| {
            *plan == self.plan || self.takes.iter().flatten().any(|t| t.plan == *plan)
        };
        let throws = (0..64).map(|k| dice(self.count(), seed.wrapping_add(k)));
        let Some(plan) = throws.into_iter().find(|p| !known(p)) else {
            return false;
        };
        self.give(plan, true)
    }

    /// Plays take `k`.
    pub fn pick(&mut self, k: usize) -> bool {
        let Some(take) = &self.takes[k] else {
            return false;
        };
        let changed = self.now != Some(k);
        (self.plan, self.now) = (take.plan.clone(), Some(k));
        changed
    }

    /// Holds the take that plays, or lets it go. A plan by hand without a well has none to hold.
    pub fn keep(&mut self) -> bool {
        let take = self.now.and_then(|k| self.takes[k].as_mut());
        take.map(|t| t.held = !t.held).is_some()
    }

    /// The plan with lane `lane` from `from` to `to`.
    pub fn swiped(plan: &[Part], (from, to): (f64, f64), lane: usize) -> Vec<Part> {
        let (from, to) = (from.min(to).max(0.0), from.max(to).min(1.0));
        let mut out = Vec::with_capacity(plan.len() + 2);
        let mut done = to - from < LEAST;
        if done {
            return plan.to_vec();
        }
        // What ends before it, the part it begins in, the new one, and the rest.
        for (start, end, old) in spans(plan) {
            if start < from {
                let end = end.min(from);
                out.push(Part { end, lane: old });
            }
            if !done && end > from {
                out.push(Part { end: to, lane });
                done = true;
            }
            if end > to {
                out.push(Part { end, lane: old });
            }
        }
        out
    }

    /// Another lane, which the others pages then work on. Nobody plays it yet: that is for the plan.
    pub fn add(&mut self, lane: SamplerSlot) -> bool {
        if self.count() >= LANES {
            return false;
        }
        self.lanes.push(lane);
        self.picked = self.lanes.len();
        true
    }

    /// Takes lane `k` (B or C) out: what it played is A's.
    fn take_out(&mut self, k: usize) {
        self.lanes.remove(k - 1);
        let count = self.count();
        let moved = |plan: &mut Vec<Part>| {
            for part in plan.iter_mut() {
                part.lane = match part.lane {
                    l if l == k => 0,
                    l if l > k => l - 1,
                    l => l,
                };
            }
            mend(plan, count);
        };
        moved(&mut self.plan);
        (self.takes.iter_mut().flatten()).for_each(|t| moved(&mut t.plan));
        self.picked = 0;
    }
}

/// How long `slot`'s sound lasts against its file's own length.
pub(crate) fn lasting(slot: &SamplerSlot) -> f64 {
    let ratio = match slot.file.stretch_mode {
        0 => 1.0,
        _ => slot.file.stretch_ratio,
    };
    ratio / speed_ratio(slot.params[SPEED])
}

impl SamplerSlot {
    /// How many lanes the clip has: 1 without others.
    pub fn lanes(&self) -> usize {
        self.file.comp.as_ref().map_or(1, |c| c.count())
    }

    /// Lane `k`: 0 is the clip's own slot.
    pub fn lane(&self, k: usize) -> &Self {
        let other = (self.file.comp.as_ref()).and_then(|c| c.lanes.get(k.checked_sub(1)?));
        other.unwrap_or(self)
    }

    /// Which lane the editor's pages work on.
    pub fn picked(&self) -> usize {
        let picked = self.file.comp.as_ref().map_or(0, |c| c.picked);
        picked.min(self.lanes() - 1)
    }

    /// The lane the editor's pages work on.
    pub fn worked(&self) -> &Self {
        self.lane(self.picked())
    }

    /// Lane `k` by itself, as a clip of its own would have it.
    pub fn solo(&self, k: usize) -> Self {
        let mut slot = self.lane(k).clone();
        slot.file.comp = None;
        slot
    }

    /// Stretches this lane, whose file is `own` seconds long, to a clip of `whole` seconds: to all of it where it is about as
    /// long, else so that it goes into it, or the clip into it, a whole number of times.
    pub fn fit_to(&mut self, own: f64, whole: f64) {
        let natural = own * lasting(self);
        let times = natural / whole;
        if !(times.is_finite() && times > 0.0) {
            return;
        }
        let aim = match times {
            t if t < 0.75 => whole / (1.0 / t).round(),
            t if t > 4.0 / 3.0 => whole * t.round(),
            _ => whole,
        };
        let before = match self.file.stretch_mode {
            0 => 1.0,
            _ => self.file.stretch_ratio,
        };
        // A hair longer, so that no rounding brings its first frames back at the clip's end.
        let ratio = before * (aim + 1e-4) / natural;
        (self.file.stretch_mode, self.file.stretch_ratio) = (1, ratio.clamp(0.25, 4.0));
    }

    /// Fits lane `k`, or all but A where that is a new one, to A. `seconds`: how long a lane's file is.
    pub fn fit_lanes(&mut self, k: usize, seconds: impl Fn(&Self) -> Option<f64>) {
        let Some(whole) = seconds(self).map(|s| s * lasting(self)) else {
            return;
        };
        let lanes = self.file.comp.iter_mut().flat_map(|c| &mut c.lanes);
        for (_, lane) in lanes.enumerate().filter(|(i, _)| k == 0 || i + 1 == k) {
            if let Some(own) = seconds(lane) {
                lane.fit_to(own, whole);
            }
        }
    }

    /// Changes the lane the editor's pages work on. The others last as long as A: where A gets longer they do too.
    pub fn work<R>(&mut self, change: impl FnOnce(&mut Self) -> R) -> R {
        let picked = self.picked();
        if let Some(lane) = picked.checked_sub(1) {
            let comp = self.file.comp.as_mut().expect("a lane is picked");
            return change(&mut comp.lanes[lane]);
        }
        let before = lasting(self);
        let out = change(self);
        self.follow(lasting(self) / before);
        out
    }

    /// The other lanes last `by` times as long.
    pub(crate) fn follow(&mut self, by: f64) {
        if !(by.is_finite() && by > 0.0) || by == 1.0 {
            return;
        }
        for lane in self.file.comp.iter_mut().flat_map(|c| &mut c.lanes) {
            if lane.file.stretch_mode != 0 {
                lane.file.stretch_ratio *= by;
            }
        }
    }

    /// What is done to the whole clip: its params and whether it plays backwards. A clip with lanes has level, pan, speed and
    /// `REV` of each in the sound they are put together to ([`crate::sample_cache`]).
    pub fn outer(&self) -> ([f32; 11], bool) {
        let mut params = self.params;
        if self.file.comp.is_none() {
            return (params, self.file.reverse);
        }
        for k in [LEVEL, PAN, SPEED] {
            params[k] = DEFAULTS[k];
        }
        (params, false)
    }

    /// The slots that name a sample: this one and its other lanes.
    pub fn sounds(&self) -> impl Iterator<Item = &Self> {
        std::iter::once(self).chain(self.file.comp.iter().flat_map(|c| &c.lanes))
    }

    /// Does `change` to this slot and its other lanes.
    pub fn each_sound(&mut self, mut change: impl FnMut(&mut Self)) {
        (self.file.comp.iter_mut().flat_map(|c| &mut c.lanes)).for_each(&mut change);
        change(self);
    }

    /// Takes lane `k` out of the clip. Without A, B takes its place; with one left it is a plain clip again.
    pub fn drop_lane(&mut self, k: usize) -> bool {
        let Some(mut comp) = self.file.comp.take() else {
            return false;
        };
        if k > comp.lanes.len() {
            self.file.comp = Some(comp);
            return false;
        }
        if k == 0 {
            // B's sound moves to A's place, which keeps the clip's id; then B is the one taken out, and what was A's or
            // B's is A's.
            let mut b = comp.lanes[0].clone();
            b.file.id = self.file.id;
            *self = b;
            comp.take_out(1);
        } else {
            comp.take_out(k);
        }
        self.file.comp = (!comp.lanes.is_empty()).then_some(comp);
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn plan(list: &[(f64, usize)]) -> Vec<Part> {
        let part = |&(end, lane)| Part { end, lane };
        list.iter().map(part).collect()
    }

    fn named(name: &str) -> SamplerSlot {
        SamplerSlot {
            name: name.into(),
            ..SamplerSlot::default()
        }
    }

    #[test]
    fn a_swipe_takes_its_part_and_nothing_else() {
        let old = plan(&[(0.5, 0), (1.0, 1)]);
        let swiped = |from, to, lane| {
            let mut new = Comp::swiped(&old, (from, to), lane);
            mend(&mut new, 3);
            new
        };
        assert_eq!(
            swiped(0.1, 0.2, 1),
            plan(&[(0.1, 0), (0.2, 1), (0.5, 0), (1.0, 1)])
        );
        assert_eq!(swiped(0.6, 0.4, 2), plan(&[(0.4, 0), (0.6, 2), (1.0, 1)]));
        assert_eq!(swiped(0.0, 1.0, 2), plan(&[(1.0, 2)]));
        assert_eq!(swiped(0.25, 0.5, 1), plan(&[(0.25, 0), (1.0, 1)]));
        assert_eq!(swiped(0.5, 1.5, 0), plan(&[(1.0, 0)]));
        assert_eq!(swiped(0.3, 0.3, 2), old);
    }

    #[test]
    fn a_plan_that_makes_no_sense_is_mended() {
        let mut bad = plan(&[(0.5, 7), (0.2, 1), (f64::NAN, 1), (0.7, 1), (3.0, 1)]);
        mend(&mut bad, 2);
        assert_eq!(bad, plan(&[(0.5, 0), (1.0, 1)]));
        let mut none = Vec::new();
        mend(&mut none, 2);
        assert_eq!(none, plan(&[(1.0, 0)]));
    }

    #[test]
    fn the_patterns_are_what_their_pictures_show() {
        let quiet = [false, true, false, true];
        let of = |p: Pattern, lanes| p.plan(lanes, &quiet);
        assert_eq!(
            of(Pattern::Trade, 3),
            plan(&[(0.25, 0), (0.5, 1), (0.75, 2), (1.0, 0)])
        );
        assert_eq!(
            of(Pattern::Answer, 3),
            plan(&[(0.25, 0), (0.5, 1), (0.75, 0), (1.0, 2)])
        );
        assert_eq!(of(Pattern::ThreeOne, 2), plan(&[(0.75, 0), (1.0, 1)]));
        assert_eq!(of(Pattern::FillEnd, 3), plan(&[(0.875, 0), (1.0, 2)]));
        assert_eq!(of(Pattern::Halves, 2), plan(&[(0.5, 0), (1.0, 1)]));
        // One that never pauses is answered where it is quietest.
        let found = pauses(&[1.0, 0.9, 0.8, 0.7, 1.0, 0.9, 0.6, 0.9]);
        assert_eq!(found.iter().filter(|q| **q).count(), 2);
        assert!(found[6] && found[3]);
    }

    #[test]
    fn another_sound_is_made_as_long_as_the_clip() {
        let lasts = |own: f64| {
            let mut lane = named("b");
            lane.fit_to(own, 4.0);
            (own * lasting(&lane) * 1000.0).round() / 1000.0
        };
        assert_eq!(lasts(3.5), 4.0);
        assert_eq!(lasts(4.6), 4.0);
        // Twice, three times; the first half of a longer one.
        assert_eq!(lasts(2.1), 2.0);
        assert_eq!(lasts(1.25), 1.333);
        assert_eq!(lasts(8.3), 8.0);
    }

    #[test]
    fn takes_fill_the_wells_and_a_held_one_stays() {
        let mut comp = Comp::new(named("b"), Pattern::Trade.plan(2, &[]));
        assert_eq!((comp.now, comp.picked, comp.count()), (Some(0), 1, 2));
        let first = comp.plan.clone();
        // By hand it is the same take.
        comp.give(plan(&[(0.5, 1), (1.0, 0)]), false);
        assert_eq!((comp.now, comp.takes[1].is_none()), (Some(0), true));
        assert!(comp.keep());
        let held = comp.plan.clone();
        // Held, a swipe makes one of its own.
        comp.give(first.clone(), false);
        assert_eq!(comp.now, Some(1));
        for seed in 0..9 {
            assert!(comp.throw(seed));
            assert_eq!(comp.takes[0].as_ref().unwrap().plan, held);
            let plans: Vec<_> = comp.takes.iter().flatten().map(|t| &t.plan).collect();
            let again = |k: usize| plans[..k].contains(&plans[k]);
            assert!(!(0..plans.len()).any(again), "{plans:?}");
        }
        assert!(comp.pick(0) && comp.plan == held);
        (comp.takes.iter_mut().flatten()).for_each(|t| t.held = true);
        assert!(!comp.throw(1));
        comp.give(first.clone(), false);
        assert_eq!((comp.now, &comp.plan), (None, &first));
    }

    #[test]
    fn a_lane_taken_out_leaves_its_parts_to_a() {
        let mut slot = named("a");
        slot.file.id = 9;
        let mut comp = Comp::new(named("b"), plan(&[(0.5, 0), (1.0, 1)]));
        assert!(comp.add(named("c")) && !comp.add(named("d")));
        comp.give(plan(&[(0.2, 0), (0.5, 1), (1.0, 2)]), false);
        slot.file.comp = Some(Box::new(comp));
        assert_eq!((slot.lanes(), slot.worked().name.as_str()), (3, "c"));
        let mut whole = slot.clone();
        assert!(slot.drop_lane(1));
        let comp = slot.file.comp.as_ref().unwrap();
        assert_eq!(comp.plan, plan(&[(0.5, 0), (1.0, 1)]));
        assert_eq!(comp.lanes[0].name, "c");
        assert!(slot.drop_lane(1) && slot.file.comp.is_none());
        assert_eq!(slot.name, "a");
        // Without A, B is A, with the clip's id.
        assert!(whole.drop_lane(0));
        assert_eq!((whole.name.as_str(), whole.file.id), ("b", 9));
        let comp = whole.file.comp.as_ref().unwrap();
        assert_eq!(comp.plan, plan(&[(0.5, 0), (1.0, 1)]));
        assert_eq!(comp.lanes[0].name, "c");
    }

    #[test]
    fn the_other_lanes_stay_as_long_as_a() {
        let mut slot = named("a");
        let mut b = named("b");
        (b.file.stretch_mode, b.file.stretch_ratio) = (1, 0.8);
        slot.file.comp = Some(Box::new(Comp::new(b, Vec::new())));
        slot.file.comp.as_mut().unwrap().picked = 0;
        slot.work(|a| (a.file.stretch_mode, a.file.stretch_ratio) = (1, 1.5));
        assert!((slot.lane(1).file.stretch_ratio - 1.2).abs() < 1e-9);
        // B's own stretch is B's alone.
        slot.file.comp.as_mut().unwrap().picked = 1;
        slot.work(|b| b.file.stretch_ratio = 2.0);
        assert_eq!(
            (slot.file.stretch_ratio, slot.lane(1).file.stretch_ratio),
            (1.5, 2.0)
        );
    }
}
