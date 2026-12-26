//! Snake (module type [`SNAKE`]), Honeydew's own note effect after the MDD Snake device: a 4 × 4 step sequencer
//! whose steps play in a *snake* order over the grid. A held key starts it; its notes are the sequence's, absolute, not
//! the key's. It makes notes for the instruments below it in the rack, as the Arpeggiator does, from the held keys'
//! spans.
//!
//! **Params**, normalized, in this order (the saved one): 0 Enable; six pages of 16 steps each ([`NOTES`], [`GATES`],
//! [`VELOCITIES`], [`CUSTOM`], [`PROBABILITY`], [`RATCHETS`]); the 16 step switches ([`STEP_ON`]); then [`DIRECTION`],
//! [`SPEED`], [`STEPS`], [`SHIFT`], [`SHAPE`], [`FUNDAMENTAL`], [`SCALE`], [`OCTAVE`], [`RANGE`], [`GATE_LENGTH`],
//! [`SWING`], the panel's [`PAGE`] and [`LAYOUT`] and the Custom page's [`MOD_AMOUNT`]. The laws from `v`:
//! - Note step: `round(v · 12 · Range)` semitones over the base C of [`OCTAVE`] (`round(6v)`: C0 … C6), moved to the
//!   nearest note of the Scale on the Fundamental (the lower one on a tie). Range `1 + round(5v)` octaves.
//! - Gate step: `0.1 + 0.9v` of the step, times Gate Length `0.25 · 8^v` (1 at `v = 2/3`); never past the step.
//! - Velocity step: `1 + round(254v)`. Probability step: `v` (1: always). Ratchet step: `1 + round(3v)` repeats.
//! - Custom step: plays nothing; while its step runs it moves the module's target (`Modulation`, set from the panel) by
//!   `(2v − 1) · Amount` in the target's units, `Amount = −1 + 2·`[`MOD_AMOUNT`].
//! - Step switch: on from 0.5. A step that is off, or fails its Probability, is a rest.
//! - Direction `round(3v)`: forwards, backwards, pendulum, random. Steps `1 + round(15v)`, the first so many cells of
//!   the Shape's path. Shift `round(15(2v − 1))` steps along it. Speed `round(7v)` of [`DIVISIONS`]. Swing `v`: the
//!   odd steps come `v/3` of a step late.
//! - Shape `round(7v)` of [`SHAPES`]: the order the 16 cells are walked in; with [`DRAWN`] on, the way drawn by hand
//!   instead: the cell of its `n`th place is `round(15v)` of [`WAY`]` + n` ([`order`]).
//! - A page's switch ([`LANES`]): off, its steps rest ([`REST`]) and keep their values.
//! - Three targets ([`TARGETS`]), each moved by its own Amount ([`AMOUNTS`]); [`GLIDE`] `v²/2` seconds is the way from one
//!   step's offset to the next ([`glide_seconds`]).
//!
//! The steps sit on the song's beat grid at the Speed; a held span starts at the first grid line at or after its start
//! with the first step of the path, so every press begins at the top. Random picks are a function of the module and the
//! beat, so playing a song twice gives the same notes.

/// The module type: Honeydew's own id, which a song file keeps apart from FL Studio Mobile's modules.
pub const SNAKE: u16 = 1009;

/// Steps on a page, and the cells of the grid.
pub const CELLS: usize = 16;

pub const NOTES: usize = 1;
pub const GATES: usize = NOTES + CELLS;
pub const VELOCITIES: usize = GATES + CELLS;
pub const CUSTOM: usize = VELOCITIES + CELLS;
pub const PROBABILITY: usize = CUSTOM + CELLS;
pub const RATCHETS: usize = PROBABILITY + CELLS;
pub const STEP_ON: usize = RATCHETS + CELLS;
pub const DIRECTION: usize = STEP_ON + CELLS;
pub const SPEED: usize = DIRECTION + 1;
pub const STEPS: usize = SPEED + 1;
pub const SHIFT: usize = STEPS + 1;
pub const SHAPE: usize = SHIFT + 1;
pub const FUNDAMENTAL: usize = SHAPE + 1;
pub const SCALE: usize = FUNDAMENTAL + 1;
pub const OCTAVE: usize = SCALE + 1;
pub const RANGE: usize = OCTAVE + 1;
pub const GATE_LENGTH: usize = RANGE + 1;
pub const SWING: usize = GATE_LENGTH + 1;
/// The page the panel shows (a menu of the six); saved with the song so that it opens where it was.
pub const PAGE: usize = SWING + 1;
/// The card's size, `round(v)`: 0 compact (the default), 1 expanded. Panel only; saved with the song.
pub const LAYOUT: usize = PAGE + 1;
/// The Custom page as a modulation: its Amount, `−1 + 2v` (−100 … +100 %; the middle is none).
pub const MOD_AMOUNT: usize = LAYOUT + 1;
/// On from 0.5: the way is the one drawn by hand, not the Shape's.
pub const DRAWN: usize = MOD_AMOUNT + 1;
/// The drawn way: the cell of each of its 16 places.
pub const WAY: usize = DRAWN + 1;
/// The second and the third target's Amounts, as [`MOD_AMOUNT`] is the first's.
pub const MOD_AMOUNT_2: usize = WAY + CELLS;
pub const MOD_AMOUNT_3: usize = MOD_AMOUNT_2 + 1;
/// How long the targets take from one step's offset to the next.
pub const GLIDE: usize = MOD_AMOUNT_3 + 1;
/// The pages' own switches, in the order of [`PAGES`]: on from 0.5. A page that is off keeps its steps' values, which
/// rest meanwhile ([`REST`]).
pub const LANES: usize = GLIDE + 1;
pub const PARAMS: usize = LANES + PAGES.len();

/// What every step of a page that is switched off plays: the base note, the gate and the velocity a new module has, no
/// modulation, always, once.
pub const REST: [f32; 6] = [0.0, 0.5, 100.0 / 127.0, 0.5, 1.0, 0.0];

/// Whether page `page` is on under `params` (a list from before there were switches: all are).
pub fn lane_on(params: &[f32], page: usize) -> bool {
    params.get(LANES + page).is_none_or(|&v| v >= 0.5)
}

/// Step `cell`'s value on page `page` as it plays: its own, or the page's rest.
fn step_value(params: &[f32], page: usize, cell: usize) -> f32 {
    match lane_on(params, page) {
        true => params[NOTES + page * CELLS + cell],
        false => REST[page],
    }
}

/// How many params the Custom page moves, and each one's Amount.
pub const TARGETS: usize = 3;
pub const AMOUNTS: [usize; TARGETS] = [MOD_AMOUNT, MOD_AMOUNT_2, MOD_AMOUNT_3];

/// The pages' names, in param order.
pub const PAGES: [&str; 6] = [
    "Notes",
    "Gates",
    "Velocities",
    "Custom",
    "Probability",
    "Ratchets",
];

/// The step lengths, in beats, with their names.
pub const DIVISIONS: [(f64, &str); 8] = [
    (0.125, "32"),
    (1.0 / 6.0, "16t"),
    (0.25, "16"),
    (1.0 / 3.0, "8t"),
    (0.5, "8"),
    (2.0 / 3.0, "4t"),
    (1.0, "4"),
    (2.0, "2"),
];

pub const DIRECTIONS: [&str; 4] = ["forwards", "backwards", "pendulum", "random"];

/// The scales, with the notes (semitones over the Fundamental) they hold.
pub const SCALES: [(&str, &[u8]); 12] = [
    ("Chromatic", &[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11]),
    ("Major", &[0, 2, 4, 5, 7, 9, 11]),
    ("Minor", &[0, 2, 3, 5, 7, 8, 10]),
    ("Dorian", &[0, 2, 3, 5, 7, 9, 10]),
    ("Phrygian", &[0, 1, 3, 5, 7, 8, 10]),
    ("Lydian", &[0, 2, 4, 6, 7, 9, 11]),
    ("Mixolydian", &[0, 2, 4, 5, 7, 9, 10]),
    ("Locrian", &[0, 1, 3, 5, 6, 8, 10]),
    ("Harmonic Minor", &[0, 2, 3, 5, 7, 8, 11]),
    ("Pentatonic Major", &[0, 2, 4, 7, 9]),
    ("Pentatonic Minor", &[0, 3, 5, 7, 10]),
    ("Blues", &[0, 3, 5, 6, 7, 10]),
];

/// The note names, for the Fundamental.
pub const KEYS: [&str; 12] = [
    "C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B",
];

/// The shapes: how the 16 cells (row by row, 0 at the top left) are walked.
pub const SHAPES: [&str; 8] = [
    "Rows",
    "Snake",
    "Columns",
    "Column snake",
    "Spiral in",
    "Spiral out",
    "Diagonals",
    "Zigzag",
];

/// A new module's params: a rising line of notes in C Major over two octaves, medium gates and velocities, every step
/// on and sure, no ratchets; 16n, 16 steps, no shift, the Snake shape, C Major, from C2 over two octaves, Gate Length 1,
/// no swing, the Notes page.
pub const DEFAULTS: [f32; PARAMS] = {
    let mut p = [0.0; PARAMS];
    p[0] = 1.0;
    // Degrees of C Major over two octaves, in semitones.
    let degree = [0, 2, 4, 5, 7, 9, 11, 12, 14, 16, 17, 19, 21, 23, 24, 12];
    let mut i = 0;
    while i < CELLS {
        p[NOTES + i] = degree[i] as f32 / 24.0;
        p[GATES + i] = 0.5;
        p[VELOCITIES + i] = 100.0 / 127.0;
        p[CUSTOM + i] = 0.5;
        p[PROBABILITY + i] = 1.0;
        p[RATCHETS + i] = 0.0;
        p[STEP_ON + i] = 1.0;
        i += 1;
    }
    p[SPEED] = 2.0 / 7.0;
    p[STEPS] = 1.0;
    p[SHIFT] = 0.5;
    p[SHAPE] = 1.0 / 7.0;
    p[SCALE] = 1.0 / 11.0;
    p[OCTAVE] = 2.0 / 6.0;
    p[RANGE] = 1.0 / 5.0;
    p[GATE_LENGTH] = 2.0 / 3.0;
    p[MOD_AMOUNT] = 0.5;
    p[MOD_AMOUNT_2] = 0.5;
    p[MOD_AMOUNT_3] = 0.5;
    let mut i = 0;
    while i < CELLS {
        p[WAY + i] = i as f32 / 15.0;
        i += 1;
    }
    let mut i = 0;
    while i < PAGES.len() {
        p[LANES + i] = 1.0;
        i += 1;
    }
    p
};

/// The Page param's value for page `i` of the six (a menu's item values, i/5).
pub fn menu_value(i: usize) -> f32 {
    i.min(5) as f32 / 5.0
}

fn index(v: f32, max: usize) -> usize {
    (v.clamp(0.0, 1.0) * max as f32).round() as usize
}

/// The octaves the Notes knobs span, `1 + round(5v)`.
pub fn range_octaves(v: f32) -> usize {
    1 + index(v, 5)
}

/// The base note of the Notes knobs: C of octave `round(6v)`, as a MIDI key (C0 is 12).
pub fn base_key(v: f32) -> i32 {
    12 + 12 * index(v, 6) as i32
}

/// The key the Notes step value `v` plays: its semitone over the base, moved to the nearest note of `scale` on
/// `fundamental` (both params' values), the lower on a tie, held to the MIDI keys.
pub fn step_key(v: f32, octave: f32, range: f32, fundamental: f32, scale: f32) -> i16 {
    let semitones = (v.clamp(0.0, 1.0) * 12.0 * range_octaves(range) as f32).round() as i32;
    let key = base_key(octave) + semitones;
    let root = index(fundamental, 11) as i32;
    let notes = SCALES[index(scale, SCALES.len() - 1)].1;
    let allowed = |k: i32| notes.contains(&((k - root).rem_euclid(12) as u8));
    // The nearest allowed key, the lower first.
    let near = (0..12)
        .flat_map(|d| [key - d, key + d])
        .find(|&k| allowed(k))
        .unwrap_or(key);
    near.clamp(0, 127) as i16
}

/// The Notes value nearest `v` that plays a note of the scale: the knob's snap, so that only notes of the Scale on the
/// Fundamental can be picked (the value of the semitone the key `step_key` would play).
pub fn snap_value(v: f32, octave: f32, range: f32, fundamental: f32, scale: f32) -> f32 {
    let span = 12.0 * range_octaves(range) as f32;
    let key = i32::from(step_key(v, octave, range, fundamental, scale));
    (((key - base_key(octave)) as f32) / span).clamp(0.0, 1.0)
}

/// The Glide's seconds.
pub fn glide_seconds(v: f32) -> f32 {
    0.5 * v.clamp(0.0, 1.0).powi(2)
}

/// The order the cells are walked in under `params`: the Shape's, or the drawn one. A drawn way holds every cell once,
/// whatever its params say: a cell it names twice keeps its first place, and those it leaves out come after it in turn.
pub fn order(params: &[f32]) -> [u8; CELLS] {
    let get = |i: usize| params.get(i).copied().unwrap_or(0.0);
    if get(DRAWN) < 0.5 {
        return path(index(get(SHAPE), 7));
    }
    let mut out = [0u8; CELLS];
    let mut taken = [false; CELLS];
    let mut n = 0;
    for cell in (0..CELLS).map(|i| index(get(WAY + i), 15)).chain(0..CELLS) {
        if !std::mem::replace(&mut taken[cell], true) {
            out[n] = cell as u8;
            n += 1;
        }
    }
    out
}

/// Which cells the sequence walks under `params`: the first Steps cells of the Shape's path (a step the grid hides
/// otherwise).
pub fn active_cells(params: &[f32]) -> [bool; CELLS] {
    let get = |i: usize| params.get(i).copied().unwrap_or(0.0);
    let steps = 1 + index(get(STEPS), 15);
    let order = order(params);
    let mut active = [false; CELLS];
    for &cell in &order[..steps.min(CELLS)] {
        active[usize::from(cell)] = true;
    }
    active
}

/// The order the cells are walked in for `shape` (an index of [`SHAPES`]): each of the 16 cells once.
pub fn path(shape: usize) -> [u8; CELLS] {
    let cell = |row: usize, col: usize| (row * 4 + col) as u8;
    let mut out = [0u8; CELLS];
    let mut put = |n: usize, row: usize, col: usize| out[n] = cell(row, col);
    match shape {
        0 => (0..16).for_each(|n| put(n, n / 4, n % 4)),
        1 => (0..16).for_each(|n| {
            let (row, i) = (n / 4, n % 4);
            put(n, row, if row % 2 == 0 { i } else { 3 - i });
        }),
        2 => (0..16).for_each(|n| put(n, n % 4, n / 4)),
        3 => (0..16).for_each(|n| {
            let (col, i) = (n / 4, n % 4);
            put(n, if col % 2 == 0 { i } else { 3 - i }, col);
        }),
        4 | 5 => {
            // Round the rim and in: right along the top, down the right side, left along the bottom, up the left.
            let spiral: [(usize, usize); 16] = [
                (0, 0),
                (0, 1),
                (0, 2),
                (0, 3),
                (1, 3),
                (2, 3),
                (3, 3),
                (3, 2),
                (3, 1),
                (3, 0),
                (2, 0),
                (1, 0),
                (1, 1),
                (1, 2),
                (2, 2),
                (2, 1),
            ];
            for n in 0..16 {
                let (row, col) = spiral[if shape == 4 { n } else { 15 - n }];
                put(n, row, col);
            }
        }
        _ => {
            // Diagonals: the cells of each anti-diagonal in turn; Zigzag walks every other one backwards.
            let mut n = 0;
            for sum in 0..7 {
                let mut cells: Vec<(usize, usize)> = (0..4)
                    .filter(|&row| sum >= row && sum - row < 4)
                    .map(|row| (row, sum - row))
                    .collect();
                if shape == 7 && sum % 2 == 1 {
                    cells.reverse();
                }
                for (row, col) in cells {
                    put(n, row, col);
                    n += 1;
                }
            }
        }
    }
    out
}

/// One of Snake's notes: a start and end in beats, a key and a velocity byte.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SnakeNote {
    pub start: f64,
    pub end: f64,
    pub pitch: i16,
    pub velocity: u8,
    /// The grid cell it came from.
    pub cell: u8,
}

/// One step of the sequence as it ran: the beat it started on (the swing included), its length in beats and the grid cell
/// it played (or rested on), for the panel's playhead.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SnakeStep {
    pub beat: f64,
    pub interval: f64,
    pub cell: u8,
    /// What the Custom page moves each of its targets by during the step: `(2v − 1) · Amount`.
    pub offsets: [f32; TARGETS],
    /// The Glide, in seconds.
    pub glide: f32,
}

/// A deterministic value in 0…1 from `seed` and `n` (splitmix64), the Probability's and Random's die.
fn die(seed: u64, n: i64) -> f32 {
    let mut z = seed
        .wrapping_add((n as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15))
        .wrapping_add(0x9E37_79B9_7F4A_7C15);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^= z >> 31;
    (z >> 40) as f32 / (1u64 << 24) as f32
}

/// The cell the `n`th step of a held span plays under `params`: the walk's `n`th place by Direction and Shift, as an
/// index of the Shape's path, then the cell the path puts there.
fn cell_at(params: &[f32], n: i64, seed: u64, order: &[u8; CELLS]) -> usize {
    let steps = 1 + index(params[STEPS], 15);
    let direction = index(params[DIRECTION], 3);
    let len = steps as i64;
    let place = match direction {
        0 => n.rem_euclid(len),
        1 => len - 1 - n.rem_euclid(len),
        2 if len > 1 => {
            let period = 2 * (len - 1);
            let k = n.rem_euclid(period);
            if k < len { k } else { period - k }
        }
        2 => 0,
        _ => (die(seed, n) * len as f32).floor().min((len - 1) as f32) as i64,
    };
    let shift = (15.0 * (2.0 * params[SHIFT].clamp(0.0, 1.0) - 1.0)).round() as i64;
    let place = (place + shift).rem_euclid(len);
    usize::from(order[place as usize])
}

/// Snake's notes while keys are held: `held` are the keys' `(start, end)` spans in beats (the sequence plays while any
/// is down), `params` the module's params at the start and `changes` its automation, `(beat, index, value)` in beat
/// order, which move them from `beat` on. Over `[start_beat, end_beat)` plus the notes' tails; the notes come in
/// start order.
pub fn notes(
    instance_id: i32,
    params: &[f32],
    changes: &[(f64, usize, f32)],
    held: &[(f64, f64)],
    end_beat: f64,
    out: &mut Vec<SnakeNote>,
    steps: &mut Vec<SnakeStep>,
) {
    // The spans where some key is down, joined.
    let mut spans: Vec<(f64, f64)> = held.to_vec();
    spans.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut joined: Vec<(f64, f64)> = Vec::new();
    for (a, b) in spans {
        match joined.last_mut() {
            Some(last) if a <= last.1 => last.1 = last.1.max(b),
            _ => joined.push((a, b)),
        }
    }
    let seed = instance_id as u64;
    let mut now = params.to_vec();
    let mut next_change = 0;
    for (from, to) in joined {
        let to = to.min(end_beat);
        // Params in force at the span's start fix the grid it starts on.
        while next_change < changes.len() && changes[next_change].0 <= from {
            now[changes[next_change].1] = changes[next_change].2;
            next_change += 1;
        }
        let mut interval = DIVISIONS[index(now[SPEED], 7)].0;
        let mut t = (from / interval - 1e-9).ceil() * interval;
        let mut n: i64 = 0;
        while t < to - 1e-9 {
            while next_change < changes.len() && changes[next_change].0 <= t {
                now[changes[next_change].1] = changes[next_change].2;
                next_change += 1;
            }
            interval = DIVISIONS[index(now[SPEED], 7)].0;
            let order = order(&now);
            let cell = cell_at(&now, n, seed, &order);
            let on = now[0] >= 0.5 && now[STEP_ON + cell] >= 0.5;
            let swing_delay = if n % 2 == 1 {
                f64::from(now[SWING]) / 3.0 * interval
            } else {
                0.0
            };
            let own = |page: usize| step_value(&now, page, cell);
            steps.push(SnakeStep {
                beat: t + swing_delay,
                interval,
                cell: cell as u8,
                offsets: AMOUNTS.map(|a| (2.0 * own(3) - 1.0) * (2.0 * now[a] - 1.0)),
                glide: glide_seconds(now[GLIDE]),
            });
            let beat_n = (t / interval).round() as i64;
            let sure = own(4) >= 1.0 || die(seed ^ 0xA5A5, beat_n) < own(4);
            if on && sure {
                let swing = if n % 2 == 1 {
                    now[SWING] as f64 / 3.0 * interval
                } else {
                    0.0
                };
                let key = step_key(
                    own(0),
                    now[OCTAVE],
                    now[RANGE],
                    now[FUNDAMENTAL],
                    now[SCALE],
                );
                let velocity = 1 + (254.0 * own(2).clamp(0.0, 1.0)).round() as u8;
                let repeats = 1 + index(own(5), 3);
                let length = interval / repeats as f64;
                let gate_scale = 0.25 * 8f64.powf(f64::from(now[GATE_LENGTH]));
                let gate = ((0.1 + 0.9 * f64::from(own(1))) * gate_scale).clamp(0.02, 0.98);
                for r in 0..repeats {
                    let start = t + swing + r as f64 * length;
                    out.push(SnakeNote {
                        start,
                        end: start + length * gate,
                        pitch: key,
                        velocity,
                        cell: cell as u8,
                    });
                }
            }
            n += 1;
            t += interval;
        }
    }
    out.sort_by(|a, b| a.start.total_cmp(&b.start));
    steps.sort_by(|a, b| a.beat.total_cmp(&b.beat));
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A page switched off rests and keeps its values: they play again when it is back on. Params from before the
    /// switches have every page on.
    #[test]
    fn a_page_switched_off_rests_and_keeps_its_values() {
        let play = |p: &[f32]| {
            let (mut out, mut steps) = (Vec::new(), Vec::new());
            notes(1, p, &[], &[(0.0, 1.0)], 1.0, &mut out, &mut steps);
            (out, steps)
        };
        let mut p = DEFAULTS;
        p[RATCHETS] = 1.0;
        p[VELOCITIES] = 1.0;
        p[CUSTOM] = 1.0;
        p[MOD_AMOUNT] = 1.0;
        let on = play(&p);
        assert_eq!(play(&p[..LANES]), on);
        assert_eq!(on.0.iter().filter(|n| n.cell == 0).count(), 4);
        for page in [2, 3, 5] {
            p[LANES + page] = 0.0;
        }
        let (off, steps) = play(&p);
        let first: Vec<_> = off.iter().filter(|n| n.cell == 0).collect();
        assert_eq!((first.len(), first[0].velocity), (1, 201));
        assert!(steps.iter().all(|s| s.offsets[0] == 0.0));
        p[LANES..].fill(1.0);
        assert_eq!(play(&p), on);
    }

    #[test]
    fn the_defaults_have_every_param_and_stay_in_range() {
        let p = DEFAULTS;
        assert_eq!(p.len(), PARAMS);
        assert!(p.iter().all(|v| (0.0..=1.0).contains(v)));
    }

    #[test]
    fn a_drawn_way_is_walked_as_drawn_and_mends_itself() {
        let mut p = DEFAULTS;
        assert_eq!(order(&p), path(1));
        // Only the switch on: row by row.
        p[DRAWN] = 1.0;
        assert_eq!(order(&p), path(0));
        for (i, cell) in [5, 6, 2, 5].into_iter().enumerate() {
            p[WAY + i] = cell as f32 / 15.0;
        }
        p[STEPS] = 2.0 / 15.0;
        let way = order(&p);
        assert_eq!(way[..3], [5, 6, 2]);
        let mut all = way;
        all.sort_unstable();
        assert_eq!(all, std::array::from_fn(|i| i as u8));
        let on: Vec<usize> = (0..CELLS).filter(|&c| active_cells(&p)[c]).collect();
        assert_eq!(on, [2, 5, 6]);
        // Params saved before there was a way: the Shape's.
        assert_eq!(order(&DEFAULTS[..DRAWN]), path(1));
    }

    #[test]
    fn every_shape_walks_every_cell_once() {
        for (shape, name) in SHAPES.iter().enumerate() {
            let mut seen = path(shape).to_vec();
            seen.sort_unstable();
            assert_eq!(seen, (0..16).collect::<Vec<u8>>(), "{name}");
        }
        // Rows go straight on; the snake turns at the end of each row.
        assert_eq!(path(0)[..5], [0, 1, 2, 3, 4]);
        assert_eq!(path(1)[..8], [0, 1, 2, 3, 7, 6, 5, 4]);
        assert_eq!(path(2)[..5], [0, 4, 8, 12, 1]);
    }

    #[test]
    fn a_note_step_lands_on_the_scale() {
        // C Major from C2 over one octave: a half-way knob (6 semitones) is F#, which is not in the scale: F (the
        // lower of F and G on a tie, 5 and 7 are 1 and 1 away from 6).
        let key = |v: f32, scale: f32| step_key(v, 2.0 / 6.0, 0.0, 0.0, scale);
        assert_eq!(key(0.0, 1.0 / 11.0), 36);
        assert_eq!(key(0.5, 1.0 / 11.0), 41);
        // Chromatic takes it as it is.
        assert_eq!(key(0.5, 0.0), 42);
        // The fundamental moves the scale: D Major has F#, not F.
        assert_eq!(step_key(0.5, 2.0 / 6.0, 0.0, 2.0 / 11.0, 1.0 / 11.0), 42);
    }

    fn run(params: &[f32], held: &[(f64, f64)]) -> Vec<SnakeNote> {
        let mut out = Vec::new();
        notes(7, params, &[], held, 100.0, &mut out, &mut Vec::new());
        out
    }

    #[test]
    fn a_held_key_plays_the_steps_on_the_grid_from_the_first_line() {
        let mut p = DEFAULTS;
        // 4n, 4 steps, forwards, the Rows shape, step keys C, D, E, F (0, 2, 4, 5 of 12 over one octave).
        p[SPEED] = 6.0 / 7.0;
        p[STEPS] = 3.0 / 15.0;
        p[SHAPE] = 0.0;
        p[SHIFT] = 0.5;
        p[RANGE] = 0.0;
        for (i, semitones) in [0, 2, 4, 5].into_iter().enumerate() {
            p[NOTES + i] = semitones as f32 / 12.0;
        }
        let got = run(&p, &[(0.25, 4.0)]);
        // The first grid line at or after 0.25 is beat 1, then beats 2 and 3 (the span ends at 4: three more).
        let starts: Vec<f64> = got.iter().map(|n| n.start).collect();
        assert_eq!(starts, [1.0, 2.0, 3.0]);
        let keys: Vec<i16> = got.iter().map(|n| n.pitch).collect();
        assert_eq!(keys, [36, 38, 40]);
        assert!(got.iter().all(|n| n.end > n.start && n.end < n.start + 1.0));
    }

    #[test]
    fn steps_that_are_off_or_fail_their_chance_are_rests() {
        let mut p = DEFAULTS;
        p[SPEED] = 6.0 / 7.0;
        p[SHAPE] = 0.0;
        p[STEP_ON + 1] = 0.0;
        let got = run(&p, &[(0.0, 4.0)]);
        // Beats 0, 2 and 3: step 1 (beat 1) is off.
        let starts: Vec<f64> = got.iter().map(|n| n.start).collect();
        assert_eq!(starts, [0.0, 2.0, 3.0]);
        // Probability 0 plays nothing; the same song twice plays the same.
        let mut never = DEFAULTS;
        for i in 0..CELLS {
            never[PROBABILITY + i] = 0.0;
        }
        assert!(run(&never, &[(0.0, 4.0)]).is_empty());
        let mut half = DEFAULTS;
        for i in 0..CELLS {
            half[PROBABILITY + i] = 0.5;
        }
        assert_eq!(run(&half, &[(0.0, 8.0)]), run(&half, &[(0.0, 8.0)]));
    }

    #[test]
    fn every_step_is_reported_with_its_cell_even_a_rest() {
        let mut p = DEFAULTS;
        p[SPEED] = 6.0 / 7.0;
        p[SHAPE] = 0.0;
        p[STEP_ON + 1] = 0.0;
        let (mut notes_out, mut steps) = (Vec::new(), Vec::new());
        notes(7, &p, &[], &[(0.0, 3.0)], 100.0, &mut notes_out, &mut steps);
        let cells: Vec<u8> = steps.iter().map(|s| s.cell).collect();
        assert_eq!(cells, [0, 1, 2], "the rest on step 1 is a step too");
        assert_eq!(steps[1].beat, 1.0);
        assert!(steps.iter().all(|s| s.interval == 1.0));
        assert_eq!(notes_out.len(), 2);
    }

    #[test]
    fn the_knob_snaps_to_the_scale_and_the_grid_hides_the_cells_past_steps() {
        // C Major from C2 over two octaves: a knob a little past F# snaps to a note of the scale.
        let (octave, range, root, scale) = (2.0 / 6.0, 1.0 / 5.0, 0.0, 1.0 / 11.0);
        for k in 0..=240 {
            let v = k as f32 / 240.0;
            let key = step_key(v, octave, range, root, scale);
            let snapped = snap_value(v, octave, range, root, scale);
            assert_eq!(step_key(snapped, octave, range, root, scale), key, "{v}");
            assert!(
                (key - 36).rem_euclid(12) < 12
                    && [0, 2, 4, 5, 7, 9, 11].contains(&((key - 36) % 12))
            );
        }
        let mut p = DEFAULTS;
        p[STEPS] = 4.0 / 15.0;
        p[SHAPE] = 0.0;
        let active = active_cells(&p);
        assert_eq!(active.iter().filter(|&&a| a).count(), 5);
        assert!(active[..5].iter().all(|&a| a) && active[5..].iter().all(|&a| !a));
        // The Snake shape turns at the end of the row: five steps are the row and the first cell of the next, from the right.
        p[SHAPE] = 1.0 / 7.0;
        let active = active_cells(&p);
        assert!(active[..4].iter().all(|&a| a) && active[7]);
    }

    #[test]
    fn a_steps_custom_value_is_its_modulation_offset() {
        let mut p = DEFAULTS;
        p[SPEED] = 6.0 / 7.0;
        p[SHAPE] = 0.0;
        p[CUSTOM] = 1.0;
        p[CUSTOM + 1] = 0.5;
        p[MOD_AMOUNT] = 1.0;
        let (mut notes_out, mut steps) = (Vec::new(), Vec::new());
        notes(7, &p, &[], &[(0.0, 2.0)], 100.0, &mut notes_out, &mut steps);
        assert_eq!(steps[0].offsets[0], 1.0, "full custom at full amount");
        assert_eq!(steps[1].offsets[0], 0.0, "the middle moves nothing");
        p[MOD_AMOUNT] = 0.0;
        steps.clear();
        notes(7, &p, &[], &[(0.0, 2.0)], 100.0, &mut notes_out, &mut steps);
        assert_eq!(
            steps[0].offsets[0], -1.0,
            "a negative amount turns it round"
        );
        p[MOD_AMOUNT] = 0.5;
        steps.clear();
        notes(7, &p, &[], &[(0.0, 2.0)], 100.0, &mut notes_out, &mut steps);
        assert!(
            steps.iter().all(|s| s.offsets == [0.0; TARGETS]),
            "no amount, no offset"
        );
    }

    #[test]
    fn ratchets_repeat_a_step_inside_its_length() {
        let mut p = DEFAULTS;
        p[SPEED] = 6.0 / 7.0;
        p[RATCHETS] = 1.0;
        p[SHAPE] = 0.0;
        let got = run(&p, &[(0.0, 1.0)]);
        assert_eq!(got.len(), 4, "a ratchet of 4");
        assert!((got[1].start - 0.25).abs() < 1e-9);
        assert!(got.iter().all(|n| n.pitch == got[0].pitch));
    }

    #[test]
    fn direction_and_shift_choose_the_step_a_press_begins_on() {
        let mut p = DEFAULTS;
        p[SPEED] = 6.0 / 7.0;
        p[SHAPE] = 0.0;
        p[STEPS] = 3.0 / 15.0;
        p[DIRECTION] = 1.0 / 3.0;
        let keys = |p: &[f32]| {
            run(p, &[(0.0, 4.0)])
                .iter()
                .map(|n| n.pitch)
                .collect::<Vec<_>>()
        };
        let forwards = {
            let mut q = p;
            q[DIRECTION] = 0.0;
            keys(&q)
        };
        let backwards = keys(&p);
        assert_eq!(forwards.len(), 4);
        assert_eq!(
            backwards[0], forwards[3],
            "backwards begins on the last step"
        );
        // Shift +1 starts one step along.
        let mut shifted = p;
        shifted[DIRECTION] = 0.0;
        shifted[SHIFT] = 0.5 + 0.5 / 15.0;
        assert_eq!(keys(&shifted)[0], forwards[1]);
    }

    #[test]
    fn several_keys_joined_are_one_sequence_and_a_release_leaves_the_notes_to_end() {
        let p = DEFAULTS;
        let one = run(&p, &[(0.0, 1.0), (0.5, 2.0)]);
        let joined = run(&p, &[(0.0, 2.0)]);
        assert_eq!(one, joined);
        // A note started just before the release rings out past it.
        let ring = run(&p, &[(0.0, 0.3)]);
        assert!(ring.iter().any(|n| n.end > 0.3));
    }
}
