//! What the MSEG of the MOD bar has under SHAPE (owner, 31.12.): curves that are ready, and what is done to the one there
//! is. A curve is the points of [`super::ModSource::nodes`]: place, height and the bend of the way to the next.

use super::{MAX_NODES, nodes};

/// A point.
type Node = [f32; 3];

/// The ready curves.
pub const NAMES: [&str; 12] = [
    "SINE", "TRIANGLE", "RISING", "FALLING", "SQUARE", "PULSE", "STAIRS", "DROP", "SWELL",
    "DOUBLE", "GALLOP", "TRIPLETS",
];

/// How far apart the two points of an upright edge stand.
const EDGE: f32 = 1e-3;

/// Falls quickly at first, and rises slowly at first.
const QUICK: f32 = 0.72;
const SLOW: f32 = 0.28;

/// The curve [`NAMES`] has at `k`.
pub fn ready(k: usize) -> Vec<Node> {
    let hits = |at: &[f32]| {
        let mut all = Vec::new();
        for (k, &x) in at.iter().enumerate() {
            let end = at.get(k + 1).map_or(1.0, |x| x - EDGE);
            all.extend([[x, 1.0, QUICK], [end, 0.0, 0.5]]);
        }
        all
    };
    match k {
        // A quarter of a sine is this bend of a straight way, to within a twentieth: closer would take more points than one
        // wants to pull at.
        0 => vec![
            [0.0, 0.5, 0.617],
            [0.25, 1.0, 0.366],
            [0.5, 0.5, 0.617],
            [0.75, 0.0, 0.366],
            [1.0, 0.5, 0.5],
        ],
        1 => vec![[0.0, 0.0, 0.5], [0.5, 1.0, 0.5], [1.0, 0.0, 0.5]],
        2 => vec![[0.0, 0.0, 0.5], [1.0, 1.0, 0.5]],
        3 => vec![[0.0, 1.0, 0.5], [1.0, 0.0, 0.5]],
        4 | 5 => {
            let wide = if k == 4 { 0.5 } else { 0.125 };
            vec![
                [0.0, 1.0, 0.5],
                [wide, 1.0, 0.5],
                [wide + EDGE, 0.0, 0.5],
                [1.0, 0.0, 0.5],
            ]
        }
        6 => (0..4)
            .flat_map(|q| {
                let (from, v) = (q as f32 / 4.0, q as f32 / 3.0);
                let to = if q == 3 { 1.0 } else { from + 0.25 - EDGE };
                [[from, v, 0.5], [to, v, 0.5]]
            })
            .collect(),
        7 => vec![[0.0, 1.0, QUICK], [1.0, 0.0, 0.5]],
        8 => vec![[0.0, 0.0, SLOW], [1.0, 1.0, 0.5]],
        9 => hits(&[0.0, 0.5]),
        // The sixteenths of a psytrance bass after the kick.
        10 => vec![
            [0.0, 0.0, 0.5],
            [0.25 - EDGE, 0.0, 0.5],
            [0.25, 1.0, QUICK],
            [0.5 - EDGE, 0.0, 0.5],
            [0.5, 1.0, QUICK],
            [0.75 - EDGE, 0.0, 0.5],
            [0.75, 1.0, QUICK],
            [1.0, 0.0, 0.5],
        ],
        _ => hits(&[0.0, 1.0 / 3.0, 2.0 / 3.0]),
    }
}

/// Which ready curve `all` is.
pub fn name(all: &[Node]) -> Option<&'static str> {
    let same = |a: &Node, b: &Node| a.iter().zip(b).all(|(a, b)| (a - b).abs() < 1e-4);
    (0..NAMES.len())
        .find(|&k| {
            let one = ready(k);
            one.len() == all.len() && one.iter().zip(all).all(|(a, b)| same(a, b))
        })
        .map(|k| NAMES[k])
}

/// The bend that has a way at `v` of its height in its middle.
fn bend_for(v: f32) -> f32 {
    let power = v.clamp(1e-3, 1.0 - 1e-3).ln() / 0.5_f32.ln();
    (0.5 - power.log2() / 6.0).clamp(0.0, 1.0)
}

/// How high a way with the bend `by` is in its middle.
fn middle(by: f32) -> f32 {
    0.5_f32.powf((6.0 * (0.5 - by)).exp2())
}

/// `all` backwards.
pub fn mirrored(all: &[Node]) -> Vec<Node> {
    let n = all.len();
    (0..n)
        .rev()
        .map(|k| {
            // The way on from here was the way to it.
            let by = if k == 0 { 0.5 } else { all[k - 1][2] };
            [1.0 - all[k][0], all[k][1], bend_for(1.0 - middle(by))]
        })
        .collect()
}

/// `all` upside down.
pub fn turned(all: &[Node]) -> Vec<Node> {
    all.iter().map(|n| [n[0], 1.0 - n[1], n[2]]).collect()
}

/// `all` later by `by` of its length; what goes out at the end comes in at the start.
pub fn shifted(all: &[Node], by: f32) -> Vec<Node> {
    let cut = 1.0 - by.rem_euclid(1.0);
    if all.len() < 2 || !(2.0 * EDGE..1.0 - 2.0 * EDGE).contains(&cut) {
        return all.to_vec();
    }
    let mut all = all.to_vec();
    let at = all.partition_point(|n| n[0] < cut - 2.0 * EDGE);
    if (all[at][0] - cut).abs() > 2.0 * EDGE {
        // The way it is cut in is bent as it was, on both sides.
        let (a, b, v) = (all[at - 1], all[at], nodes(&all, cut));
        let half = |from: Node, to: Node| {
            let mid = nodes(&all, 0.5 * (from[0] + to[0]));
            match (to[1] - from[1]).abs() < 1e-3 {
                true => 0.5,
                false => bend_for((mid - from[1]) / (to[1] - from[1])),
            }
        };
        let new = [cut, v, 0.5];
        let (first, second) = (half(a, new), half(new, b));
        all[at - 1][2] = first;
        all.insert(at, [cut, v, second]);
    }
    let last = all.len() - 1;
    let mut out: Vec<Node> = Vec::with_capacity(all.len() + 2);
    // An edge at the cut: what comes after it is the start, what is before it the end.
    let start = match at < last && all[at + 1][0] - all[at][0] < 2.0 * EDGE {
        true => at + 1,
        false => at,
    };
    let shift = |n: Node, x: f32| [(n[0] - cut + x).clamp(0.0, 1.0), n[1], n[2]];
    out.extend(all[start..].iter().map(|&n| shift(n, 0.0)));
    out[0][0] = 0.0;
    let seam = out[out.len() - 1];
    if (seam[1] - all[0][1]).abs() < 1e-3 {
        out.pop();
        out.extend(all[..=at].iter().map(|&n| shift(n, 1.0)));
    } else {
        // It did not end where it began: an edge there.
        let from = out.len();
        out.extend(all[..=at].iter().map(|&n| shift(n, 1.0)));
        out[from][0] = (out[from][0] + EDGE).min(1.0);
    }
    let end = out.len() - 1;
    out[end][0] = 1.0;
    out[end][2] = 0.5;
    match out.len() <= MAX_NODES && out.is_sorted_by(|a, b| a[0] <= b[0]) {
        true => out,
        false => all,
    }
}

/// A curve nobody drew, on `cells` cells: points here and there, ways bent and straight, an edge now and then. Every `seed`
/// is another one.
pub fn thrown(seed: u64, cells: usize) -> Vec<Node> {
    let mut state = seed | 1;
    let mut roll = || {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        (state.wrapping_mul(0x2545_F491_4F6C_DD1D) >> 40) as f32 / (1_u64 << 24) as f32
    };
    for _ in 0..4 {
        roll();
    }
    let cells = if cells == 0 { 16 } else { cells.min(32) };
    let (often, edges) = (0.25 + 0.6 * roll(), 0.5 * roll());
    let mut all = vec![[0.0, roll(), 0.5]];
    for k in 1..=cells {
        if k < cells && roll() > often {
            continue;
        }
        let x = k as f32 / cells as f32;
        let before = all.len() - 1;
        all[before][2] = if roll() < 0.4 {
            0.5
        } else {
            0.15 + 0.7 * roll()
        };
        if k < cells && roll() < edges && all.len() + 2 < MAX_NODES {
            all.push([x - EDGE, roll(), 0.5]);
        }
        all.push([x, roll(), 0.5]);
    }
    all
}

#[cfg(test)]
mod tests {
    use super::*;

    fn valid(all: &[Node]) {
        let (first, last) = (all[0], all[all.len() - 1]);
        assert_eq!((first[0], last[0]), (0.0, 1.0), "{all:?}");
        assert!(all.len() <= MAX_NODES && all.is_sorted_by(|a, b| a[0] <= b[0]));
        assert!(all.iter().flatten().all(|v| (0.0..=1.0).contains(v)));
    }

    /// How far `a` is from `b` at most, but beside an edge.
    fn apart(a: impl Fn(f32) -> f32, b: impl Fn(f32) -> f32) -> f32 {
        let mut far: Vec<f32> = (0..400)
            .map(|k| (k as f32 + 0.5) / 400.0)
            .map(|x| (a(x) - b(x)).abs())
            .collect();
        far.sort_by(f32::total_cmp);
        far[395]
    }

    #[test]
    fn every_ready_curve_is_one_and_knows_its_name() {
        for (k, word) in NAMES.iter().enumerate() {
            let all = ready(k);
            valid(&all);
            assert_eq!(name(&all), Some(*word));
        }
        let sine = ready(0);
        let far = apart(
            |x| nodes(&sine, x),
            |x| 0.5 + 0.5 * (std::f32::consts::TAU * x).sin(),
        );
        assert!(far < 0.045, "{far}");
    }

    #[test]
    fn a_curve_is_mirrored_turned_and_shifted() {
        for all in (0..NAMES.len())
            .map(ready)
            .chain((1..30).map(|s| thrown(s, 16)))
        {
            let back = mirrored(&all);
            valid(&back);
            // A bend backwards is not quite the same one; the middle of every way is.
            let far = apart(|x| nodes(&back, x), |x| nodes(&all, 1.0 - x));
            assert!(far < 0.45, "{far} {all:?}");
            let down = turned(&all);
            assert!(apart(|x| nodes(&down, x), |x| 1.0 - nodes(&all, x)) < 1e-4);
            for by in [0.25, 0.0625, 0.4] {
                let later = shifted(&all, by);
                valid(&later);
                let far = apart(
                    |x| nodes(&later, x),
                    |x| nodes(&all, (x - by).rem_euclid(1.0)),
                );
                assert!(far < 0.12, "{far} by {by} {all:?} {later:?}");
            }
        }
    }

    #[test]
    fn thrown_curves_are_all_different() {
        let all: Vec<_> = (1..40).map(|s| thrown(s * 977, 16)).collect();
        for (k, a) in all.iter().enumerate() {
            valid(a);
            for b in &all[..k] {
                assert!(apart(|x| nodes(a, x), |x| nodes(b, x)) > 0.2);
            }
        }
    }
}
