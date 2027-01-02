//! What the audio editor's `SLICE` and `WARP` pages do to a clip's [`ClipEdit`]: cutting at places, splitting, joining,
//! moving a cut, reordering and dicing slices; setting, moving and freeing warp markers, and pulling the hits to the
//! grid (`TIGHTEN`, `SWING`). Pure data: positions are shares of the clip, as in the plan itself.

use honeydew_audio::clip_edit::{ClipEdit, MAX_BEND, MAX_ITEMS, MIN_GAP, Pin, Shape, Slice};

/// The grid the hits are pulled to, in shares of the clip: a line every `step`, every other one `SWING`'s.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Steps {
    /// One step, as a share of the clip.
    pub step: f64,
}

/// Cuts `edit` at the source places `cuts` (any order, ends not needed), in their natural order. A slice that starts
/// where an old one did keeps what was done to that one.
pub fn cut_at(edit: &mut ClipEdit, cuts: &[f64]) {
    let mut at: Vec<f64> = (cuts.iter().copied())
        .filter(|c| (MIN_GAP..=1.0 - MIN_GAP).contains(c))
        .collect();
    at.sort_by(f64::total_cmp);
    at.dedup_by(|b, a| *b - *a < MIN_GAP);
    at.truncate(MAX_ITEMS - 1);
    let ends = at.iter().copied().chain([1.0]);
    let old = std::mem::take(&mut edit.slices);
    edit.slices = ([0.0].into_iter().chain(at.iter().copied()).zip(ends))
        .map(|(start, end)| {
            let was = old.iter().find(|s| (s.start - start).abs() < MIN_GAP);
            was.map_or_else(|| Slice::new(start, end), |s| Slice { start, end, ..*s })
        })
        .collect();
}

/// Splits slice `index` where it plays the warped source's middle, or at the grid line nearest to that, if it has one
/// inside. The new half follows it. Whether it did.
pub fn split(edit: &mut ClipEdit, index: usize, grid: Option<f64>) -> bool {
    let Some(&s) = edit.slices.get(index) else {
        return false;
    };
    if edit.slices.len() >= MAX_ITEMS || s.end - s.start < 4.0 * MIN_GAP {
        return false;
    }
    let (from, to) = (edit.warped(s.start), edit.warped(s.end));
    let mut middle = (from + to) / 2.0;
    if let Some(g) = grid.filter(|&g| g > 0.0) {
        let line = (middle / g).round() * g;
        // A line that leaves both halves at least a quarter of the slice.
        if line > from + (to - from) / 4.0 && line < to - (to - from) / 4.0 {
            middle = line;
        }
    }
    let at = edit
        .unwarped(middle)
        .clamp(s.start + MIN_GAP, s.end - MIN_GAP);
    edit.slices[index].end = at;
    edit.slices.insert(index + 1, Slice { start: at, ..s });
    // A reversed slice plays its end first.
    if s.reverse {
        edit.slices.swap(index, index + 1);
    }
    true
}

/// Joins slice `index` with the one of the source next to it, the later one where there is one; what was done to
/// `index` holds for both. A copy, which has none, takes the time of the one that plays after it, or before. Returns the
/// joined slice's place in the list.
pub fn join(edit: &mut ClipEdit, index: usize) -> Option<usize> {
    let s = *edit.slices.get(index)?;
    let next = edit.slices.iter().position(|o| o.start == s.end);
    let before = || edit.slices.iter().position(|o| o.end == s.start);
    let Some(other) = next.or_else(before) else {
        let other = match index + 1 < edit.slices.len() {
            true => index + 1,
            false => index.checked_sub(1)?,
        };
        edit.slices[index] = fitted(edit, s, long(edit, index) + long(edit, other));
        edit.slices.remove(other);
        return Some(index - usize::from(other < index));
    };
    let o = edit.slices[other];
    (edit.slices[index].start, edit.slices[index].end) = (s.start.min(o.start), s.end.max(o.end));
    edit.slices.remove(other);
    Some(index - usize::from(other < index))
}

/// Moves the cut that starts slice `index` to the source place `to`, between the ends of its two neighbours in the
/// source. A copy, which has none before it there, takes the time from the one that plays before it. Whether it moved; the
/// source's own start does not.
pub fn move_cut(edit: &mut ClipEdit, index: usize, to: f64) -> bool {
    let Some(&s) = edit.slices.get(index) else {
        return false;
    };
    let Some(before) = edit.slices.iter().position(|o| o.end == s.start) else {
        return move_copy(edit, index, to);
    };
    let (low, high) = (edit.slices[before].start + MIN_GAP, s.end - MIN_GAP);
    if low >= high {
        return false;
    }
    let to = to.clamp(low, high);
    (edit.slices[before].end, edit.slices[index].start) = (to, to);
    to != s.start
}

/// [`move_cut`] of a slice that goes on from no other one: what it loses, the one that plays before it gains.
fn move_copy(edit: &mut ClipEdit, index: usize, to: f64) -> bool {
    let (Some(before), s) = (index.checked_sub(1), edit.slices[index]) else {
        return false;
    };
    let b = edit.slices[before];
    let (from, end) = (edit.warped(s.start), edit.warped(b.end));
    // Both stay inside the source and keep a little.
    let low = (edit.warped(b.start) + MIN_GAP - end).max(-from);
    let high = (edit.warped(s.end) - MIN_GAP - from).min(1.0 - end);
    if low >= high {
        return false;
    }
    let by = (edit.warped(to) - from).clamp(low, high);
    let (start, stop) = (edit.unwarped(from + by), edit.unwarped(end + by));
    (edit.slices[index].start, edit.slices[before].end) = (start, stop);
    start != s.start
}

/// Moves slice `index` so that it plays before the one now at `before` (the list's length: last). Returns its new
/// place.
pub fn reorder(edit: &mut ClipEdit, index: usize, before: usize) -> usize {
    if index >= edit.slices.len() {
        return index;
    }
    let s = edit.slices.remove(index);
    let to = (before - usize::from(before > index)).min(edit.slices.len());
    edit.slices.insert(to, s);
    to
}

/// `DICE`: a new variation from the natural order with nothing done to the slices. The first slice stays (the downbeat);
/// the others swap only with ones about as long, so that the beat stays, and a few are reversed, repeated or muted.
pub fn dice(edit: &mut ClipEdit, seed: u64) {
    let mut state = seed ^ 0x9e37_79b9_7f4a_7c15;
    let mut roll = |n: usize| {
        // splitmix64
        state = state.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = state;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        ((z ^ (z >> 31)) % n.max(1) as u64) as usize
    };
    let mut slices: Vec<Slice> = (edit.slices.iter())
        .map(|s| Slice::new(s.start, s.end))
        .collect();
    slices.sort_by(|a, b| a.start.total_cmp(&b.start));
    let long = |s: &Slice| edit.warped(s.end) - edit.warped(s.start);
    for i in 1..slices.len() {
        let mate = 1 + roll(slices.len() - 1);
        let (a, b) = (long(&slices[i]), long(&slices[mate]));
        if a.min(b) > 0.75 * a.max(b) {
            slices.swap(i, mate);
        }
    }
    for s in slices.iter_mut().skip(1) {
        match roll(20) {
            0..=2 => s.reverse = true,
            3..=5 => s.repeat = [2, 2, 3, 4][roll(4)],
            6 => s.mute = true,
            _ => {}
        }
    }
    edit.slices = slices;
}

/// How likely a slice is moved, turned, rolled, tuned, run down or up as a tape, and cut short or left out in a [`flip`],
/// 0 … 1 each. Each knob throws which of its kinds comes (owner, 2.1.: few knobs, one for all rolls).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Flip(pub [f32; 6]);

impl Default for Flip {
    fn default() -> Self {
        Self([0.7, 0.2, 0.2, 0.0, 0.1, 0.1])
    }
}

/// The numbers a seed gives, 0 up to 1, one after the other.
pub(super) fn numbers(seed: u64) -> impl FnMut() -> f32 {
    let mut state = seed ^ 0x9e37_79b9_7f4a_7c15;
    move || {
        // splitmix64
        state = state.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = state;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        ((z ^ (z >> 31)) >> 40) as f32 / (1u32 << 24) as f32
    }
}

/// Which of `n` the number `r` is.
fn pick(r: f32, n: usize) -> usize {
    ((r * n as f32) as usize).min(n.saturating_sub(1))
}

/// A take of `edit`'s slices: the first one stays (the downbeat), and so do those at the `locked` places; the others swap
/// only with ones about as long, so that the beat stays, and have things done to them as `by` says. Every slice draws the
/// same numbers whatever `by` says: turning one of its knobs up only adds to the take. One thing at a time is made of a
/// slice ([`Shape`]), and no two rolls that go somewhere come one after the other: that would be too much.
pub fn flip(edit: &ClipEdit, by: &Flip, locked: impl Fn(usize) -> bool, seed: u64) -> Vec<Slice> {
    let mut unit = numbers(seed);
    let mut slices = edit.slices.clone();
    let free: Vec<usize> = (1..slices.len()).filter(|&i| !locked(i)).collect();
    let order = by.0[0];
    let long = |s: &Slice| edit.warped(s.end) - edit.warped(s.start);
    for &i in &free {
        let (r, mate) = (unit(), free[pick(unit(), free.len())]);
        let (a, b) = (long(&slices[i]), long(&slices[mate]));
        if r < order && a.min(b) > 0.75 * a.max(b) {
            slices.swap(i, mate);
        }
    }
    let mut rolled = None;
    for &i in &free {
        let r: [f32; 10] = std::array::from_fn(|_| unit());
        // A TRIPLET has its place.
        if slices[i - 1].shape == Shape::Triplet {
            continue;
        }
        // It takes the next one's too: only one that is free and about as long.
        let room = slices.get(i + 1).is_some_and(|next| {
            let (a, b) = (long(&slices[i]), long(next));
            free.contains(&(i + 1)) && next.shape == Shape::Plain && a.min(b) > 0.9 * a.max(b)
        });
        let far = rolled.is_none_or(|k| i > k + 2);
        if treat(&mut slices[i], r, by, (far, room)) {
            rolled = Some(i);
        }
    }
    slices
}

/// Makes of `s` what `by` and the numbers `r` say: a roll that goes somewhere only where there is none near (`far`), a
/// TRIPLET only with `room` for it. Whether it is such a roll now.
fn treat(s: &mut Slice, r: [f32; 10], by: &Flip, (far, room): (bool, bool)) -> bool {
    let [order, reverse, roll, pitch, tape, gate] = by.0;
    // What is there by hand stays.
    let plain = s.shape == Shape::Plain && s.repeat == 1;
    let mut rolls = false;
    if plain && r[0] < roll {
        match pick(r[1], 10) {
            5..=7 if far => s.shape = Shape::Roll,
            8 if far => s.shape = Shape::Ladder,
            9 if far && room => s.shape = Shape::Triplet,
            k => s.repeat = [2, 2, 3, 4, 4, 2, 4, 8, 3, 3][k],
        }
        rolls = s.shape != Shape::Plain;
    } else if plain && r[2] < tape {
        s.shape = match r[3] < 0.6 {
            true => Shape::Stop,
            false => Shape::SpinUp,
        };
    } else if r[4] < reverse {
        match plain && r[5] < 0.4 {
            true => s.shape = Shape::Suck,
            false => s.reverse ^= true,
        }
    } else if plain && r[6] < 0.12 * order {
        s.shape = Shape::Micro;
    }
    if r[7] < pitch {
        match s.shape == Shape::Plain && s.repeat == 1 && r[8] < 0.3 {
            true => s.shape = Shape::Dive,
            false => {
                let by = [-12.0, -7.0, -5.0, 5.0, 7.0, 12.0][pick(r[8], 6)];
                s.pitch = (s.pitch + by).clamp(-24.0, 24.0);
            }
        }
    }
    // Cut short, or for a third of them left out: never what something was made of.
    if r[9] < gate && s.shape == Shape::Plain {
        let share = r[9] / gate;
        match share < 1.0 / 3.0 {
            true => s.mute = true,
            false => s.decay = s.decay.min([0.25, 0.4, 0.6][pick(1.5 * share - 0.5, 3)]),
        }
    }
    rolls
}

/// `s` made `len` long as it lies in the warped source of `edit`: cut, or going on into what comes after it, and where the
/// source ends before that, begun earlier.
fn fitted(edit: &ClipEdit, s: Slice, len: f64) -> Slice {
    let from = edit.warped(s.start);
    if (edit.warped(s.end) - from - len).abs() < 1e-12 {
        return s;
    }
    let at = from.min(1.0 - len).max(0.0);
    let start = if at == from {
        s.start
    } else {
        edit.unwarped(at)
    };
    let end = match at + len > 1.0 - 1e-12 {
        true => 1.0,
        false => edit.unwarped(at + len),
    };
    Slice { start, end, ..s }
}

/// How long slice `i` of `edit` is as it lies in the warped source.
fn long(edit: &ClipEdit, i: usize) -> f64 {
    edit.warped(edit.slices[i].end) - edit.warped(edit.slices[i].start)
}

/// Which slice of `original` has the place of slice `i` of `edit`: the one of its number, or after a split or a join the one
/// that plays in its middle.
fn same_place(edit: &ClipEdit, original: &[Slice], i: usize) -> Option<usize> {
    if edit.slices.len() == original.len() {
        return (i < original.len()).then_some(i);
    }
    let (a, b) = *edit.places().get(i)?;
    let whole = ClipEdit {
        slices: original.to_vec(),
        ..edit.clone()
    };
    (whole.places().iter()).position(|p| (p.0..p.1).contains(&(0.5 * (a + b))))
}

/// What `original` has at the place of slice `i` of `edit`, as long as that is: all others stay where they are.
pub fn original_at(edit: &ClipEdit, original: &[Slice], i: usize) -> Option<Slice> {
    let k = same_place(edit, original, i)?;
    Some(fitted(edit, original[k], long(edit, i)))
}

/// One throw for slice `i` of `edit` alone: what `original` has there, or a copy of another of its slices (`ORDER`), with
/// something done to it as `by` says, and just as long as the slice is now.
pub fn throw(edit: &ClipEdit, original: &[Slice], i: usize, by: &Flip, seed: u64) -> Option<Slice> {
    let own = same_place(edit, original, i)?;
    let (len, mut unit) = (long(edit, i), numbers(seed));
    // One that starts too late has not enough source left.
    let others: Vec<usize> = (0..original.len())
        .filter(|&k| k != own && edit.warped(original[k].start) + len <= 1.0 + 1e-9)
        .collect();
    let (r, k) = (unit(), pick(unit(), others.len()));
    let from = if r < by.0[0] && !others.is_empty() {
        others[k]
    } else {
        own
    };
    let mut s = fitted(edit, original[from], len);
    // No TRIPLET: that takes the next one's place.
    treat(&mut s, std::array::from_fn(|_| unit()), by, (true, false));
    Some(s)
}

/// `FLIP` for slice `i` of `edit` alone ([`throw`]): thrown until it is another one than now and than the
/// ORIGINAL's, which has a key of its own; and the seed that made it.
/// Towards the last throws the knobs count for more, so that a small one brings something too. `None` where nothing does.
pub fn flip_one(
    edit: &ClipEdit,
    original: &[Slice],
    i: usize,
    by: &Flip,
    seed: u64,
) -> Option<(Slice, u64)> {
    let now = *edit.slices.get(i)?;
    let plain = original_at(edit, original, i)?;
    (0..THROWS).find_map(|n| {
        let more = 1.0 + 0.5 * n.saturating_sub(THROWS / 2) as f32;
        let by = Flip(by.0.map(|v| (v * more).min(1.0)));
        let seed = seed.wrapping_add(n.wrapping_mul(0x9e37_79b9_7f4a_7c15));
        let s = throw(edit, original, i, &by, seed)?;
        (s != now && s != plain).then_some((s, seed))
    })
}

/// So often [`flip_one`] tries.
const THROWS: u64 = 64;

/// How far a marker may go: its place in the source and the markers beside it, each part at most [`MAX_BEND`] times
/// slower or faster.
fn room(before: (f64, f64), src: f64, after: (f64, f64)) -> (f64, f64) {
    let (a, b) = (src - before.0, after.0 - src);
    let low = (before.1 + a / MAX_BEND).max(after.1 - b * MAX_BEND);
    let high = (before.1 + a * MAX_BEND).min(after.1 - b / MAX_BEND);
    (low.max(before.1 + MIN_GAP), high.min(after.1 - MIN_GAP))
}

/// The markers beside place `src` of `pins`, the clip's ends included, but for the one at `skip`.
fn beside(pins: &[Pin], src: f64, skip: Option<usize>) -> ((f64, f64), (f64, f64)) {
    let mut around = ((0.0, 0.0), (1.0, 1.0));
    for (i, p) in pins.iter().enumerate() {
        if skip == Some(i) {
            continue;
        }
        if p.src < src {
            around.0 = (p.src, p.dst);
        } else {
            around.1 = (p.src, p.dst);
            break;
        }
    }
    around
}

/// Sets a marker by hand on the source's place `src`, where it sounds now; the one that is there already becomes the
/// hand's. Returns its place in the list, `None` where there is no room for one.
pub fn pin(edit: &mut ClipEdit, src: f64) -> Option<usize> {
    if let Some(i) = (edit.pins.iter()).position(|p| (p.src - src).abs() < MIN_GAP) {
        edit.pins[i].hand = true;
        return Some(i);
    }
    let dst = edit.warped(src);
    let (before, after) = beside(&edit.pins, src, None);
    let fits = src - before.0 >= MIN_GAP
        && after.0 - src >= MIN_GAP
        && dst - before.1 >= MIN_GAP
        && after.1 - dst >= MIN_GAP;
    if !fits || edit.pins.len() >= MAX_ITEMS {
        return None;
    }
    let i = edit.pins.partition_point(|p| p.src < src);
    let hand = true;
    edit.pins.insert(i, Pin { src, dst, hand });
    Some(i)
}

/// Moves marker `index` to `dst`, as far as its neighbours let it, and makes it the hand's.
pub fn move_pin(edit: &mut ClipEdit, index: usize, dst: f64) {
    let Some(&p) = edit.pins.get(index) else {
        return;
    };
    let (before, after) = beside(&edit.pins, p.src, Some(index));
    let (low, high) = room(before, p.src, after);
    let dst = if low < high {
        dst.clamp(low, high)
    } else {
        p.dst
    };
    edit.pins[index] = Pin {
        dst,
        hand: true,
        ..p
    };
}

/// `TIGHTEN` and `SWING` at the plan's settings: every hit gets a marker that pulls it `tighten` of the way to the
/// nearest line of `steps`; `swing` delays the off steps by up to a third of a step (1: triplets). Markers set by hand
/// stay, and hits that would pass a neighbour, or bend a part more than [`MAX_BEND`], go without.
pub fn tighten(edit: &mut ClipEdit, steps: Steps) {
    edit.pins.retain(|p| p.hand);
    let (t, swing) = (f64::from(edit.tighten), f64::from(edit.swing));
    if (t <= 0.0 && swing <= 0.0) || !(steps.step.is_finite() && steps.step > 0.0) {
        return;
    }
    let (hand, step) = (edit.clone(), steps.step);
    // Each hit's place now and the line it is nearest to; of two at one line, the nearer one keeps it.
    let mut hits: Vec<(f64, f64, f64)> = Vec::new();
    for &src in edit.hits.iter().filter(|&&h| h > MIN_GAP) {
        let now = hand.warped(src);
        let line = (now / step).round();
        match hits.last_mut() {
            Some(last) if last.2 == line => {
                if (now - line * step).abs() < (last.1 - line * step).abs() {
                    *last = (src, now, line);
                }
            }
            _ => hits.push((src, now, line)),
        }
    }
    let mut last = (0.0, 0.0);
    let mut by_hand = hand.pins.iter().map(|p| (p.src, p.dst)).chain([(1.0, 1.0)]);
    let mut next = by_hand.next().unwrap_or((1.0, 1.0));
    for (src, now, line) in hits {
        while next.0 <= src + MIN_GAP && next.0 < 1.0 {
            last = next;
            next = by_hand.next().unwrap_or((1.0, 1.0));
        }
        let off = if line.rem_euclid(2.0) == 1.0 {
            swing * step / 3.0
        } else {
            0.0
        };
        let dst = now + t * (line * step - now) + off;
        let (low, high) = room(last, src, next);
        if src - last.0 < MIN_GAP || next.0 - src < MIN_GAP || !(low..=high).contains(&dst) {
            continue;
        }
        let i = edit.pins.partition_point(|p| p.src < src);
        let hand = false;
        edit.pins.insert(i, Pin { src, dst, hand });
        last = (src, dst);
        if edit.pins.len() >= MAX_ITEMS {
            break;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The slices as (start, end) in hundredths, in playing order.
    fn parts(edit: &ClipEdit) -> Vec<(i32, i32)> {
        let h = |x: f64| (x * 100.0).round() as i32;
        edit.slices.iter().map(|s| (h(s.start), h(s.end))).collect()
    }

    /// The plan holds what a file must hold too: nothing is mended.
    fn whole(edit: &ClipEdit) {
        let mut mended = edit.clone();
        mended.mend();
        assert_eq!(&mended, edit);
    }

    fn quarters() -> ClipEdit {
        let mut edit = ClipEdit::default();
        cut_at(&mut edit, &[0.5, 0.25, 0.75]);
        edit
    }

    #[test]
    fn a_new_cut_keeps_what_was_done_to_the_slices_that_start_where_they_did() {
        let mut edit = quarters();
        assert_eq!(parts(&edit), [(0, 25), (25, 50), (50, 75), (75, 100)]);
        edit.slices[2].reverse = true;
        cut_at(&mut edit, &[0.0, 0.1, 0.5, 0.500_01, 1.0, 7.0]);
        assert_eq!(parts(&edit), [(0, 10), (10, 50), (50, 100)]);
        assert!(edit.slices[2].reverse && !edit.slices[1].reverse);
        whole(&edit);
        cut_at(&mut edit, &[]);
        assert_eq!(parts(&edit), [(0, 100)]);
    }

    #[test]
    fn a_split_goes_to_a_line_near_the_middle_and_join_takes_it_back() {
        let mut edit = quarters();
        assert!(split(&mut edit, 1, Some(0.11)));
        // 0.375 is the middle, 0.33 the line.
        assert_eq!(parts(&edit)[1..3], [(25, 33), (33, 50)]);
        whole(&edit);
        assert_eq!(join(&mut edit, 1), Some(1));
        assert_eq!(parts(&edit), parts(&quarters()));
        // The last joins backwards.
        assert_eq!(join(&mut edit, 3), Some(2));
        assert_eq!(parts(&edit), [(0, 25), (25, 50), (50, 100)]);
        // No line inside: the middle. A reversed slice's end plays first.
        edit.slices[2].reverse = true;
        assert!(split(&mut edit, 2, Some(0.5)));
        assert_eq!(parts(&edit)[2..], [(75, 100), (50, 75)]);
        whole(&edit);
        // One slice alone joins nothing.
        let mut one = ClipEdit::default();
        cut_at(&mut one, &[]);
        assert_eq!(join(&mut one, 0), None);
        assert!(!split(&mut one, 5, None));
    }

    #[test]
    fn a_cut_moves_between_its_neighbours_wherever_they_play() {
        let mut edit = quarters();
        assert_eq!(reorder(&mut edit, 1, 4), 3);
        assert_eq!(parts(&edit), [(0, 25), (50, 75), (75, 100), (25, 50)]);
        // Slice (50, 75) starts where (25, 50), now last, ends.
        assert!(move_cut(&mut edit, 1, 0.6));
        assert_eq!(parts(&edit), [(0, 25), (60, 75), (75, 100), (25, 60)]);
        assert!(move_cut(&mut edit, 1, 0.99));
        assert!(edit.slices[1].start < 0.75);
        assert!(!move_cut(&mut edit, 0, 0.1), "the source's start");
        whole(&edit);
        assert_eq!(reorder(&mut edit, 3, 0), 0);
        assert_eq!(reorder(&mut edit, 9, 0), 9);
        whole(&edit);
    }

    #[test]
    fn dice_keeps_the_downbeat_and_every_slice_and_is_the_seeds() {
        let mut edit = ClipEdit::default();
        cut_at(
            &mut edit,
            &(1..16).map(|i| f64::from(i) / 16.0).collect::<Vec<_>>(),
        );
        let before = edit.clone();
        let mut seen = Vec::new();
        for seed in 0..20 {
            dice(&mut edit, seed);
            whole(&edit);
            assert!(edit.slices[0].is_plain() && edit.slices[0].start == 0.0);
            assert_eq!(edit.slices.len(), 16);
            assert_ne!(edit, before);
            seen.push(edit.clone());
        }
        dice(&mut edit, 3);
        assert_eq!(edit, seen[3]);
        assert_ne!(seen[3], seen[4]);
        // Slices of other lengths do not swap.
        let mut edit = ClipEdit::default();
        cut_at(&mut edit, &[0.1, 0.4]);
        dice(&mut edit, 1);
        assert_eq!(parts(&edit), [(0, 10), (10, 40), (40, 100)]);
    }

    #[test]
    fn a_marker_starts_where_it_sounds_and_stays_between_its_neighbours() {
        let mut edit = ClipEdit::default();
        assert_eq!(pin(&mut edit, 0.5), Some(0));
        assert_eq!(edit.pins[0].dst, 0.5);
        move_pin(&mut edit, 0, 0.6);
        assert_eq!(pin(&mut edit, 0.25), Some(0));
        assert!((edit.pins[0].dst - 0.3).abs() < 1e-9);
        assert_eq!(pin(&mut edit, 0.5), Some(1), "the one that is there");
        // No further than the parts bend.
        move_pin(&mut edit, 0, 0.9);
        assert!(edit.pins[0].dst < edit.pins[1].dst);
        whole(&edit);
        assert_eq!(pin(&mut edit, 0.0), None);
        assert_eq!(pin(&mut edit, 1.0), None);
    }

    #[test]
    fn tighten_pulls_the_hits_to_the_lines_and_swing_delays_the_off_ones() {
        let steps = Steps { step: 0.125 };
        let mut edit = ClipEdit {
            hits: vec![0.0, 0.13, 0.26, 0.27, 0.49, 0.9],
            ..ClipEdit::default()
        };
        edit.tighten = 1.0;
        tighten(&mut edit, steps);
        let at = |e: &ClipEdit| e.pins.iter().map(|p| (p.src, p.dst)).collect::<Vec<_>>();
        // 0.27 is a second hit at the line of 0.26.
        assert_eq!(
            at(&edit),
            [(0.13, 0.125), (0.26, 0.25), (0.49, 0.5), (0.9, 0.875)]
        );
        whole(&edit);
        // Half way; and again from where the hits are, not from where they were pulled.
        edit.tighten = 0.5;
        tighten(&mut edit, steps);
        assert!((edit.warped(0.26) - 0.255).abs() < 1e-9);
        // Swing alone: the off steps, a third of a step late.
        (edit.tighten, edit.swing) = (0.0, 1.0);
        tighten(&mut edit, steps);
        assert!((edit.warped(0.13) - (0.13 + 0.125 / 3.0)).abs() < 1e-9);
        assert!((edit.warped(0.26) - 0.26).abs() < 1e-9);
        // The hand's marker stays, and the hits go from where it puts them.
        (edit.tighten, edit.swing) = (0.0, 0.0);
        tighten(&mut edit, steps);
        assert!(edit.pins.is_empty());
        let i = pin(&mut edit, 0.49).unwrap();
        move_pin(&mut edit, i, 0.55);
        edit.tighten = 1.0;
        tighten(&mut edit, steps);
        assert!((edit.warped(0.49) - 0.55).abs() < 1e-9);
        assert_eq!(edit.pins.iter().filter(|p| p.hand).count(), 1);
        whole(&edit);
    }

    /// A flip leaves the downbeat and what is locked, is the same for the same seed, and with its knobs down does nothing.
    #[test]
    fn a_flip_keeps_the_downbeat_and_what_is_locked() {
        let mut edit = ClipEdit::default();
        cut_at(&mut edit, &[0.125, 0.25, 0.375, 0.5, 0.625, 0.75, 0.875]);
        edit.slices[3].pitch = 5.0;
        let still = flip(&edit, &Flip([0.0; 6]), |_| false, 7);
        assert_eq!(still, edit.slices);
        let all = Flip([1.0; 6]);
        for seed in 0..20 {
            let take = flip(&edit, &all, |i| i == 3, seed);
            assert_eq!((take[0], take[3]), (edit.slices[0], edit.slices[3]));
            assert_ne!(take, edit.slices);
            let mut rolls = (take.iter().enumerate())
                .filter(|(_, s)| matches!(s.shape, Shape::Roll | Shape::Ladder | Shape::Triplet))
                .map(|(i, _)| i);
            let first = rolls.next();
            assert!(rolls.all(|i| i > first.unwrap() + 2), "one roll at a time");
            assert_eq!(take, flip(&edit, &all, |i| i == 3, seed));
            let mut starts: Vec<f64> = take.iter().map(|s| s.start).collect();
            starts.sort_by(f64::total_cmp);
            assert!(starts.windows(2).all(|w| w[0] < w[1]), "every slice once");
        }
    }

    #[test]
    fn one_slice_is_thrown_alone_and_all_others_stay_where_they_are() {
        let hand = true;
        let pins = [(0.3, 0.36), (0.7, 0.66)].map(|(src, dst)| Pin { src, dst, hand });
        for pins in [Vec::new(), pins.to_vec()] {
            let mut edit = ClipEdit {
                pins,
                ..ClipEdit::default()
            };
            cut_at(&mut edit, &[0.1, 0.25, 0.4, 0.5, 0.65, 0.75, 0.9]);
            let original = edit.slices.clone();
            let mut copies = 0;
            for seed in 0..200 {
                let i = seed as usize % edit.slices.len();
                let before = edit.clone();
                let by = Flip([0.8, 0.3, 0.3, 0.2, 0.2, 0.2]);
                let (slice, made) = flip_one(&edit, &original, i, &by, seed).expect("another one");
                assert_ne!(slice, edit.slices[i], "every throw brings something");
                assert_eq!(throw(&edit, &original, i, &by, made), Some(slice));
                edit.slices[i] = slice;
                for k in (0..edit.slices.len()).filter(|&k| k != i) {
                    assert_eq!(edit.slices[k], before.slices[k]);
                }
                for (a, b) in edit.places().iter().zip(before.places()) {
                    assert!((a.0 - b.0).abs() < 1e-9 && (a.1 - b.1).abs() < 1e-9);
                }
                assert_ne!(slice.shape, Shape::Triplet);
                copies += usize::from((slice.start - original[i].start).abs() > 1e-9);
                whole(&edit);
            }
            assert!(copies > 50, "{copies}");
            // At the end of the sample there is nothing to go on into: a longer one begins earlier.
            let last = original[original.len() - 1];
            let longer = fitted(&edit, last, 0.2);
            assert_eq!((longer.end, longer.start < last.start), (1.0, true));
            assert!((1.0 - edit.warped(longer.start) - 0.2).abs() < 1e-9);
            // Back to what was there, bit for bit.
            for i in 0..original.len() {
                edit.slices[i] = original_at(&edit, &original, i).unwrap();
            }
            for (a, b) in edit.slices.iter().zip(&original) {
                assert!((a.start - b.start).abs() < 1e-9 && (a.end - b.end).abs() < 1e-9);
                assert_eq!(
                    Slice {
                        start: b.start,
                        end: b.end,
                        ..*a
                    },
                    *b
                );
            }
            // No knob, nothing new.
            edit.slices.clone_from(&original);
            assert_eq!(flip_one(&edit, &original, 2, &Flip([0.0; 6]), 1), None);
        }
    }

    #[test]
    fn a_copy_is_joined_and_cut_like_any_other_slice() {
        let mut edit = quarters();
        // The second quarter plays again in the place of the last, and a marker moves after that.
        edit.slices[3] = edit.slices[1];
        edit.slices[0] = Slice {
            start: 0.5,
            end: 0.75,
            ..edit.slices[0]
        };
        whole(&edit);
        let mut cut = edit.clone();
        assert!(move_cut(&mut cut, 2, 0.55));
        assert!(
            (cut.places()[2].0 - 0.55).abs() < 1e-9,
            "{:?}",
            cut.places()
        );
        assert_eq!(cut.places().last().unwrap().1, 1.0);
        let mut joined = edit.clone();
        assert_eq!(join(&mut joined, 3), Some(2));
        let (_, last) = (joined.places()[0], joined.places()[2]);
        assert!((last.0 - 0.5).abs() < 1e-9 && last.1 == 1.0, "{last:?}");
        whole(&joined);
        edit.pins.push(Pin {
            src: 0.5,
            dst: 0.6,
            hand: true,
        });
        let places = edit.places();
        assert!(
            places
                .windows(2)
                .all(|w| w[0].1 == w[1].0 && w[0].1 > w[0].0)
        );
        assert_eq!(places.last().unwrap().1, 1.0);
        whole(&edit);
    }
}
