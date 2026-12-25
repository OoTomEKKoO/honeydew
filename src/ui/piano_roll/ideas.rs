//! The music of the block's `GENERATE` page (owner: "quickly lay down rules, then nearly endless sequences"): a
//! [`Brief`] says what is wanted, an [`Idea`] is one answer to it. No drawing and no song in here, so that the rules can
//! be tested for themselves.
//!
//! **Cells.** Time is cut into cells of the chosen speed. Whether a cell starts a note, and which one, comes from numbers
//! rolled for that cell alone ([`dice`]), not from one running generator: more density only adds notes, another range
//! only moves them, a changed curve keeps the rhythm, and [`Idea::age`] (`EVOLVE`) re-rolls a few cells while all others
//! stay. The rhythm, the notes and the chords have seeds of their own, which is what `LOCK` holds.
//!
//! **Rules** ([`rule`]) are promises: a leap wider than a fifth does not happen while its rule is on, whatever the other
//! settings say. Every note is of the scale and within the bars.

use serde::{Deserialize, Serialize};

use super::compose::{fitted, key_of, offsets, sorted, voice_led};
use super::notes::note as span;
use crate::song::{Event, PPQ};

/// The rules, as bits of [`Brief::rules`].
pub(crate) mod rule {
    pub const START_ROOT: u32 = 1;
    pub const END_ROOT: u32 = 1 << 1;
    pub const STRONG_CHORD: u32 = 1 << 2;
    pub const NO_TWICE: u32 = 1 << 3;
    pub const FIFTH: u32 = 1 << 4;
    pub const LOW_LONG: u32 = 1 << 5;
    pub const CALL: u32 = 1 << 6;
    pub const CHANGE: u32 = 1 << 7;
    pub const REST: u32 = 1 << 8;
    pub const TRIPLETS: u32 = 1 << 9;
    pub const KICK: u32 = 1 << 10;
    pub const ROOM: u32 = 1 << 11;
    pub const SEVENTHS: u32 = 1 << 12;
    pub const SMOOTH: u32 = 1 << 13;
    pub const WIDE: u32 = 1 << 14;
    /// All of them.
    #[cfg(test)]
    pub const ALL: u32 = (1 << 15) - 1;
}
use rule::*;

/// The rules as the sheet groups and names them.
pub(crate) const RULES: [(&str, &[(u32, &str)]); 3] = [
    (
        "NOTES",
        &[
            (START_ROOT, "Start on root"),
            (END_ROOT, "End on root"),
            (STRONG_CHORD, "Strong beat = chord"),
            (NO_TWICE, "No note twice"),
            (FIFTH, "Biggest leap: 5th"),
            (LOW_LONG, "Low notes stay long"),
        ],
    ),
    (
        "RHYTHM",
        &[
            (CALL, "Call and answer"),
            (CHANGE, "Repeat with change"),
            (REST, "Rest before bar 1"),
            (TRIPLETS, "Triplets"),
            (KICK, "Follow the kick"),
            (ROOM, "Leave room for bass"),
        ],
    ),
    (
        "CHORDS",
        &[
            (SEVENTHS, "7ths and 9ths"),
            (SMOOTH, "Smooth voicings"),
            (WIDE, "Spread wide"),
        ],
    ),
];

/// How a brief feels: where its notes like to start, how long they are, how its chords are struck.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) enum Style {
    Lofi,
    Acid,
    Bass,
    Arp,
    House,
    Ambient,
    Trap,
    Pop,
    Minor,
    Epic,
}

/// The styles by name. The first [`STARTS`] are the sheet's `START FROM`.
pub(crate) const STYLES: [(&str, Style); 10] = [
    ("Lo-fi Keys", Style::Lofi),
    ("Acid Line", Style::Acid),
    ("Bass Line", Style::Bass),
    ("Arp", Style::Arp),
    ("House Stabs", Style::House),
    ("Ambient", Style::Ambient),
    ("Trap Lead", Style::Trap),
    ("Pop", Style::Pop),
    ("Minor", Style::Minor),
    ("Epic", Style::Epic),
];
pub(crate) const STARTS: usize = 7;

/// The parts a brief may write.
pub(crate) const CHORDS: usize = 0;
pub(crate) const MELODY: usize = 1;
pub(crate) const BASS: usize = 2;
/// The bars and the speeds (a cell's length in beats) offered.
pub(crate) const BARS: [u8; 4] = [1, 2, 4, 8];
pub(crate) const SPEEDS: [(&str, f64); 4] =
    [("1/4", 1.0), ("1/8", 0.5), ("1/16", 0.25), ("1/32", 0.125)];
/// How many bars the `REPEAT` knob says over again; 0: none.
const REPEATS: [usize; 4] = [0, 4, 2, 1];

/// The knobs, by their place.
pub(crate) const DENSITY: usize = 0;
pub(crate) const RANGE: usize = 1;
pub(crate) const LEAPS: usize = 2;
pub(crate) const REPEAT: usize = 3;
pub(crate) const SWING: usize = 4;
pub(crate) const SURPRISE: usize = 5;

/// What is asked for.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub(crate) struct Brief {
    /// Which of [`CHORDS`], [`MELODY`] and [`BASS`] are written.
    pub parts: [bool; 3],
    pub style: Style,
    /// The key and the scale (an id into the scales); `None` follows the project's.
    pub key: Option<u8>,
    pub scale: Option<usize>,
    pub bars: u8,
    /// Which of the [`SPEEDS`].
    pub speed: usize,
    /// 0…1 each.
    pub knobs: [f32; 6],
    /// The melody's course: how high it is at the start, a third, two thirds and the end.
    pub curve: [f32; 4],
    pub rules: u32,
    /// The scale degree each bar's chord stands on, 1 the tonic.
    pub degrees: [u8; 4],
    pub octave: i8,
}

/// One answer to a brief.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Idea {
    /// The number the user sees.
    pub number: u32,
    /// The seeds of the rhythm, the notes and the chords.
    pub seeds: [u64; 3],
    /// How often `EVOLVE` changed it.
    pub age: u32,
    pub star: bool,
}

/// What `LOCK` holds while new ideas come.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum Lock {
    #[default]
    Off,
    Rhythm,
    Notes,
    /// The clip's own notes are the melody; chords and bass are written to them.
    MyNotes,
}

pub(crate) const LOCKS: [(&str, Lock); 4] = [
    ("Off", Lock::Off),
    ("Rhythm", Lock::Rhythm),
    ("Notes", Lock::Notes),
    ("My notes", Lock::MyNotes),
];

/// What the brief is written into: the scale, the bar's beats, the kicks (beats, one bar pattern or more) and the
/// melody that stays with [`Lock::MyNotes`].
#[derive(Clone, Copy, Debug)]
pub(crate) struct Place<'a> {
    /// The project's root and scale mask, or the brief's own.
    pub scale: (u8, u16),
    pub bpb: f64,
    pub kicks: &'a [f64],
    pub mine: Option<&'a [Event]>,
}

/// A number 0…1 for `k` alone.
fn dice(seed: u64, k: u64) -> f64 {
    let mut z = seed
        .wrapping_add(k.wrapping_mul(0x9e37_79b9_7f4a_7c15))
        .wrapping_add(0x9e37_79b9_7f4a_7c15);
    z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    ((z ^ (z >> 31)) >> 11) as f64 / (1u64 << 53) as f64
}

impl Idea {
    /// Idea `number`; `held`: the one whose locked side it keeps.
    pub fn new(number: u32, held: Option<(Idea, Lock)>) -> Self {
        let mut seeds =
            [1, 2, 3].map(|k| (dice(u64::from(number), k) * (1u64 << 52) as f64) as u64);
        match held {
            Some((idea, Lock::Rhythm)) => seeds[0] = idea.seeds[0],
            Some((idea, Lock::Notes)) => seeds[1] = idea.seeds[1],
            _ => {}
        }
        Self {
            number,
            seeds,
            age: 0,
            star: false,
        }
    }

    /// The dice of cell `k` for `what`, as often re-rolled as the idea's age says.
    fn roll(&self, seed: usize, what: u64, k: usize) -> f64 {
        let k = k as u64;
        let again = (1..=u64::from(self.age))
            .filter(|&g| dice(self.seeds[2] ^ g.wrapping_mul(0x51_7cc1), k) < 0.12)
            .count() as u64;
        dice(self.seeds[seed], (what << 48) | (again << 32) | k)
    }
}

impl Default for Brief {
    fn default() -> Self {
        Self::of(Style::Lofi)
    }
}

impl Brief {
    /// The brief a style starts from.
    pub fn of(style: Style) -> Self {
        let base = Self {
            parts: [true, true, false],
            style,
            key: None,
            scale: None,
            bars: 4,
            speed: 2,
            knobs: [0.6, 0.4, 0.3, 0.67, 0.12, 0.25],
            curve: [0.45, 0.85, 0.6, 0.35],
            rules: START_ROOT | STRONG_CHORD | FIFTH | CALL | CHANGE | SEVENTHS | SMOOTH,
            degrees: [1, 6, 3, 7],
            octave: 0,
        };
        match style {
            Style::Lofi => base,
            Style::Acid => Self {
                parts: [false, true, false],
                knobs: [0.75, 0.3, 0.6, 1.0, 0.0, 0.4],
                curve: [0.3, 0.6, 0.4, 0.7],
                rules: START_ROOT | CHANGE,
                degrees: [1, 1, 1, 7],
                octave: -2,
                ..base
            },
            Style::Bass => Self {
                parts: [false, false, true],
                knobs: [0.5, 0.2, 0.3, 0.67, 0.05, 0.2],
                rules: START_ROOT | KICK | CHANGE | LOW_LONG,
                ..base
            },
            Style::Arp => Self {
                parts: [true, false, false],
                knobs: [0.9, 0.5, 0.3, 0.67, 0.0, 0.1],
                rules: SEVENTHS | SMOOTH,
                degrees: [1, 6, 4, 5],
                ..base
            },
            Style::House => Self {
                parts: [true, false, true],
                knobs: [0.5, 0.3, 0.2, 1.0, 0.1, 0.2],
                rules: START_ROOT | SEVENTHS | SMOOTH | CHANGE | ROOM,
                degrees: [1, 1, 6, 7],
                ..base
            },
            Style::Ambient => Self {
                speed: 1,
                knobs: [0.25, 0.6, 0.5, 0.0, 0.0, 0.3],
                curve: [0.3, 0.55, 0.9, 0.5],
                rules: STRONG_CHORD | SEVENTHS | SMOOTH | WIDE | NO_TWICE,
                degrees: [1, 4, 6, 5],
                ..base
            },
            Style::Trap => Self {
                parts: [false, true, false],
                knobs: [0.5, 0.4, 0.35, 0.67, 0.0, 0.3],
                curve: [0.8, 0.6, 0.75, 0.3],
                rules: START_ROOT | CHANGE | REST | FIFTH | ROOM,
                ..base
            },
            Style::Pop => Self {
                speed: 1,
                knobs: [0.6, 0.4, 0.25, 0.67, 0.0, 0.15],
                rules: START_ROOT | END_ROOT | STRONG_CHORD | FIFTH | CALL | SMOOTH,
                degrees: [1, 5, 6, 4],
                ..base
            },
            Style::Minor => Self {
                speed: 1,
                rules: START_ROOT | STRONG_CHORD | CHANGE | SMOOTH,
                degrees: [1, 7, 6, 5],
                ..base
            },
            Style::Epic => Self {
                parts: [true, true, true],
                speed: 1,
                knobs: [0.45, 0.6, 0.4, 0.33, 0.0, 0.2],
                curve: [0.2, 0.45, 0.7, 0.95],
                rules: START_ROOT | END_ROOT | STRONG_CHORD | SMOOTH | WIDE,
                degrees: [1, 6, 3, 7],
                ..base
            },
        }
    }

    pub fn has(&self, rule: u32) -> bool {
        self.rules & rule != 0
    }

    /// How many octaves the melody spans.
    pub fn octaves(&self) -> f32 {
        ((0.5 + 2.5 * self.knobs[RANGE]) * 2.0).round() / 2.0
    }

    /// After how many bars it says itself again; 0: never.
    pub fn repeats(&self) -> usize {
        REPEATS[((self.knobs[REPEAT] * 3.0).round() as usize).min(3)]
    }

    /// The bar's chord, as its place in [`Self::degrees`].
    pub fn chord_of(&self, bar: usize) -> usize {
        bar % self.degrees.len()
    }
}

/// How high the curve through `points` is at `t`, both 0…1: smooth, and never beyond the points.
pub(crate) fn curve_at(points: &[f32; 4], t: f32) -> f32 {
    let x = t.clamp(0.0, 1.0) * 3.0;
    let i = (x as usize).min(2);
    let f = x - i as f32;
    let (a, b) = (points[i], points[i + 1]);
    // The slope at a point: level at a peak, else the gentler of its two sides, so that nothing overshoots.
    let slope = |k: usize| -> f32 {
        if k == 0 || k == 3 {
            return 0.0;
        }
        let (l, r) = (points[k] - points[k - 1], points[k + 1] - points[k]);
        match l * r > 0.0 {
            true => l.signum() * l.abs().min(r.abs()),
            false => 0.0,
        }
    };
    let (f2, f3) = (f * f, f * f * f);
    let v = (2.0 * f3 - 3.0 * f2 + 1.0) * a
        + (f3 - 2.0 * f2 + f) * slope(i)
        + (3.0 * f2 - 2.0 * f3) * b
        + (f3 - f2) * slope(i + 1);
    v.clamp(0.0, 1.0)
}

/// The scale steps of a chord on a degree, from its root.
fn steps(brief: &Brief, slot: usize) -> &'static [i32] {
    match (brief.has(SEVENTHS), slot) {
        (true, 0) => &[0, 2, 4, 6, 8],
        (true, _) => &[0, 2, 4, 6],
        _ => &[0, 2, 4],
    }
}

/// The chord in `slot` by its numeral and its name (`VI`, `Abmaj7`).
pub(crate) fn chord_name(brief: &Brief, slot: usize, (root, mask): (u8, u16)) -> (String, String) {
    const FLATS: [&str; 12] = [
        "C", "Db", "D", "Eb", "E", "F", "Gb", "G", "Ab", "A", "Bb", "B",
    ];
    const NUMERALS: [&str; 7] = ["I", "II", "III", "IV", "V", "VI", "VII"];
    let offs = scale_offsets(mask);
    let degree = i32::from(brief.degrees[slot % 4]);
    let base = 24 + i32::from(root);
    let at = |step: i32| i32::from(key_of(base, &offs, degree + step, 0));
    let of = |step: i32| (at(step) - at(0)).rem_euclid(12);
    let (third, fifth, seventh, ninth) = (of(2), of(4), of(6), of(8));
    let minor = third == 3;
    let sevenths = brief.has(SEVENTHS);
    let ninth = slot == 0 && ninth == 2;
    let quality = match (third, fifth, sevenths) {
        (3, 6, true) if seventh == 10 => "m7b5".to_owned(),
        (3, 6, _) => "dim".to_owned(),
        (4, 8, _) => "aug".to_owned(),
        (_, _, true) => {
            let n = if ninth { "9" } else { "7" };
            match (minor, seventh) {
                (true, _) => format!("m{n}"),
                (false, 11) => format!("maj{n}"),
                _ => n.to_owned(),
            }
        }
        (3, ..) => "m".to_owned(),
        _ => String::new(),
    };
    let numeral = NUMERALS[(degree - 1).rem_euclid(7) as usize];
    let numeral = match minor {
        true => numeral.to_lowercase(),
        false => numeral.to_owned(),
    };
    let name = FLATS[at(0).rem_euclid(12) as usize];
    (numeral, format!("{name}{quality}"))
}

/// The scale's semitones: a chromatic one is written in minor, as the old panel did for all but major styles.
fn scale_offsets(mask: u16) -> Vec<i32> {
    match mask.count_ones() {
        3..=10 => offsets(mask),
        _ => offsets(crate::song::scales::SCALE_MASKS[12]),
    }
}

/// The cells of a brief: how long one is, how many a bar has, how many there are.
#[derive(Clone, Copy, Debug)]
struct Cells {
    len: f64,
    bar: usize,
    all: usize,
}

impl Cells {
    fn of(brief: &Brief, bpb: f64) -> Self {
        let len = SPEEDS[brief.speed.min(SPEEDS.len() - 1)].1;
        let len = if brief.has(TRIPLETS) {
            len * 2.0 / 3.0
        } else {
            len
        };
        let bar = ((bpb / len).round() as usize).max(1);
        Self {
            len: bpb / bar as f64,
            bar,
            all: bar * usize::from(brief.bars.max(1)),
        }
    }
}

/// How gladly cell `k` starts a note, 0…1, by the style.
fn weight(style: Style, cells: &Cells, k: usize) -> f64 {
    let beat = (k % cells.bar) as f64 * cells.len;
    let on = |every: f64| (beat / every - (beat / every).round()).abs() < 1e-6;
    match style {
        Style::Acid | Style::Arp => 0.75 + if on(1.0) { 0.15 } else { 0.0 },
        Style::House => match (on(1.0), on(0.5)) {
            (true, _) => 0.35,
            (_, true) => 1.0,
            _ => 0.4,
        },
        Style::Ambient => match (beat < 1e-6, on(2.0), on(1.0)) {
            (true, ..) => 1.0,
            (_, true, _) => 0.8,
            (.., true) => 0.5,
            _ => 0.15,
        },
        Style::Lofi | Style::Trap => match (beat < 1e-6, on(1.0), on(0.5)) {
            (true, ..) => 0.95,
            // The second and the fourth beat are the snare's.
            (_, true, _) => 0.5,
            (.., true) => 0.65,
            _ => 0.42,
        },
        _ => match (beat < 1e-6, on(1.0), on(0.5)) {
            (true, ..) => 1.0,
            (_, true, _) => 0.8,
            (.., true) => 0.5,
            _ => 0.25,
        },
    }
}

/// How much of the way to the next note one sounds.
fn gate(style: Style) -> f64 {
    match style {
        Style::Acid | Style::Arp => 0.7,
        Style::House => 0.55,
        Style::Trap => 0.85,
        Style::Ambient | Style::Epic => 1.0,
        _ => 0.92,
    }
}

/// The writer: a brief, an idea and the place they go to.
struct Writer<'a> {
    brief: &'a Brief,
    idea: &'a Idea,
    at: Place<'a>,
    cells: Cells,
    offs: Vec<i32>,
    degrees: Vec<u8>,
}

impl Writer<'_> {
    /// How many cells are free for notes: with the rest, all but the last beat.
    fn open(&self) -> usize {
        match self.brief.has(REST) {
            true => {
                let beat = (1.0 / self.cells.len).round().max(1.0) as usize;
                self.cells.all.saturating_sub(beat).max(1)
            }
            false => self.cells.all,
        }
    }

    /// Half a phrase of call and answer: a bar, or half of the only one.
    fn half(&self) -> usize {
        match self.brief.bars {
            0 | 1 => (self.cells.bar / 2).max(1),
            _ => self.cells.bar,
        }
    }

    fn answers(&self, k: usize) -> bool {
        self.brief.has(CALL) && (k / self.half()) % 2 == 1
    }

    /// The cell whose dice cell `k` uses: an answer's are its call's, a repeat's the first time's.
    fn source(&self, k: usize) -> usize {
        let k = if self.answers(k) { k - self.half() } else { k };
        let motif = self.brief.repeats() * self.cells.bar;
        if motif == 0 || k < motif {
            return k;
        }
        let changed = self.brief.has(CHANGE) && k % motif >= motif - (motif / 4).max(1);
        if changed { k } else { k % motif }
    }

    /// Whether a note starts in cell `k`, for `part`.
    fn starts(&self, part: usize, k: usize) -> bool {
        let half = self.half();
        // The call leaves the answer room to breathe in.
        let breath = self.brief.has(CALL)
            && !self.answers(k)
            && k % half >= half - (half / 4).max(1)
            && self.cells.all > half;
        if k >= self.open() || part == MELODY && breath {
            return false;
        }
        let mut w = weight(self.brief.style, &self.cells, k);
        if part == BASS && k % self.cells.bar == 0 {
            w = 1.0;
        }
        if self.brief.has(KICK) && !self.at.kicks.is_empty() {
            let (from, len) = (k as f64 * self.cells.len, self.cells.len);
            let kick = (self.at.kicks.iter()).any(|b| (b - from).abs() < len / 2.0);
            if kick {
                return true;
            }
            w *= 0.3;
        }
        let surprise = f64::from(self.brief.knobs[SURPRISE]);
        let s = self.source(k);
        // A surprise turns the weights round: the note no one waits for.
        if self.idea.roll(0, 8 + part as u64, s) < surprise * 0.3 {
            w = 1.0 - w;
        }
        let density = f64::from(self.brief.knobs[DENSITY]).max(0.03);
        let p = 1.0 - (1.0 - density).powf(w * 1.6);
        self.idea.roll(0, part as u64, s) < p
    }

    /// Where cell `k` lies in beats, swung.
    fn beat(&self, k: usize) -> f64 {
        let swing = match self.brief.has(TRIPLETS) {
            true => 0.0,
            false => f64::from(self.brief.knobs[SWING]) * 0.66,
        };
        let odd = if k % self.cells.bar % 2 == 1 {
            swing
        } else {
            0.0
        };
        (k as f64 + odd) * self.cells.len
    }

    /// The tonic the melody is counted from.
    fn base(&self) -> i32 {
        60 + i32::from(self.at.scale.0) + 12 * i32::from(self.brief.octave)
    }

    /// The key of the scale's step `degree` from the tonic, 0 the tonic itself.
    fn key(&self, degree: i32) -> i32 {
        i32::from(key_of(self.base(), &self.offs, degree + 1, 0))
    }

    /// The scale degrees of the chord under cell `k`, within one octave from the tonic.
    fn chord_degrees(&self, k: usize) -> Vec<i32> {
        let bar = k / self.cells.bar;
        let n = self.offs.len() as i32;
        let d = i32::from(self.degrees[bar.min(self.degrees.len() - 1)]);
        [0, 2, 4].map(|s| (d - 1 + s).rem_euclid(n)).to_vec()
    }

    /// A note, `len` beats long, but never past the end; louder on the strong places.
    fn note(&self, k: usize, len: f64, key: i32, loud: f64) -> Event {
        let ppq = f64::from(PPQ);
        let start = (self.beat(k) * ppq).round();
        let end = (self.open() as f64 * self.cells.len * ppq).round();
        let ticks = (len * ppq).round().min(end - start).max(1.0);
        let w = weight(Style::Pop, &self.cells, k);
        let velocity = loud + 34.0 * w + 26.0 * (self.idea.roll(1, 30, k) - 0.5);
        Event::Note {
            pos: start as u32,
            key: key.clamp(0, 127) as u8,
            len_beats: ticks / ppq,
            velocity: velocity.round().clamp(1.0, 255.0) as u8,
            pan: Event::DEFAULT_PAN,
            slide: false,
        }
    }

    /// The melody's cells: every start, with the least of the notes' rules that decide them.
    fn melody(&self) -> Vec<Event> {
        let b = self.brief;
        let n = self.offs.len() as i32;
        let reach = b.octaves() * n as f32 / 2.0;
        // The degrees within reach (0 the tonic), in the range of the keys.
        let floor = if b.has(ROOM) { 48 } else { 12 };
        let mut lo = (-reach.ceil()) as i32;
        let mut hi = reach.ceil() as i32;
        while self.key(lo) < floor && lo < 60 {
            lo += 1;
        }
        hi = hi.max(lo + n);
        while self.key(hi) > 120 && hi > lo + 2 {
            hi -= 1;
        }
        let mut starts: Vec<usize> = (0..self.cells.all)
            .filter(|&k| self.starts(MELODY, k))
            .collect();
        // Two short notes right behind each other sound like a slip unless many are wanted or the style lives on them.
        if !b.has(KICK) && !matches!(b.style, Style::Acid | Style::Arp) && self.cells.len < 0.3 {
            let few = 0.9 * (1.0 - f64::from(b.knobs[DENSITY]));
            let mut before = None;
            starts.retain(|&k| {
                let close = k > 0 && before == Some(k - 1);
                let weak = k % 2 == 1;
                let kept = !(close && weak && self.idea.roll(0, 7, self.source(k)) < 0.3 + few);
                before = if kept { Some(k) } else { before };
                kept
            });
        }
        if starts.is_empty() {
            starts.push(0);
        }
        let surprise = f64::from(b.knobs[SURPRISE]);
        let leaps = f64::from(b.knobs[LEAPS]);
        let leap = if b.has(FIFTH) { 7 } else { 127 };
        let mut placed: Vec<(usize, i32)> = Vec::new();
        let mut held = 0;
        let last = starts.len() - 1;
        for (i, &k) in starts.iter().enumerate() {
            if k < held && i != last {
                continue;
            }
            let s = self.source(k);
            let t = k as f32 / (self.cells.all.max(2) - 1) as f32;
            let aim = f64::from(lo) + f64::from(curve_at(&b.curve, t)) * f64::from(hi - lo);
            let mut want = aim + (self.idea.roll(1, 1, s) - 0.5) * (2.0 + 10.0 * leaps);
            if self.idea.roll(1, 2, s) < surprise * 0.35 {
                want += if self.idea.roll(1, 3, s) < 0.5 {
                    5.0
                } else {
                    -5.0
                };
            }
            let prev = placed.last().map(|p| p.1);
            // Small leaps wanted: the line walks toward the curve rather than jumping to it.
            if let Some(prev) = prev {
                let most = 1.0 + 9.0 * leaps;
                want = want.clamp(f64::from(prev) - most, f64::from(prev) + most);
            }
            let root = |d: i32| d.rem_euclid(n) == 0;
            let chord = self.chord_degrees(k);
            let beat = k as f64 % self.cells.bar as f64 * self.cells.len;
            let strong = (beat / 2.0 - (beat / 2.0).round()).abs() < 1e-6;
            let next_strong = b.has(STRONG_CHORD) && strong;
            let answered = b.has(CALL)
                && self.answers(k)
                && starts.get(i + 1).is_none_or(|&next| !self.answers(next));
            let wish = |d: i32| -> bool {
                if i == 0 && b.has(START_ROOT) || i == last && b.has(END_ROOT) {
                    return root(d);
                }
                // The root is kept for the end.
                if i + 1 == last && b.has(END_ROOT) && root(d) {
                    return false;
                }
                if next_strong || answered {
                    return chord.contains(&d.rem_euclid(n));
                }
                true
            };
            let bound = |d: i32| -> bool {
                prev.is_none_or(|p| {
                    (self.key(d) - self.key(p)).abs() <= leap && !(b.has(NO_TWICE) && d == p)
                })
            };
            let nearest = |ok: &dyn Fn(i32) -> bool| {
                (lo - n..=hi + n)
                    .filter(|&d| (0..=127).contains(&self.key(d)) && self.key(d) >= floor.min(48))
                    .filter(|&d| ok(d))
                    .min_by(|x, y| {
                        (f64::from(*x) - want)
                            .abs()
                            .total_cmp(&(f64::from(*y) - want).abs())
                    })
            };
            let degree = nearest(&|d| bound(d) && wish(d))
                .or_else(|| nearest(&bound))
                .unwrap_or(0);
            if b.has(LOW_LONG) && degree < lo + (hi - lo) / 3 {
                held = k + 3;
            }
            placed.push((k, degree));
        }
        let gate = gate(b.style);
        (0..placed.len())
            .map(|i| {
                let (k, degree) = placed[i];
                let next = placed
                    .get(i + 1)
                    .map_or(self.open() as f64 * self.cells.len, |p| self.beat(p.0));
                let room = next - self.beat(k);
                let low = b.has(LOW_LONG) && degree < lo + (hi - lo) / 3;
                let long = match b.style {
                    Style::Ambient => 8.0,
                    Style::Epic => 4.0,
                    _ => 2.0,
                };
                let len = if low {
                    room
                } else {
                    (room * gate).min(long).max(self.cells.len * 0.4).min(room)
                };
                self.note(k, len, self.key(degree), 176.0)
            })
            .collect()
    }

    /// The bass: the chords' roots, two octaves down, with a fifth or an octave where it leaps.
    fn bass(&self) -> Vec<Event> {
        let b = self.brief;
        let mut starts: Vec<usize> = (0..self.cells.all)
            .filter(|&k| self.starts(BASS, k))
            .collect();
        if starts.is_empty() {
            starts.push(0);
        }
        let base = 36 + i32::from(self.at.scale.0) - if self.at.scale.0 > 7 { 12 } else { 0 };
        let base = if b.parts[MELODY] || b.parts[CHORDS] {
            base
        } else {
            (base + 12 * i32::from(b.octave)).max(12)
        };
        let gate = gate(b.style);
        let free = f64::from(b.knobs[LEAPS] * 0.6 + b.knobs[SURPRISE] * 0.4);
        (0..starts.len())
            .map(|i| {
                let k = starts[i];
                let bar = k / self.cells.bar;
                let d = i32::from(self.degrees[bar.min(self.degrees.len() - 1)]);
                // The root under the chord, no higher than a fifth over the tonic.
                let d = if d > 5 { d - self.offs.len() as i32 } else { d };
                let s = self.source(k);
                let step = match (k % self.cells.bar, self.idea.roll(1, 20, s)) {
                    (0, _) => 0,
                    (_, r) if r < free * 0.35 => 4,
                    (_, r) if r < free * 0.8 => self.offs.len() as i32,
                    _ => 0,
                };
                let next = starts
                    .get(i + 1)
                    .map_or(self.open() as f64 * self.cells.len, |&n| self.beat(n));
                let room = next - self.beat(k);
                let g = if b.has(LOW_LONG) { 1.0 } else { gate };
                let len = (room * g).min(if b.has(LOW_LONG) { 4.0 } else { 1.5 });
                let key = i32::from(key_of(base, &self.offs, d + step, 0));
                self.note(k, len, key, 184.0)
            })
            .collect()
    }

    fn chords(&self) -> Vec<Event> {
        let b = self.brief;
        let base = 48 + i32::from(self.at.scale.0) - if self.at.scale.0 > 7 { 12 } else { 0 }
            + 12 * i32::from(b.octave.clamp(-1, 2));
        let bar = self.cells.bar;
        let mut out = Vec::new();
        let mut prev: Option<Vec<i32>> = None;
        for (i, &d) in self.degrees.iter().enumerate() {
            let chord: Vec<i32> = (steps(b, b.chord_of(i)).iter())
                .map(|&s| i32::from(key_of(base, &self.offs, i32::from(d) + s, 0)))
                .collect();
            let mut chord = match (b.has(SMOOTH), &prev) {
                // A 9th more or less than the chord before: only as many tones as both have are compared.
                (true, Some(prev)) => voice_led(&chord, Some(prev), base),
                _ => chord,
            };
            prev = Some(chord.clone());
            if b.has(WIDE) && chord.len() > 2 {
                chord[1] += 12;
                if chord.len() > 3 {
                    chord[3] += 12;
                }
            }
            if b.has(ROOM) {
                while chord.iter().any(|&k| k < 48) {
                    chord.iter_mut().for_each(|k| *k += 12);
                }
            }
            chord.sort_unstable();
            chord.dedup();
            let first = i * bar;
            let cell = |beat: f64| ((beat / self.cells.len).round() as usize).min(bar - 1);
            let bpb = self.at.bpb;
            if b.style == Style::Arp {
                self.arp(first, &chord, &mut out);
                continue;
            }
            // Where the chord is struck in its bar, and for how long, in beats.
            let hits: Vec<(f64, f64)> = match b.style {
                Style::House | Style::Acid => (0..bpb.floor() as usize)
                    .map(|n| (n as f64 + 0.5, 0.3))
                    .filter(|h| {
                        let s = self.source(first + cell(h.0));
                        self.idea.roll(0, 40, s) < 0.35 + 0.65 * f64::from(b.knobs[DENSITY])
                    })
                    .collect(),
                Style::Trap => vec![(0.0, bpb / 2.0), (bpb / 2.0, bpb / 2.0)],
                Style::Lofi if b.knobs[DENSITY] > 0.5 && bpb >= 3.0 => {
                    vec![(0.0, 1.5), (1.5, bpb - 1.5)]
                }
                _ => vec![(0.0, bpb)],
            };
            for (beat, len) in hits {
                let k = first + cell(beat);
                if k >= self.open() {
                    continue;
                }
                for (n, &key) in chord.iter().enumerate() {
                    let mut e = self.note(k, len, key, 132.0);
                    // Keys under a hand: a hair after each other.
                    if b.style == Style::Lofi
                        && let Event::Note { pos, len_beats, .. } = &mut e
                    {
                        let late = 3 * n as u32;
                        *pos += late;
                        *len_beats = (*len_beats - f64::from(late) / f64::from(PPQ)).max(0.05);
                    }
                    out.push(e);
                }
            }
        }
        out
    }

    /// A bar's chord one tone at a time, up, down or up and down by the idea, over the melody's range.
    fn arp(&self, first: usize, chord: &[i32], out: &mut Vec<Event>) {
        let octaves = self.brief.octaves().ceil() as i32;
        let mut tones: Vec<i32> = (0..octaves)
            .flat_map(|o| chord.iter().map(move |k| k + 12 * o))
            .collect();
        tones.sort_unstable();
        tones.dedup();
        match (self.idea.roll(1, 50, 0) * 3.0) as usize {
            0 => {}
            1 => tones.reverse(),
            _ => {
                let back: Vec<i32> = tones.iter().rev().skip(1).copied().collect();
                tones.extend(back.iter().take(back.len().saturating_sub(1)));
            }
        }
        let gate = gate(self.brief.style);
        for k in 0..self.cells.bar {
            let at = first + k;
            if at >= self.open() || !(k == 0 || self.starts(CHORDS, at)) {
                continue;
            }
            // A surprise takes another tone.
            let s = self.source(at);
            let jump = match self.idea.roll(1, 51, s) < f64::from(self.brief.knobs[SURPRISE]) * 0.4
            {
                true => 2,
                false => 0,
            };
            let key = tones[(k + jump) % tones.len()];
            out.push(self.note(at, self.cells.len * gate, key, 150.0));
        }
    }
}

/// The notes of `idea` for `brief` in `at` (module docs), sorted: the chords', the melody's and the bass's.
pub(crate) fn write(brief: &Brief, idea: &Idea, at: Place) -> [Vec<Event>; 3] {
    let offs = scale_offsets(at.scale.1);
    let bars = usize::from(brief.bars.max(1));
    let mut degrees: Vec<u8> = (0..bars)
        .map(|bar| {
            let d = usize::from(brief.degrees[brief.chord_of(bar)].max(1));
            ((d - 1) % offs.len() + 1) as u8
        })
        .collect();
    // The clip's own notes are the melody: the chords are looked for under them.
    if let Some(mine) = at.mine {
        // Counted from the tonic, as the scale's steps are.
        let mut mine = mine.to_vec();
        for e in &mut mine {
            if let Event::Note { key, .. } = e {
                *key = (*key + 12 - at.scale.0 % 12) % 12;
            }
        }
        degrees = fitted(&mine, &offs, bars, at.bpb);
    }
    let writer = Writer {
        brief,
        idea,
        at,
        cells: Cells::of(brief, at.bpb),
        offs,
        degrees,
    };
    let mut out: [Vec<Event>; 3] = Default::default();
    match at.mine {
        Some(mine) => {
            let end = bars as f64 * at.bpb * f64::from(PPQ);
            let mine = mine.iter().filter(|e| span(e).is_some_and(|n| n.0 < end));
            out[MELODY].extend(mine.copied());
        }
        None if brief.parts[MELODY] => out[MELODY] = writer.melody(),
        None => {}
    }
    if brief.parts[CHORDS] {
        out[CHORDS] = writer.chords();
    }
    if brief.parts[BASS] {
        out[BASS] = writer.bass();
    }
    out.map(sorted)
}

/// The lowest and the highest key the melody's curve reaches.
pub(crate) fn reach(brief: &Brief, scale: (u8, u16)) -> (f32, f32) {
    let base = 60.0 + f32::from(scale.0) + 12.0 * f32::from(brief.octave);
    let half = 6.0 * brief.octaves();
    (base - half, base + half)
}

#[cfg(test)]
mod tests;
