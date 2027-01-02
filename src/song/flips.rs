//! The takes of an audio clip's `FLIP` page, kept with the clip (owner, 2.1.: "they stay, also when the app was shut"): four
//! of them, the slices they were made of and how far its knobs let them go.
//!
//! Those slices are the ORIGINAL (owner, 2.1.): once there is a take nothing changes them but a new cut. What is done by
//! hand belongs to the take that plays; where the ORIGINAL plays, it makes a take of its own ([`Flips::by_hand`]).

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
    /// Something was done to it by hand, or to one of its slices alone: the knobs do not make it again.
    pub hand: bool,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Flips {
    pub amounts: Flip,
    /// The ORIGINAL, and whether the song held its slices: else the clip was whole.
    pub base: Vec<Slice>,
    pub cut: bool,
    pub takes: [Option<Take>; TAKES],
    /// The take that plays; `None`: the ORIGINAL, or something by hand while all wells are held.
    pub now: Option<usize>,
    /// Where the next one goes, unless what is there is held.
    pub next: usize,
    /// The places in the row whose slices are locked.
    pub locks: Vec<usize>,
}

impl Flips {
    /// There is a take, and with it an ORIGINAL to keep.
    pub fn any(&self) -> bool {
        self.takes.iter().any(Option::is_some)
    }

    /// The well the next take goes to: an empty one, else the oldest that is not held.
    pub fn free(&self) -> Option<usize> {
        let order = || (0..TAKES).map(|k| (self.next + k) % TAKES);
        let empty = order().find(|&k| self.takes[k].is_none());
        empty.or_else(|| order().find(|&k| self.takes[k].as_ref().is_some_and(|t| !t.held)))
    }

    pub fn locked(&self, i: usize) -> bool {
        self.locks.contains(&i)
    }

    /// Locks the slice at place `i`, or lets it go.
    pub fn lock(&mut self, i: usize) {
        match self.locks.iter().position(|&l| l == i) {
            Some(k) => drop(self.locks.swap_remove(k)),
            None => self.locks.push(i),
        }
    }

    /// Take `k`, if the one that plays is not held and so may change.
    pub fn open(&self) -> Option<usize> {
        self.now
            .filter(|&k| self.takes[k].as_ref().is_some_and(|t| !t.held))
    }

    /// A new take of the ORIGINAL, and its well; none while all are held.
    pub fn roll(&mut self, edit: &mut ClipEdit, seed: u64) -> Option<usize> {
        let k = self.free()?;
        self.make(edit, k, seed);
        self.next = (k + 1) % TAKES;
        self.now = Some(k);
        Some(k)
    }

    /// The take that plays made again as the knobs stand now. Whether there is one the knobs made and that is not held.
    pub fn again(&mut self, edit: &mut ClipEdit) -> bool {
        let Some(k) = self.open() else {
            return false;
        };
        let seed = (self.takes[k].as_ref()).and_then(|t| (!t.hand).then_some(t.seed));
        if let Some(seed) = seed {
            self.make(edit, k, seed);
        }
        seed.is_some()
    }

    fn make(&mut self, edit: &mut ClipEdit, k: usize, seed: u64) {
        edit.slices.clone_from(&self.base);
        edit.slices = clip_ops::flip(edit, &self.amounts, |i| self.locked(i), seed);
        let held = self.takes[k].as_ref().is_some_and(|t| t.held);
        self.takes[k] = Some(Take {
            seed,
            slices: edit.slices.clone(),
            held,
            hand: false,
        });
    }

    /// Plays take `k`. Whether there is such a one.
    pub fn pick(&mut self, edit: &mut ClipEdit, k: usize) -> bool {
        let Some(Some(take)) = self.takes.get(k) else {
            return false;
        };
        edit.slices.clone_from(&take.slices);
        self.now = Some(k);
        true
    }

    /// Plays the ORIGINAL, just as it was.
    pub fn original(&mut self, edit: &mut ClipEdit) {
        match self.cut {
            true => edit.slices.clone_from(&self.base),
            false => edit.slices.clear(),
        }
        self.now = None;
    }

    /// The clip is cut anew into `slices`, which the song holds (`cut`) or not: they are the ORIGINAL now.
    pub fn recut(&mut self, slices: &[Slice], cut: bool) {
        self.base = slices.to_vec();
        self.cut = cut;
        self.now = None;
        self.locks.clear();
    }

    /// The song's slices are `slices` now, whatever was done to them: the take that plays is that then, held or not. While
    /// the ORIGINAL plays they are a new take, as long as there is a well for it.
    pub fn by_hand(&mut self, slices: &[Slice]) {
        if !self.any() {
            (self.base, self.cut) = (slices.to_vec(), !slices.is_empty());
            return;
        }
        if let Some(take) = self.now.and_then(|k| self.takes[k].as_mut()) {
            if take.slices != slices {
                (take.slices, take.hand) = (slices.to_vec(), true);
            }
            return;
        }
        if slices.is_empty() || slices == self.base {
            return;
        }
        if let Some(k) = self.free() {
            self.takes[k] = Some(Take {
                seed: 0,
                slices: slices.to_vec(),
                held: false,
                hand: true,
            });
            (self.now, self.next) = (Some(k), (k + 1) % TAKES);
        }
    }

    /// Slice `i` of the clip alone becomes another one, in the take that plays; of the ORIGINAL or a held take a new one is
    /// made so. Whether there was a well for it.
    pub fn one(&mut self, edit: &mut ClipEdit, i: usize, slice: Slice) -> bool {
        let open = self.open();
        let Some(k) = open
            .or_else(|| self.free())
            .filter(|_| i < edit.slices.len())
        else {
            return false;
        };
        edit.slices[i] = slice;
        if open.is_none() {
            self.next = (k + 1) % TAKES;
        }
        self.takes[k] = Some(Take {
            seed: 0,
            slices: edit.slices.clone(),
            held: false,
            hand: true,
        });
        self.now = Some(k);
        true
    }

    /// Which take `slices` are, for a file that does not say so.
    pub fn find(&mut self, slices: &[Slice]) {
        let holds = |t: &Option<Take>| t.as_ref().is_some_and(|t| t.slices == slices);
        self.now = match slices.is_empty() || slices == self.base {
            true => None,
            false => self.takes.iter().position(holds),
        };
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

    /// A clip in eighths whose third slice is turned around, and the takes of it.
    fn eighths() -> (ClipEdit, Flips) {
        let mut edit = ClipEdit::default();
        clip_ops::cut_at(&mut edit, &[0.125, 0.25, 0.375, 0.5, 0.625, 0.75, 0.875]);
        edit.slices[2].reverse = true;
        let mut flips = Flips::default();
        flips.by_hand(&edit.slices);
        (edit, flips)
    }

    #[test]
    fn the_original_stays_whatever_is_done() {
        let (mut edit, mut flips) = eighths();
        let original = edit.slices.clone();
        for seed in 0..10 {
            flips.roll(&mut edit, seed);
        }
        // By hand: it is the take that plays, held or not, and the knobs leave it alone from then on.
        let k = flips.now.unwrap();
        flips.takes[k].as_mut().unwrap().held = true;
        edit.slices[4].mute ^= true;
        flips.by_hand(&edit.slices);
        let take = flips.takes[k].clone().unwrap();
        assert_eq!(
            (&take.slices, take.held, take.hand),
            (&edit.slices, true, true)
        );
        assert_eq!(flips.now, Some(k));
        flips.takes[k].as_mut().unwrap().held = false;
        assert!(!flips.again(&mut edit));
        flips.original(&mut edit);
        assert_eq!((&edit.slices, flips.now), (&original, None));
        // While it plays itself, the change is a take of its own.
        edit.slices[1].pitch = 3.0;
        flips.by_hand(&edit.slices);
        let new = flips.now.expect("a take");
        assert_eq!(flips.takes[new].as_ref().unwrap().slices, edit.slices);
        assert_eq!(flips.base, original);
        // With all held it is only the song's.
        flips.original(&mut edit);
        for take in flips.takes.iter_mut().flatten() {
            take.held = true;
        }
        let takes = flips.takes.clone();
        edit.slices[1].mute = true;
        flips.by_hand(&edit.slices);
        assert_eq!((flips.now, &flips.takes), (None, &takes));
        assert_eq!(flips.base, original);
        // A new cut is a new ORIGINAL.
        clip_ops::cut_at(&mut edit, &[0.5]);
        flips.recut(&edit.slices, true);
        assert_eq!((flips.base.len(), &flips.takes), (2, &takes));
    }

    #[test]
    fn one_slice_changes_the_take_that_plays_or_makes_a_new_one() {
        let (mut edit, mut flips) = eighths();
        let original = edit.slices.clone();
        let other = |s: Slice| Slice { pitch: 7.0, ..s };
        assert!(flips.one(&mut edit, 3, other(original[3])));
        assert_eq!((flips.now, &flips.base), (Some(0), &original));
        // The same take goes on.
        assert!(flips.one(&mut edit, 4, other(original[4])));
        assert_eq!((flips.now, flips.takes[1].is_none()), (Some(0), true));
        // A held one is left as it is.
        flips.takes[0].as_mut().unwrap().held = true;
        let kept = flips.takes[0].clone();
        assert!(flips.one(&mut edit, 5, other(original[5])));
        assert_eq!((flips.now, &flips.takes[0]), (Some(1), &kept));
        let slices = &flips.takes[1].as_ref().unwrap().slices;
        assert_eq!(slices.iter().filter(|s| s.pitch == 7.0).count(), 3);
        for k in 1..TAKES {
            let take = flips.takes[1].clone().map(|t| Take { held: true, ..t });
            flips.takes[k] = take;
        }
        let before = (edit.clone(), flips.clone());
        assert!(!flips.one(&mut edit, 6, other(original[6])));
        assert_eq!((edit, flips), before);
    }
}
