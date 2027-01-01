//! The takes of an audio clip's `FLIP` page, kept with the clip (owner, 2.1.: "they stay, also when the app was shut"): four
//! of them, the slices they were made of and how far its knobs let them go.

use honeydew_audio::clip_edit::{ClipEdit, Slice};

use super::clip_ops::{self, Flip};

/// How many takes there are to compare.
pub const TAKES: usize = 4;

/// One throw of the dice.
#[derive(Clone, Debug, PartialEq)]
pub struct Take {
    pub seed: u64,
    pub slices: Vec<Slice>,
    /// `KEEP`: no new take comes in its place.
    pub held: bool,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Flips {
    pub amounts: Flip,
    /// The slices the takes are made of, and whether the song held them: else the clip was whole.
    pub base: Vec<Slice>,
    pub cut: bool,
    pub takes: [Option<Take>; TAKES],
    /// Where the next one goes, unless what is there is held.
    pub next: usize,
    /// Where the locked slices start in the source.
    pub locks: Vec<f64>,
}

impl Flips {
    /// The well the next take goes to: an empty one, else the oldest that is not held.
    pub fn free(&self) -> Option<usize> {
        let order = || (0..TAKES).map(|k| (self.next + k) % TAKES);
        let empty = order().find(|&k| self.takes[k].is_none());
        empty.or_else(|| order().find(|&k| self.takes[k].as_ref().is_some_and(|t| !t.held)))
    }

    pub fn locked(&self, s: &Slice) -> bool {
        self.locks.contains(&s.start)
    }

    /// Locks `s`, or lets it go.
    pub fn lock(&mut self, s: &Slice) {
        match self.locks.iter().position(|&l| l == s.start) {
            Some(i) => drop(self.locks.swap_remove(i)),
            None => self.locks.push(s.start),
        }
    }

    /// A new take of `edit`'s slices, and its well; none while all are held.
    pub fn roll(&mut self, edit: &mut ClipEdit, seed: u64) -> Option<usize> {
        let k = self.free()?;
        self.make(edit, k, seed);
        self.next = (k + 1) % TAKES;
        Some(k)
    }

    /// Take `k` made again as the knobs stand now.
    pub fn again(&mut self, edit: &mut ClipEdit, k: usize) {
        if let Some(seed) = self.takes[k].as_ref().map(|t| t.seed) {
            self.make(edit, k, seed);
        }
    }

    fn make(&mut self, edit: &mut ClipEdit, k: usize, seed: u64) {
        edit.slices.clone_from(&self.base);
        edit.slices = clip_ops::flip(edit, &self.amounts, |s| self.locked(s), seed);
        let held = self.takes[k].as_ref().is_some_and(|t| t.held);
        self.takes[k] = Some(Take {
            seed,
            slices: edit.slices.clone(),
            held,
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_held_take_keeps_its_well() {
        let mut edit = ClipEdit::default();
        clip_ops::cut_at(&mut edit, &[0.125, 0.25, 0.375, 0.5, 0.625, 0.75, 0.875]);
        let mut flips = Flips {
            base: edit.slices.clone(),
            ..Flips::default()
        };
        let wells: Vec<_> = (0..4).map(|s| flips.roll(&mut edit, s)).collect();
        assert_eq!(wells, [0, 1, 2, 3].map(Some));
        let kept = flips.takes[0].clone().map(|t| Take { held: true, ..t });
        flips.takes[0].clone_from(&kept);
        assert_eq!(flips.roll(&mut edit, 5), Some(1));
        for seed in 6..20 {
            flips.roll(&mut edit, seed);
        }
        assert_eq!(flips.takes[0], kept);
        for take in flips.takes.iter_mut().flatten() {
            take.held = true;
        }
        assert_eq!((flips.free(), flips.roll(&mut edit, 9)), (None, None));
    }
}
