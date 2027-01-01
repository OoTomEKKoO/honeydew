//! What Sting plays: a pattern of sixteen steps, how DICE makes one, and what FLIP turns it into while the written one
//! stays as it is. Plain data and arithmetic, the same for the audio thread and the picture, and nothing here allocates.

pub const STEPS: usize = 16;
/// The highest degree a step can hold.
pub const DEGREES: u8 = 32;

/// One step as it is written.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Step {
    pub on: bool,
    /// The scale degree, 0 the root. A rest keeps it, so that RHYTHM can bring the note back.
    pub degree: u8,
    /// 0 none, 1 light, 2 middle, 3 full.
    pub accent: u8,
    /// Glides into the next step.
    pub slide: bool,
    /// Held on into the next step without a new strike.
    pub tie: bool,
    /// Hits in the step, 1 … 4.
    pub hits: u8,
}

impl Step {
    pub const REST: Self = Self {
        on: false,
        degree: 0,
        accent: 0,
        slide: false,
        tie: false,
        hits: 1,
    };

    pub const fn note(degree: u8, accent: u8) -> Self {
        Self {
            on: true,
            degree,
            accent,
            slide: false,
            tie: false,
            hits: 1,
        }
    }

    pub const fn slid(self) -> Self {
        Self {
            slide: true,
            ..self
        }
    }

    /// The accent as the voice takes it.
    pub fn strength(self) -> f32 {
        f32::from(self.accent.min(3)) / 3.0
    }
}

pub type Pattern = [Step; STEPS];

/// Two whole numbers a step's param value is made of: 4096 places between 0 and 1, which an `f32` holds exactly.
const PLACES: f32 = 4096.0;

/// A step as its param value.
pub const fn encode(s: Step) -> f32 {
    let hits = s.hits.saturating_sub(1) as u32;
    let code = s.on as u32
        + 2 * s.degree as u32
        + 64 * s.accent as u32
        + 256 * s.slide as u32
        + 512 * s.tie as u32
        + 1024 * hits;
    code as f32 / PLACES
}

/// The step a param value stands for.
pub fn decode(v: f32) -> Step {
    let code = (v.clamp(0.0, 1.0) * PLACES).round().min(PLACES - 1.0) as u32;
    Step {
        on: code & 1 == 1,
        degree: (code >> 1 & 31) as u8,
        accent: (code >> 6 & 3) as u8,
        slide: code >> 8 & 1 == 1,
        tie: code >> 9 & 1 == 1,
        hits: (code >> 10 & 3) as u8 + 1,
    }
}

/// A number 0 … 1 out of `x`, the same one every time.
pub fn unit(x: u64) -> f32 {
    let mut z = x.wrapping_add(0x9E37_79B9_7F4A_7C15);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    ((z ^ (z >> 31)) >> 40) as f32 / (1u64 << 24) as f32
}

// DICE

pub const ENGINES: [&str; 4] = ["Acid", "Bass", "Lead", "Arp"];

/// The rows of a pattern, each of which can be thrown by itself.
pub const ROWS: [&str; 5] = ["RHYTHM", "NOTE", "ACCENT", "SLIDE", "ROLL"];
pub const RHYTHM: usize = 0;
pub const NOTE: usize = 1;
pub const ACCENT: usize = 2;
pub const SLIDE: usize = 3;
pub const ROLL: usize = 4;

/// What DICE goes by, each 0 … 1.
#[derive(Clone, Copy, Debug)]
pub struct Dice {
    pub engine: usize,
    /// How far it goes from what the engine does most.
    pub wild: f32,
    pub density: f32,
    pub range: f32,
    pub accent: f32,
    pub slide: f32,
    /// How many notes an octave of the scale has.
    pub octave: u8,
}

/// How likely each engine plays each sixteenth of a bar: what makes a line an acid line or a bass line is where it rests.
const PULSE: [[f32; 16]; 4] = [
    // Acid: dense, the offbeats nearly as heavy as the beats.
    [
        1.0, 0.55, 0.7, 0.75, 0.65, 0.6, 0.85, 0.5, 0.8, 0.55, 0.75, 0.7, 0.6, 0.65, 0.8, 0.6,
    ],
    // Bass: leaves the beat to the kick and rolls behind it.
    [
        0.35, 0.8, 1.0, 0.75, 0.2, 0.8, 1.0, 0.75, 0.25, 0.8, 1.0, 0.75, 0.2, 0.8, 1.0, 0.85,
    ],
    // Lead: groups of three against the four.
    [
        1.0, 0.25, 0.35, 0.95, 0.25, 0.4, 0.95, 0.3, 0.45, 0.9, 0.25, 0.5, 0.9, 0.3, 0.75, 0.45,
    ],
    // Arp: hardly a rest.
    [
        1.0, 0.9, 0.9, 0.9, 0.95, 0.9, 0.9, 0.85, 1.0, 0.9, 0.9, 0.9, 0.95, 0.9, 0.9, 0.85,
    ],
];

/// The rows `change` of `old` thrown anew by `seed`; the others stay as they are. Every row has dice of its own, so that
/// the same seed gives the same accents whichever rows are thrown with them.
pub fn throw(old: &Pattern, change: [bool; 5], seed: u64, dice: Dice) -> Pattern {
    let engine = dice.engine.min(ENGINES.len() - 1);
    let roll = |row: usize, i: usize, k: u64| {
        unit(seed ^ ((row as u64 + 1) << 40) ^ ((i as u64) << 20) ^ k.wrapping_mul(0x5DEE_CE66))
    };
    let wild = dice.wild;
    let mut out = *old;
    if change[RHYTHM] {
        // The pattern has a figure of half a bar that comes again with a change, as a played one has.
        let heavy = |i: usize| {
            let from = if i >= 8 && roll(RHYTHM, i, 7) > 0.25 + 0.5 * wild {
                i - 8
            } else {
                i
            };
            let usual = PULSE[engine][from];
            usual + (roll(RHYTHM, from, 1) - 0.5) * (0.35 + 0.9 * wild)
        };
        let want = (2.0 + 14.0 * dice.density).round() as usize;
        // The heaviest places play.
        for (i, step) in out.iter_mut().enumerate() {
            let mine = heavy(i);
            let before = (0..STEPS)
                .filter(|&k| {
                    let other = heavy(k);
                    other > mine || (other == mine && k < i)
                })
                .count();
            step.on = before < want;
            step.tie = false;
        }
        // A rest after a note becomes a held note now and then, more where the line is thin.
        for i in 0..STEPS - 1 {
            let next = out[i + 1].on;
            if out[i].on && !next && roll(RHYTHM, i, 3) < 0.05 + 0.25 * wild {
                out[i].tie = true;
                out[i + 1] = Step {
                    on: true,
                    accent: 0,
                    slide: false,
                    tie: false,
                    hits: 1,
                    ..out[i + 1]
                };
            }
        }
    }
    if change[NOTE] {
        let octave = dice.octave.max(1);
        let top = (f32::from(octave) * (0.35 + 2.0 * dice.range)).round() as u8;
        let top = top.clamp(1, DEGREES - 1);
        // The fifth, or what is nearest to it in a scale of fewer notes.
        let fifth = (f32::from(octave) * 0.6).round() as u8;
        let third = (f32::from(octave) * 0.3).round() as u8;
        let up = roll(NOTE, 0, 9) < 0.5;
        let mut at = 0u8;
        for (i, step) in out.iter_mut().enumerate() {
            let [a, b, c] = [1, 2, 3].map(|k| roll(NOTE, i, k));
            let free = (b * f32::from(top + 1)) as u8;
            at = match engine {
                // The root, over and over, with leaps to the octave and steps around.
                0 => {
                    if a < 0.42 - 0.25 * wild {
                        0
                    } else if a < 0.62 - 0.1 * wild && octave <= top {
                        octave
                    } else {
                        free
                    }
                }
                // Stays on a note for a while, and comes home at every beat's end.
                1 => {
                    if i % 8 == 0 || a < 0.5 - 0.35 * wild {
                        0
                    } else if a < 0.75 - 0.3 * wild {
                        at
                    } else if c < 0.6 - 0.4 * wild {
                        [third, fifth, octave][(b * 3.0) as usize % 3].min(top)
                    } else {
                        free
                    }
                }
                // Walks: to a neighbour mostly, sometimes a leap.
                2 => {
                    if i == 0 {
                        [0, third, fifth][(a * 3.0) as usize % 3].min(top)
                    } else if c < 0.2 + 0.4 * wild {
                        free
                    } else {
                        let by = 1 + (b * 2.0) as i16;
                        let to = i16::from(at) + if a < 0.5 { by } else { -by };
                        to.rem_euclid(i16::from(top) + 1) as u8
                    }
                }
                // Up or down the chord, as far as RANGE goes, and over again.
                _ => {
                    let chord = [0, third, fifth];
                    let many = (f32::from(top) / f32::from(octave) * 3.0).ceil().max(2.0) as usize;
                    let k = if c < 0.5 * wild {
                        (b * many as f32) as usize % many
                    } else if up {
                        i % many
                    } else {
                        many - 1 - i % many
                    };
                    (chord[k % 3] + octave * (k / 3) as u8).min(DEGREES - 1)
                }
            };
            step.degree = at;
        }
        // It begins at home.
        if engine != 2 && roll(NOTE, 0, 5) > 0.5 * wild {
            out[0].degree = 0;
        }
    }
    if change[ACCENT] {
        for (i, step) in out.iter_mut().enumerate() {
            let heavy: f32 = [1.0, 0.4, 0.6, 0.9][(i + [0, 1, 0, 1][engine]) % 4];
            let much = dice.accent * (heavy + (1.0 - heavy) * wild) * 1.25;
            let r = roll(ACCENT, i, 1);
            step.accent = if r >= much {
                0
            } else {
                // The further under, the stronger.
                3 - (2.99 * r / much.max(1e-6)) as u8
            };
        }
    }
    if change[SLIDE] {
        for i in 0..STEPS {
            let leap = out[i].degree != out[(i + 1) % STEPS].degree;
            let much = dice.slide * if leap { 1.0 } else { 0.25 };
            out[i].slide = roll(SLIDE, i, 1) < 0.8 * much;
        }
    }
    if change[ROLL] {
        for (i, step) in out.iter_mut().enumerate() {
            let much = (0.06 + 0.3 * wild) * if i % 4 == 3 { 1.6 } else { 0.7 };
            step.hits = if roll(ROLL, i, 1) < much {
                2 + (roll(ROLL, i, 2) * 2.99) as u8
            } else {
                1
            };
        }
    }
    clean(&mut out);
    out
}

/// Takes away what cannot sound: a slide or a tie into nothing, several hits of a note that is held on.
pub fn clean(p: &mut Pattern) {
    for i in 0..STEPS {
        let goes_on = p[i].on && p[(i + 1) % STEPS].on;
        p[i].slide &= goes_on;
        p[i].tie &= goes_on && !p[i].slide;
        if p[i].slide || p[i].tie {
            p[i].hits = 1;
        }
    }
}

/// VARIATION: the same line with a few places of the rows `change` from another throw.
pub fn vary(old: &Pattern, change: [bool; 5], seed: u64, dice: Dice) -> Pattern {
    let other = throw(old, change, seed, dice);
    let mut out = *old;
    for i in 0..STEPS {
        // A quarter of it, and the end of the pattern before its beginning.
        if unit(seed ^ (i as u64 + 77)) < 0.15 + 0.25 * i as f32 / STEPS as f32 {
            out[i] = other[i];
        }
    }
    if out == *old {
        let at = (unit(seed ^ 99) * STEPS as f32) as usize % STEPS;
        out[at] = Step {
            degree: old[at].degree,
            on: !old[at].on,
            ..Step::REST
        };
    }
    clean(&mut out);
    out
}

/// FILL: the pattern's own steps thrown together for the last bar before something new.
pub fn fill(old: &Pattern, seed: u64) -> Pattern {
    let way = (unit(seed ^ 0xF111) * 4.0) as usize;
    let mut out = *old;
    for (i, step) in out.iter_mut().enumerate() {
        let from = match way {
            // The second half backwards.
            0 if i >= 8 => 23 - i,
            // The last beats stutter on what stood before.
            1 if i >= 12 => 8 + i % 2,
            1 if i >= 8 => 8 + i % 4,
            // Everything a little on.
            2 => (i + 3) % STEPS,
            // Two steps, each twice.
            3 if i >= 8 => 8 + (i - 8) / 2,
            _ => i,
        };
        *step = old[from];
        (step.slide, step.tie) = (false, false);
        if i >= 12 {
            step.on = true;
            step.hits = if i >= 14 { 3 } else { 2 };
            step.accent = step.accent.max((i - 12) as u8);
        }
    }
    clean(&mut out);
    out
}

// FLIP

pub const PLAYS: [&str; 7] = [
    "Forward",
    "Backward",
    "Ping-Pong",
    "Zigzag",
    "Threes",
    "Spiral",
    "Random",
];

/// The written step that play mode `play` has at step `n` of the song, in a pattern of `length`.
pub fn walk(play: usize, n: i64, length: usize) -> usize {
    let len = length.clamp(1, STEPS) as i64;
    let at = n.rem_euclid(len);
    let bar = n.div_euclid(len);
    let to = match play {
        1 => len - 1 - at,
        2 => {
            let round = (2 * len - 2).max(1);
            let k = n.rem_euclid(round);
            if k < len { k } else { round - k }
        }
        // Two on and one back, over and over.
        3 => (at / 3 + at % 3).rem_euclid(len),
        // Each three steps twice, then on to the next but one.
        4 => (at / 6 * 6 + at % 3).rem_euclid(len),
        // From both ends to the middle.
        5 => {
            if at % 2 == 0 {
                at / 2
            } else {
                len - 1 - at / 2
            }
        }
        // Another order in every bar, the beat of the first step kept.
        6 if at > 0 => (unit(((bar as u64) << 8) ^ at as u64 ^ 0x4A) * len as f32) as i64 % len,
        _ => at,
    };
    to as usize
}

/// FLIP's knobs as they stand.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Flip {
    pub play: usize,
    pub length: usize,
    /// How many steps come again at the end of each half bar, 0 … 4.
    pub repeat: usize,
    /// By how many steps each row is turned against the others, 0 … 15.
    pub rhythm: usize,
    pub note: usize,
    pub accent: usize,
    /// How much of the melody stands on its head, 0 … 1.
    pub mirror: f32,
    /// How far the notes go apart in octaves, 0 … 1.
    pub spread: f32,
    /// How many of the weaker notes fall away, 0 … 1.
    pub thin: f32,
    /// How many notes an octave of the scale has.
    pub octave: u8,
}

impl Flip {
    /// The one that leaves a pattern of `length` as it is written.
    pub const fn none(length: usize, octave: u8) -> Self {
        Self {
            play: 0,
            length,
            repeat: 0,
            rhythm: 0,
            note: 0,
            accent: 0,
            mirror: 0.0,
            spread: 0.0,
            thin: 0.0,
            octave,
        }
    }
}

/// Where in the pattern PLAY and REPEAT are at step `n` of the song.
fn place(flip: &Flip, n: i64) -> usize {
    let mut n = n;
    if flip.repeat > 0 {
        // The last steps before every half bar come from the ones before them.
        let size = flip.repeat as i64;
        let inside = n.rem_euclid(8);
        if inside >= 8 - size {
            n -= size;
        }
    }
    walk(flip.play, n, flip.length)
}

/// The written step whose rhythm sounds at step `n` of the song: the one that lights up.
pub fn written(flip: &Flip, n: i64) -> usize {
    (place(flip, n) + flip.rhythm) % flip.length.clamp(1, STEPS)
}

/// The step that sounds at step `n` of the song: `pattern` as `flip` turns it. The same `n` always gives the same one, so
/// that a seek, the picture and an export hear one line.
pub fn flipped(pattern: &Pattern, flip: &Flip, n: i64) -> Step {
    let len = flip.length.clamp(1, STEPS);
    let at = place(flip, n);
    let turned = |by: usize| pattern[(at + by) % len];
    let rhythm = turned(flip.rhythm);
    let mut step = Step {
        on: rhythm.on,
        tie: rhythm.tie,
        hits: rhythm.hits,
        slide: rhythm.slide,
        degree: 0,
        accent: turned(flip.accent).accent,
    };
    if !step.on {
        return Step::REST;
    }
    // The melody goes on from note to note, also where the rhythm was moved off it: the how manieth note of the pattern
    // this step is, `note` further on.
    let (mut before, mut notes) = (0, 0);
    for (k, s) in pattern[..len].iter().enumerate() {
        if s.on {
            notes += 1;
            if k < (at + flip.rhythm) % len {
                before += 1;
            }
        }
    }
    let want = if flip.rhythm == 0 && flip.note == 0 {
        before
    } else if flip.play == 0 {
        // Counted from where the bar begins now, so that its first note is the melody's first.
        let first = (0..flip.rhythm).filter(|&k| pattern[k % len].on).count();
        (before + notes * 2 - first % notes + flip.note) % notes
    } else {
        (before + flip.note) % notes
    };
    step.degree = (pattern[..len].iter().filter(|s| s.on).nth(want)).map_or(0, |s| s.degree);
    let octave = flip.octave.max(1);
    let inside = step.degree % octave;
    // The roots stay where they are, everything else is as far under the octave as it was over the root.
    if inside > 0 && flip.mirror > 0.0 && unit(want as u64 ^ 0x3188) < flip.mirror {
        step.degree = step.degree - inside + octave - inside;
    }
    if flip.spread > 0.0 && unit((want as u64 * 3) ^ 0x59BE) < 0.75 * flip.spread {
        let up = if unit(want as u64 ^ 0x71) < 0.3 * flip.spread {
            2
        } else {
            1
        };
        step.degree = (step.degree + up * octave).min(DEGREES - 1);
    }
    if flip.thin > 0.0 {
        // The accented stay longest, and the first step is always there.
        let beat = if at.is_multiple_of(4) { 0.2 } else { 0.0 };
        let hold = 0.25 * step.strength() + beat + 0.55 * unit(at as u64 ^ 0x7414);
        if at != 0 && hold < flip.thin * 0.8 {
            return Step::REST;
        }
    }
    step
}

/// The line that is heard, for the picture and for KEEP: sixteen steps from the bar's beginning, cleaned.
pub fn line(pattern: &Pattern, flip: &Flip) -> Pattern {
    let mut out = std::array::from_fn(|k| flipped(pattern, flip, k as i64));
    clean(&mut out);
    out
}

// GROOVE

pub const GROOVES: [&str; 8] = [
    "Straight",
    "Swing",
    "Shuffle",
    "Push",
    "Laid Back",
    "Garage",
    "Broken",
    "Drunk",
];

/// How a groove plays a step: how late (in steps), how hard, how long (of the gate), and what it adds to the accent.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Feel {
    pub late: f32,
    pub hard: f32,
    pub long: f32,
    pub accent: f32,
}

impl Feel {
    pub const PLAIN: Self = Self {
        late: 0.0,
        hard: 1.0,
        long: 1.0,
        accent: 0.0,
    };

    fn towards(self, to: Self, t: f32) -> Self {
        let m = |a: f32, b: f32| a + (b - a) * t;
        Self {
            late: m(self.late, to.late),
            hard: m(self.hard, to.hard),
            long: m(self.long, to.long),
            accent: m(self.accent, to.accent),
        }
    }
}

/// Lateness, strength, length, accent, for the sixteen steps of a bar. Each groove differs in all four from the next: on
/// the listening page of 1.1. those that only moved the time and the strength were hardly told apart.
const FEELS: [[[f32; 4]; 16]; 8] = {
    const fn four(a: [[f32; 4]; 4]) -> [[f32; 4]; 16] {
        let mut out = [[0.0; 4]; 16];
        let mut i = 0;
        while i < 16 {
            out[i] = a[i % 4];
            i += 1;
        }
        out
    }
    const fn eight(a: [[f32; 4]; 8]) -> [[f32; 4]; 16] {
        let mut out = [[0.0; 4]; 16];
        let mut i = 0;
        while i < 16 {
            out[i] = a[i % 8];
            i += 1;
        }
        out
    }
    [
        four([[0.0, 1.0, 1.0, 0.0]; 4]),
        // Swing: the second and fourth late and short.
        four([
            [0.0, 1.0, 1.25, 0.15],
            [0.34, 0.5, 0.55, 0.0],
            [0.0, 0.85, 1.25, 0.0],
            [0.34, 0.6, 0.55, 0.0],
        ]),
        // Shuffle: full triplets, the offbeat kicked.
        four([
            [0.0, 0.8, 1.5, 0.0],
            [0.5, 0.35, 0.35, 0.0],
            [0.0, 1.0, 0.6, 0.6],
            [0.5, 0.75, 0.35, 0.0],
        ]),
        // Push: three, three, two, a hair early, all else whispered.
        eight([
            [0.0, 1.0, 1.5, 0.8],
            [0.0, 0.3, 0.4, 0.0],
            [0.0, 0.35, 0.4, 0.0],
            [-0.12, 1.0, 1.5, 0.7],
            [0.0, 0.3, 0.4, 0.0],
            [0.0, 0.35, 0.4, 0.0],
            [-0.14, 1.0, 1.1, 0.7],
            [0.0, 0.4, 0.4, 0.0],
        ]),
        // Laid Back: behind the beat and long, the beat itself soft.
        four([
            [0.06, 0.65, 1.7, 0.0],
            [0.3, 0.45, 1.3, 0.0],
            [0.26, 1.0, 1.7, 0.4],
            [0.42, 0.5, 0.8, 0.0],
        ]),
        // Garage: skips, short, the third pushed and the last dragged.
        eight([
            [0.0, 1.0, 0.6, 0.5],
            [0.46, 0.3, 0.35, 0.0],
            [-0.1, 0.75, 0.5, 0.0],
            [0.38, 1.0, 1.2, 0.7],
            [0.0, 0.35, 0.4, 0.0],
            [0.46, 0.45, 0.35, 0.0],
            [0.1, 1.0, 1.3, 0.3],
            [0.4, 0.4, 0.35, 0.0],
        ]),
        // Broken: the accents of a drum break.
        [
            [0.0, 1.0, 0.8, 0.8],
            [0.0, 0.3, 0.5, 0.0],
            [0.08, 0.9, 0.5, 0.0],
            [0.12, 0.35, 0.4, 0.0],
            [0.0, 1.0, 1.4, 1.0],
            [0.14, 0.3, 0.4, 0.0],
            [0.05, 0.3, 0.4, 0.0],
            [0.18, 0.85, 1.2, 0.3],
            [0.0, 0.35, 0.4, 0.0],
            [0.16, 0.95, 0.7, 0.4],
            [0.0, 0.9, 0.6, 0.0],
            [0.14, 0.35, 0.4, 0.0],
            [0.0, 1.0, 1.4, 1.0],
            [0.14, 0.35, 0.4, 0.0],
            [0.08, 0.6, 0.5, 0.0],
            [0.2, 0.9, 1.1, 0.5],
        ],
        // Drunk: never where it is expected.
        [
            [0.0, 1.0, 0.7, 0.3],
            [0.36, 0.45, 1.3, 0.0],
            [0.12, 0.9, 0.4, 0.0],
            [-0.14, 0.4, 0.6, 0.0],
            [0.2, 0.75, 1.5, 0.5],
            [0.48, 0.5, 0.4, 0.0],
            [-0.1, 1.0, 0.5, 0.0],
            [0.28, 0.35, 1.2, 0.0],
            [0.08, 0.85, 0.5, 0.0],
            [0.16, 0.6, 0.9, 0.4],
            [0.4, 0.4, 0.4, 0.0],
            [-0.06, 0.95, 1.4, 0.0],
            [0.26, 0.5, 0.5, 0.0],
            [0.44, 0.4, 1.1, 0.0],
            [-0.16, 0.9, 0.6, 0.6],
            [0.34, 0.65, 0.8, 0.0],
        ],
    ]
};

/// How step `n` is played by groove `groove` moved by `morph` (0 … 1) through the ones after it, round to where it began,
/// as deep as `depth`.
pub fn feel(groove: usize, morph: f32, depth: f32, n: i64) -> Feel {
    let k = n.rem_euclid(STEPS as i64) as usize;
    let at = groove as f32 + morph.clamp(0.0, 1.0) * (GROOVES.len() - 1) as f32;
    let whole = at as usize;
    let of = |g: usize| {
        let [late, hard, long, accent] = FEELS[g % GROOVES.len()][k];
        Feel {
            late,
            hard,
            long,
            accent,
        }
    };
    let feel = of(whole).towards(of(whole + 1), at - whole as f32);
    Feel::PLAIN.towards(feel, depth.clamp(0.0, 1.0))
}

#[cfg(test)]
mod tests {
    use super::*;

    const ALL: [bool; 5] = [true; 5];
    const DICE: Dice = Dice {
        engine: 0,
        wild: 0.3,
        density: 0.7,
        range: 0.4,
        accent: 0.4,
        slide: 0.3,
        octave: 7,
    };

    fn sixteen() -> Pattern {
        throw(&[Step::REST; STEPS], ALL, 5, DICE)
    }

    #[test]
    fn every_step_comes_back_from_its_value() {
        for code in 0..4096u32 {
            let s = decode(code as f32 / PLACES);
            assert_eq!(decode(encode(s)), s);
            assert_eq!((encode(s) * PLACES).round() as u32, code);
        }
    }

    #[test]
    fn a_throw_changes_only_the_rows_it_is_told_to() {
        for engine in 0..ENGINES.len() {
            for seed in 0..60 {
                let dice = Dice { engine, ..DICE };
                let old = throw(&[Step::REST; STEPS], ALL, seed, dice);
                assert_eq!(old, throw(&[Step::REST; STEPS], ALL, seed, dice));
                let mut change = [false; 5];
                change[NOTE] = true;
                let new = throw(&old, change, seed + 1000, dice);
                for (a, b) in old.iter().zip(&new) {
                    let same = Step {
                        degree: b.degree,
                        ..*a
                    };
                    assert_eq!(same, *b);
                }
                change = [false; 5];
                change[ACCENT] = true;
                let new = throw(&old, change, seed + 1000, dice);
                assert!(
                    old.iter()
                        .zip(&new)
                        .all(|(a, b)| a.degree == b.degree && a.on == b.on && a.slide == b.slide)
                );
            }
        }
    }

    /// The engines are told apart by where they rest and how they move, over many throws.
    #[test]
    fn the_engines_are_different_players() {
        let many = |engine: usize| {
            let (mut beat, mut roots, mut steps) = (0, 0, 0);
            for seed in 0..200 {
                let p = throw(&[Step::REST; STEPS], ALL, seed, Dice { engine, ..DICE });
                beat += (0..4).filter(|k| p[4 * k].on).count();
                roots += p.iter().filter(|s| s.on && s.degree == 0).count();
                steps += (1..STEPS)
                    .filter(|&k| p[k].degree.abs_diff(p[k - 1].degree) <= 2)
                    .count();
            }
            (beat, roots, steps)
        };
        let [acid, bass, lead, arp] = [0, 1, 2, 3].map(many);
        assert!(
            bass.0 * 2 < acid.0,
            "the bass leaves the beat: {bass:?} {acid:?}"
        );
        assert!(bass.1 > lead.1 && acid.1 > lead.1, "{lead:?}");
        assert!(
            lead.2 > acid.2 && lead.2 > arp.2,
            "{lead:?} {acid:?} {arp:?}"
        );
    }

    #[test]
    fn density_sets_how_many_play_and_nothing_slides_into_a_rest() {
        for seed in 0..100 {
            let count = |density: f32| {
                let dice = Dice {
                    density,
                    wild: 0.0,
                    ..DICE
                };
                let p = throw(&[Step::REST; STEPS], ALL, seed, dice);
                for (k, s) in p.iter().enumerate() {
                    if s.slide || s.tie {
                        assert!(s.on && p[(k + 1) % STEPS].on);
                    }
                }
                p.iter().filter(|s| s.on).count()
            };
            assert!(count(0.0) < 6 && count(1.0) == 16);
        }
    }

    #[test]
    fn a_variation_is_near_and_never_the_same() {
        let old = sixteen();
        let mut apart = 0;
        for seed in 0..200 {
            let new = vary(&old, ALL, seed, DICE);
            assert_ne!(new, old);
            apart += old.iter().zip(&new).filter(|(a, b)| a != b).count();
        }
        assert!(apart < 200 * 7, "{apart}");
        for seed in 0..50 {
            assert_ne!(fill(&old, seed), old);
        }
    }

    #[test]
    fn with_every_knob_down_a_flip_is_the_pattern_itself() {
        for seed in 0..50 {
            let old = throw(&[Step::REST; STEPS], ALL, seed, DICE);
            let flip = Flip::none(16, 7);
            for n in 0..32 {
                let (was, now) = (old[n % 16], flipped(&old, &flip, n as i64));
                assert_eq!(now.on, was.on);
                if was.on {
                    assert_eq!(now, was);
                }
            }
        }
    }

    #[test]
    fn every_knob_of_a_flip_changes_the_line_and_keeps_it_in_the_scale() {
        let old = sixteen();
        let none = Flip::none(16, 7);
        let plain = line(&old, &none);
        let all = [
            Flip { play: 1, ..none },
            Flip {
                play: 2,
                length: 7,
                ..none
            },
            Flip { play: 3, ..none },
            Flip { play: 4, ..none },
            Flip { play: 5, ..none },
            Flip { play: 6, ..none },
            Flip { length: 5, ..none },
            Flip { repeat: 2, ..none },
            Flip { rhythm: 3, ..none },
            Flip { note: 2, ..none },
            Flip { accent: 3, ..none },
            Flip {
                mirror: 1.0,
                ..none
            },
            Flip {
                spread: 1.0,
                ..none
            },
            Flip { thin: 0.6, ..none },
        ];
        for (k, flip) in all.iter().enumerate() {
            assert_ne!(line(&old, flip), plain, "flip {k}");
        }
        // The rhythm moves under the notes: the first note stays the first, and none is lost.
        let moved = line(&old, &Flip { rhythm: 3, ..none });
        let notes =
            |p: &Pattern| -> Vec<u8> { p.iter().filter(|s| s.on).map(|s| s.degree).collect() };
        assert_eq!(notes(&moved), notes(&plain));
        // The roots stay when the melody stands on its head, and turning it twice brings it back.
        let over = line(
            &old,
            &Flip {
                mirror: 1.0,
                ..none
            },
        );
        for (a, b) in plain.iter().zip(&over) {
            assert_eq!(a.degree % 7 == 0, b.degree % 7 == 0);
        }
        assert_eq!(
            line(
                &over,
                &Flip {
                    mirror: 1.0,
                    ..none
                }
            ),
            plain
        );
        // THIN takes more away the further it goes, never the first step.
        let left = |thin: f32| notes(&line(&old, &Flip { thin, ..none })).len();
        assert!(left(0.3) >= left(0.6) && left(0.6) >= left(1.0) && left(1.0) < left(0.0));
        assert_eq!(line(&old, &Flip { thin: 1.0, ..none })[0].on, plain[0].on);
    }

    #[test]
    fn every_way_of_playing_stays_in_the_pattern() {
        for play in 0..PLAYS.len() {
            for length in 1..=16 {
                for n in -40..40 {
                    assert!(walk(play, n, length) < length);
                }
            }
        }
        // Silence stays silence.
        let none = [Step::REST; STEPS];
        let flip = Flip {
            rhythm: 5,
            note: 3,
            play: 2,
            ..Flip::none(9, 7)
        };
        assert!((0..40).all(|n| !flipped(&none, &flip, n).on));
    }

    /// No two grooves are near each other, no step comes before the one ahead of it, and MORPH goes through them all.
    #[test]
    fn the_grooves_are_far_apart_and_in_order() {
        let far = |a: usize, b: usize| {
            (0..16)
                .map(|n| {
                    let (a, b) = (feel(a, 0.0, 1.0, n), feel(b, 0.0, 1.0, n));
                    (a.late - b.late).abs()
                        + (a.hard - b.hard).abs()
                        + 0.5 * (a.long - b.long).abs()
                })
                .sum::<f32>()
                / 16.0
        };
        for (a, name) in GROOVES.iter().enumerate() {
            for (b, other) in GROOVES.iter().enumerate().take(a) {
                assert!(far(a, b) > 0.28, "{name} {other}: {}", far(a, b));
            }
            for t in 0..=70 {
                for n in 0..16 {
                    let at = |n: i64| n as f32 + feel(a, t as f32 / 70.0, 1.0, n).late;
                    assert!(at(n + 1) - at(n) > 0.35, "{name} {t} {n}");
                }
            }
            assert_eq!(feel(a, 0.6, 0.0, 3), Feel::PLAIN);
        }
        assert_eq!(feel(0, 1.0, 1.0, 5), feel(7, 0.0, 1.0, 5));
    }
}
