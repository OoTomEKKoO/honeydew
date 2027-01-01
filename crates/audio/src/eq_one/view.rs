//! What an EQ One's window gets from the sound.

use super::BANDS;
use crate::filter::view::{self as ear, Heard};

/// Where its own sound stands in the numbers, after how much of each band is at work, and the other track's.
pub(crate) const OWN: usize = BANDS;
pub(crate) const OTHER: usize = OWN + ear::LEN;
pub(crate) const LEN: usize = OTHER + ear::LEN;

/// How much of each band is at work, 0 … 1; `None` for another module's numbers.
pub fn moved(slab: &[f32]) -> Option<[f32; BANDS]> {
    (slab.len() == LEN).then(|| std::array::from_fn(|b| slab[b]))
}

/// What comes in and goes out.
pub fn own(slab: &[f32]) -> Option<Heard> {
    (slab.len() == LEN).then(|| ear::heard(&slab[OWN..OTHER]))?
}

/// The other track, in the first of the two levels.
pub fn other(slab: &[f32]) -> Option<Heard> {
    (slab.len() == LEN).then(|| ear::heard(&slab[OTHER..]))?
}
